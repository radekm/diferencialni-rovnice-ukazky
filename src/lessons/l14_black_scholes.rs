//! Lekce 14: Black–Scholes. Cena opce a delta v závislosti na ceně akcie a době do splatnosti,
//! odhad ceny metodou Monte Carlo proti vzorci a numerické řešení rovnice vedení tepla,
//! na kterou se Black–Scholesova rovnice převede.

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{
    Bar, BarChart, Corner, HLine, Legend, Line, LineStyle, Plot, PlotBounds, Points, VLine,
    uniform_grid_spacer,
};

use super::{
    Lesson, Scene, axis_label, coarse_spacer, format_number, format_significant, log_label,
    nice_spacer,
};
use crate::math::black_scholes::{self as bs, HeatSolution};
use crate::math::finance::{self, Contract, OptionKind};
use crate::math::stats::{self, Histogram};

const SCENES: &[Scene] = &[
    Scene {
        id: "l14-cena-kupni",
        description: "Cena a delta kupní opce pro různé doby do splatnosti",
    },
    Scene {
        id: "l14-cena-prodejni",
        description: "Cena a delta prodejní opce pro různé doby do splatnosti",
    },
    Scene {
        id: "l14-mc-1000",
        description: "Monte Carlo s 1000 cestami",
    },
    Scene {
        id: "l14-mc-100000",
        description: "Monte Carlo se 100 000 cestami",
    },
    Scene {
        id: "l14-mc-mu",
        description: "Monte Carlo se skutečným driftem μ místo sazby r: špatná cena",
    },
    Scene {
        id: "l14-teplo-20",
        description: "Rovnice vedení tepla na mřížce s 20 kousky",
    },
    Scene {
        id: "l14-teplo-160",
        description: "Rovnice vedení tepla na mřížce se 160 kousky",
    },
    Scene {
        id: "l14-teplo-vybuch",
        description: "Příliš dlouhý krok v čase: řešení vybuchne",
    },
];

const TAU_COLORS: [Color32; 4] = [
    Color32::from_rgb(31, 119, 180),
    Color32::from_rgb(44, 160, 44),
    Color32::from_rgb(255, 127, 14),
    Color32::from_rgb(148, 103, 189),
];
const SNAPSHOT_COLORS: [Color32; 5] = [
    Color32::from_rgb(40, 40, 40),
    Color32::from_rgb(148, 103, 189),
    Color32::from_rgb(255, 127, 14),
    Color32::from_rgb(44, 160, 44),
    Color32::from_rgb(214, 39, 40),
];
const FORMULA_COLOR: Color32 = Color32::from_rgb(214, 39, 40);
const NUMERIC_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const BAR_COLOR: Color32 = Color32::from_rgb(158, 202, 225);
const EXERCISE_COLOR: Color32 = Color32::from_rgb(255, 187, 120);
const DARK: Color32 = Color32::from_rgb(40, 40, 40);

const SIDE_WIDTH: f32 = 310.0;
/// Dnešní cena akcie (pro Monte Carlo a tabulky).
const S0: f64 = 100.0;
/// Doba do splatnosti (roky).
const MATURITY: f64 = 1.0;
/// Doby do splatnosti, pro které se kreslí cena opce (a výplata pro τ = 0).
const TAUS: [f64; 4] = [1.0, 0.5, 0.25, 0.1];
/// Rozsah cen akcie v grafech.
const S_RANGE: (f64, f64) = (50.0, 150.0);
/// Nejvíc cest Monte Carlo.
const MAX_PATHS: usize = 100_000;
/// Skutečný drift akcie.
const MU: f64 = 0.08;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Price,
    MonteCarlo,
    Heat,
}

/// Klíč keše Monte Carlo: druh opce, realizační cena, volatilita, sazba, drift μ?, semínko.
type McKey = (OptionKind, u64, u64, u64, bool, u64);
/// Simulované ceny akcie v den splatnosti a diskontované výplaty.
type McData = (Vec<f64>, Vec<f64>);

pub struct BlackScholesLesson {
    mode: Mode,
    seed: u64,
    kind: OptionKind,
    strike: f64,
    /// Volatilita a sazba v procentech za rok.
    sigma: f64,
    rate: f64,
    /// Cena akcie, pro kterou se ukazují čísla v tabulce.
    spot: f64,
    // Monte Carlo: počet cest 10^paths_log a drift.
    paths_log: f64,
    use_mu: bool,
    mc_cache: Option<(McKey, McData)>,
    // Rovnice vedení tepla.
    pieces: usize,
    ratio: f64,
}

impl Default for BlackScholesLesson {
    fn default() -> Self {
        Self {
            mode: Mode::Price,
            seed: 1,
            kind: OptionKind::Call,
            strike: 100.0,
            sigma: 20.0,
            rate: 4.0,
            spot: 100.0,
            paths_log: 3.0,
            use_mu: false,
            mc_cache: None,
            pieces: 20,
            ratio: 0.4,
        }
    }
}

/// Graf bez možnosti posouvání a přibližování; rozsah os určí lekce.
fn static_plot(id: &str, width: f32, height: f32) -> Plot<'static> {
    Plot::new(id)
        .width(width.max(150.0))
        .height(height.max(120.0))
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .allow_double_click_reset(false)
        .x_axis_formatter(axis_label)
        .y_axis_formatter(axis_label)
}

fn seed_controls(ui: &mut egui::Ui, seed: &mut u64) {
    ui.label("semínko:");
    ui.add(egui::DragValue::new(seed).range(0..=u64::MAX / 2));
    if ui.button("Nové semínko").clicked() {
        *seed += 1;
    }
}

/// Body funkce ceny akcie na rozsahu grafu.
fn curve(f: impl Fn(f64) -> f64) -> Vec<[f64; 2]> {
    (0..=400)
        .map(|i| {
            let s = S_RANGE.0 + (S_RANGE.1 - S_RANGE.0) * f64::from(i) / 400.0;
            [s, f(s)]
        })
        .collect()
}

impl BlackScholesLesson {
    fn contract(&self, s: f64, tau: f64) -> Contract {
        Contract {
            kind: self.kind,
            s0: s,
            strike: self.strike,
            rate: self.rate / 100.0,
            sigma: self.sigma / 100.0,
            maturity: tau,
        }
    }

    fn common_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("l14_kind")
                .selected_text(self.kind.label())
                .width(130.0)
                .show_ui(ui, |ui| {
                    for k in OptionKind::ALL {
                        ui.selectable_value(&mut self.kind, k, k.label());
                    }
                });
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.strike, 60.0..=140.0)
                    .step_by(1.0)
                    .text("realizační cena K")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.sigma, 5.0..=60.0)
                    .step_by(1.0)
                    .text("volatilita σ (%)")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.rate, 0.0..=10.0)
                    .step_by(0.5)
                    .text("sazba r (%)")
                    .custom_formatter(|value, _| format_number(value, 1)),
            );
        });
    }

    fn price_ui(&mut self, ui: &mut egui::Ui) {
        self.common_controls(ui);
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.spot, S_RANGE.0..=S_RANGE.1)
                    .step_by(1.0)
                    .text("cena akcie S pro tabulku")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
        });
        ui.add_space(6.0);
        let payoff = curve(|s| self.kind.payoff(s, self.strike));
        let prices: Vec<Vec<[f64; 2]>> = TAUS
            .iter()
            .map(|&tau| curve(|s| bs::price(&self.contract(s, tau))))
            .collect();
        let deltas: Vec<Vec<[f64; 2]>> = TAUS
            .iter()
            .map(|&tau| curve(|s| bs::delta(&self.contract(s, tau))))
            .collect();
        let payoff_delta: Vec<[f64; 2]> = curve(|s| bs::delta(&self.contract(s, 0.0)));
        let c = self.contract(self.spot, MATURITY);
        let (d1, d2) = bs::d1_d2(&c);
        let exercise = match self.kind {
            OptionKind::Call => stats::standard_normal_cdf(d2),
            OptionKind::Put => stats::standard_normal_cdf(-d2),
        };
        let tree = finance::binomial_price(c, 2048);
        let v_hi = (S_RANGE.1 - S_RANGE.0) * 0.55;
        let (d_lo, d_hi) = match self.kind {
            OptionKind::Call => (-0.05, 1.05),
            OptionKind::Put => (-1.05, 0.05),
        };
        let corner = match self.kind {
            OptionKind::Call => Corner::LeftTop,
            OptionKind::Put => Corner::RightTop,
        };

        let available = ui.available_size();
        let width = available.x - SIDE_WIDTH - 16.0;
        let top = (available.y - 6.0) * 0.6;
        let bottom = available.y - 6.0 - top;
        let draw_lines =
            |plot_ui: &mut egui_plot::PlotUi, sets: &[Vec<[f64; 2]>], zero: &[[f64; 2]]| {
                for (index, (points, tau)) in sets.iter().zip(TAUS).enumerate() {
                    plot_ui.line(
                        Line::new(
                            format!("τ = {} roku", format_significant(tau, 2)),
                            points.clone(),
                        )
                        .color(TAU_COLORS[index])
                        .width(2.0),
                    );
                }
                plot_ui.line(
                    Line::new("τ = 0 (výplata)", zero.to_vec())
                        .color(DARK)
                        .style(LineStyle::dashed_dense())
                        .width(2.0)
                        .allow_band(false),
                );
            };
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                static_plot("l14_price", width, top)
                    .legend(Legend::default().position(corner))
                    .x_grid_spacer(nice_spacer(S_RANGE.1 - S_RANGE.0))
                    .y_grid_spacer(coarse_spacer(v_hi))
                    .y_axis_label("cena opce V")
                    .show(ui, |plot_ui| {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [S_RANGE.0, -1.0],
                            [S_RANGE.1, v_hi],
                        ));
                        draw_lines(plot_ui, &prices, &payoff);
                        plot_ui.vline(
                            VLine::new("", self.spot)
                                .color(Color32::GRAY)
                                .style(LineStyle::dotted_dense())
                                .width(1.2),
                        );
                    });
                ui.add_space(6.0);
                static_plot("l14_delta", width, bottom)
                    .legend(Legend::default().position(match self.kind {
                        OptionKind::Call => Corner::LeftTop,
                        OptionKind::Put => Corner::RightBottom,
                    }))
                    .x_grid_spacer(nice_spacer(S_RANGE.1 - S_RANGE.0))
                    .y_grid_spacer(coarse_spacer(1.1))
                    .x_axis_label("cena akcie S")
                    .y_axis_label("delta ∂V/∂S")
                    .show(ui, |plot_ui| {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [S_RANGE.0, d_lo],
                            [S_RANGE.1, d_hi],
                        ));
                        draw_lines(plot_ui, &deltas, &payoff_delta);
                        plot_ui.vline(
                            VLine::new("", self.spot)
                                .color(Color32::GRAY)
                                .style(LineStyle::dotted_dense())
                                .width(1.2),
                        );
                    });
            });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new(format!("Black–Scholes, {}", self.kind.label())).strong());
                ui.label(match self.kind {
                    OptionKind::Call => "V = S·Φ(d₁) − K·e^(−rτ)·Φ(d₂)",
                    OptionKind::Put => "V = K·e^(−rτ)·Φ(−d₂) − S·Φ(−d₁)",
                });
                ui.add_space(6.0);
                egui::Grid::new("l14_price_table")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("cena akcie S");
                        ui.label(format_number(self.spot, 0));
                        ui.end_row();
                        ui.label("doba do splatnosti τ");
                        ui.label("1 rok");
                        ui.end_row();
                        ui.label("d₁");
                        ui.label(format_number(d1, 4));
                        ui.end_row();
                        ui.label("d₂");
                        ui.label(format_number(d2, 4));
                        ui.end_row();
                        ui.label("cena opce (vzorec)");
                        ui.label(format_number(bs::price(&c), 3));
                        ui.end_row();
                        ui.label("cena opce (strom, 2048 kroků)");
                        ui.label(format_number(tree, 3));
                        ui.end_row();
                        ui.label("delta");
                        ui.label(format_number(bs::delta(&c), 4));
                        ui.end_row();
                        ui.label("gama ∂²V/∂S²");
                        ui.label(format_number(bs::gamma(&c), 4));
                        ui.end_row();
                        ui.label("q-pravděpodobnost uplatnění");
                        ui.label(format!("{} %", format_number(100.0 * exercise, 1)));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(
                    "Čím dál od splatnosti, tím víc je zalomení výplaty zaoblené, jako teplo, \
                     které se rozlévá. Delta je sklon křivky ceny.",
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Barevné křivky jsou ceny (nahoře) a delty (dole) pro různé doby do \
                         splatnosti τ, černá čárkovaná je výplata.",
                    )
                    .weak(),
                );
            });
        });
    }

    fn monte_carlo_ui(&mut self, ui: &mut egui::Ui) {
        self.common_controls(ui);
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.paths_log, 1.0..=5.0)
                    .step_by(0.25)
                    .text("počet cest")
                    .custom_formatter(|value, _| format_number(10f64.powf(value).round(), 0)),
            );
            ui.add_space(8.0);
            ui.checkbox(
                &mut self.use_mu,
                "akcie roste skutečným driftem μ = 8 % místo r",
            );
            ui.add_space(8.0);
            seed_controls(ui, &mut self.seed);
        });
        ui.add_space(6.0);
        let c = self.contract(S0, MATURITY);
        let drift = if self.use_mu { MU } else { c.rate };
        let key = (
            self.kind,
            self.strike.to_bits(),
            self.sigma.to_bits(),
            self.rate.to_bits(),
            self.use_mu,
            self.seed,
        );
        if self.mc_cache.as_ref().map(|(k, _)| *k) != Some(key) {
            let prices = bs::simulate_prices(&c, drift, MAX_PATHS, self.seed);
            let payoffs = bs::discounted_payoffs(&c, &prices);
            self.mc_cache = Some((key, (prices, payoffs)));
        }
        let Some((_, (all_prices, payoffs))) = &self.mc_cache else {
            return;
        };
        let n = (10f64.powf(self.paths_log).round() as usize).clamp(10, MAX_PATHS);
        let used = &payoffs[..n];
        let estimate = stats::mean(used);
        let sd = stats::variance(used).sqrt();
        let error = sd / (n as f64).sqrt();
        let formula = bs::price(&c);
        let exercised = used.iter().filter(|&&v| v > 0.0).count() as f64 / n as f64;
        let (_, d2) = bs::d1_d2(&c);
        let q_exercise = match self.kind {
            OptionKind::Call => stats::standard_normal_cdf(d2),
            OptionKind::Put => stats::standard_normal_cdf(-d2),
        };
        // Průběžný odhad v logaritmicky rozložených počtech cest.
        let mut running = Vec::new();
        let mut sum = 0.0;
        let mut next = 10.0f64;
        for (i, v) in payoffs.iter().enumerate() {
            sum += v;
            let count = (i + 1) as f64;
            if count >= next {
                running.push([count.log10(), sum / count]);
                next *= 10f64.powf(0.02);
            }
        }
        let overall_sd = stats::variance(payoffs).sqrt();
        let band = |sign: f64| -> Vec<[f64; 2]> {
            (0..=200)
                .map(|i| {
                    let log_n = 1.0 + 4.0 * f64::from(i) / 200.0;
                    [
                        log_n,
                        formula + sign * 2.0 * overall_sd / 10f64.powf(log_n).sqrt(),
                    ]
                })
                .collect()
        };
        let y_half = (2.5 * overall_sd / 10f64.sqrt()).max(1.0);
        // Histogram ceny akcie v den splatnosti pro použité cesty.
        let prices = &all_prices[..n];
        let bins = 60;
        let (h_lo, h_hi) = (S_RANGE.0 - 20.0, S_RANGE.1 + 50.0);
        let bin = (h_hi - h_lo) / bins as f64;
        let hist = Histogram::new(prices, h_lo, bin, bins);
        let bars: Vec<Bar> = (0..bins)
            .map(|i| {
                let center = hist.center(i);
                let color = if self.kind.payoff(center, self.strike) > 0.0 {
                    EXERCISE_COLOR
                } else {
                    BAR_COLOR
                };
                Bar::new(center, hist.density(i))
                    .width(bin * 0.95)
                    .fill(color)
                    .stroke(egui::Stroke::NONE)
            })
            .collect();
        let peak = (0..bins)
            .map(|i| hist.density(i))
            .fold(0.0, f64::max)
            .max(1e-3);

        let available = ui.available_size();
        let total = available.x - SIDE_WIDTH - 24.0;
        let left = total * 0.55;
        ui.horizontal_top(|ui| {
            static_plot("l14_mc", left, available.y)
                .legend(Legend::default().position(Corner::RightTop))
                .x_axis_formatter(log_label)
                .x_grid_spacer(uniform_grid_spacer(|_| [0.5, 1.0, 5.0]))
                .y_grid_spacer(coarse_spacer(2.0 * y_half))
                .x_axis_label("počet cest (logaritmicky)")
                .y_axis_label("odhad ceny opce")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [0.9, formula - y_half],
                        [5.1, formula + y_half],
                    ));
                    plot_ui.hline(
                        HLine::new("vzorec", formula)
                            .color(FORMULA_COLOR)
                            .width(2.0),
                    );
                    for (sign, id) in [(1.0, "hi"), (-1.0, "lo")] {
                        plot_ui.line(
                            Line::new("vzorec ± 2 směrodatné chyby", band(sign))
                                .id(format!("l14_mc_band_{id}"))
                                .color(FORMULA_COLOR)
                                .style(LineStyle::dashed_loose())
                                .width(1.2),
                        );
                    }
                    plot_ui.line(
                        Line::new("průběžný odhad", running)
                            .color(NUMERIC_COLOR)
                            .width(1.6),
                    );
                    plot_ui.vline(
                        VLine::new("", (n as f64).log10())
                            .color(Color32::GRAY)
                            .width(1.0),
                    );
                    plot_ui.points(
                        Points::new("", vec![[(n as f64).log10(), estimate]])
                            .color(DARK)
                            .radius(5.0),
                    );
                });
            ui.add_space(8.0);
            static_plot("l14_mc_hist", total - left - 8.0, available.y)
                .show_axes([true, false])
                .x_grid_spacer(nice_spacer(h_hi - h_lo))
                .x_axis_label("cena akcie v den splatnosti S(T)")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [h_lo, 0.0],
                        [h_hi, peak * 1.15],
                    ));
                    plot_ui.bar_chart(BarChart::new("", bars).color(BAR_COLOR));
                    plot_ui.vline(
                        VLine::new("", self.strike)
                            .color(DARK)
                            .style(LineStyle::dotted_dense())
                            .width(1.5),
                    );
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new(format!("Monte Carlo, {}", self.kind.label())).strong());
                ui.label("cena ≈ e^(−rT) · průměr výplat");
                ui.add_space(6.0);
                egui::Grid::new("l14_mc_table")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("počet cest n");
                        ui.label(n.to_string());
                        ui.end_row();
                        ui.label("drift akcie v simulaci");
                        ui.label(format!("{} %", format_number(100.0 * drift, 1)));
                        ui.end_row();
                        ui.label("odhad ceny");
                        ui.label(format_number(estimate, 3));
                        ui.end_row();
                        ui.label("směrodatná chyba σ_V/√n");
                        ui.label(format_number(error, 3));
                        ui.end_row();
                        ui.label("vzorec");
                        ui.label(format_number(formula, 3));
                        ui.end_row();
                        ui.label("opce uplatněna (simulace)");
                        ui.label(format!("{} %", format_number(100.0 * exercised, 1)));
                        ui.end_row();
                        ui.label("q-pravděpodobnost Φ(±d₂)");
                        ui.label(format!("{} %", format_number(100.0 * q_exercise, 1)));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(if self.use_mu {
                    "Se skutečným driftem μ vychází jiná, špatná cena. Opce se oceňuje ve světě, \
                     kde akcie roste bezrizikovou sazbou r."
                } else {
                    "Desetkrát přesnější odhad stojí stokrát víc cest: chyba klesá jako 1/√n."
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Vpravo histogram ceny akcie v den splatnosti; oranžové sloupce jsou \
                         ceny, při kterých opce něco vyplatí.",
                    )
                    .weak(),
                );
            });
        });
    }

    fn heat_ui(&mut self, ui: &mut egui::Ui) {
        self.common_controls(ui);
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.pieces, 10..=200)
                    .logarithmic(true)
                    .text("kousků mřížky"),
            );
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.ratio, 0.1..=0.6)
                    .step_by(0.01)
                    .text("poměr r = D·Δτ/Δx²")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
        });
        ui.add_space(6.0);
        let c = self.contract(S0, MATURITY);
        let solution = HeatSolution::solve(c, self.pieces, self.ratio);
        let (s_lo, s_hi) = solution.stock_range();
        let (from, to) = (s_lo.max(S_RANGE.0), s_hi.min(S_RANGE.1));
        let exact = |s: f64| bs::price(&self.contract(s, MATURITY));
        let numeric_curve: Vec<[f64; 2]> = (0..=400)
            .map(|i| {
                let s = from + (to - from) * f64::from(i) / 400.0;
                [s, solution.value(s)]
            })
            .collect();
        let shift = (c.rate - 0.5 * c.sigma * c.sigma) * MATURITY;
        // Uzly mřížky v ceně akcie (jen ty v rozsahu grafu).
        let nodes: Vec<[f64; 2]> = solution
            .x
            .iter()
            .map(|&x| (x - shift).exp())
            .filter(|&s| (S_RANGE.0..=S_RANGE.1).contains(&s))
            .map(|s| [s, solution.value(s)])
            .collect();
        let errors: Vec<[f64; 2]> = numeric_curve
            .iter()
            .map(|p| [p[0], p[1] - exact(p[0])])
            .collect();
        let max_error = (70..=140)
            .map(|s| (solution.value(f64::from(s)) - exact(f64::from(s))).abs())
            .fold(0.0, f64::max);
        let err_scale = errors
            .iter()
            .map(|p| p[1].abs())
            .fold(0.0, f64::max)
            .clamp(1e-3, 1e3)
            * 1.2;
        let v_hi = (S_RANGE.1 - S_RANGE.0) * 0.55;
        // Výřez kolem zalomení výplaty: ln K ± 2,5σ√T.
        let half = 2.5 * c.sigma * MATURITY.sqrt();
        let x_lo = self.strike.ln() - half;
        let x_hi = self.strike.ln() + half;
        let u_hi = self
            .kind
            .payoff(x_lo.exp(), self.strike)
            .max(self.kind.payoff(x_hi.exp(), self.strike))
            .max(1.0);

        let available = ui.available_size();
        let total = available.x - SIDE_WIDTH - 24.0;
        let left = total * 0.55;
        let top = (available.y - 6.0) * 0.62;
        let bottom = available.y - 6.0 - top;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                static_plot("l14_heat_price", left, top)
                    .legend(Legend::default().position(match self.kind {
                        OptionKind::Call => Corner::LeftTop,
                        OptionKind::Put => Corner::RightTop,
                    }))
                    .x_grid_spacer(nice_spacer(S_RANGE.1 - S_RANGE.0))
                    .y_grid_spacer(coarse_spacer(v_hi))
                    .y_axis_label("cena opce dnes")
                    .show(ui, |plot_ui| {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [S_RANGE.0, -1.0],
                            [S_RANGE.1, v_hi],
                        ));
                        plot_ui.line(
                            Line::new("vzorec", curve(exact))
                                .color(FORMULA_COLOR)
                                .width(2.5),
                        );
                        plot_ui.line(
                            Line::new("rovnice vedení tepla na mřížce", numeric_curve)
                                .color(NUMERIC_COLOR)
                                .width(1.5),
                        );
                        if nodes.len() <= 80 {
                            plot_ui.points(Points::new("", nodes).color(NUMERIC_COLOR).radius(3.0));
                        }
                    });
                ui.add_space(6.0);
                static_plot("l14_heat_error", left, bottom)
                    .x_grid_spacer(nice_spacer(S_RANGE.1 - S_RANGE.0))
                    .y_grid_spacer(coarse_spacer(2.0 * err_scale))
                    .x_axis_label("cena akcie S")
                    .y_axis_label("chyba")
                    .show(ui, |plot_ui| {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [S_RANGE.0, -err_scale],
                            [S_RANGE.1, err_scale],
                        ));
                        plot_ui.hline(HLine::new("", 0.0).color(Color32::GRAY).width(1.0));
                        plot_ui.line(Line::new("", errors).color(NUMERIC_COLOR).width(1.5));
                    });
            });
            ui.add_space(8.0);
            static_plot("l14_heat_u", total - left - 8.0, available.y)
                .legend(Legend::default().position(match self.kind {
                    OptionKind::Call => Corner::LeftTop,
                    OptionKind::Put => Corner::RightTop,
                }))
                .x_grid_spacer(nice_spacer(2.0 * (x_hi - x_lo)))
                .y_grid_spacer(coarse_spacer(u_hi * 1.1))
                .x_axis_label("x = ln S + (r − σ²/2)τ")
                .y_axis_label("„teplota“ u(x, τ)")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [x_lo, -0.05 * u_hi],
                        [x_hi, u_hi * 1.1],
                    ));
                    for (index, (tau, u)) in solution.snapshots.iter().enumerate() {
                        let points: Vec<[f64; 2]> =
                            solution.x.iter().zip(u).map(|(&x, &u)| [x, u]).collect();
                        plot_ui.line(
                            Line::new(format!("τ = {}", format_number(*tau, 2)), points)
                                .color(SNAPSHOT_COLORS[index % SNAPSHOT_COLORS.len()])
                                .width(1.8)
                                .allow_band(false),
                        );
                    }
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("∂u/∂τ = ½σ²·∂²u/∂x²").strong());
                ui.label("V = e^(−rτ)·u,  x = ln S + (r − σ²/2)τ");
                ui.add_space(6.0);
                egui::Grid::new("l14_heat_table")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("„teplotní vodivost“ D = σ²/2");
                        ui.label(format_number(0.5 * c.sigma * c.sigma, 3));
                        ui.end_row();
                        ui.label("kousků mřížky");
                        ui.label(self.pieces.to_string());
                        ui.end_row();
                        ui.label("Δx");
                        ui.label(format_significant(solution.x[1] - solution.x[0], 3));
                        ui.end_row();
                        ui.label("kroků v čase");
                        ui.label(solution.steps.to_string());
                        ui.end_row();
                        ui.label("Δτ");
                        ui.label(format_significant(solution.dtau, 3));
                        ui.end_row();
                        ui.label("poměr r");
                        ui.label(format_number(solution.ratio, 3));
                        ui.end_row();
                        ui.label("cena při S = 100 (mřížka)");
                        ui.label(format_number(solution.value(S0), 3));
                        ui.end_row();
                        ui.label("cena při S = 100 (vzorec)");
                        ui.label(format_number(bs::price(&c), 3));
                        ui.end_row();
                        ui.label("největší chyba pro S od 70 do 140");
                        ui.label(format_significant(max_error, 3));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(if solution.ratio > 0.5 {
                    "Poměr r je větší než 1/2: explicitní schéma z lekce 9 je nestabilní \
                     a řešení vybuchne."
                } else {
                    "Vpravo je výplata jako počáteční „teplota“ tyče, která se rozlévá. \
                     Vlevo je z ní zpátky spočítaná cena opce."
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Tyč sahá od ln K − 5σ√T do ln K + 5σ√T. Na okrajích známe hodnotu opce \
                         skoro přesně.",
                    )
                    .weak(),
                );
            });
        });
    }
}

impl Lesson for BlackScholesLesson {
    fn id(&self) -> &'static str {
        "l14"
    }

    fn title(&self) -> &'static str {
        "14. Black–Scholes"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Price, "Cena opce");
            ui.selectable_value(&mut self.mode, Mode::MonteCarlo, "Monte Carlo");
            ui.selectable_value(&mut self.mode, Mode::Heat, "Rovnice vedení tepla");
        });
        ui.add_space(4.0);
        match self.mode {
            Mode::Price => self.price_ui(ui),
            Mode::MonteCarlo => self.monte_carlo_ui(ui),
            Mode::Heat => self.heat_ui(ui),
        }
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        match scene_id {
            "l14-cena-kupni" => {}
            "l14-cena-prodejni" => self.kind = OptionKind::Put,
            "l14-mc-1000" => self.mode = Mode::MonteCarlo,
            "l14-mc-100000" => {
                self.mode = Mode::MonteCarlo;
                self.paths_log = 5.0;
            }
            "l14-mc-mu" => {
                self.mode = Mode::MonteCarlo;
                self.paths_log = 5.0;
                self.use_mu = true;
            }
            "l14-teplo-20" => self.mode = Mode::Heat,
            "l14-teplo-160" => {
                self.mode = Mode::Heat;
                self.pieces = 160;
            }
            "l14-teplo-vybuch" => {
                self.mode = Mode::Heat;
                self.pieces = 100;
                self.ratio = 0.55;
            }
            other => bail!("lesson l14 has no scene {other}"),
        }
        Ok(())
    }
}
