//! Lekce 11: náhodná procházka a Brownův pohyb. Mnoho procházek a histogram jejich konečných
//! poloh, zjemňování kroku, „mikroskop“ nad cestou Brownova pohybu a Brownův pohyb s driftem.

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{
    Bar, BarChart, Corner, HLine, Legend, Line, LineStyle, Plot, PlotBounds, Points,
    uniform_grid_spacer,
};

use super::{
    Lesson, Scene, axis_label, coarse_spacer, format_number, format_significant, log_label,
    nice_spacer,
};
use crate::math::brownian::{self, Scaling};
use crate::math::rng::Rng;
use crate::math::stats::{self, Histogram};

const SCENES: &[Scene] = &[
    Scene {
        id: "l11-prochazky",
        description: "2000 náhodných procházek po 100 krocích a histogram konečných poloh",
    },
    Scene {
        id: "l11-zjemnovani",
        description: "1000 kroků s Δx = √Δt: Brownův pohyb",
    },
    Scene {
        id: "l11-zjemnovani-dt",
        description: "1000 kroků s Δx = Δt: náhoda zmizí",
    },
    Scene {
        id: "l11-zjemnovani-ctvrta",
        description: "1000 kroků s Δx = ⁴√Δt: rozptyl uletí",
    },
    Scene {
        id: "l11-mikroskop-1",
        description: "Cesta Brownova pohybu a hladká funkce bez zvětšení",
    },
    Scene {
        id: "l11-mikroskop-256",
        description: "Zvětšení 256× v čase a 16× svisle: Brownův pohyb vypadá stejně",
    },
    Scene {
        id: "l11-mikroskop-256-rovne",
        description: "Zvětšení 256× v obou osách: hladká funkce je přímka, Brownův pohyb ne",
    },
    Scene {
        id: "l11-drift-den",
        description: "Drift 8 % a volatilita 20 % ročně během jednoho dne",
    },
    Scene {
        id: "l11-drift-25",
        description: "Drift 8 % a volatilita 20 % ročně během 25 let",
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
const MEAN_COLOR: Color32 = Color32::from_rgb(40, 40, 40);

const SIDE_WIDTH: f32 = 300.0;
/// Kolik cest se kreslí; statistiky se počítají ze všech.
const DRAWN_PATHS: usize = 30;
/// Počet úseků jemné cesty pro mikroskop (2¹⁸).
const MICROSCOPE_STEPS: usize = 1 << 18;
/// Nejvíc bodů, které se z jemné cesty kreslí.
const MICROSCOPE_POINTS: usize = 4000;
/// Střed okna mikroskopu v čase.
const MICROSCOPE_CENTER: f64 = 0.5;
/// Polovina výšky okna mikroskopu bez zvětšení.
const MICROSCOPE_HALF_HEIGHT: f64 = 1.5;
/// Počet chodců v režimu zjemňování.
const REFINE_WALKERS: usize = 1000;

/// Cesty mnoha chodců: pro každého polohy ve všech časech.
type Paths = Vec<Vec<f64>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Walks,
    Refine,
    Microscope,
    Drift,
}

pub struct BrownianLesson {
    mode: Mode,
    seed: u64,
    // Procházky.
    walkers: usize,
    steps: usize,
    walks_cache: Option<((usize, usize, u64), Paths)>,
    // Zjemňování.
    scaling: Scaling,
    refine_steps: usize,
    refine_cache: Option<((Scaling, usize, u64), Paths)>,
    // Mikroskop: zvětšení 4^zoom.
    zoom: u32,
    sqrt_scaling: bool,
    microscope_cache: Option<(u64, Vec<f64>)>,
    // Drift a šum (v procentech za rok).
    mu: f64,
    sigma: f64,
    horizon: f64,
}

impl Default for BrownianLesson {
    fn default() -> Self {
        Self {
            mode: Mode::Walks,
            seed: 1,
            walkers: 2000,
            steps: 100,
            walks_cache: None,
            scaling: Scaling::SquareRoot,
            refine_steps: 1000,
            refine_cache: None,
            zoom: 0,
            sqrt_scaling: true,
            microscope_cache: None,
            mu: 8.0,
            sigma: 20.0,
            horizon: 1.0,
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

impl BrownianLesson {
    fn walks_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.walkers, 10..=5000)
                    .logarithmic(true)
                    .text("chodců"),
            );
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.steps, 10..=1000)
                    .logarithmic(true)
                    .text("kroků"),
            );
            ui.add_space(8.0);
            seed_controls(ui, &mut self.seed);
        });
        ui.add_space(6.0);
        let key = (self.walkers, self.steps, self.seed);
        if self.walks_cache.as_ref().map(|(k, _)| *k) != Some(key) {
            self.walks_cache = Some((key, brownian::random_walks(key.0, key.1, key.2)));
        }
        let Some((_, walks)) = &self.walks_cache else {
            return;
        };
        let n = self.steps;
        let sigma = (n as f64).sqrt();
        let ends: Vec<f64> = walks.iter().map(|p| p[n]).collect();
        let mean = stats::mean(&ends);
        let var = stats::variance(&ends);
        let at_zero = ends.iter().filter(|&&x| x == 0.0).count() as f64 / ends.len() as f64;
        let exact_zero = stats::exact_sum_distribution(stats::Experiment::Coin, n)
            .and_then(|d| d.into_iter().find(|&(s, _)| s == 0))
            .map_or(0.0, |(_, p)| p);
        let y_half = 3.5 * sigma;

        // Histogram konečných poloh (sousední možné polohy jsou od sebe 2).
        let hist = Histogram::new(&ends, -(n as f64) - 1.0, 2.0, n + 1);
        let bars: Vec<Bar> = (0..hist.counts.len())
            .filter(|&i| hist.center(i).abs() <= y_half)
            .map(|i| {
                Bar::new(hist.center(i), hist.density(i))
                    .width(1.84)
                    .fill(BAR_COLOR)
                    .stroke(egui::Stroke::NONE)
            })
            .collect();
        let density: Vec<[f64; 2]> = (0..=300)
            .map(|i| {
                let y = -y_half + 2.0 * y_half * f64::from(i) / 300.0;
                [brownian::heat_kernel(y, n as f64), y]
            })
            .collect();
        let peak = stats::normal_pdf(0.0, 0.0, sigma);
        let band = |k: f64| -> Vec<[f64; 2]> {
            (0..=200)
                .map(|i| {
                    let t = n as f64 * f64::from(i) / 200.0;
                    [t, k * t.sqrt()]
                })
                .collect()
        };

        let available = ui.available_size();
        let width = available.x - SIDE_WIDTH - 24.0;
        let paths_width = width * 0.72;
        ui.horizontal_top(|ui| {
            static_plot("l11_walks", paths_width, available.y)
                .legend(Legend::default().position(Corner::LeftTop))
                .x_grid_spacer(nice_spacer(n as f64))
                .x_axis_label("počet kroků")
                .y_axis_label("poloha")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [0.0, -y_half],
                        [n as f64, y_half],
                    ));
                    for (index, path) in walks.iter().take(DRAWN_PATHS).enumerate() {
                        plot_ui.line(
                            Line::new("", path_points(path, 1.0, 2000))
                                .color(path_color(index))
                                .width(1.0)
                                .allow_band(false),
                        );
                    }
                    for (k, name) in [(1.0, "±√n"), (2.0, "±2√n")] {
                        let style = if k == 1.0 {
                            LineStyle::dashed_loose()
                        } else {
                            LineStyle::dotted_dense()
                        };
                        for sign in [1.0, -1.0] {
                            plot_ui.line(
                                Line::new(name, band(sign * k))
                                    .id(format!("l11_band_{k}_{sign}"))
                                    .color(BAND_COLOR)
                                    .style(style)
                                    .width(1.8),
                            );
                        }
                    }
                });
            ui.add_space(4.0);
            static_plot("l11_walks_hist", width - paths_width - 4.0, available.y)
                .show_axes([true, false])
                .x_axis_label("hustota")
                .x_grid_spacer(uniform_grid_spacer(move |_| {
                    [peak / 2.0, peak, 10.0 * peak]
                }))
                .x_axis_formatter(|_, _| String::new())
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [0.0, -y_half],
                        [peak * 1.25, y_half],
                    ));
                    plot_ui.bar_chart(BarChart::new("", bars).horizontal().color(BAR_COLOR));
                    plot_ui.line(Line::new("", density).color(BAND_COLOR).width(2.0));
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Krok ±1 podle hodu mincí").strong());
                ui.label(format!(
                    "{} chodců, kreslí se prvních {}.",
                    self.walkers,
                    DRAWN_PATHS.min(self.walkers)
                ));
                ui.add_space(6.0);
                egui::Grid::new("l11_walks_table")
                    .num_columns(3)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(format!("po {n} krocích"));
                        ui.label(RichText::new("teorie").strong());
                        ui.label(RichText::new("simulace").strong());
                        ui.end_row();
                        ui.label("průměrná poloha");
                        ui.label("0");
                        ui.label(format_significant(mean, 3));
                        ui.end_row();
                        ui.label("rozptyl");
                        ui.label(format!("{n}"));
                        ui.label(format_significant(var, 4));
                        ui.end_row();
                        ui.label("směrodatná odchylka");
                        ui.label(format_significant(sigma, 4));
                        ui.label(format_significant(var.sqrt(), 4));
                        ui.end_row();
                        ui.label("zpátky v nule");
                        ui.label(format!("{} %", format_number(100.0 * exact_zero, 2)));
                        ui.label(format!("{} %", format_number(100.0 * at_zero, 2)));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(
                    "Chodci se rozlézají jako √n: po stu krocích typicky o 10, po deseti \
                     tisících o 100.",
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Vpravo je histogram poloh po posledním kroku (otočený) a hustota \
                         normálního rozdělení s rozptylem n.",
                    )
                    .weak(),
                );
            });
        });
    }

    fn refine_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Délka kroku:");
            egui::ComboBox::from_id_salt("l11_scaling")
                .selected_text(self.scaling.label())
                .width(120.0)
                .show_ui(ui, |ui| {
                    for scaling in Scaling::ALL {
                        ui.selectable_value(&mut self.scaling, scaling, scaling.label());
                    }
                });
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.refine_steps, 1..=4096)
                    .logarithmic(true)
                    .text("kroků do času 1"),
            );
            ui.add_space(8.0);
            seed_controls(ui, &mut self.seed);
        });
        ui.add_space(6.0);
        let key = (self.scaling, self.refine_steps, self.seed);
        if self.refine_cache.as_ref().map(|(k, _)| *k) != Some(key) {
            let walks = brownian::scaled_walks(REFINE_WALKERS, key.1, 1.0, key.0, key.2);
            self.refine_cache = Some((key, walks));
        }
        let Some((_, walks)) = &self.refine_cache else {
            return;
        };
        let n = self.refine_steps;
        let dt = 1.0 / n as f64;
        let dx = self.scaling.step(dt);
        let theory = self.scaling.variance_at(1.0, n);
        let ends: Vec<f64> = walks.iter().map(|p| p[n]).collect();
        let var = stats::variance(&ends);
        let y_half = (3.5 * theory.sqrt()).max(3.5);
        let log_n_max = 4096f64.log10();

        let available = ui.available_size();
        let width = available.x - SIDE_WIDTH - 24.0;
        let paths_width = width * 0.55;
        ui.horizontal_top(|ui| {
            static_plot("l11_refine", paths_width, available.y)
                .x_grid_spacer(nice_spacer(1.0))
                .x_axis_label("čas t")
                .y_axis_label("poloha")
                .show(ui, |plot_ui| {
                    plot_ui
                        .set_plot_bounds(PlotBounds::from_min_max([0.0, -y_half], [1.0, y_half]));
                    plot_ui.hline(HLine::new("", 0.0).color(Color32::GRAY).width(1.0));
                    for (index, path) in walks.iter().take(20).enumerate() {
                        plot_ui.line(
                            Line::new("", path_points(path, dt, 3000))
                                .color(path_color(index))
                                .width(1.2)
                                .allow_band(false),
                        );
                    }
                });
            ui.add_space(8.0);
            static_plot(
                "l11_refine_variance",
                width - paths_width - 8.0,
                available.y,
            )
            .legend(Legend::default().position(Corner::LeftTop))
            .x_axis_formatter(log_label)
            .y_axis_formatter(log_label)
            .x_grid_spacer(uniform_grid_spacer(|_| [0.5, 1.0, 5.0]))
            .y_grid_spacer(uniform_grid_spacer(|_| [1.0, 2.0, 10.0]))
            .x_axis_label("počet kroků (logaritmicky)")
            .y_axis_label("rozptyl v čase 1 (logaritmicky)")
            .show(ui, |plot_ui| {
                plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                    [-0.1, -4.0],
                    [log_n_max + 0.1, 2.0],
                ));
                for (index, scaling) in Scaling::ALL.into_iter().enumerate() {
                    let points: Vec<[f64; 2]> = (0..=100)
                        .map(|i| {
                            let log_n = log_n_max * f64::from(i) / 100.0;
                            let steps = 10f64.powf(log_n);
                            // Rozptyl n·Δx² pro neceločíselné n (jen pro hladkou čáru).
                            let v = steps * scaling.step(1.0 / steps).powi(2);
                            [log_n, v.log10()]
                        })
                        .collect();
                    plot_ui.line(
                        Line::new(scaling.label(), points)
                            .color(PATH_COLORS[index])
                            .width(if scaling == self.scaling { 3.0 } else { 1.5 }),
                    );
                }
                plot_ui.points(
                    Points::new(
                        "simulace",
                        vec![[(n as f64).log10(), var.max(1e-12).log10()]],
                    )
                    .color(MEAN_COLOR)
                    .radius(5.0),
                );
            });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(
                    RichText::new(format!("Procházka do času 1, {}", self.scaling.label()))
                        .strong(),
                );
                ui.add_space(6.0);
                egui::Grid::new("l11_refine_table")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("počet kroků n");
                        ui.label(n.to_string());
                        ui.end_row();
                        ui.label("časový krok Δt");
                        ui.label(format_significant(dt, 4));
                        ui.end_row();
                        ui.label("délka kroku Δx");
                        ui.label(format_significant(dx, 4));
                        ui.end_row();
                        ui.label("rozptyl v čase 1: n·Δx²");
                        ui.label(format_significant(theory, 4));
                        ui.end_row();
                        ui.label(format!("rozptyl ze simulace ({REFINE_WALKERS} chodců)"));
                        ui.label(format_significant(var, 4));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(match self.scaling {
                    Scaling::SquareRoot => {
                        "Rozptyl zůstává 1, ať je kroků kolik chce. Cesty jsou čím dál \
                         jemněji rozeklané: blíží se Brownovu pohybu."
                    }
                    Scaling::Linear => {
                        "Rozptyl je 1/n a s jemnějším krokem mizí. Kroky se navzájem vyruší \
                         a z náhody nic nezbude."
                    }
                    Scaling::FourthRoot => {
                        "Rozptyl je √n a s jemnějším krokem roste nade všechny meze. Kroky \
                         jsou na tak krátký čas příliš velké."
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Vpravo je rozptyl v čase 1 pro všechny tři volby. Jen Δx = √Δt dává \
                         vodorovnou přímku.",
                    )
                    .weak(),
                );
            });
        });
    }

    fn microscope_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.zoom, 0..=6)
                    .text("zvětšení v čase")
                    .custom_formatter(|value, _| format!("{}×", 4u32.pow(value as u32))),
            );
            ui.add_space(8.0);
            ui.checkbox(&mut self.sqrt_scaling, "svisle zvětšit jen √-krát");
            ui.add_space(8.0);
            seed_controls(ui, &mut self.seed);
        });
        ui.add_space(6.0);
        if self.microscope_cache.as_ref().map(|(s, _)| *s) != Some(self.seed) {
            let mut rng = Rng::new(self.seed);
            let path = brownian::brownian_path(MICROSCOPE_STEPS, 1.0, &mut rng);
            self.microscope_cache = Some((self.seed, path));
        }
        let Some((_, path)) = &self.microscope_cache else {
            return;
        };
        let factor = f64::from(4u32.pow(self.zoom));
        let vertical = if self.sqrt_scaling {
            factor.sqrt()
        } else {
            factor
        };
        let half_width = 0.5 / factor;
        let half_height = MICROSCOPE_HALF_HEIGHT / vertical;
        let (t_lo, t_hi) = (
            MICROSCOPE_CENTER - half_width,
            MICROSCOPE_CENTER + half_width,
        );
        let dt = 1.0 / MICROSCOPE_STEPS as f64;
        let first = (t_lo / dt).floor() as usize;
        let last = ((t_hi / dt).ceil() as usize).min(MICROSCOPE_STEPS);
        let window = &path[first..=last];
        let brown: Vec<[f64; 2]> = path_points(window, dt, MICROSCOPE_POINTS)
            .into_iter()
            .map(|[t, w]| [t + first as f64 * dt, w])
            .collect();
        let center_index = (MICROSCOPE_CENTER / dt).round() as usize;
        let brown_center = path[center_index];
        let smooth = |t: f64| {
            (2.0 * std::f64::consts::PI * t).sin() + 0.3 * (6.0 * std::f64::consts::PI * t).cos()
        };
        let smooth_points: Vec<[f64; 2]> = (0..=600)
            .map(|i| {
                let t = t_lo + (t_hi - t_lo) * f64::from(i) / 600.0;
                [t, smooth(t)]
            })
            .collect();
        let smooth_center = smooth(MICROSCOPE_CENTER);
        // Jak moc se cesta v okně skutečně mění (od nejnižšího po nejvyšší bod).
        let (lo, hi) = window
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &w| {
                (a.min(w), b.max(w))
            });

        let available = ui.available_size();
        let width = (available.x - SIDE_WIDTH - 28.0) / 2.0;
        let draw = |ui: &mut egui::Ui,
                    id: &str,
                    title: &str,
                    points: Vec<[f64; 2]>,
                    center: f64,
                    color: Color32| {
            static_plot(id, width, available.y)
                .legend(Legend::default().position(Corner::LeftTop))
                .x_grid_spacer(nice_spacer(t_hi - t_lo))
                .y_grid_spacer(coarse_spacer(2.0 * half_height))
                .x_axis_label("čas t")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [t_lo, center - half_height],
                        [t_hi, center + half_height],
                    ));
                    plot_ui.line(
                        Line::new(title, points)
                            .color(color)
                            .width(1.4)
                            .allow_band(false),
                    );
                });
        };
        ui.horizontal_top(|ui| {
            draw(
                ui,
                "l11_microscope_brown",
                "Brownův pohyb W(t)",
                brown,
                brown_center,
                PATH_COLORS[0],
            );
            ui.add_space(8.0);
            draw(
                ui,
                "l11_microscope_smooth",
                "hladká funkce",
                smooth_points,
                smooth_center,
                PATH_COLORS[1],
            );
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Mikroskop nad cestou").strong());
                ui.add_space(6.0);
                egui::Grid::new("l11_microscope_table")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("zvětšení v čase");
                        ui.label(format!("{}×", format_number(factor, 0)));
                        ui.end_row();
                        ui.label("zvětšení svisle");
                        ui.label(format!("{}×", format_number(vertical, 0)));
                        ui.end_row();
                        ui.label("šířka okna v čase");
                        ui.label(format_significant(2.0 * half_width, 4));
                        ui.end_row();
                        ui.label("výška okna");
                        ui.label(format_significant(2.0 * half_height, 4));
                        ui.end_row();
                        ui.label("rozpětí W v okně");
                        ui.label(format_significant(hi - lo, 3));
                        ui.end_row();
                        ui.label("√(šířka okna)");
                        ui.label(format_significant((2.0 * half_width).sqrt(), 3));
                        ui.end_row();
                        ui.label("součet (ΔW)² v okně");
                        ui.label(format_significant(brownian::quadratic_variation(window), 3));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(if self.sqrt_scaling {
                    "Svisle zvětšujeme jen √-krát. Brownův pohyb pak v každém zvětšení vypadá \
                     stejně rozeklaně, hladká funkce se narovnává do vodorovné čáry."
                } else {
                    "Obě osy zvětšujeme stejně, jako kalkulovým mikroskopem v lekci 0. Hladká \
                     funkce se mění v přímku. Brownův pohyb ne: je čím dál divočejší a utíká \
                     z okna nahoru a dolů."
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Cesta má 262 144 kroků. Při největším zvětšení zbývá v okně 64 kroků.",
                    )
                    .weak(),
                );
            });
        });
    }

    fn drift_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.mu, -20.0..=30.0)
                    .step_by(0.5)
                    .text("drift μ (% za rok)")
                    .custom_formatter(|value, _| format_number(value, 1)),
            );
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.sigma, 0.0..=50.0)
                    .step_by(0.5)
                    .text("volatilita σ (% za rok)")
                    .custom_formatter(|value, _| format_number(value, 1)),
            );
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.horizon, 0.004..=50.0)
                    .logarithmic(true)
                    .text("doba T (roky)")
                    .custom_formatter(|value, _| format_significant(value, 3)),
            );
            ui.add_space(8.0);
            seed_controls(ui, &mut self.seed);
        });
        ui.add_space(6.0);
        let (mu, sigma, horizon) = (self.mu, self.sigma, self.horizon);
        let paths = brownian::drift_paths(DRAWN_PATHS, 400, horizon, mu, sigma, self.seed);
        let mean_end = mu * horizon;
        let sd_end = sigma * horizon.sqrt();
        let loss = if sigma > 0.0 {
            stats::standard_normal_cdf(-mean_end / sd_end)
        } else if mean_end < 0.0 {
            1.0
        } else {
            0.0
        };
        let line = |k: f64| -> Vec<[f64; 2]> {
            (0..=200)
                .map(|i| {
                    let t = horizon * f64::from(i) / 200.0;
                    [t, mu * t + k * sigma * t.sqrt()]
                })
                .collect()
        };
        // Svislý rozsah: celý pás ±3σ√T kolem driftu a k tomu nula.
        let y_hi = (mean_end + 3.0 * sd_end).max(0.0) + 1e-3;
        let y_lo = (mean_end - 3.0 * sd_end).min(0.0) - 1e-3;

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            static_plot("l11_drift", available.x - SIDE_WIDTH - 16.0, available.y)
                .legend(Legend::default().position(Corner::LeftTop))
                .x_grid_spacer(nice_spacer(horizon))
                .x_axis_label("čas (roky)")
                .y_axis_label("změna X (%)")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([0.0, y_lo], [horizon, y_hi]));
                    plot_ui.hline(HLine::new("", 0.0).color(Color32::GRAY).width(1.0));
                    for (index, path) in paths.iter().enumerate() {
                        plot_ui.line(
                            Line::new("", path_points(path, horizon / 400.0, 500))
                                .color(path_color(index))
                                .width(1.0)
                                .allow_band(false),
                        );
                    }
                    plot_ui.line(
                        Line::new("drift μt", line(0.0))
                            .color(MEAN_COLOR)
                            .width(2.5),
                    );
                    for sign in [1.0, -1.0] {
                        plot_ui.line(
                            Line::new("μt ± 2σ√t", line(2.0 * sign))
                                .id(format!("l11_drift_band_{sign}"))
                                .color(BAND_COLOR)
                                .style(LineStyle::dashed_loose())
                                .width(1.8),
                        );
                    }
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("X(t) = μ·t + σ·W(t)").strong());
                ui.label("(změna ceny v procentech, zjednodušeně)");
                ui.add_space(6.0);
                egui::Grid::new("l11_drift_table")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("doba T (roky)");
                        ui.label(format_significant(horizon, 3));
                        ui.end_row();
                        ui.label("obchodních dní (250 za rok)");
                        ui.label(format_number(250.0 * horizon, 0));
                        ui.end_row();
                        ui.label("drift za dobu T: μT");
                        ui.label(format!("{} %", format_significant(mean_end, 3)));
                        ui.end_row();
                        ui.label("šum za dobu T: σ√T");
                        ui.label(format!("{} %", format_significant(sd_end, 3)));
                        ui.end_row();
                        ui.label("pravděpodobnost ztráty");
                        ui.label(format!("{} %", format_number(100.0 * loss, 1)));
                        ui.end_row();
                        if mu != 0.0 && sigma > 0.0 {
                            ui.label("drift = šum v čase (σ/μ)²");
                            ui.label(format!(
                                "{} let",
                                format_significant((sigma / mu).powi(2), 3)
                            ));
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                ui.label(
                    "Drift roste jako t, šum jako √t. Na krátkou dobu proto vždycky převládá \
                     šum, na dlouhou drift.",
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Černá čára je drift, červené čárkované μt ± 2σ√t: pás, ve kterém je \
                         asi 95 % cest.",
                    )
                    .weak(),
                );
            });
        });
    }
}

impl Lesson for BrownianLesson {
    fn id(&self) -> &'static str {
        "l11"
    }

    fn title(&self) -> &'static str {
        "11. Brownův pohyb"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Walks, "Náhodné procházky");
            ui.selectable_value(&mut self.mode, Mode::Refine, "Zjemňování kroku");
            ui.selectable_value(&mut self.mode, Mode::Microscope, "Mikroskop");
            ui.selectable_value(&mut self.mode, Mode::Drift, "Drift a šum");
        });
        ui.add_space(4.0);
        match self.mode {
            Mode::Walks => self.walks_ui(ui),
            Mode::Refine => self.refine_ui(ui),
            Mode::Microscope => self.microscope_ui(ui),
            Mode::Drift => self.drift_ui(ui),
        }
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        // Drahé simulace (jemná cesta mikroskopu) si necháme, nezávisí na scéně.
        let microscope = self.microscope_cache.take();
        *self = Self::default();
        self.microscope_cache = microscope;
        match scene_id {
            "l11-prochazky" => {}
            "l11-zjemnovani" => self.mode = Mode::Refine,
            "l11-zjemnovani-dt" => {
                self.mode = Mode::Refine;
                self.scaling = Scaling::Linear;
            }
            "l11-zjemnovani-ctvrta" => {
                self.mode = Mode::Refine;
                self.scaling = Scaling::FourthRoot;
            }
            "l11-mikroskop-1" => self.mode = Mode::Microscope,
            "l11-mikroskop-256" => {
                self.mode = Mode::Microscope;
                self.zoom = 4;
            }
            "l11-mikroskop-256-rovne" => {
                self.mode = Mode::Microscope;
                self.zoom = 4;
                self.sqrt_scaling = false;
            }
            "l11-drift-den" => {
                self.mode = Mode::Drift;
                self.horizon = 0.004;
            }
            "l11-drift-25" => {
                self.mode = Mode::Drift;
                self.horizon = 25.0;
            }
            other => bail!("lesson l11 has no scene {other}"),
        }
        Ok(())
    }
}
