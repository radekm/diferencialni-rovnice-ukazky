//! Lekce 10: náhoda. Histogram součtu mnoha náhodných pokusů proti hustotě normálního
//! rozdělení, běžící průměr hodů kostkou a plocha pod normální křivkou.

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{
    Bar, BarChart, Corner, FilledArea, HLine, Legend, Line, LineStyle, Plot, PlotBounds, Points,
    VLine, uniform_grid_spacer,
};

use super::{Lesson, Scene, axis_label, format_number, format_significant, log_label, nice_spacer};
use crate::math::stats::{self, Experiment, Histogram};

const SCENES: &[Scene] = &[
    Scene {
        id: "l10-kostka-1",
        description: "Jedna kostka, 10 000 hodů: všechna čísla stejně často",
    },
    Scene {
        id: "l10-kostky-2",
        description: "Součet dvou kostek: trojúhelník, nejčastěji 7",
    },
    Scene {
        id: "l10-kostky-10",
        description: "Součet deseti kostek: zvonová křivka",
    },
    Scene {
        id: "l10-mince-100",
        description: "Součet sta hodů mincí ±1: střed 0, odchylka 10",
    },
    Scene {
        id: "l10-rovnomerne-12",
        description: "Součet dvanácti náhodných čísel z [0, 1)",
    },
    Scene {
        id: "l10-prumer",
        description: "Běžící průměr hodů kostkou se blíží k 3,5",
    },
    Scene {
        id: "l10-normalni",
        description: "Standardní normální rozdělení: plocha mezi −1 a 1",
    },
    Scene {
        id: "l10-iq",
        description: "IQ (μ = 100, σ = 15): podíl lidí nad 130",
    },
];

const BAR_COLOR: Color32 = Color32::from_rgb(158, 202, 225);
const EXACT_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const NORMAL_COLOR: Color32 = Color32::from_rgb(214, 39, 40);
const AREA_COLOR: Color32 = Color32::from_rgba_premultiplied(214, 39, 40, 70);
const PATH_COLORS: [Color32; 5] = [
    Color32::from_rgb(31, 119, 180),
    Color32::from_rgb(255, 127, 14),
    Color32::from_rgb(44, 160, 44),
    Color32::from_rgb(148, 103, 189),
    Color32::from_rgb(140, 86, 75),
];

const SIDE_WIDTH: f32 = 320.0;
/// Kolik řad hodů kostkou ukazuje graf běžícího průměru.
const RUNS: usize = 5;
/// Počet hodů v jedné řadě (10⁴).
const MAX_THROWS_EXPONENT: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Sums,
    RunningMean,
    Normal,
}

/// Zadání simulace součtů; když se nezmění, simulace se nepočítá znovu.
#[derive(Clone, Copy, PartialEq)]
struct SumsKey {
    experiment: Experiment,
    n: usize,
    repetitions: usize,
    seed: u64,
}

pub struct ChanceLesson {
    mode: Mode,
    experiment: Experiment,
    /// Kolik pokusů se sčítá.
    n: usize,
    /// Kolikrát se součet zopakuje.
    repetitions: usize,
    seed: u64,
    show_exact: bool,
    sums_cache: Option<(SumsKey, Vec<f64>)>,
    means_cache: Option<(u64, Vec<Vec<f64>>)>,
    // Normální rozdělení: parametry a interval [a, b], krajní meze mohou být nekonečné.
    mu: f64,
    sigma: f64,
    a: f64,
    b: f64,
    a_infinite: bool,
    b_infinite: bool,
}

impl Default for ChanceLesson {
    fn default() -> Self {
        Self {
            mode: Mode::Sums,
            experiment: Experiment::Die,
            n: 1,
            repetitions: 10_000,
            seed: 1,
            show_exact: true,
            sums_cache: None,
            means_cache: None,
            mu: 0.0,
            sigma: 1.0,
            a: -1.0,
            b: 1.0,
            a_infinite: false,
            b_infinite: false,
        }
    }
}

/// Graf bez možnosti posouvání a přibližování; rozsah os určí lekce.
fn static_plot(id: &str, width: f32, height: f32) -> Plot<'static> {
    Plot::new(id)
        .width(width.max(200.0))
        .height(height.max(150.0))
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .allow_double_click_reset(false)
        .y_axis_formatter(axis_label)
}

/// Řidší mřížka pro vysoké grafy: hlavní čáry zhruba po čtvrtinách rozsahu, vedlejší po pětinách
/// hlavního kroku. Standardní mřížka by u malých hodnot hustoty popsala každou setinu.
fn coarse_spacer(range: f64) -> Box<dyn Fn(egui_plot::GridInput) -> Vec<egui_plot::GridMark>> {
    let target = range / 4.0;
    let power = 10f64.powf(target.log10().floor());
    let big = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * power)
        .find(|&step| step >= target)
        .unwrap_or(10.0 * power);
    // Vedlejší čáry po pětinách: kroky 1, 2, 5 dělené pěti jsou zase „hezká“ desetinná čísla.
    uniform_grid_spacer(move |_| [big / 5.0, big, 10.0 * big])
}

/// Popisek počtu: 10 000 místo 10000.
fn format_count(value: usize) -> String {
    let digits = value.to_string();
    let mut result = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            result.push(' ');
        }
        result.push(c);
    }
    result
}

impl ChanceLesson {
    fn sums_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Pokus:");
            egui::ComboBox::from_id_salt("l10_experiment")
                .selected_text(self.experiment.label())
                .width(190.0)
                .show_ui(ui, |ui| {
                    for experiment in Experiment::ALL {
                        ui.selectable_value(&mut self.experiment, experiment, experiment.label());
                    }
                });
            ui.add_space(8.0);
            ui.add(egui::Slider::new(&mut self.n, 1..=100).text("sčítaných pokusů n"));
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.repetitions, 100..=100_000)
                    .logarithmic(true)
                    .text("opakování")
                    .custom_formatter(|value, _| format_count(value as usize)),
            );
        });
        ui.horizontal(|ui| {
            ui.label("semínko:");
            ui.add(egui::DragValue::new(&mut self.seed).range(0..=u64::MAX / 2));
            if ui.button("Nové semínko").clicked() {
                self.seed += 1;
            }
            ui.add_space(8.0);
            if self.experiment.lattice_step().is_some() {
                ui.checkbox(&mut self.show_exact, "přesné pravděpodobnosti");
            }
        });
        ui.add_space(6.0);

        let key = SumsKey {
            experiment: self.experiment,
            n: self.n,
            repetitions: self.repetitions,
            seed: self.seed,
        };
        if self.sums_cache.as_ref().map(|(k, _)| *k) != Some(key) {
            tracing::debug!(n = key.n, repetitions = key.repetitions, "simulating sums");
            let sums = stats::simulate_sums(key.experiment, key.n, key.repetitions, key.seed);
            self.sums_cache = Some((key, sums));
        }
        let Some((_, sums)) = &self.sums_cache else {
            return;
        };

        let experiment = self.experiment;
        let n = self.n as f64;
        let mu = n * experiment.mean();
        let sigma = (n * experiment.variance()).sqrt();
        let sample_mean = stats::mean(sums);
        let sample_var = stats::variance(sums);
        // Teoretický podíl v pásu ±kσ: přesně (u kostky a mince), jinak z normálního rozdělení.
        let exact_distribution = stats::exact_sum_distribution(experiment, self.n);
        let theory_within = |k: f64| match &exact_distribution {
            Some(d) => d
                .iter()
                .filter(|&&(s, _)| (s as f64 - mu).abs() <= k * sigma + 1e-9)
                .map(|&(_, p)| p)
                .sum(),
            None => stats::normal_probability(mu - k * sigma, mu + k * sigma, mu, sigma),
        };
        let within = |k: f64| {
            sums.iter()
                .filter(|&&s| (s - mu).abs() <= k * sigma + 1e-9)
                .count() as f64
                / sums.len() as f64
        };

        // Přihrádky: u kostky a mince jedna na každý možný součet, jinak 50 přes ±5σ.
        let (histogram, x_min, x_max) = match experiment.lattice_step() {
            Some(step) => {
                let (lo, hi) = match experiment {
                    Experiment::Coin => (-n, n),
                    _ => (n, 6.0 * n),
                };
                let bins = ((hi - lo) / step).round() as usize + 1;
                let hist = Histogram::new(sums, lo - 0.5 * step, step, bins);
                let x_min = (mu - 4.5 * sigma).max(lo - step);
                let x_max = (mu + 4.5 * sigma).min(hi + step);
                (hist, x_min, x_max)
            }
            None => {
                // Součet rovnoměrných čísel leží v [0, n], normální součet kdekoli.
                let (mut lo, mut hi) = (mu - 5.0 * sigma, mu + 5.0 * sigma);
                if experiment == Experiment::Uniform {
                    lo = lo.max(0.0);
                    hi = hi.min(n);
                }
                let bins = 50;
                let hist = Histogram::new(sums, lo, (hi - lo) / bins as f64, bins);
                (hist, lo, hi)
            }
        };
        let bars: Vec<Bar> = (0..histogram.counts.len())
            .map(|i| {
                Bar::new(histogram.center(i), histogram.density(i))
                    .width(histogram.width * 0.92)
                    .fill(BAR_COLOR)
                    .stroke(egui::Stroke::NONE)
            })
            .collect();
        let normal: Vec<[f64; 2]> = (0..=400)
            .map(|i| {
                let x = x_min + (x_max - x_min) * f64::from(i) / 400.0;
                [x, stats::normal_pdf(x, mu, sigma)]
            })
            .collect();
        let exact: Option<Vec<[f64; 2]>> = match (experiment.lattice_step(), self.show_exact) {
            (Some(step), true) => exact_distribution.as_ref().map(|d| {
                d.iter()
                    .map(|&(s, p)| [s as f64, p / step])
                    .filter(|p| (x_min..=x_max).contains(&p[0]))
                    .collect()
            }),
            _ => None,
        };
        let y_max = (0..histogram.counts.len())
            .map(|i| histogram.density(i))
            .fold(stats::normal_pdf(mu, mu, sigma), f64::max)
            * 1.15;

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            static_plot("l10_sums", available.x - SIDE_WIDTH - 16.0, available.y)
                .legend(Legend::default().position(Corner::RightTop))
                .x_axis_formatter(axis_label)
                .x_grid_spacer(nice_spacer(0.5 * (x_max - x_min)))
                .y_grid_spacer(coarse_spacer(y_max))
                .x_axis_label("součet")
                .y_axis_label("podíl na jednotku délky (hustota)")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([x_min, 0.0], [x_max, y_max]));
                    plot_ui.bar_chart(BarChart::new("histogram", bars).color(BAR_COLOR));
                    plot_ui.line(
                        Line::new("normální rozdělení", normal)
                            .color(NORMAL_COLOR)
                            .width(2.2),
                    );
                    if let Some(points) = exact {
                        plot_ui.points(
                            Points::new("přesně", points)
                                .color(EXACT_COLOR)
                                .radius(if self.n <= 20 { 4.0 } else { 2.5 }),
                        );
                    }
                    plot_ui.vline(
                        VLine::new("", mu)
                            .color(Color32::GRAY)
                            .style(LineStyle::dashed_loose())
                            .width(1.0),
                    );
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(
                    RichText::new(format!("Součet {} × {}", self.n, experiment.label())).strong(),
                );
                ui.label(format!(
                    "{} opakování, semínko {}",
                    format_count(self.repetitions),
                    self.seed
                ));
                ui.add_space(6.0);
                egui::Grid::new("l10_sums_table")
                    .num_columns(3)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("");
                        ui.label(RichText::new("teorie").strong());
                        ui.label(RichText::new("simulace").strong());
                        ui.end_row();
                        ui.label("střední hodnota");
                        ui.label(format_significant(mu, 4));
                        ui.label(format_significant(sample_mean, 4));
                        ui.end_row();
                        ui.label("rozptyl");
                        ui.label(format_significant(sigma * sigma, 4));
                        ui.label(format_significant(sample_var, 4));
                        ui.end_row();
                        ui.label("směrodatná odchylka");
                        ui.label(format_significant(sigma, 4));
                        ui.label(format_significant(sample_var.sqrt(), 4));
                        ui.end_row();
                        ui.label("v pásu ±1σ");
                        ui.label(format!(
                            "{} %",
                            format_number(100.0 * theory_within(1.0), 1)
                        ));
                        ui.label(format!("{} %", format_number(100.0 * within(1.0), 1)));
                        ui.end_row();
                        ui.label("v pásu ±2σ");
                        ui.label(format!(
                            "{} %",
                            format_number(100.0 * theory_within(2.0), 1)
                        ));
                        ui.label(format!("{} %", format_number(100.0 * within(2.0), 1)));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(format!(
                    "Jeden pokus: střední hodnota {}, rozptyl {}. Součet n pokusů: n-krát víc \
                     obojího, odchylka roste jen jako √n.",
                    format_significant(experiment.mean(), 4),
                    format_significant(experiment.variance(), 4)
                ));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Modré sloupce jsou simulace, tmavé body přesné pravděpodobnosti, \
                         červená křivka normální rozdělení se stejnou střední hodnotou \
                         a rozptylem.",
                    )
                    .weak(),
                );
            });
        });
    }

    fn running_mean_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("semínko první řady:");
            ui.add(egui::DragValue::new(&mut self.seed).range(0..=u64::MAX / 2));
            if ui.button("Nové semínko").clicked() {
                self.seed += RUNS as u64;
            }
        });
        ui.add_space(6.0);
        let throws = 10usize.pow(MAX_THROWS_EXPONENT as u32);
        if self.means_cache.as_ref().map(|(s, _)| *s) != Some(self.seed) {
            let runs = (0..RUNS as u64)
                .map(|k| stats::running_die_means(throws, self.seed + k))
                .collect();
            self.means_cache = Some((self.seed, runs));
        }
        let Some((_, runs)) = &self.means_cache else {
            return;
        };
        let sigma = Experiment::Die.variance().sqrt();
        // Body grafu: log₁₀ počtu hodů, aby byl vidět začátek i konec.
        let sample_counts: Vec<usize> = {
            let mut counts: Vec<usize> = (0..=400)
                .map(|i| {
                    10f64
                        .powf(f64::from(MAX_THROWS_EXPONENT) * f64::from(i) / 400.0)
                        .round() as usize
                })
                .collect();
            counts.dedup();
            counts
        };
        let envelope = |sign: f64| -> Vec<[f64; 2]> {
            sample_counts
                .iter()
                .map(|&k| {
                    let k = k as f64;
                    [k.log10(), 3.5 + sign * 2.0 * sigma / k.sqrt()]
                })
                .collect()
        };

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            static_plot("l10_running", available.x - SIDE_WIDTH - 16.0, available.y)
                .legend(Legend::default().position(Corner::RightTop))
                .x_axis_formatter(log_label)
                .x_grid_spacer(uniform_grid_spacer(|_| [0.5, 1.0, 5.0]))
                .x_axis_label("počet hodů (logaritmicky)")
                .y_axis_label("průměr hodů")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [-0.05, 1.0],
                        [f64::from(MAX_THROWS_EXPONENT) + 0.05, 6.0],
                    ));
                    plot_ui.hline(
                        HLine::new("střední hodnota 3,5", 3.5)
                            .color(Color32::DARK_GRAY)
                            .width(1.5),
                    );
                    plot_ui.line(
                        Line::new("3,5 ± 2σ/√n", envelope(1.0))
                            .color(NORMAL_COLOR)
                            .style(LineStyle::dashed_loose())
                            .width(1.5),
                    );
                    plot_ui.line(
                        Line::new("3,5 ± 2σ/√n", envelope(-1.0))
                            .id("l10_envelope_lower")
                            .color(NORMAL_COLOR)
                            .style(LineStyle::dashed_loose())
                            .width(1.5),
                    );
                    for (index, run) in runs.iter().enumerate() {
                        let points: Vec<[f64; 2]> = sample_counts
                            .iter()
                            .map(|&k| [(k as f64).log10(), run[k - 1]])
                            .collect();
                        plot_ui.line(
                            Line::new("", points)
                                .color(PATH_COLORS[index % PATH_COLORS.len()])
                                .width(1.6)
                                .allow_band(false),
                        );
                    }
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Zákon velkých čísel").strong());
                ui.label(format!(
                    "{} řad po {} hodech kostkou.",
                    RUNS,
                    format_count(throws)
                ));
                ui.add_space(6.0);
                egui::Grid::new("l10_running_table")
                    .num_columns(4)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(RichText::new("řada").strong());
                        for k in [10usize, 100, throws] {
                            ui.label(RichText::new(format!("po {}", format_count(k))).strong());
                        }
                        ui.end_row();
                        for (index, run) in runs.iter().enumerate() {
                            ui.label(
                                RichText::new(format!("{}", index + 1))
                                    .color(PATH_COLORS[index % PATH_COLORS.len()]),
                            );
                            for k in [10usize, 100, throws] {
                                ui.label(format_number(run[k - 1], 3));
                            }
                            ui.end_row();
                        }
                        ui.label("± 2σ/√n");
                        for k in [10usize, 100, throws] {
                            ui.label(format_number(2.0 * sigma / (k as f64).sqrt(), 3));
                        }
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(
                    "Průměr se blíží ke střední hodnotě 3,5. Odchylka klesá jako 1/√n: \
                     stokrát víc hodů, desetkrát přesnější průměr.",
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Červené čárkované čáry ohraničují pás, ve kterém průměr leží \
                         asi v 95 % případů.",
                    )
                    .weak(),
                );
            });
        });
    }

    fn normal_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("standardní (μ = 0, σ = 1)").clicked() {
                self.mu = 0.0;
                self.sigma = 1.0;
                self.a = -1.0;
                self.b = 1.0;
            }
            if ui.button("IQ (μ = 100, σ = 15)").clicked() {
                self.mu = 100.0;
                self.sigma = 15.0;
                self.a = 85.0;
                self.b = 115.0;
            }
            ui.add_space(8.0);
            for k in [1.0, 2.0, 3.0] {
                if ui.button(format!("±{}σ", format_number(k, 0))).clicked() {
                    self.a = self.mu - k * self.sigma;
                    self.b = self.mu + k * self.sigma;
                    self.a_infinite = false;
                    self.b_infinite = false;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.mu, -10.0..=200.0)
                    .text("μ")
                    .custom_formatter(|value, _| format_number(value, 1)),
            );
            ui.add(
                egui::Slider::new(&mut self.sigma, 0.2..=40.0)
                    .logarithmic(true)
                    .text("σ")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
        });
        let lo = self.mu - 4.0 * self.sigma;
        let hi = self.mu + 4.0 * self.sigma;
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.a_infinite, "a = −∞");
            ui.add_enabled(
                !self.a_infinite,
                egui::Slider::new(&mut self.a, lo..=hi)
                    .text("a")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(8.0);
            ui.checkbox(&mut self.b_infinite, "b = +∞");
            ui.add_enabled(
                !self.b_infinite,
                egui::Slider::new(&mut self.b, lo..=hi)
                    .text("b")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
        });
        ui.add_space(6.0);

        let (mu, sigma) = (self.mu, self.sigma);
        let a = if self.a_infinite {
            f64::NEG_INFINITY
        } else {
            self.a
        };
        let b = if self.b_infinite {
            f64::INFINITY
        } else {
            self.b
        };
        let probability = if a < b {
            stats::normal_probability(a, b, mu, sigma)
        } else {
            0.0
        };
        let curve: Vec<[f64; 2]> = (0..=400)
            .map(|i| {
                let x = lo + (hi - lo) * f64::from(i) / 400.0;
                [x, stats::normal_pdf(x, mu, sigma)]
            })
            .collect();
        let (fill_a, fill_b) = (a.max(lo), b.min(hi));
        let area: Option<(Vec<f64>, Vec<f64>, Vec<f64>)> = (fill_a < fill_b).then(|| {
            let xs: Vec<f64> = (0..=300)
                .map(|i| fill_a + (fill_b - fill_a) * f64::from(i) / 300.0)
                .collect();
            let tops: Vec<f64> = xs
                .iter()
                .map(|&x| stats::normal_pdf(x, mu, sigma))
                .collect();
            (xs.clone(), vec![0.0; xs.len()], tops)
        });
        let peak = stats::normal_pdf(mu, mu, sigma);

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            static_plot("l10_normal", available.x - SIDE_WIDTH - 16.0, available.y)
                .legend(Legend::default().position(Corner::RightTop))
                .x_axis_formatter(axis_label)
                .x_grid_spacer(nice_spacer(0.5 * (hi - lo)))
                .y_grid_spacer(coarse_spacer(peak * 1.15))
                .x_axis_label("x")
                .y_axis_label("hustota f(x)")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [lo - 0.05 * (hi - lo), 0.0],
                        [hi + 0.05 * (hi - lo), peak * 1.15],
                    ));
                    if let Some((xs, bottoms, tops)) = &area {
                        plot_ui.add(
                            FilledArea::new(
                                format!(
                                    "P(a < X < b) = {} %",
                                    format_number(100.0 * probability, 2)
                                ),
                                xs,
                                bottoms,
                                tops,
                            )
                            .fill_color(AREA_COLOR),
                        );
                    }
                    plot_ui.line(Line::new("hustota", curve).color(NORMAL_COLOR).width(2.2));
                    for k in [-3.0, -2.0, -1.0, 1.0, 2.0, 3.0] {
                        plot_ui.vline(
                            VLine::new("", mu + k * sigma)
                                .color(Color32::LIGHT_GRAY)
                                .style(LineStyle::dashed_loose())
                                .width(1.0),
                        );
                    }
                    plot_ui.vline(VLine::new("", mu).color(Color32::GRAY).width(1.0));
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("f(x) = e^(−(x − μ)²/(2σ²)) / (σ√(2π))").strong());
                ui.add_space(6.0);
                let show = |x: f64| {
                    if x.is_infinite() {
                        if x > 0.0 {
                            "+∞".to_owned()
                        } else {
                            "−∞".to_owned()
                        }
                    } else {
                        format_number(x, 2)
                    }
                };
                egui::Grid::new("l10_normal_table")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("interval");
                        ui.label(format!("({}; {})", show(a), show(b)));
                        ui.end_row();
                        ui.label("v jednotkách σ od μ");
                        ui.label(format!(
                            "({}; {})",
                            show((a - mu) / sigma),
                            show((b - mu) / sigma)
                        ));
                        ui.end_row();
                        ui.label("plocha P(a < X < b)");
                        ui.label(
                            RichText::new(format!("{} %", format_number(100.0 * probability, 2)))
                                .strong(),
                        );
                        ui.end_row();
                        ui.label("výška vrcholu");
                        ui.label(format_significant(peak, 4));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(
                    "Pravděpodobnost je plocha pod hustotou. Program ji počítá jako součet \
                     tenkých proužků (Simpsonovo pravidlo), vzorec pro ni neexistuje.",
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Šedé čárkované čáry jsou μ ± σ, μ ± 2σ a μ ± 3σ. Mezi nimi leží \
                         68,3 %, 95,4 % a 99,7 % plochy.",
                    )
                    .weak(),
                );
            });
        });
    }
}

impl Lesson for ChanceLesson {
    fn id(&self) -> &'static str {
        "l10"
    }

    fn title(&self) -> &'static str {
        "10. Náhoda"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Sums, "Součet náhod");
            ui.selectable_value(&mut self.mode, Mode::RunningMean, "Průměr mnoha hodů");
            ui.selectable_value(&mut self.mode, Mode::Normal, "Normální rozdělení");
        });
        ui.add_space(4.0);
        match self.mode {
            Mode::Sums => self.sums_ui(ui),
            Mode::RunningMean => self.running_mean_ui(ui),
            Mode::Normal => self.normal_ui(ui),
        }
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        match scene_id {
            "l10-kostka-1" => {}
            "l10-kostky-2" => self.n = 2,
            "l10-kostky-10" => self.n = 10,
            "l10-mince-100" => {
                self.experiment = Experiment::Coin;
                self.n = 100;
            }
            "l10-rovnomerne-12" => {
                self.experiment = Experiment::Uniform;
                self.n = 12;
            }
            "l10-prumer" => self.mode = Mode::RunningMean,
            "l10-normalni" => self.mode = Mode::Normal,
            "l10-iq" => {
                self.mode = Mode::Normal;
                self.mu = 100.0;
                self.sigma = 15.0;
                self.a = 130.0;
                self.b_infinite = true;
            }
            other => bail!("lesson l10 has no scene {other}"),
        }
        Ok(())
    }
}
