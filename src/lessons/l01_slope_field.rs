//! Lekce 1: směrové pole. Kliknutím do grafu se zadá počáteční podmínka a nakreslí se řešení.

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{Line, Plot, PlotBounds, Points};

use super::{Lesson, Scene, axis_label, format_number, format_significant};
use crate::math::ode;
use crate::math::slope_field::FieldEquation;

const SCENES: &[Scene] = &[
    Scene {
        id: "l01-smerove-pole",
        description: "Směrové pole rovnice dy/dt = 0,5·y bez řešení",
    },
    Scene {
        id: "l01-reseni-rustu",
        description: "dy/dt = 0,5·y s několika řešeními",
    },
    Scene {
        id: "l01-t-minus-y",
        description: "dy/dt = t − y s několika řešeními",
    },
    Scene {
        id: "l01-logisticka",
        description: "dy/dt = y(1 − y) s několika řešeními",
    },
];

/// Jaké rovnice jde vybrat (rovnice růstu s výchozím k; k se pak mění posuvníkem).
const EQUATIONS: [FieldEquation; 4] = [
    FieldEquation::Growth { k: 0.5 },
    FieldEquation::TMinusY,
    FieldEquation::Logistic,
    FieldEquation::Time,
];

const FIELD_COLOR: Color32 = Color32::from_rgb(140, 140, 140);
const SOLUTION_COLORS: [Color32; 6] = [
    Color32::from_rgb(31, 119, 180),
    Color32::from_rgb(214, 39, 40),
    Color32::from_rgb(44, 160, 44),
    Color32::from_rgb(148, 103, 189),
    Color32::from_rgb(255, 127, 14),
    Color32::from_rgb(23, 190, 207),
];

/// Počet úseček směrového pole ve vodorovném a svislém směru.
const FIELD_COLUMNS: usize = 25;
const FIELD_ROWS: usize = 19;
/// Délka úsečky směrového pole v pixelech.
const SEGMENT_PIXELS: f64 = 18.0;
/// Počet kroků řešiče na každou stranu od počátečního bodu.
const SOLVER_STEPS: usize = 800;

pub struct SlopeField {
    equation: FieldEquation,
    /// Parametr k pro rovnici růstu (pamatujeme si ho i při přepnutí na jinou rovnici).
    k: f64,
    /// Počáteční podmínky (t₀, y₀) nakreslených řešení.
    initial_points: Vec<[f64; 2]>,
}

impl Default for SlopeField {
    fn default() -> Self {
        Self {
            equation: FieldEquation::Growth { k: 0.5 },
            k: 0.5,
            initial_points: Vec::new(),
        }
    }
}

impl SlopeField {
    fn current_equation(&self) -> FieldEquation {
        match self.equation {
            FieldEquation::Growth { .. } => FieldEquation::Growth { k: self.k },
            other => other,
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Rovnice:");
            let before = self.equation;
            egui::ComboBox::from_id_salt("l01_equation")
                .selected_text(self.equation.label())
                .width(160.0)
                .show_ui(ui, |ui| {
                    for equation in EQUATIONS {
                        let selected = std::mem::discriminant(&self.equation)
                            == std::mem::discriminant(&equation);
                        if ui.selectable_label(selected, equation.label()).clicked() {
                            self.equation = equation;
                        }
                    }
                });
            if std::mem::discriminant(&before) != std::mem::discriminant(&self.equation) {
                // Jiná rovnice má jiný výřez, stará řešení by nedávala smysl.
                self.initial_points.clear();
                tracing::debug!(equation = self.equation.label(), "equation changed");
            }
            if matches!(self.equation, FieldEquation::Growth { .. }) {
                ui.add_space(16.0);
                ui.add(
                    egui::Slider::new(&mut self.k, -1.0..=1.0)
                        .step_by(0.05)
                        .text("k")
                        .custom_formatter(|value, _| format_number(value, 2)),
                );
            }
            ui.add_space(16.0);
            if ui.button("Smazat řešení").clicked() {
                self.initial_points.clear();
            }
        });
    }

    fn plot(&mut self, ui: &mut egui::Ui) {
        let equation = self.current_equation();
        let window = equation.window();
        let bounds =
            PlotBounds::from_min_max([window.t_min, window.y_min], [window.t_max, window.y_max]);
        let solutions: Vec<Vec<[f64; 2]>> = self
            .initial_points
            .iter()
            .map(|&[t0, y0]| solution_through(equation, t0, y0))
            .collect();
        let initial_points = self.initial_points.clone();

        // Pod grafem musí zbýt místo na řádek se sklonem v místě myši.
        let plot_height = (ui.available_height() - 28.0).max(200.0);
        let response = Plot::new("l01_plot")
            .height(plot_height)
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .allow_boxed_zoom(false)
            .allow_double_click_reset(false)
            .x_axis_label("t")
            .y_axis_label("y")
            .x_axis_formatter(axis_label)
            .y_axis_formatter(axis_label)
            .show(ui, |plot_ui| {
                plot_ui.set_plot_bounds(bounds);

                // Měřítko v pixelech na jednotku, aby všechny úsečky měly stejnou délku
                // na obrazovce bez ohledu na sklon.
                let frame = plot_ui.transform().frame();
                let px_per_t = f64::from(frame.width()) / (window.t_max - window.t_min);
                let px_per_y = f64::from(frame.height()) / (window.y_max - window.y_min);

                for i in 0..FIELD_COLUMNS {
                    for j in 0..FIELD_ROWS {
                        let t = window.t_min
                            + (window.t_max - window.t_min) * (i as f64 + 0.5)
                                / FIELD_COLUMNS as f64;
                        let y = window.y_min
                            + (window.y_max - window.y_min) * (j as f64 + 0.5) / FIELD_ROWS as f64;
                        let slope = equation.slope(t, y);
                        // Směr (1, sklon) převedený na pixely a znormovaný na délku úsečky.
                        let (dx_px, dy_px) = (px_per_t, slope * px_per_y);
                        let norm = (dx_px * dx_px + dy_px * dy_px).sqrt();
                        let half_t = 0.5 * SEGMENT_PIXELS * dx_px / norm / px_per_t;
                        let half_y = 0.5 * SEGMENT_PIXELS * dy_px / norm / px_per_y;
                        plot_ui.line(
                            Line::new(
                                "pole",
                                vec![[t - half_t, y - half_y], [t + half_t, y + half_y]],
                            )
                            .color(FIELD_COLOR)
                            .width(1.5),
                        );
                    }
                }

                for (index, points) in solutions.into_iter().enumerate() {
                    plot_ui.line(
                        Line::new(format!("řešení {}", index + 1), points)
                            .color(SOLUTION_COLORS[index % SOLUTION_COLORS.len()])
                            .width(2.5),
                    );
                }
                if !initial_points.is_empty() {
                    plot_ui.points(
                        Points::new("počáteční podmínky", initial_points)
                            .color(Color32::BLACK)
                            .radius(4.5),
                    );
                }

                plot_ui.pointer_coordinate()
            });

        // Kliknutí přidá počáteční podmínku.
        if response.response.clicked()
            && let Some(point) = response.inner
        {
            tracing::debug!(t0 = point.x, y0 = point.y, "initial condition added");
            self.initial_points.push([point.x, point.y]);
        }

        // Pod grafem: sklon v místě myši.
        ui.horizontal(|ui| match response.inner {
            Some(point) => {
                ui.label(format!(
                    "Myš: t = {}, y = {}, sklon dy/dt = {}",
                    format_number(point.x, 2),
                    format_number(point.y, 2),
                    format_significant(equation.slope(point.x, point.y), 3),
                ));
            }
            None => {
                ui.label(RichText::new("Najeď myší do grafu a uvidíš sklon v daném bodě.").weak());
            }
        });
    }
}

/// Řešení procházející bodem (t0, y0), spočítané dopředu i dozadu v čase přes celý výřez.
fn solution_through(equation: FieldEquation, t0: f64, y0: f64) -> Vec<[f64; 2]> {
    let window = equation.window();
    // Řešení, která utečou daleko z výřezu, dál nepočítáme.
    let y_limit = 10.0 * window.y_max.abs().max(window.y_min.abs());
    let f = |t: f64, y: f64| equation.slope(t, y);
    let mut backward = ode::solve(f, t0, y0, window.t_min, SOLVER_STEPS, y_limit);
    let forward = ode::solve(f, t0, y0, window.t_max, SOLVER_STEPS, y_limit);
    backward.reverse();
    // Počáteční bod je v obou polovinách, podruhé ho vynecháme.
    backward.extend(forward.into_iter().skip(1));
    backward
}

impl Lesson for SlopeField {
    fn id(&self) -> &'static str {
        "l01"
    }

    fn title(&self) -> &'static str {
        "1. Směrové pole"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.label(
            "Každá úsečka ukazuje sklon, který rovnice předepisuje v daném bodě. \
             Klikni do grafu: z bodu, kam klikneš, vyjde řešení, které se směrovým polem řídí.",
        );
        ui.add_space(6.0);
        self.controls(ui);
        ui.add_space(6.0);
        self.plot(ui);
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        let at_zero = |values: &[f64]| values.iter().map(|&y| [0.0, y]).collect::<Vec<_>>();
        match scene_id {
            "l01-smerove-pole" => {}
            "l01-reseni-rustu" => self.initial_points = at_zero(&[-1.0, 0.0, 0.5, 1.0, 2.0]),
            "l01-t-minus-y" => {
                self.equation = FieldEquation::TMinusY;
                self.initial_points = at_zero(&[-2.0, -1.0, 0.5, 2.0, 4.0]);
            }
            "l01-logisticka" => {
                self.equation = FieldEquation::Logistic;
                self.initial_points = at_zero(&[-0.05, 0.1, 0.5, 1.0, 1.4]);
            }
            other => bail!("lesson l01 has no scene {other}"),
        }
        Ok(())
    }
}
