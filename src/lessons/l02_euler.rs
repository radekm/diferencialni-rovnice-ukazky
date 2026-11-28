//! Lekce 2: Eulerova metoda a integrál jako součet obdélníčků.

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{Bar, BarChart, Legend, Line, Plot, Points};

use super::{Lesson, Scene, axis_label, format_number, format_significant};
use crate::math::euler::{self, step_count};
use crate::math::integral::{self, Integrand};
use crate::math::ode;
use crate::math::slope_field::FieldEquation;

const SCENES: &[Scene] = &[
    Scene {
        id: "l02-euler-krok-05",
        description: "Eulerova metoda pro dy/dt = y s krokem 0,5",
    },
    Scene {
        id: "l02-euler-krok-01",
        description: "Eulerova metoda pro dy/dt = y s krokem 0,1",
    },
    Scene {
        id: "l02-euler-t-minus-y",
        description: "Eulerova metoda pro dy/dt = t − y, y(0) = 2, krok 0,5",
    },
    Scene {
        id: "l02-integral-10",
        description: "Integrál t² od 0 do 1 jako součet 10 obdélníčků",
    },
    Scene {
        id: "l02-integral-100",
        description: "Integrál t² od 0 do 1 jako součet 100 obdélníčků",
    },
];

const EXACT_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const EULER_COLOR: Color32 = Color32::from_rgb(214, 39, 40);
const BAR_FILL: Color32 = Color32::from_rgb(158, 202, 225);
const BAR_STROKE: Color32 = Color32::from_rgb(49, 130, 189);

/// Šířka panelu s čísly vpravo od grafu.
const SIDE_WIDTH: f32 = 330.0;
/// Kolik kroků Eulerovy metody vypsat v tabulce.
const TABLE_ROWS: usize = 12;

/// Rovnice, které jde v režimu Eulerovy metody vybrat.
const EQUATIONS: [FieldEquation; 3] = [
    FieldEquation::Growth { k: 1.0 },
    FieldEquation::TMinusY,
    FieldEquation::Logistic,
];

fn equation_label(equation: FieldEquation) -> &'static str {
    match equation {
        // V této lekci má rovnice růstu vždy k = 1.
        FieldEquation::Growth { .. } => "dy/dt = y",
        other => other.label(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Euler,
    Integral,
}

pub struct EulerLesson {
    mode: Mode,
    // Režim Eulerovy metody.
    equation: FieldEquation,
    y0: f64,
    t_end: f64,
    step: f64,
    // Režim integrálu.
    integrand: Integrand,
    a: f64,
    b: f64,
    rectangles: usize,
}

impl Default for EulerLesson {
    fn default() -> Self {
        Self {
            mode: Mode::Euler,
            equation: FieldEquation::Growth { k: 1.0 },
            y0: 1.0,
            t_end: 1.0,
            step: 0.5,
            integrand: Integrand::Square,
            a: 0.0,
            b: 1.0,
            rectangles: 10,
        }
    }
}

impl EulerLesson {
    fn euler_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Rovnice:");
            egui::ComboBox::from_id_salt("l02_equation")
                .selected_text(equation_label(self.equation))
                .width(150.0)
                .show_ui(ui, |ui| {
                    for equation in EQUATIONS {
                        ui.selectable_value(&mut self.equation, equation, equation_label(equation));
                    }
                });
            ui.add_space(12.0);
            ui.add(
                egui::Slider::new(&mut self.y0, -2.0..=3.0)
                    .step_by(0.1)
                    .text("y(0)")
                    .custom_formatter(|value, _| format_number(value, 1)),
            );
            ui.add_space(12.0);
            ui.add(
                egui::Slider::new(&mut self.t_end, 0.5..=5.0)
                    .step_by(0.5)
                    .text("do času t")
                    .custom_formatter(|value, _| format_number(value, 1)),
            );
            ui.add_space(12.0);
            ui.add(
                egui::Slider::new(&mut self.step, 0.01..=1.0)
                    .logarithmic(true)
                    .text("krok Δt")
                    .custom_formatter(|value, _| format_significant(value, 2)),
            );
        });
        ui.add_space(6.0);

        let equation = self.equation;
        let f = move |t: f64, y: f64| equation.slope(t, y);
        let euler_points = euler::euler(f, 0.0, self.y0, self.t_end, self.step);
        // „Přesné“ řešení: Runge–Kutta s velmi malým krokem.
        let exact_points = ode::solve(f, 0.0, self.y0, self.t_end, 2000, 1e12);
        let exact_end = exact_points.last().map_or(f64::NAN, |p| p[1]);
        let euler_end = euler_points.last().map_or(f64::NAN, |p| p[1]);
        let actual_step = self.t_end / step_count(0.0, self.t_end, self.step) as f64;

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            Plot::new("l02_euler_plot")
                .width((available.x - SIDE_WIDTH - 16.0).max(200.0))
                .height(available.y.max(200.0))
                .legend(Legend::default())
                .allow_drag(false)
                .allow_zoom(false)
                .allow_scroll(false)
                .allow_boxed_zoom(false)
                .x_axis_label("t")
                .y_axis_label("y")
                .x_axis_formatter(axis_label)
                .y_axis_formatter(axis_label)
                .show(ui, |plot_ui| {
                    plot_ui.line(
                        Line::new("přesné řešení", exact_points)
                            .color(EXACT_COLOR)
                            .width(2.5),
                    );
                    plot_ui.line(
                        Line::new("Eulerova metoda", euler_points.clone())
                            .color(EULER_COLOR)
                            .width(2.0),
                    );
                    plot_ui.points(
                        Points::new("Eulerova metoda", euler_points.clone())
                            .color(EULER_COLOR)
                            .radius(4.0),
                    );
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Kroky Eulerovy metody").strong());
                ui.label(format!(
                    "yₙ₊₁ = yₙ + f(tₙ, yₙ)·Δt, Δt = {}",
                    format_significant(actual_step, 3)
                ));
                ui.add_space(4.0);
                egui::Grid::new("l02_steps")
                    .num_columns(4)
                    .spacing([14.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        for header in ["n", "tₙ", "yₙ", "sklon f(tₙ, yₙ)"] {
                            ui.label(RichText::new(header).strong());
                        }
                        ui.end_row();
                        let shown = euler_points.len().min(TABLE_ROWS);
                        for (n, &[t, y]) in euler_points.iter().enumerate().take(shown) {
                            ui.label(n.to_string());
                            ui.label(format_significant(t, 3));
                            ui.label(format_significant(y, 5));
                            ui.label(format_significant(f(t, y), 4));
                            ui.end_row();
                        }
                        if euler_points.len() > shown {
                            ui.label("…");
                            ui.end_row();
                        }
                    });
                ui.add_space(10.0);
                egui::Grid::new("l02_euler_summary")
                    .num_columns(2)
                    .spacing([14.0, 4.0])
                    .show(ui, |ui| {
                        let t_end = format_number(self.t_end, 1);
                        ui.label(RichText::new(format!("Euler: y({t_end})")).color(EULER_COLOR));
                        ui.label(format_significant(euler_end, 6));
                        ui.end_row();
                        ui.label(RichText::new(format!("přesně: y({t_end})")).color(EXACT_COLOR));
                        ui.label(format_significant(exact_end, 6));
                        ui.end_row();
                        ui.label("chyba");
                        ui.label(format_significant(exact_end - euler_end, 4));
                        ui.end_row();
                    });
            });
        });
    }

    fn integral_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Funkce:");
            egui::ComboBox::from_id_salt("l02_integrand")
                .selected_text(self.integrand.label())
                .show_ui(ui, |ui| {
                    for integrand in Integrand::ALL {
                        ui.selectable_value(&mut self.integrand, integrand, integrand.label());
                    }
                });
            ui.add_space(12.0);
            for (value, name) in [(&mut self.a, "od a"), (&mut self.b, "do b")] {
                ui.add(
                    egui::Slider::new(value, -3.0..=3.0)
                        .step_by(0.1)
                        .text(name)
                        .custom_formatter(|value, _| format_number(value, 1)),
                );
                ui.add_space(12.0);
            }
            ui.add(
                egui::Slider::new(&mut self.rectangles, 1..=200)
                    .logarithmic(true)
                    .text("počet obdélníčků n"),
            );
        });
        ui.add_space(6.0);

        let integrand = self.integrand;
        let (a, b, n) = (self.a, self.b, self.rectangles);
        let width = (b - a) / n as f64;
        let bars: Vec<Bar> = integral::left_points(a, b, n)
            .map(|t| {
                Bar::new(t + width / 2.0, integrand.value(t))
                    .width(width.abs())
                    .fill(BAR_FILL)
                    .stroke(egui::Stroke::new(1.0, BAR_STROKE))
            })
            .collect();
        let sum = integral::left_sum(|t| integrand.value(t), a, b, n);
        let exact = integrand.exact_integral(a, b);
        // Graf funkce kreslíme i kousek za meze integrálu.
        let (lo, hi) = (a.min(b) - 0.5, a.max(b) + 0.5);
        let curve: Vec<[f64; 2]> = (0..=300)
            .map(|i| {
                let t = lo + (hi - lo) * f64::from(i) / 300.0;
                [t, integrand.value(t)]
            })
            .collect();

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            Plot::new("l02_integral_plot")
                .width((available.x - SIDE_WIDTH - 16.0).max(200.0))
                .height(available.y.max(200.0))
                .allow_drag(false)
                .allow_zoom(false)
                .allow_scroll(false)
                .allow_boxed_zoom(false)
                .include_y(0.0)
                .x_axis_label("t")
                .x_axis_formatter(axis_label)
                .y_axis_formatter(axis_label)
                .show(ui, |plot_ui| {
                    plot_ui.bar_chart(BarChart::new("obdélníčky", bars).allow_hover(false));
                    plot_ui.line(
                        Line::new(integrand.label(), curve)
                            .color(EXACT_COLOR)
                            .width(2.5),
                    );
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Integrál jako součet").strong());
                ui.label(
                    "Každý obdélníček má šířku Δt a výšku f(t) na svém levém kraji, \
                     takže jeho plocha je f(t)·Δt. Pod osou t se plocha počítá záporně.",
                );
                ui.add_space(8.0);
                egui::Grid::new("l02_integral_numbers")
                    .num_columns(2)
                    .spacing([14.0, 6.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("šířka obdélníčku Δt");
                        ui.label(format_significant(width, 4));
                        ui.end_row();
                        ui.label("součet obdélníčků");
                        ui.label(format_significant(sum, 6));
                        ui.end_row();
                        ui.label("přesně F(b) − F(a)");
                        ui.label(format_significant(exact, 6));
                        ui.end_row();
                        ui.label("rozdíl");
                        ui.label(format_significant(exact - sum, 4));
                        ui.end_row();
                    });
            });
        });
    }
}

impl Lesson for EulerLesson {
    fn id(&self) -> &'static str {
        "l02"
    }

    fn title(&self) -> &'static str {
        "2. Eulerova metoda a integrál"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Euler, "Eulerova metoda");
            ui.selectable_value(&mut self.mode, Mode::Integral, "Integrál jako součet");
        });
        ui.add_space(6.0);
        match self.mode {
            Mode::Euler => self.euler_ui(ui),
            Mode::Integral => self.integral_ui(ui),
        }
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        match scene_id {
            "l02-euler-krok-05" => {}
            "l02-euler-krok-01" => self.step = 0.1,
            "l02-euler-t-minus-y" => {
                self.equation = FieldEquation::TMinusY;
                self.y0 = 2.0;
            }
            "l02-integral-10" => self.mode = Mode::Integral,
            "l02-integral-100" => {
                self.mode = Mode::Integral;
                self.rectangles = 100;
            }
            other => bail!("lesson l02 has no scene {other}"),
        }
        Ok(())
    }
}
