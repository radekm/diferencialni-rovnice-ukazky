//! Lekce 8: přesnost numerických metod. Porovnání Eulera, Heuna a RK4 na stejné rovnici
//! a graf chyby v závislosti na délce kroku v logaritmickém měřítku.

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{
    Corner, GridMark, Legend, Line, LineStyle, Plot, PlotBounds, Points, uniform_grid_spacer,
};

use super::{Lesson, Scene, axis_label, format_number, format_significant, superscript};
use crate::math::methods::{self, Method, TestEquation};

const SCENES: &[Scene] = &[
    Scene {
        id: "l08-porovnani",
        description: "dy/dt = y s krokem 0,25: Euler, Heun a RK4 proti přesnému řešení",
    },
    Scene {
        id: "l08-chyba-log",
        description: "Chyba v t = 1 v závislosti na kroku, logaritmické osy",
    },
    Scene {
        id: "l08-nestabilita",
        description: "dy/dt = −20·y s krokem 0,125: Eulerova metoda vybuchne",
    },
];

const EXACT_COLOR: Color32 = Color32::from_rgb(60, 60, 60);

fn method_color(method: Method) -> Color32 {
    match method {
        Method::Euler => Color32::from_rgb(214, 39, 40),
        Method::Heun => Color32::from_rgb(255, 127, 14),
        Method::Rk4 => Color32::from_rgb(31, 119, 180),
    }
}

const SIDE_WIDTH: f32 = 330.0;
/// Nejvíc kroků v grafu chyby (10⁵).
const MAX_STEPS_EXPONENT: i32 = 5;
/// Kolik bodů grafu chyby připadá na jeden řád počtu kroků.
const POINTS_PER_DECADE: i32 = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Compare,
    ErrorPlot,
}

/// Chyby všech metod pro jednu rovnici: (metoda, body [log₁₀ h, log₁₀ chyba]).
type ErrorCurves = Vec<(Method, Vec<[f64; 2]>)>;

pub struct MethodsLesson {
    mode: Mode,
    equation: TestEquation,
    step: f64,
    shown: [bool; 3],
    /// Graf chyby se počítá dlouho (až 10⁵ kroků), proto si ho pamatujeme pro danou rovnici.
    error_cache: Option<(TestEquation, ErrorCurves)>,
}

impl Default for MethodsLesson {
    fn default() -> Self {
        Self {
            mode: Mode::Compare,
            equation: TestEquation::Growth,
            step: 0.25,
            shown: [true; 3],
            error_cache: None,
        }
    }
}

/// Graf bez možnosti posouvání a přibližování; rozsah os určí lekce.
fn static_plot(id: &str, width: f32, height: f32) -> Plot<'static> {
    Plot::new(id)
        .width(width.max(200.0))
        .height(height.max(200.0))
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .allow_double_click_reset(false)
}

/// Popisek logaritmické osy: v celých číslech k napíše 10^k, jinde nic.
fn log_label(mark: GridMark, _range: &std::ops::RangeInclusive<f64>) -> String {
    let rounded = mark.value.round();
    if (mark.value - rounded).abs() < 1e-9 {
        format!("10{}", superscript(rounded as i32))
    } else {
        String::new()
    }
}

/// Počty kroků pro graf chyby: 1, 1,6, 2,5, 4, 6,3, 10, … zaokrouhleno, bez opakování.
fn step_counts() -> Vec<usize> {
    let mut counts: Vec<usize> = (0..=MAX_STEPS_EXPONENT * POINTS_PER_DECADE)
        .map(|k| {
            10f64
                .powf(f64::from(k) / f64::from(POINTS_PER_DECADE))
                .round() as usize
        })
        .collect();
    counts.dedup();
    counts
}

fn error_curves(equation: TestEquation) -> ErrorCurves {
    let counts = step_counts();
    Method::ALL
        .iter()
        .map(|&method| {
            let points = counts
                .iter()
                .filter_map(|&n| {
                    let error = equation.error(method, n);
                    // Nulová chyba (přesná shoda v plovoucí čárce) nejde zlogaritmovat.
                    (error > 0.0 && error.is_finite())
                        .then(|| [(equation.end() / n as f64).log10(), error.log10()])
                })
                .collect();
            (method, points)
        })
        .collect()
}

impl MethodsLesson {
    fn equation_combo(&mut self, ui: &mut egui::Ui) {
        ui.label("Rovnice:");
        egui::ComboBox::from_id_salt("l08_equation")
            .selected_text(self.equation.label())
            .width(200.0)
            .show_ui(ui, |ui| {
                for equation in TestEquation::ALL {
                    ui.selectable_value(&mut self.equation, equation, equation.label());
                }
            });
    }

    fn compare_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            self.equation_combo(ui);
            ui.add_space(12.0);
            ui.add(
                egui::Slider::new(&mut self.step, 0.01..=0.5)
                    .step_by(0.005)
                    .text("krok h")
                    .custom_formatter(|value, _| format_number(value, 3)),
            );
            ui.add_space(12.0);
            for (index, method) in Method::ALL.iter().enumerate() {
                ui.checkbox(
                    &mut self.shown[index],
                    RichText::new(method.label()).color(method_color(*method)),
                );
            }
        });
        ui.add_space(6.0);

        let equation = self.equation;
        let end = equation.end();
        let steps = ((end / self.step).round() as usize).max(1);
        let h = end / steps as f64;
        let exact: Vec<[f64; 2]> = (0..=400)
            .map(|i| {
                let t = end * f64::from(i) / 400.0;
                [t, equation.exact(t)]
            })
            .collect();
        let solutions: Vec<(Method, Vec<[f64; 2]>)> = Method::ALL
            .iter()
            .map(|&method| (method, equation.solve(method, steps)))
            .collect();

        // Rozsah osy y podle přesného řešení, s rezervou pro numerická řešení, která uletí.
        let (lo, hi) = exact
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p[1]), hi.max(p[1]))
            });
        let span = (hi - lo).max(1e-6);
        let (mut y_min, mut y_max) = (lo - 0.1 * span, hi + 0.1 * span);
        for (index, (_, points)) in solutions.iter().enumerate() {
            if !self.shown[index] {
                continue;
            }
            for p in points {
                y_min = y_min.min(p[1].max(lo - 3.0 * span));
                y_max = y_max.max(p[1].min(hi + 3.0 * span));
            }
        }
        let shown = self.shown;

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            static_plot("l08_compare", available.x - SIDE_WIDTH - 16.0, available.y)
                .legend(Legend::default().position(Corner::LeftTop))
                .x_axis_formatter(axis_label)
                .y_axis_formatter(axis_label)
                .x_axis_label("t")
                .y_axis_label("y")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([0.0, y_min], [end, y_max]));
                    plot_ui.line(Line::new("přesně", exact).color(EXACT_COLOR).width(2.5));
                    for (index, (method, points)) in solutions.iter().enumerate() {
                        if !shown[index] {
                            continue;
                        }
                        let color = method_color(*method);
                        plot_ui.line(
                            Line::new(method.label(), points.clone())
                                .color(color)
                                .width(1.8)
                                .allow_band(false),
                        );
                        plot_ui.points(
                            Points::new(method.label(), points.clone())
                                .color(color)
                                .radius(3.5),
                        );
                    }
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new(equation.label()).strong());
                ui.label(format!(
                    "{} kroků délky h = {}",
                    steps,
                    format_significant(h, 4)
                ));
                ui.add_space(6.0);
                egui::Grid::new("l08_compare_table")
                    .num_columns(4)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(RichText::new("metoda").strong());
                        ui.label(RichText::new(format!("y({})", format_number(end, 0))).strong());
                        ui.label(RichText::new("chyba").strong());
                        ui.label(RichText::new("výpočtů f").strong());
                        ui.end_row();
                        ui.label("přesně");
                        ui.label(format_significant(equation.exact(end), 6));
                        ui.label("");
                        ui.label("");
                        ui.end_row();
                        for (method, points) in &solutions {
                            let y = points.last().map_or(f64::NAN, |p| p[1]);
                            ui.label(RichText::new(method.label()).color(method_color(*method)));
                            ui.label(format_significant(y, 6));
                            ui.label(format_significant((y - equation.exact(end)).abs(), 3));
                            ui.label(format!("{}", steps * method.evaluations_per_step()));
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                if equation == TestEquation::FastDecay {
                    let factor = 1.0 - 20.0 * h;
                    ui.label(format!(
                        "Euler násobí y v každém kroku číslem 1 − 20·h = {}.",
                        format_significant(factor, 4)
                    ));
                    ui.label(if factor.abs() < 1.0 {
                        "|1 − 20h| < 1: Euler je stabilní."
                    } else {
                        "|1 − 20h| ≥ 1: Euler je nestabilní, chyba se nezmenšuje."
                    });
                }
            });
        });
    }

    fn error_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| self.equation_combo(ui));
        ui.add_space(6.0);

        let equation = self.equation;
        if self.error_cache.as_ref().map(|(eq, _)| *eq) != Some(equation) {
            tracing::debug!(equation = equation.label(), "computing error curves");
            self.error_cache = Some((equation, error_curves(equation)));
        }
        let Some((_, curves)) = &self.error_cache else {
            return;
        };
        let end = equation.end();
        let y_min = curves
            .iter()
            .flat_map(|(_, points)| points.iter().map(|p| p[1]))
            .fold(0.0f64, f64::min)
            .floor()
            - 0.5;
        let y_max = curves
            .iter()
            .flat_map(|(_, points)| points.iter().map(|p| p[1]))
            .fold(f64::NEG_INFINITY, f64::max)
            .min(3.0)
            .ceil()
            + 0.5;
        let x_min = (end / 10f64.powi(MAX_STEPS_EXPONENT)).log10() - 0.2;
        let x_max = end.log10() + 0.2;

        // Odhad řádu ze dvou bodů: 10 a 100 kroků.
        let orders: Vec<(Method, f64)> = Method::ALL
            .iter()
            .map(|&method| {
                let (h1, h2) = (end / 10.0, end / 100.0);
                let order = methods::estimated_order(
                    h1,
                    equation.error(method, 10),
                    h2,
                    equation.error(method, 100),
                );
                (method, order)
            })
            .collect();

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            static_plot("l08_errors", available.x - SIDE_WIDTH - 16.0, available.y)
                .legend(Legend::default().position(Corner::LeftTop))
                .x_axis_formatter(log_label)
                .y_axis_formatter(log_label)
                .x_grid_spacer(uniform_grid_spacer(|_| [0.5, 1.0, 5.0]))
                .y_grid_spacer(uniform_grid_spacer(|_| [1.0, 5.0, 10.0]))
                .x_axis_label("krok h (logaritmicky)")
                .y_axis_label("chyba na konci (logaritmicky)")
                .show(ui, |plot_ui| {
                    plot_ui
                        .set_plot_bounds(PlotBounds::from_min_max([x_min, y_min], [x_max, y_max]));
                    for (method, points) in curves {
                        let color = method_color(*method);
                        plot_ui.line(
                            Line::new(method.label(), points.clone())
                                .color(color)
                                .width(2.0)
                                .allow_band(false),
                        );
                        plot_ui.points(
                            Points::new(method.label(), points.clone())
                                .color(color)
                                .radius(3.0),
                        );
                    }
                    // Hranice přesnosti čísel v počítači (asi 16 platných číslic).
                    plot_ui.line(
                        Line::new(
                            "přesnost počítače ≈ 10⁻¹⁶",
                            vec![[x_min, -16.0], [x_max, -16.0]],
                        )
                        .color(Color32::GRAY)
                        .style(LineStyle::dashed_loose())
                        .width(1.2),
                    );
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new(equation.label()).strong());
                ui.label(format!(
                    "Chyba v čase t = {} pro 1 až 100 000 kroků.",
                    format_number(end, 0)
                ));
                ui.add_space(6.0);
                egui::Grid::new("l08_orders")
                    .num_columns(5)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(RichText::new("metoda").strong());
                        ui.label(RichText::new("10 kroků").strong());
                        ui.label(RichText::new("100 kroků").strong());
                        ui.label(RichText::new("sklon").strong());
                        ui.label(RichText::new("řád").strong());
                        ui.end_row();
                        for (method, order) in &orders {
                            ui.label(RichText::new(method.label()).color(method_color(*method)));
                            ui.label(format_significant(equation.error(*method, 10), 3));
                            ui.label(format_significant(equation.error(*method, 100), 3));
                            ui.label(format_number(*order, 2));
                            ui.label(method.order().to_string());
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                ui.label(
                    "V logaritmickém měřítku je chyba C·hᵖ přímka se sklonem p. \
                     Sklon je řád metody: Euler 1, Heun 2, RK4 4.",
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Pod 10⁻¹⁴ už chybu neurčuje metoda, ale zaokrouhlování: \
                         počítač má jen asi 16 platných číslic.",
                    )
                    .weak(),
                );
            });
        });
    }
}

impl Lesson for MethodsLesson {
    fn id(&self) -> &'static str {
        "l08"
    }

    fn title(&self) -> &'static str {
        "8. Přesnost numerických metod"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Compare, "Porovnání metod");
            ui.selectable_value(&mut self.mode, Mode::ErrorPlot, "Chyba a délka kroku");
        });
        ui.add_space(6.0);
        match self.mode {
            Mode::Compare => self.compare_ui(ui),
            Mode::ErrorPlot => self.error_ui(ui),
        }
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        // Spočítaný graf chyby si necháme, je drahý a nezávisí na scéně.
        let cache = self.error_cache.take();
        *self = Self::default();
        self.error_cache = cache;
        match scene_id {
            "l08-porovnani" => {}
            "l08-chyba-log" => self.mode = Mode::ErrorPlot,
            "l08-nestabilita" => {
                self.equation = TestEquation::FastDecay;
                self.step = 0.125;
            }
            other => bail!("lesson l08 has no scene {other}"),
        }
        Ok(())
    }
}
