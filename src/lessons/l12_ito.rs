//! Lekce 12: stochastické diferenciální rovnice a Itôovo lemma. Cesty ceny akcie podle
//! geometrického Brownova pohybu a histogram koncové ceny, experiment „součet (ΔW)² → t“
//! a Eulerova–Maruyamova metoda proti přesnému řešení na téže cestě.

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
use crate::math::brownian;
use crate::math::rng::Rng;
use crate::math::sde::{self, Gbm, Simulation, StrongErrors};
use crate::math::stats::{self, Histogram};

const SCENES: &[Scene] = &[
    Scene {
        id: "l12-cesty",
        description: "Cesty akcie (μ = 8 %, σ = 20 %) za rok a histogram koncové ceny",
    },
    Scene {
        id: "l12-cesty-25",
        description: "Cesty akcie za 25 let: medián a střední hodnota se rozcházejí",
    },
    Scene {
        id: "l12-cesty-volatilni",
        description: "Volatilita 50 % za 10 let: medián klesá, střední hodnota roste",
    },
    Scene {
        id: "l12-kvadraticka-4",
        description: "Součet (ΔW)² se 4 kroky: hrubé schody",
    },
    Scene {
        id: "l12-kvadraticka-4096",
        description: "Součet (ΔW)² s 4096 kroky: skoro přesně t",
    },
    Scene {
        id: "l12-euler-8",
        description: "Euler–Maruyama s 8 kroky proti přesnému řešení na téže cestě",
    },
    Scene {
        id: "l12-euler-512",
        description: "Euler–Maruyama s 512 kroky: splývá s přesným řešením",
    },
];

const PATH_COLORS: [Color32; 6] = [
    Color32::from_rgb(31, 119, 180),
    Color32::from_rgb(255, 127, 14),
    Color32::from_rgb(44, 160, 44),
    Color32::from_rgb(148, 103, 189),
    Color32::from_rgb(140, 86, 75),
    Color32::from_rgb(23, 190, 207),
];
const BAND_COLOR: Color32 = Color32::from_rgb(214, 39, 40);
const BAR_COLOR: Color32 = Color32::from_rgb(158, 202, 225);
const DARK: Color32 = Color32::from_rgb(40, 40, 40);
const EXACT_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const EULER_COLOR: Color32 = Color32::from_rgb(255, 127, 14);
const NAIVE_COLOR: Color32 = Color32::from_rgb(148, 103, 189);

const SIDE_WIDTH: f32 = 310.0;
/// Počáteční cena akcie.
const S0: f64 = 100.0;
/// Počet simulovaných cest akcie (statistiky a histogram).
const STOCK_PATHS: usize = 10_000;
/// Počet kroků každé cesty akcie.
const STOCK_STEPS: usize = 250;
/// Kolik cest akcie se kreslí.
const DRAWN_PATHS: usize = 30;
/// Jemnost cest pro součet (ΔW)²: 2^16 kroků.
const QV_MAX_LEVEL: u32 = 16;
/// Počet cest v experimentu se součtem (ΔW)².
const QV_PATHS: usize = 8;
/// Kolik průběžných součtů se kreslí vlevo.
const QV_DRAWN: usize = 3;
/// Jemnost cesty pro Eulerovu–Maruyamovu metodu: 2^12 kroků.
const EM_MAX_LEVEL: u32 = 12;
/// Počet cest pro průměrnou chybu Eulerovy–Maruyamovy metody.
const EM_PATHS: usize = 1000;

/// Cesty Brownova pohybu.
type Paths = Vec<Vec<f64>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Stock,
    Quadratic,
    Euler,
}

pub struct ItoLesson {
    mode: Mode,
    seed: u64,
    // Akcie (drift a volatilita v procentech za rok).
    mu: f64,
    sigma: f64,
    horizon: f64,
    stock_cache: Option<((u64, u64, u64, u64), Simulation)>,
    // Součet (ΔW)²: počet kroků 2^level na intervalu délky qv_t.
    qv_level: u32,
    qv_t: f64,
    qv_cache: Option<((u64, u64), Paths)>,
    // Euler–Maruyama: počet kroků 2^em_level do času 1.
    em_level: u32,
    em_cache: Option<((u64, u64, u64), StrongErrors)>,
}

impl Default for ItoLesson {
    fn default() -> Self {
        Self {
            mode: Mode::Stock,
            seed: 1,
            mu: 8.0,
            sigma: 20.0,
            horizon: 1.0,
            stock_cache: None,
            qv_level: 4,
            qv_t: 1.0,
            qv_cache: None,
            em_level: 3,
            em_cache: None,
        }
    }
}

/// Graf bez možnosti posouvání a přibližování; rozsah os určí lekce.
fn static_plot(id: &str, width: f32, height: f32) -> Plot<'static> {
    Plot::new(id)
        .width(width.max(150.0))
        .height(height.max(150.0))
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .allow_double_click_reset(false)
        .x_axis_formatter(axis_label)
        .y_axis_formatter(axis_label)
}

fn path_color(index: usize) -> Color32 {
    PATH_COLORS[index % PATH_COLORS.len()].gamma_multiply(0.8)
}

/// Body cesty v časech 0, dt, 2·dt, … (nejvýš `max_points` bodů, ostatní se přeskočí).
fn path_points(path: &[f64], dt: f64, max_points: usize) -> Vec<[f64; 2]> {
    let stride = path.len().div_ceil(max_points).max(1);
    path.iter()
        .enumerate()
        .filter(|(i, _)| i % stride == 0 || *i == path.len() - 1)
        .map(|(i, &x)| [dt * i as f64, x])
        .collect()
}

fn seed_controls(ui: &mut egui::Ui, seed: &mut u64) {
    ui.label("semínko:");
    ui.add(egui::DragValue::new(seed).range(0..=u64::MAX / 2));
    if ui.button("Nové semínko").clicked() {
        *seed += 1;
    }
}

fn percent_slider(
    ui: &mut egui::Ui,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    text: &str,
) {
    ui.add(
        egui::Slider::new(value, range)
            .step_by(0.5)
            .text(text)
            .custom_formatter(|value, _| format_number(value, 1)),
    );
}

fn steps_slider(ui: &mut egui::Ui, level: &mut u32, max: u32, text: &str) {
    ui.add(
        egui::Slider::new(level, 0..=max)
            .text(text)
            .custom_formatter(|value, _| format!("{}", 1u64 << value as u32)),
    );
}

impl ItoLesson {
    fn gbm(&self) -> Gbm {
        Gbm {
            s0: S0,
            mu: self.mu / 100.0,
            sigma: self.sigma / 100.0,
        }
    }

    fn stock_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            percent_slider(ui, &mut self.mu, -20.0..=30.0, "drift μ (% za rok)");
            ui.add_space(8.0);
            percent_slider(ui, &mut self.sigma, 0.0..=80.0, "volatilita σ (% za rok)");
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.horizon, 0.1..=30.0)
                    .logarithmic(true)
                    .text("doba T (roky)")
                    .custom_formatter(|value, _| format_significant(value, 3)),
            );
            ui.add_space(8.0);
            seed_controls(ui, &mut self.seed);
        });
        ui.add_space(6.0);
        let gbm = self.gbm();
        let horizon = self.horizon;
        let key = (
            self.mu.to_bits(),
            self.sigma.to_bits(),
            horizon.to_bits(),
            self.seed,
        );
        if self.stock_cache.as_ref().map(|(k, _)| *k) != Some(key) {
            let simulation =
                gbm.simulate(STOCK_PATHS, STOCK_STEPS, horizon, self.seed, DRAWN_PATHS);
            self.stock_cache = Some((key, simulation));
        }
        let Some((_, simulation)) = &self.stock_cache else {
            return;
        };
        let finals = &simulation.finals;
        let sim_mean = stats::mean(finals);
        let sim_sd = stats::variance(finals).sqrt();
        let mut sorted = finals.clone();
        sorted.sort_by(f64::total_cmp);
        let sim_median = sorted[sorted.len() / 2];
        let sim_below = finals.iter().filter(|&&s| s < S0).count() as f64 / finals.len() as f64;
        let log_returns: Vec<f64> = finals.iter().map(|s| (s / S0).ln()).collect();
        let sim_log = stats::mean(&log_returns);

        // Svislý rozsah: do 99,5 % cest a aspoň kousek nad počáteční cenou.
        // Nahoře nad 97,7 % cest, dole nejvýš od nuly, jinak kousek pod 0,5 % nejnižších cest.
        let y_hi = (gbm.quantile(horizon, 2.0) * 1.1).max(1.3 * S0);
        let y_lo = (gbm.quantile(horizon, -2.6) * 0.9).min(0.8 * S0);
        let y_lo = if y_lo < 0.25 * y_hi { 0.0 } else { y_lo };
        let bins = 60;
        let width = (y_hi - y_lo) / bins as f64;
        let hist = Histogram::new(finals, y_lo, width, bins);
        let bars: Vec<Bar> = (0..bins)
            .map(|i| {
                Bar::new(hist.center(i), hist.density(i))
                    .width(width * 0.92)
                    .fill(BAR_COLOR)
                    .stroke(egui::Stroke::NONE)
            })
            .collect();
        let density: Vec<[f64; 2]> = (1..=400)
            .map(|i| {
                let s = y_lo + (y_hi - y_lo) * f64::from(i) / 400.0;
                [gbm.density(horizon, s), s]
            })
            .collect();
        let peak = density
            .iter()
            .map(|p| p[0])
            .chain((0..bins).map(|i| hist.density(i)))
            .fold(0.0, f64::max);
        let curve = |f: &dyn Fn(f64) -> f64| -> Vec<[f64; 2]> {
            (0..=200)
                .map(|i| {
                    let t = horizon * f64::from(i) / 200.0;
                    [t, f(t)]
                })
                .collect()
        };
        let dt = horizon / STOCK_STEPS as f64;

        let available = ui.available_size();
        let total = available.x - SIDE_WIDTH - 24.0;
        let paths_width = total * 0.7;
        ui.horizontal_top(|ui| {
            static_plot("l12_stock", paths_width, available.y)
                .legend(Legend::default().position(Corner::LeftTop))
                .x_grid_spacer(nice_spacer(horizon))
                .y_grid_spacer(nice_spacer(y_hi - y_lo))
                .x_axis_label("čas (roky)")
                .y_axis_label("cena akcie S")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([0.0, y_lo], [horizon, y_hi]));
                    plot_ui.hline(HLine::new("", S0).color(Color32::GRAY).width(1.0));
                    for (index, path) in simulation.paths.iter().enumerate() {
                        plot_ui.line(
                            Line::new("", path_points(path, dt, 500))
                                .color(path_color(index))
                                .width(1.0)
                                .allow_band(false),
                        );
                    }
                    plot_ui.line(
                        Line::new("střední hodnota S₀·e^(μt)", curve(&|t| gbm.mean(t)))
                            .color(DARK)
                            .style(LineStyle::dashed_dense())
                            .width(2.2),
                    );
                    plot_ui.line(
                        Line::new("medián S₀·e^((μ − σ²/2)t)", curve(&|t| gbm.median(t)))
                            .color(DARK)
                            .width(2.5),
                    );
                    for (z, id) in [(1.96, "hi"), (-1.96, "lo")] {
                        plot_ui.line(
                            Line::new("95 % cest", curve(&|t| gbm.quantile(t, z)))
                                .id(format!("l12_band_{id}"))
                                .color(BAND_COLOR)
                                .style(LineStyle::dashed_loose())
                                .width(1.8),
                        );
                    }
                });
            ui.add_space(4.0);
            static_plot("l12_stock_hist", total - paths_width - 4.0, available.y)
                .show_axes([true, false])
                .x_axis_label("hustota S(T)")
                .x_grid_spacer(uniform_grid_spacer(move |_| {
                    [peak / 2.0, peak, 10.0 * peak]
                }))
                .y_grid_spacer(nice_spacer(y_hi - y_lo))
                .x_axis_formatter(|_, _| String::new())
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [0.0, y_lo],
                        [peak * 1.15, y_hi],
                    ));
                    plot_ui.bar_chart(BarChart::new("", bars).horizontal().color(BAR_COLOR));
                    plot_ui.line(Line::new("", density).color(BAND_COLOR).width(2.0));
                    plot_ui.hline(HLine::new("", S0).color(Color32::GRAY).width(1.0));
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("dS = μS dt + σS dW").strong());
                ui.label("S(t) = S₀·exp((μ − σ²/2)t + σW(t)),  S₀ = 100");
                ui.add_space(6.0);
                egui::Grid::new("l12_stock_table")
                    .num_columns(3)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(format!(
                            "cena v čase T = {}",
                            format_significant(horizon, 3)
                        ));
                        ui.label(RichText::new("teorie").strong());
                        ui.label(RichText::new("simulace").strong());
                        ui.end_row();
                        ui.label("střední hodnota");
                        ui.label(format_number(gbm.mean(horizon), 2));
                        ui.label(format_number(sim_mean, 2));
                        ui.end_row();
                        ui.label("medián");
                        ui.label(format_number(gbm.median(horizon), 2));
                        ui.label(format_number(sim_median, 2));
                        ui.end_row();
                        ui.label("směrodatná odchylka");
                        ui.label(format_number(gbm.std_dev(horizon), 2));
                        ui.label(format_number(sim_sd, 2));
                        ui.end_row();
                        ui.label("ztráta: S(T) < S₀");
                        ui.label(format!(
                            "{} %",
                            format_number(100.0 * gbm.probability_below(horizon, S0), 1)
                        ));
                        ui.label(format!("{} %", format_number(100.0 * sim_below, 1)));
                        ui.end_row();
                        ui.label("průměr ln(S(T)/S₀)");
                        ui.label(format_number(gbm.log_drift() * horizon, 4));
                        ui.label(format_number(sim_log, 4));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(format!(
                    "Typická cesta roste tempem μ − σ²/2 = {} % ročně, průměr všech cest \
                     tempem μ = {} %.",
                    format_number(100.0 * gbm.log_drift(), 2),
                    format_number(self.mu, 1)
                ));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{STOCK_PATHS} cest po {STOCK_STEPS} krocích, kreslí se prvních \
                         {DRAWN_PATHS}. Vpravo histogram ceny v čase T a logaritmicko-normální \
                         hustota."
                    ))
                    .weak(),
                );
            });
        });
    }

    fn quadratic_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            steps_slider(ui, &mut self.qv_level, QV_MAX_LEVEL, "kroků");
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.qv_t, 0.25..=4.0)
                    .step_by(0.25)
                    .text("délka intervalu t")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(8.0);
            seed_controls(ui, &mut self.seed);
        });
        ui.add_space(6.0);
        let t = self.qv_t;
        let key = (t.to_bits(), self.seed);
        if self.qv_cache.as_ref().map(|(k, _)| *k) != Some(key) {
            let mut rng = Rng::new(self.seed);
            let fine = 1usize << QV_MAX_LEVEL;
            let paths = (0..QV_PATHS)
                .map(|_| brownian::brownian_path(fine, t, &mut rng))
                .collect();
            self.qv_cache = Some((key, paths));
        }
        let Some((_, paths)) = &self.qv_cache else {
            return;
        };
        let n = 1usize << self.qv_level;
        let factor = (1usize << QV_MAX_LEVEL) / n;
        let dt = t / n as f64;
        let coarse: Vec<Vec<f64>> = paths.iter().map(|p| sde::coarsen(p, factor)).collect();
        let first = &coarse[0];
        let qv = sde::power_variation(first, 2);
        let abs_sum = sde::power_variation(first, 1);
        let cube_sum = sde::power_variation(first, 3);
        let sd = sde::quadratic_variation_sd(t, n);
        let running: Vec<Vec<f64>> = coarse
            .iter()
            .take(QV_DRAWN)
            .map(|p| sde::running_quadratic_variation(p))
            .collect();
        let y_left = running
            .iter()
            .flat_map(|r| r.last().copied())
            .fold(1.6 * t, f64::max);
        // Konečný součet pro všechny počty kroků 1, 2, 4, …, 2^16 (u každé cesty).
        let levels: Vec<Vec<[f64; 2]>> = paths
            .iter()
            .map(|p| {
                (0..=QV_MAX_LEVEL)
                    .map(|level| {
                        let steps = 1usize << level;
                        let c = sde::coarsen(p, (1usize << QV_MAX_LEVEL) / steps);
                        [(steps as f64).log10(), sde::power_variation(&c, 2)]
                    })
                    .collect()
            })
            .collect();
        let log_max = (1u64 << QV_MAX_LEVEL) as f64;
        let log_max = log_max.log10();
        let band = |sign: f64| -> Vec<[f64; 2]> {
            (0..=200)
                .map(|i| {
                    let log_n = log_max * f64::from(i) / 200.0;
                    let steps = 10f64.powf(log_n);
                    [log_n, t + sign * 2.0 * t * (2.0 / steps).sqrt()]
                })
                .collect()
        };

        let available = ui.available_size();
        let total = available.x - SIDE_WIDTH - 24.0;
        let left_width = total * 0.42;
        ui.horizontal_top(|ui| {
            static_plot("l12_qv_running", left_width, available.y)
                .legend(Legend::default().position(Corner::LeftTop))
                .x_grid_spacer(nice_spacer(2.0 * t))
                .y_grid_spacer(coarse_spacer(y_left))
                .x_axis_label("čas s")
                .y_axis_label("průběžný součet (ΔW)² do času s")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([0.0, 0.0], [t, y_left]));
                    plot_ui.line(
                        Line::new("s (délka uběhlého času)", vec![[0.0, 0.0], [t, t]])
                            .color(DARK)
                            .style(LineStyle::dashed_loose())
                            .width(2.0),
                    );
                    for (index, r) in running.iter().enumerate() {
                        plot_ui.line(
                            Line::new(format!("cesta {}", index + 1), path_points(r, dt, 5000))
                                .color(PATH_COLORS[index])
                                .width(1.6)
                                .allow_band(false),
                        );
                    }
                });
            ui.add_space(8.0);
            static_plot("l12_qv_levels", total - left_width - 8.0, available.y)
                .legend(Legend::default().position(Corner::RightTop))
                .x_axis_formatter(log_label)
                .x_grid_spacer(uniform_grid_spacer(|_| [0.5, 1.0, 5.0]))
                .y_grid_spacer(coarse_spacer(3.0 * t))
                .x_axis_label("počet kroků (logaritmicky)")
                .y_axis_label("součet (ΔW)² přes celý interval")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [-0.1, 0.0],
                        [log_max + 0.1, 3.0 * t],
                    ));
                    plot_ui.hline(HLine::new("t", t).color(DARK).width(2.0));
                    for (sign, id) in [(1.0, "hi"), (-1.0, "lo")] {
                        plot_ui.line(
                            Line::new("t ± 2t·√(2/n)", band(sign))
                                .id(format!("l12_qv_band_{id}"))
                                .color(BAND_COLOR)
                                .style(LineStyle::dashed_loose())
                                .width(1.8),
                        );
                    }
                    for (index, points) in levels.iter().enumerate() {
                        plot_ui.line(
                            Line::new("", points.clone())
                                .color(path_color(index))
                                .width(1.2),
                        );
                    }
                    plot_ui.vline(
                        VLine::new("", (n as f64).log10())
                            .color(Color32::GRAY)
                            .width(1.0),
                    );
                    plot_ui.points(
                        Points::new("", vec![[(n as f64).log10(), qv]])
                            .color(PATH_COLORS[0])
                            .radius(5.0),
                    );
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Součet čtverců přírůstků").strong());
                ui.label("Interval [0, t] rozdělený na n stejných kroků.");
                ui.add_space(6.0);
                egui::Grid::new("l12_qv_table")
                    .num_columns(3)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("počet kroků n");
                        ui.label(n.to_string());
                        ui.label("");
                        ui.end_row();
                        ui.label("krok Δt");
                        ui.label(format_significant(dt, 4));
                        ui.label("");
                        ui.end_row();
                        ui.label("");
                        ui.label(RichText::new("teorie").strong());
                        ui.label(RichText::new("cesta 1").strong());
                        ui.end_row();
                        ui.label("součet (ΔW)²");
                        ui.label(format!(
                            "{} ± {}",
                            format_significant(t, 3),
                            format_significant(sd, 2)
                        ));
                        ui.label(format_significant(qv, 4));
                        ui.end_row();
                        ui.label("součet |ΔW|");
                        ui.label(format_significant(
                            sde::expected_power_variation(t, n, 1),
                            4,
                        ));
                        ui.label(format_significant(abs_sum, 4));
                        ui.end_row();
                        ui.label("součet |ΔW|³");
                        ui.label(format_significant(
                            sde::expected_power_variation(t, n, 3),
                            3,
                        ));
                        ui.label(format_significant(cube_sum, 3));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(
                    "Se zjemňováním kroku se součet (ΔW)² blíží délce intervalu t a jeho \
                     kolísání t·√(2/n) mizí. Součet |ΔW| roste nade všechny meze, součet |ΔW|³ \
                     mizí.",
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Vlevo průběžný součet (ΔW)² pro tři cesty, vpravo konečný součet pro \
                         osm cest a všechny počty kroků. Hrubé kroky jsou součty jemných, jde \
                         pořád o tytéž cesty.",
                    )
                    .weak(),
                );
            });
        });
    }

    fn euler_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            percent_slider(ui, &mut self.mu, -20.0..=30.0, "drift μ (% za rok)");
            ui.add_space(8.0);
            percent_slider(ui, &mut self.sigma, 0.0..=80.0, "volatilita σ (% za rok)");
        });
        ui.horizontal(|ui| {
            steps_slider(ui, &mut self.em_level, EM_MAX_LEVEL, "kroků do času 1");
            ui.add_space(8.0);
            seed_controls(ui, &mut self.seed);
        });
        ui.add_space(6.0);
        let gbm = self.gbm();
        let key = (self.mu.to_bits(), self.sigma.to_bits(), self.seed);
        if self.em_cache.as_ref().map(|(k, _)| *k) != Some(key) {
            let errors = sde::strong_errors(&gbm, 1.0, EM_MAX_LEVEL, EM_PATHS, self.seed);
            self.em_cache = Some((key, errors));
        }
        let Some((_, errors)) = &self.em_cache else {
            return;
        };
        // Tatáž cesta jako první cesta v průměrné chybě (stejné semínko a jemnost).
        let fine = 1usize << EM_MAX_LEVEL;
        let fine_dt = 1.0 / fine as f64;
        let w = brownian::brownian_path(fine, 1.0, &mut Rng::new(self.seed));
        let n = 1usize << self.em_level;
        let dt = 1.0 / n as f64;
        let coarse = sde::coarsen(&w, fine / n);
        let em = gbm.euler_maruyama(dt, &coarse);
        let exact: Vec<f64> = w
            .iter()
            .enumerate()
            .map(|(i, &w)| gbm.exact(fine_dt * i as f64, w))
            .collect();
        let naive: Vec<f64> = w
            .iter()
            .enumerate()
            .map(|(i, &w)| gbm.naive(fine_dt * i as f64, w))
            .collect();
        let (exact_end, em_end, naive_end) = (exact[fine], em[n], naive[fine]);
        let mean_error = errors.errors[self.em_level as usize].1;
        let (lo, hi) = exact
            .iter()
            .chain(&em)
            .chain(&naive)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &s| {
                (a.min(s), b.max(s))
            });
        let margin = 0.08 * (hi - lo).max(1.0);
        let em_points: Vec<[f64; 2]> = em
            .iter()
            .enumerate()
            .map(|(i, &s)| [dt * i as f64, s])
            .collect();
        let log_errors: Vec<[f64; 2]> = errors
            .errors
            .iter()
            .map(|&(steps, e)| [(steps as f64).log10(), e.max(1e-12).log10()])
            .collect();
        // Přímka se sklonem −½ procházející chybou pro jeden krok.
        let anchor = log_errors[0][1];
        let log_max = (fine as f64).log10();
        let reference = vec![[0.0, anchor], [log_max, anchor - 0.5 * log_max]];
        let naive_log = errors.naive.max(1e-12).log10();
        let y_top = log_errors
            .iter()
            .map(|p| p[1])
            .fold(naive_log, f64::max)
            .ceil()
            + 0.3;
        let y_bottom = (anchor - 0.5 * log_max)
            .min(
                log_errors
                    .iter()
                    .map(|p| p[1])
                    .fold(f64::INFINITY, f64::min),
            )
            .floor()
            - 0.3;

        let available = ui.available_size();
        let total = available.x - SIDE_WIDTH - 24.0;
        let left_width = total * 0.55;
        ui.horizontal_top(|ui| {
            static_plot("l12_em_path", left_width, available.y)
                .legend(Legend::default().position(Corner::LeftTop))
                .x_grid_spacer(nice_spacer(1.0))
                .y_grid_spacer(coarse_spacer(hi - lo + 2.0 * margin))
                .x_axis_label("čas (roky)")
                .y_axis_label("cena akcie S")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [0.0, lo - margin],
                        [1.0, hi + margin],
                    ));
                    plot_ui.line(
                        Line::new("přesné řešení", path_points(&exact, fine_dt, 4097))
                            .color(EXACT_COLOR)
                            .width(1.4)
                            .allow_band(false),
                    );
                    plot_ui.line(
                        Line::new(
                            "bez −σ²/2: S₀·e^(μt + σW)",
                            path_points(&naive, fine_dt, 4097),
                        )
                        .color(NAIVE_COLOR.gamma_multiply(0.8))
                        .width(1.2)
                        .allow_band(false),
                    );
                    plot_ui.line(
                        Line::new(format!("Euler–Maruyama, {n} kroků"), em_points.clone())
                            .color(EULER_COLOR)
                            .width(2.2)
                            .allow_band(false),
                    );
                    if n <= 64 {
                        plot_ui.points(Points::new("", em_points).color(EULER_COLOR).radius(3.5));
                    }
                });
            ui.add_space(8.0);
            static_plot("l12_em_errors", total - left_width - 8.0, available.y)
                .legend(Legend::default().position(Corner::RightTop))
                .x_axis_formatter(log_label)
                .y_axis_formatter(log_label)
                .x_grid_spacer(uniform_grid_spacer(|_| [0.5, 1.0, 5.0]))
                .y_grid_spacer(uniform_grid_spacer(|_| [0.5, 1.0, 5.0]))
                .x_axis_label("počet kroků (logaritmicky)")
                .y_axis_label("průměrná chyba v čase 1 (logaritmicky)")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [-0.1, y_bottom],
                        [log_max + 0.1, y_top],
                    ));
                    plot_ui.line(
                        Line::new("sklon −½", reference)
                            .color(Color32::GRAY)
                            .style(LineStyle::dotted_dense())
                            .width(1.5),
                    );
                    plot_ui.line(
                        Line::new("bez −σ²/2", vec![[0.0, naive_log], [log_max, naive_log]])
                            .color(NAIVE_COLOR)
                            .style(LineStyle::dashed_dense())
                            .width(2.0),
                    );
                    plot_ui.line(
                        Line::new("Euler–Maruyama", log_errors.clone())
                            .color(EULER_COLOR)
                            .width(2.0),
                    );
                    plot_ui.points(Points::new("", log_errors).color(EULER_COLOR).radius(3.0));
                    plot_ui.points(
                        Points::new(
                            "",
                            vec![[(n as f64).log10(), mean_error.max(1e-12).log10()]],
                        )
                        .color(DARK)
                        .radius(6.0),
                    );
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Euler–Maruyama").strong());
                ui.label("S ← S + μS·Δt + σS·ΔW");
                ui.add_space(6.0);
                egui::Grid::new("l12_em_table")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("počet kroků n");
                        ui.label(n.to_string());
                        ui.end_row();
                        ui.label("krok Δt");
                        ui.label(format_significant(dt, 4));
                        ui.end_row();
                        ui.label("S(1) přesně");
                        ui.label(format_number(exact_end, 2));
                        ui.end_row();
                        ui.label("S(1) Euler–Maruyama");
                        ui.label(format_number(em_end, 2));
                        ui.end_row();
                        ui.label("S(1) bez −σ²/2");
                        ui.label(format_number(naive_end, 2));
                        ui.end_row();
                        ui.label(format!("průměrná chyba EM ({EM_PATHS} cest)"));
                        ui.label(format_number(mean_error, 3));
                        ui.end_row();
                        ui.label("průměrná chyba bez −σ²/2");
                        ui.label(format_number(errors.naive, 3));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(
                    "Metoda nic neví o −σ²/2, a přesto se s jemnějším krokem blíží přesnému \
                     řešení. „Řešení“ bez Itôovy opravy se od něj liší, ať je krok jakýkoli.",
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Vpravo průměrná chyba v čase 1 přes 1000 cest. Při stokrát jemnějším \
                         kroku klesne jen desetkrát: řád ½.",
                    )
                    .weak(),
                );
            });
        });
    }
}

impl Lesson for ItoLesson {
    fn id(&self) -> &'static str {
        "l12"
    }

    fn title(&self) -> &'static str {
        "12. Itôovo lemma"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Stock, "Cesty akcie");
            ui.selectable_value(&mut self.mode, Mode::Quadratic, "Součet (ΔW)²");
            ui.selectable_value(&mut self.mode, Mode::Euler, "Euler–Maruyama");
        });
        ui.add_space(4.0);
        match self.mode {
            Mode::Stock => self.stock_ui(ui),
            Mode::Quadratic => self.quadratic_ui(ui),
            Mode::Euler => self.euler_ui(ui),
        }
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        match scene_id {
            "l12-cesty" => {}
            "l12-cesty-25" => self.horizon = 25.0,
            "l12-cesty-volatilni" => {
                self.sigma = 50.0;
                self.horizon = 10.0;
            }
            "l12-kvadraticka-4" => {
                self.mode = Mode::Quadratic;
                self.qv_level = 2;
            }
            "l12-kvadraticka-4096" => {
                self.mode = Mode::Quadratic;
                self.qv_level = 12;
            }
            "l12-euler-8" => {
                self.mode = Mode::Euler;
                self.sigma = 50.0;
                self.em_level = 3;
            }
            "l12-euler-512" => {
                self.mode = Mode::Euler;
                self.sigma = 50.0;
                self.em_level = 9;
            }
            other => bail!("lesson l12 has no scene {other}"),
        }
        Ok(())
    }
}
