//! Lekce 13: opce. Grafy výplat a zisku, binomický strom s cenou opce v každém uzlu
//! a simulace zajištění prodané opce (delta hedging) s různou četností přenastavení.

use anyhow::bail;
use egui::{Align2, Color32, RichText};
use egui_plot::{
    Bar, BarChart, Corner, HLine, Legend, Line, LineStyle, PlotBounds, PlotPoint, Points, Text,
    VLine,
};

use super::widgets::{number_slider, power_slider, seed_controls, static_plot};
use super::{Lesson, Scene, coarse_spacer, format_number, format_significant, nice_spacer};
use crate::math::finance::{self, BinomialTree, Contract, OptionKind};
use crate::math::sde;
use crate::math::stats::{self, Histogram};

const SCENES: &[Scene] = &[
    Scene {
        id: "l13-vyplata-kupni",
        description: "Výplata a zisk koupené kupní opce s realizační cenou 100",
    },
    Scene {
        id: "l13-vyplata-prodejni",
        description: "Výplata a zisk koupené prodejní opce s realizační cenou 100",
    },
    Scene {
        id: "l13-strom-1",
        description: "Binomický strom s jedním krokem",
    },
    Scene {
        id: "l13-strom-4",
        description: "Binomický strom se čtyřmi kroky a cena opce podle počtu kroků",
    },
    Scene {
        id: "l13-zajisteni-4",
        description: "Zajištění prodané kupní opce se 4 přenastaveními za rok",
    },
    Scene {
        id: "l13-zajisteni-256",
        description: "Zajištění prodané kupní opce s 256 přenastaveními za rok",
    },
];

const STOCK_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const OPTION_COLOR: Color32 = Color32::from_rgb(214, 39, 40);
const PORTFOLIO_COLOR: Color32 = Color32::from_rgb(44, 160, 44);
const PROFIT_COLOR: Color32 = Color32::from_rgb(255, 127, 14);
const NAKED_COLOR: Color32 = Color32::from_rgb(190, 190, 190);
const HEDGED_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const DARK: Color32 = Color32::from_rgb(40, 40, 40);

const SIDE_WIDTH: f32 = 310.0;
/// Dnešní cena akcie.
const S0: f64 = 100.0;
/// Doba do splatnosti (roky).
const MATURITY: f64 = 1.0;
/// Počet kroků stromu pro „přesnou“ cenu (limitu) a pro zajištění.
const FINE_STEPS: usize = 512;
/// Nejvíc kroků stromu, který se kreslí.
const MAX_DRAWN_STEPS: usize = 6;
/// Nejvíc kroků v grafu ceny podle počtu kroků.
const CONVERGENCE_STEPS: usize = 100;
/// Počet simulovaných cest při zajištění.
const HEDGE_PATHS: usize = 2000;
/// Drift akcie ve skutečném světě (zajištění na něm nezávisí).
const MU: f64 = 0.08;
/// Největší počet přenastavení: 2^9 = 512.
const MAX_HEDGE_LEVEL: u32 = 9;

/// Klíč keše simulace zajištění: realizační cena, volatilita, sazba, semínko a druh opce.
type HedgeKey = (u64, u64, u64, u64, OptionKind);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Payoff,
    Tree,
    Hedge,
}

/// Výsledky zajištění: pro každou cestu (zajištěné při 1, 2, 4, … přenastaveních) a bez zajištění.
struct HedgeData {
    paths: Vec<Vec<f64>>,
    tree: BinomialTree,
    hedged: Vec<Vec<f64>>,
    naked: Vec<f64>,
}

pub struct OptionsLesson {
    mode: Mode,
    seed: u64,
    kind: OptionKind,
    /// Koupená (true) nebo prodaná opce.
    long: bool,
    show_stock: bool,
    strike: f64,
    /// Volatilita a sazba v procentech za rok.
    sigma: f64,
    rate: f64,
    tree_steps: usize,
    hedge_level: u32,
    hedge_cache: Option<(HedgeKey, HedgeData)>,
}

impl Default for OptionsLesson {
    fn default() -> Self {
        Self {
            mode: Mode::Payoff,
            seed: 1,
            kind: OptionKind::Call,
            long: true,
            show_stock: false,
            strike: 100.0,
            sigma: 20.0,
            rate: 4.0,
            tree_steps: 1,
            hedge_level: 2,
            hedge_cache: None,
        }
    }
}

fn kind_combo(ui: &mut egui::Ui, kind: &mut OptionKind) {
    egui::ComboBox::from_id_salt("l13_kind")
        .selected_text(kind.label())
        .width(130.0)
        .show_ui(ui, |ui| {
            for k in OptionKind::ALL {
                ui.selectable_value(kind, k, k.label());
            }
        });
}

impl OptionsLesson {
    fn contract(&self) -> Contract {
        Contract {
            kind: self.kind,
            s0: S0,
            strike: self.strike,
            rate: self.rate / 100.0,
            sigma: self.sigma / 100.0,
            maturity: MATURITY,
        }
    }

    fn strike_slider(&mut self, ui: &mut egui::Ui) {
        ui.add(
            number_slider(&mut self.strike, 60.0..=140.0)
                .step_by(1.0)
                .text("realizační cena K")
                .custom_formatter(|value, _| format_number(value, 0)),
        );
    }

    fn market_sliders(&mut self, ui: &mut egui::Ui) {
        ui.add(
            number_slider(&mut self.sigma, 5.0..=60.0)
                .step_by(1.0)
                .text("volatilita σ (%)")
                .custom_formatter(|value, _| format_number(value, 0)),
        );
        ui.add_space(8.0);
        ui.add(
            number_slider(&mut self.rate, 0.0..=10.0)
                .step_by(0.5)
                .text("sazba r (%)")
                .custom_formatter(|value, _| format_number(value, 1)),
        );
    }

    fn payoff_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            kind_combo(ui, &mut self.kind);
            ui.add_space(8.0);
            ui.selectable_value(&mut self.long, true, "koupená");
            ui.selectable_value(&mut self.long, false, "prodaná");
            ui.add_space(8.0);
            self.strike_slider(ui);
            ui.add_space(8.0);
            ui.checkbox(&mut self.show_stock, "porovnat s akcií");
        });
        ui.add_space(6.0);
        let contract = self.contract();
        let premium = finance::binomial_price(contract, FINE_STEPS);
        let sign = if self.long { 1.0 } else { -1.0 };
        let k = self.strike;
        let curve = |f: &dyn Fn(f64) -> f64| -> Vec<[f64; 2]> {
            (0..=400)
                .map(|i| {
                    let s = 200.0 * f64::from(i) / 400.0;
                    [s, f(s)]
                })
                .collect()
        };
        let payoff = curve(&|s| sign * self.kind.payoff(s, k));
        let profit = curve(&|s| sign * (self.kind.payoff(s, k) - premium));
        let breakeven = match self.kind {
            OptionKind::Call => k + premium,
            OptionKind::Put => k - premium,
        };
        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            let corner = match (self.kind, self.long) {
                (OptionKind::Call, true) | (OptionKind::Put, false) => Corner::LeftTop,
                _ => Corner::RightTop,
            };
            static_plot("l13_payoff", available.x - SIDE_WIDTH - 16.0, available.y)
                .legend(Legend::default().position(corner))
                .x_grid_spacer(nice_spacer(200.0))
                .y_grid_spacer(nice_spacer(160.0))
                .x_axis_label("cena akcie v den splatnosti S(T)")
                .y_axis_label("Kč")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([0.0, -60.0], [200.0, 100.0]));
                    plot_ui.hline(HLine::new("", 0.0).color(Color32::GRAY).width(1.0));
                    plot_ui.vline(
                        VLine::new("realizační cena K", k)
                            .color(Color32::GRAY)
                            .style(LineStyle::dotted_dense())
                            .width(1.5),
                    );
                    if self.show_stock {
                        plot_ui.line(
                            Line::new("akcie: S(T) − S₀", curve(&|s| sign * (s - S0)))
                                .color(STOCK_COLOR)
                                .style(LineStyle::dashed_loose())
                                .width(1.8),
                        );
                    }
                    plot_ui.line(Line::new("výplata", payoff).color(OPTION_COLOR).width(3.0));
                    plot_ui.line(
                        Line::new("zisk = výplata − prémie", profit)
                            .color(PROFIT_COLOR)
                            .style(LineStyle::dashed_dense())
                            .width(2.2),
                    );
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        if self.long { "Koupená" } else { "Prodaná" },
                        self.kind.label()
                    ))
                    .strong(),
                );
                ui.label(match self.kind {
                    OptionKind::Call => "výplata max(S(T) − K, 0)",
                    OptionKind::Put => "výplata max(K − S(T), 0)",
                });
                ui.add_space(6.0);
                egui::Grid::new("l13_payoff_table")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("dnešní cena akcie S₀");
                        ui.label(format_number(S0, 0));
                        ui.end_row();
                        ui.label("realizační cena K");
                        ui.label(format_number(k, 0));
                        ui.end_row();
                        ui.label("splatnost T");
                        ui.label("1 rok");
                        ui.end_row();
                        ui.label("prémie (cena opce)");
                        ui.label(format_number(premium, 2));
                        ui.end_row();
                        ui.label("hranice zisku S(T)");
                        ui.label(format_number(breakeven, 2));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(if self.long {
                    "Kupující zaplatí prémii a víc ztratit nemůže. Zisk má, jen když se cena \
                     pohne dost daleko jeho směrem."
                } else {
                    "Prodávající dostane prémii hned, ale riskuje velkou ztrátu. Proto se \
                     zajišťuje."
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "Prémie je cena z binomického stromu (σ = {} %, r = {} %), úrok \
                         z prémie za rok zanedbáváme.",
                        format_number(self.sigma, 0),
                        format_number(self.rate, 1)
                    ))
                    .weak(),
                );
            });
        });
    }

    fn tree_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            kind_combo(ui, &mut self.kind);
            ui.add_space(8.0);
            self.strike_slider(ui);
            ui.add_space(8.0);
            ui.add(number_slider(&mut self.tree_steps, 1..=MAX_DRAWN_STEPS).text("kroků"));
        });
        ui.horizontal(|ui| self.market_sliders(ui));
        ui.add_space(6.0);
        let contract = self.contract();
        let n = self.tree_steps;
        let tree = BinomialTree::new(contract, n);
        let arbitrage_free = finance::tree_is_arbitrage_free(&contract, n);
        // Replikace v prvním kroku: delta akcií a peníze v bance.
        let root = finance::one_step(
            S0,
            tree.stock(1, 1),
            tree.stock(1, 0),
            (contract.rate * tree.dt).exp(),
            tree.value(1, 1),
            tree.value(1, 0),
        );
        let limit = finance::binomial_price(contract, 2048);
        // Ceny ze stromů, ve kterých je arbitráž, nedávají smysl a do grafu nepatří.
        let convergence: Vec<[f64; 2]> = (1..=CONVERGENCE_STEPS)
            .filter(|&m| finance::tree_is_arbitrage_free(&contract, m))
            .map(|m| [m as f64, finance::binomial_price(contract, m)])
            .collect();
        let s_hi = tree.stock(n, n);
        let s_lo = tree.stock(n, 0);
        let margin = 0.12 * (s_hi - s_lo);
        let dt = tree.dt;
        let (p_lo, p_hi) = convergence
            .iter()
            .fold((limit, limit), |(a, b), p| (a.min(p[1]), b.max(p[1])));
        let p_margin = 0.15 * (p_hi - p_lo).max(0.5);

        let available = ui.available_size();
        let total = available.x - SIDE_WIDTH - 24.0;
        let left = total * 0.58;
        ui.horizontal_top(|ui| {
            static_plot("l13_tree", left, available.y)
                .x_grid_spacer(nice_spacer(MATURITY))
                .y_grid_spacer(coarse_spacer(s_hi - s_lo + 2.0 * margin))
                .x_axis_label("čas (roky)")
                .y_axis_label("cena akcie S")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [-0.08, s_lo - margin],
                        [MATURITY + 0.12, s_hi + margin],
                    ));
                    plot_ui.hline(
                        HLine::new("", self.strike)
                            .color(Color32::GRAY)
                            .style(LineStyle::dotted_dense())
                            .width(1.2),
                    );
                    for i in 0..n {
                        for j in 0..=i {
                            let from = [dt * i as f64, tree.stock(i, j)];
                            for jj in [j, j + 1] {
                                plot_ui.line(
                                    Line::new(
                                        "",
                                        vec![from, [dt * (i + 1) as f64, tree.stock(i + 1, jj)]],
                                    )
                                    .color(Color32::from_gray(170))
                                    .width(1.2),
                                );
                            }
                        }
                    }
                    let nodes: Vec<[f64; 2]> = (0..=n)
                        .flat_map(|i| (0..=i).map(move |j| (i, j)))
                        .map(|(i, j)| [dt * i as f64, tree.stock(i, j)])
                        .collect();
                    plot_ui.points(Points::new("", nodes).color(STOCK_COLOR).radius(4.0));
                    for i in 0..=n {
                        for j in 0..=i {
                            let p = PlotPoint::new(dt * i as f64, tree.stock(i, j));
                            plot_ui.text(
                                Text::new(
                                    "",
                                    p,
                                    RichText::new(format_number(tree.stock(i, j), 2))
                                        .size(12.0)
                                        .color(STOCK_COLOR),
                                )
                                .id(format!("l13_s_{i}_{j}"))
                                .color(STOCK_COLOR)
                                .anchor(Align2::CENTER_BOTTOM),
                            );
                            plot_ui.text(
                                Text::new(
                                    "",
                                    p,
                                    RichText::new(format_number(tree.value(i, j), 2))
                                        .size(12.0)
                                        .color(OPTION_COLOR),
                                )
                                .id(format!("l13_v_{i}_{j}"))
                                .color(OPTION_COLOR)
                                .anchor(Align2::CENTER_TOP),
                            );
                        }
                    }
                });
            ui.add_space(8.0);
            static_plot("l13_convergence", total - left - 8.0, available.y)
                .legend(Legend::default().position(Corner::RightTop))
                .x_grid_spacer(nice_spacer(2.5 * CONVERGENCE_STEPS as f64))
                .y_grid_spacer(coarse_spacer(p_hi - p_lo + 2.0 * p_margin))
                .x_axis_label("počet kroků stromu")
                .y_axis_label("cena opce")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [0.0, p_lo - p_margin],
                        [CONVERGENCE_STEPS as f64 + 1.0, p_hi + p_margin],
                    ));
                    plot_ui.hline(
                        HLine::new("limita (2048 kroků)", limit)
                            .color(DARK)
                            .style(LineStyle::dashed_loose())
                            .width(1.5),
                    );
                    plot_ui.line(
                        Line::new("cena ze stromu", convergence)
                            .color(OPTION_COLOR)
                            .width(1.5),
                    );
                    if arbitrage_free {
                        plot_ui.points(
                            Points::new("", vec![[n as f64, tree.price()]])
                                .color(DARK)
                                .radius(5.0),
                        );
                    }
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new(format!("Binomický strom, {}", self.kind.label())).strong());
                ui.label("Modře cena akcie, červeně hodnota opce.");
                ui.add_space(6.0);
                egui::Grid::new("l13_tree_table")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("krok Δt (roky)");
                        ui.label(format_significant(dt, 4));
                        ui.end_row();
                        ui.label("růst u = e^(σ√Δt)");
                        ui.label(format_number(tree.up, 4));
                        ui.end_row();
                        ui.label("pokles d = 1/u");
                        ui.label(format_number(tree.down, 4));
                        ui.end_row();
                        ui.label("pravděpodobnost q");
                        ui.label(format_number(root.q, 4));
                        ui.end_row();
                        ui.label("replikace: akcií (delta)");
                        ui.label(format_number(root.delta, 4));
                        ui.end_row();
                        ui.label("replikace: v bance");
                        ui.label(format_number(root.bond, 2));
                        ui.end_row();
                        ui.label(format!("cena opce (strom, n = {n})"));
                        ui.label(format_number(tree.price(), 3));
                        ui.end_row();
                        ui.label("cena opce (2048 kroků)");
                        ui.label(format_number(limit, 3));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                if !arbitrage_free {
                    ui.label(
                        RichText::new(
                            "Pozor, tenhle strom nedává smysl: q není mezi 0 a 1. Banka v něm za \
                             krok vydělá aspoň tolik co akcie i při růstu (neplatí e^(rΔt) < u), \
                             takže na trhu je arbitráž. Přidej kroky, nebo zvětši volatilitu.",
                        )
                        .strong()
                        .color(OPTION_COLOR),
                    );
                    ui.add_space(6.0);
                }
                ui.label(
                    "Hodnota v uzlu je průměr dvou následníků s vahami q a 1 − q, diskontovaný \
                     o úrok za jeden krok. Počítá se od konce, kde je hodnota výplata.",
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Vpravo cena opce podle počtu kroků. S jemnějším stromem se ustálí.",
                    )
                    .weak(),
                );
            });
        });
    }

    fn hedge_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            kind_combo(ui, &mut self.kind);
            ui.add_space(8.0);
            self.strike_slider(ui);
            ui.add_space(8.0);
            ui.add(
                power_slider(&mut self.hedge_level, MAX_HEDGE_LEVEL, 2, "")
                    .text("přenastavení za rok"),
            );
        });
        ui.horizontal(|ui| {
            self.market_sliders(ui);
            ui.add_space(8.0);
            seed_controls(ui, &mut self.seed);
        });
        ui.add_space(6.0);
        let contract = self.contract();
        let key = (
            self.strike.to_bits(),
            self.sigma.to_bits(),
            self.rate.to_bits(),
            self.seed,
            self.kind,
        );
        if self.hedge_cache.as_ref().map(|(k, _)| *k) != Some(key) {
            let tree = BinomialTree::new(contract, FINE_STEPS);
            let paths = finance::stock_paths(&contract, MU, HEDGE_PATHS, FINE_STEPS, self.seed);
            let mut hedged = Vec::new();
            let mut naked = Vec::new();
            for level in 0..=MAX_HEDGE_LEVEL {
                let (h, n) = finance::hedge_results(&tree, &paths, 1usize << level);
                hedged.push(h);
                naked = n;
            }
            self.hedge_cache = Some((
                key,
                HedgeData {
                    paths,
                    tree,
                    hedged,
                    naked,
                },
            ));
        }
        let Some((_, data)) = &self.hedge_cache else {
            return;
        };
        let n = 1usize << self.hedge_level;
        let coarse = sde::coarsen(&data.paths[0], FINE_STEPS / n);
        let trace = finance::hedge(&data.tree, &coarse);
        let fine_dt = MATURITY / FINE_STEPS as f64;
        let stock_line: Vec<[f64; 2]> = data.paths[0]
            .iter()
            .enumerate()
            .map(|(i, &s)| [fine_dt * i as f64, s])
            .collect();
        // Hodnota opce podél jemné cesty (podle stromu), aby byla vidět hladce.
        let option_line: Vec<[f64; 2]> = data.paths[0]
            .iter()
            .enumerate()
            .map(|(i, &s)| {
                let v = if i == FINE_STEPS {
                    self.kind.payoff(s, self.strike)
                } else {
                    data.tree.value_at(i, s)
                };
                [fine_dt * i as f64, v]
            })
            .collect();
        // Body v okamžicích přenastavení a hodnota portfolia podél jemné cesty mezi nimi.
        let portfolio_points: Vec<[f64; 2]> = trace
            .times
            .iter()
            .zip(&trace.portfolio)
            .map(|(&t, &p)| [t, p])
            .collect();
        let portfolio_line: Vec<[f64; 2]> = trace
            .portfolio_along(self.rate / 100.0, &data.paths[0])
            .into_iter()
            .enumerate()
            .map(|(i, p)| [fine_dt * i as f64, p])
            .collect();
        let hedged = &data.hedged[self.hedge_level as usize];
        let sd_hedged = stats::variance(hedged).sqrt();
        let mean_hedged = stats::mean(hedged);
        let sd_naked = stats::variance(&data.naked).sqrt();
        let mean_naked = stats::mean(&data.naked);
        let (x_lo, x_hi) = (-40.0, 20.0);
        let bins = 120;
        let width = (x_hi - x_lo) / bins as f64;
        let bars = |values: &[f64], color: Color32| -> Vec<Bar> {
            let hist = Histogram::new(values, x_lo, width, bins);
            (0..bins)
                .filter(|&i| hist.counts[i] > 0)
                .map(|i| {
                    Bar::new(hist.center(i), hist.density(i))
                        .width(width)
                        .fill(color)
                        .stroke(egui::Stroke::NONE)
                })
                .collect()
        };
        let naked_bars = bars(&data.naked, NAKED_COLOR);
        let hedged_bars = bars(hedged, HEDGED_COLOR);
        let peak = Histogram::new(hedged, x_lo, width, bins)
            .counts
            .iter()
            .max()
            .map_or(0.1, |&c| c as f64 / (hedged.len() as f64 * width))
            .max(0.05);
        let (s_lo, s_hi) = data.paths[0]
            .iter()
            .fold((self.strike, self.strike), |(a, b), &s| {
                (a.min(s), b.max(s))
            });
        let s_margin = 0.08 * (s_hi - s_lo);
        let v_hi = option_line
            .iter()
            .map(|p| p[1])
            .chain(portfolio_line.iter().map(|p| p[1]))
            .fold(1.0, f64::max);
        let v_lo = option_line
            .iter()
            .map(|p| p[1])
            .chain(portfolio_line.iter().map(|p| p[1]))
            .fold(0.0, f64::min);
        let v_margin = 0.08 * (v_hi - v_lo);

        let available = ui.available_size();
        let total = available.x - SIDE_WIDTH - 24.0;
        let left = total * 0.5;
        let half = (available.y - 12.0) * 0.38;
        let third = available.y - 12.0 - 2.0 * half;
        let delta_line: Vec<[f64; 2]> = trace
            .times
            .iter()
            .zip(&trace.delta)
            .flat_map(|(&t, &d)| [[t, d], [t + MATURITY / n as f64, d]])
            .take(2 * n)
            .collect();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                static_plot("l13_hedge_stock", left, half)
                    .legend(Legend::default().position(Corner::LeftTop))
                    .x_grid_spacer(nice_spacer(MATURITY))
                    .y_grid_spacer(coarse_spacer(s_hi - s_lo + 2.0 * s_margin))
                    .y_axis_label("cena akcie")
                    .show(ui, |plot_ui| {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [0.0, s_lo - s_margin],
                            [MATURITY, s_hi + s_margin],
                        ));
                        plot_ui.hline(
                            HLine::new("realizační cena K", self.strike)
                                .color(Color32::GRAY)
                                .style(LineStyle::dotted_dense())
                                .width(1.5),
                        );
                        plot_ui.line(
                            Line::new("akcie (cesta 1)", stock_line)
                                .color(STOCK_COLOR)
                                .width(1.3),
                        );
                        if n <= 64 {
                            let points: Vec<[f64; 2]> = trace
                                .times
                                .iter()
                                .zip(&trace.stock)
                                .map(|(&t, &s)| [t, s])
                                .collect();
                            plot_ui.points(Points::new("", points).color(DARK).radius(3.5));
                        }
                    });
                ui.add_space(6.0);
                static_plot("l13_hedge_values", left, half)
                    .legend(Legend::default().position(Corner::LeftTop))
                    .x_grid_spacer(nice_spacer(MATURITY))
                    .y_grid_spacer(coarse_spacer(v_hi - v_lo + 2.0 * v_margin))
                    .y_axis_label("Kč")
                    .show(ui, |plot_ui| {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [0.0, v_lo - v_margin],
                            [MATURITY, v_hi + v_margin],
                        ));
                        plot_ui.line(
                            Line::new("hodnota opce", option_line)
                                .color(OPTION_COLOR)
                                .width(1.5),
                        );
                        plot_ui.line(
                            Line::new("zajišťovací portfolio", portfolio_line.clone())
                                .color(PORTFOLIO_COLOR)
                                .width(2.0),
                        );
                        if n <= 64 {
                            plot_ui.points(
                                Points::new("", portfolio_points)
                                    .color(PORTFOLIO_COLOR)
                                    .radius(3.5),
                            );
                        }
                    });
                ui.add_space(6.0);
                static_plot("l13_hedge_delta", left, third)
                    .legend(Legend::default().position(Corner::LeftTop))
                    .x_grid_spacer(nice_spacer(MATURITY))
                    .y_grid_spacer(coarse_spacer(1.2))
                    .x_axis_label("čas (roky)")
                    .y_axis_label("akcií")
                    .show(ui, |plot_ui| {
                        let (d_lo, d_hi) = match self.kind {
                            OptionKind::Call => (-0.1, 1.1),
                            OptionKind::Put => (-1.1, 0.1),
                        };
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [0.0, d_lo],
                            [MATURITY, d_hi],
                        ));
                        plot_ui.line(
                            Line::new("delta (držený počet akcií)", delta_line)
                                .color(DARK)
                                .width(1.6)
                                .allow_band(false),
                        );
                    });
            });
            ui.add_space(8.0);
            static_plot("l13_hedge_hist", total - left - 8.0, available.y)
                .legend(Legend::default().position(Corner::LeftTop))
                .x_grid_spacer(nice_spacer(x_hi - x_lo))
                .y_grid_spacer(coarse_spacer(peak * 1.15))
                .x_axis_label("výsledek banky na konci (Kč)")
                .y_axis_label("hustota")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [x_lo, 0.0],
                        [x_hi, peak * 1.15],
                    ));
                    plot_ui
                        .bar_chart(BarChart::new("bez zajištění", naked_bars).color(NAKED_COLOR));
                    plot_ui.bar_chart(
                        BarChart::new(format!("zajištění, {n}× za rok"), hedged_bars)
                            .color(HEDGED_COLOR),
                    );
                    plot_ui.vline(VLine::new("", 0.0).color(DARK).width(1.0));
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(
                    RichText::new(format!("Banka prodala {}", self.kind.accusative_label()))
                        .strong(),
                );
                ui.label(format!(
                    "za {} Kč a zajišťuje ji akciemi.",
                    format_number(data.tree.price(), 2)
                ));
                ui.add_space(6.0);
                egui::Grid::new("l13_hedge_table")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("přenastavení za rok");
                        ui.label(n.to_string());
                        ui.end_row();
                        ui.label("delta dnes");
                        ui.label(format_number(data.tree.delta(0, 0), 3));
                        ui.end_row();
                        ui.label("výsledek na cestě 1");
                        ui.label(format_number(trace.result(), 2));
                        ui.end_row();
                        ui.label(format!("průměr ({HEDGE_PATHS} cest)"));
                        ui.label(format_number(mean_hedged, 2));
                        ui.end_row();
                        ui.label("směrodatná odchylka");
                        ui.label(format_number(sd_hedged, 2));
                        ui.end_row();
                        ui.label("bez zajištění: průměr");
                        ui.label(format_number(mean_naked, 2));
                        ui.end_row();
                        ui.label("bez zajištění: odchylka");
                        ui.label(format_number(sd_naked, 2));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(RichText::new("Odchylka podle četnosti přenastavení").strong());
                egui::Grid::new("l13_hedge_levels")
                    .num_columns(2)
                    .spacing([12.0, 2.0])
                    .striped(true)
                    .show(ui, |ui| {
                        for level in (0..=MAX_HEDGE_LEVEL).step_by(2) {
                            ui.label(format!("{}×", 1u32 << level));
                            ui.label(format_number(
                                stats::variance(&data.hedged[level as usize]).sqrt(),
                                2,
                            ));
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Akcie roste s driftem 8 % ročně, zajištění na něm ale nezávisí. \
                         Čtyřikrát častější přenastavení, zhruba poloviční odchylka.",
                    )
                    .weak(),
                );
            });
        });
    }
}

impl Lesson for OptionsLesson {
    fn id(&self) -> &'static str {
        "l13"
    }

    fn title(&self) -> &'static str {
        "13. Opce"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Payoff, "Výplata");
            ui.selectable_value(&mut self.mode, Mode::Tree, "Binomický strom");
            ui.selectable_value(&mut self.mode, Mode::Hedge, "Zajištění");
        });
        ui.add_space(4.0);
        match self.mode {
            Mode::Payoff => self.payoff_ui(ui),
            Mode::Tree => self.tree_ui(ui),
            Mode::Hedge => self.hedge_ui(ui),
        }
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        // Drahou simulaci zajištění si necháme, výchozí parametry jsou ve všech scénách stejné.
        let cache = self.hedge_cache.take();
        *self = Self::default();
        self.hedge_cache = cache;
        match scene_id {
            "l13-vyplata-kupni" => self.show_stock = true,
            "l13-vyplata-prodejni" => self.kind = OptionKind::Put,
            "l13-strom-1" => self.mode = Mode::Tree,
            "l13-strom-4" => {
                self.mode = Mode::Tree;
                self.tree_steps = 4;
            }
            "l13-zajisteni-4" => self.mode = Mode::Hedge,
            "l13-zajisteni-256" => {
                self.mode = Mode::Hedge;
                self.hedge_level = 8;
            }
            other => bail!("lesson l13 has no scene {other}"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warns_about_arbitrage_in_tree() {
        let warned = |sigma: f64, rate: f64| {
            let mut lesson = OptionsLesson {
                mode: Mode::Tree,
                sigma,
                rate,
                ..Default::default()
            };
            super::super::widgets::testing::render(&mut lesson)
                .iter()
                .any(|text| text.contains("arbitráž"))
        };
        assert!(warned(5.0, 10.0));
        assert!(!warned(20.0, 4.0));
    }
}
