//! Lekce 6: šíření nemoci (model SIR). Křivky S, I, R v čase, trajektorie ve fázové rovině
//! (s, i), reprodukční číslo, vrchol epidemie a očkování.

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{Corner, HLine, Legend, Line, LineStyle, Plot, PlotBounds, Points, VLine};

use super::{Lesson, Scene, axis_label, format_number, nice_spacer};
use crate::math::sir::{self, Sir, SirState};

const SCENES: &[Scene] = &[
    Scene {
        id: "l06-epidemie",
        description: "Epidemie s β = 0,3 a γ = 0,1 (R₀ = 3) bez opatření",
    },
    Scene {
        id: "l06-zplosteni",
        description: "Zploštění křivky: méně kontaktů, β = 0,2 (R₀ = 2)",
    },
    Scene {
        id: "l06-ockovani-50",
        description: "R₀ = 3 a polovina populace očkovaná",
    },
    Scene {
        id: "l06-ockovani-70",
        description: "R₀ = 3 a 70 % populace očkované: epidemie se nerozjede",
    },
];

const S_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const I_COLOR: Color32 = Color32::from_rgb(214, 39, 40);
const R_COLOR: Color32 = Color32::from_rgb(44, 160, 44);
const THRESHOLD_COLOR: Color32 = Color32::from_rgb(120, 120, 120);

const SIDE_WIDTH: f32 = 290.0;
/// Počet kroků RK4 na jeden den.
const STEPS_PER_DAY: f64 = 100.0;

pub struct SirLesson {
    beta: f64,
    gamma: f64,
    /// Očkovaní v procentech populace.
    vaccinated_percent: f64,
    /// Nakažení na začátku v procentech populace.
    infected_percent: f64,
    days: f64,
}

impl Default for SirLesson {
    fn default() -> Self {
        Self {
            beta: 0.3,
            gamma: 0.1,
            vaccinated_percent: 0.0,
            infected_percent: 0.1,
            days: 200.0,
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
        .x_axis_formatter(axis_label)
        .y_axis_formatter(axis_label)
}

impl SirLesson {
    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.beta, 0.05..=1.0)
                    .step_by(0.01)
                    .text("β (za den)")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(12.0);
            ui.add(
                egui::Slider::new(&mut self.gamma, 0.02..=0.5)
                    .step_by(0.01)
                    .text("γ (za den)")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(12.0);
            ui.add(
                egui::Slider::new(&mut self.days, 50.0..=400.0)
                    .step_by(10.0)
                    .text("dní")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.vaccinated_percent, 0.0..=95.0)
                    .step_by(1.0)
                    .text("očkovaní %")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
            ui.add_space(12.0);
            ui.add(
                egui::Slider::new(&mut self.infected_percent, 0.01..=5.0)
                    .logarithmic(true)
                    .text("nakažení na začátku %")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
        });
    }
}

impl Lesson for SirLesson {
    fn id(&self) -> &'static str {
        "l06"
    }

    fn title(&self) -> &'static str {
        "6. Šíření nemoci (SIR)"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        self.controls(ui);
        ui.add_space(6.0);

        let model = Sir {
            beta: self.beta,
            gamma: self.gamma,
        };
        let start = SirState::with_vaccination(
            self.vaccinated_percent / 100.0,
            self.infected_percent / 100.0,
        );
        let days = self.days;
        let steps = (days * STEPS_PER_DAY) as usize;
        let points = model.simulate(start, days, steps);
        let percent = |index: usize| -> Vec<[f64; 2]> {
            points
                .iter()
                .map(|&(t, state)| [t, 100.0 * state[index]])
                .collect()
        };
        let (s_curve, i_curve, r_curve) = (percent(0), percent(1), percent(2));
        let phase: Vec<[f64; 2]> = points
            .iter()
            .map(|&(_, [s, i, _])| [100.0 * s, 100.0 * i])
            .collect();
        let peak = model.peak(start, days, steps);
        let r0 = model.r0();
        let effective = r0 * start.s;
        let threshold = 100.0 / r0;
        let i_max = phase.iter().fold(0.0f64, |m, p| m.max(p[1]));
        let phase_top = (1.15 * i_max).max(1.0);
        let spreads = effective > 1.0;

        let available = ui.available_size();
        let phase_width = (available.x - SIDE_WIDTH - 32.0) * 0.4;
        let time_width = available.x - SIDE_WIDTH - 32.0 - phase_width;
        ui.horizontal_top(|ui| {
            static_plot("l06_time", time_width, available.y)
                .legend(Legend::default().position(Corner::RightTop))
                .x_grid_spacer(nice_spacer(days))
                .x_axis_label("čas (dny)")
                .y_axis_label("% populace")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([0.0, 0.0], [days, 105.0]));
                    if threshold < 100.0 {
                        plot_ui.hline(
                            HLine::new("práh s = 1/R₀", threshold)
                                .color(THRESHOLD_COLOR)
                                .style(LineStyle::dashed_loose())
                                .width(1.2),
                        );
                    }
                    plot_ui.line(Line::new("S: vnímaví", s_curve).color(S_COLOR).width(2.2));
                    plot_ui.line(Line::new("I: infekční", i_curve).color(I_COLOR).width(2.5));
                    plot_ui.line(
                        Line::new("R: uzdravení a imunní", r_curve)
                            .color(R_COLOR)
                            .width(2.2),
                    );
                    if spreads {
                        plot_ui.line(
                            Line::new(
                                "",
                                vec![[peak.day, 0.0], [peak.day, 100.0 * peak.infectious]],
                            )
                            .color(I_COLOR)
                            .style(LineStyle::dotted_loose())
                            .width(1.0),
                        );
                        plot_ui.points(
                            Points::new(
                                "vrchol epidemie",
                                vec![[peak.day, 100.0 * peak.infectious]],
                            )
                            .color(I_COLOR)
                            .radius(5.0),
                        );
                    }
                });
            ui.add_space(8.0);
            // Graf je úzký: hlavní krok osy s je 50 %, aby se popisky vešly.
            static_plot("l06_phase", phase_width, available.y)
                .legend(Legend::default().position(Corner::RightTop))
                .x_grid_spacer(nice_spacer(250.0))
                .x_axis_label("s: vnímaví (%)")
                .y_axis_label("i: infekční (%)")
                .show(ui, |plot_ui| {
                    plot_ui
                        .set_plot_bounds(PlotBounds::from_min_max([0.0, 0.0], [100.0, phase_top]));
                    if threshold < 100.0 {
                        plot_ui.vline(
                            VLine::new("práh s = 1/R₀", threshold)
                                .color(THRESHOLD_COLOR)
                                .style(LineStyle::dashed_loose())
                                .width(1.2),
                        );
                    }
                    plot_ui.line(Line::new("trajektorie", phase).color(I_COLOR).width(2.2));
                    plot_ui.points(
                        Points::new("začátek", vec![[100.0 * start.s, 100.0 * start.i]])
                            .color(Color32::BLACK)
                            .radius(4.0),
                    );
                });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Model SIR").strong());
                ui.label("ds/dt = −β·s·i");
                ui.label("di/dt = β·s·i − γ·i");
                ui.label("dr/dt = γ·i");
                ui.add_space(6.0);
                egui::Grid::new("l06_numbers")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("doba nemoci 1/γ");
                        ui.label(format!("{} dne", format_number(1.0 / model.gamma, 1)));
                        ui.end_row();
                        ui.label("R₀ = β/γ");
                        ui.label(format_number(r0, 2));
                        ui.end_row();
                        ui.label("R₀·s₀ na začátku");
                        ui.label(format_number(effective, 2));
                        ui.end_row();
                        ui.label("kolektivní imunita");
                        ui.label(format!(
                            "{} %",
                            format_number(100.0 * sir::herd_immunity_threshold(r0), 1)
                        ));
                        ui.end_row();
                        if spreads {
                            ui.label("zdvojení na začátku");
                            ui.label(format!(
                                "{} dne",
                                format_number(2f64.ln() / (model.beta * start.s - model.gamma), 2)
                            ));
                            ui.end_row();
                            ui.label("vrchol: den");
                            ui.label(format_number(peak.day, 1));
                            ui.end_row();
                            ui.label("vrchol: infekční");
                            ui.label(format!("{} %", format_number(100.0 * peak.infectious, 2)));
                            ui.end_row();
                            ui.label("vrchol podle vzorce");
                            ui.label(format!(
                                "{} %",
                                format_number(100.0 * model.peak_infectious(start), 2)
                            ));
                            ui.end_row();
                        }
                        ui.label("nemoc prodělá");
                        ui.label(format!(
                            "{} % populace",
                            format_number(100.0 * model.ever_infected(start), 1)
                        ));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                if spreads {
                    ui.label(
                        "R₀·s₀ > 1: každý nemocný nakazí víc než jednoho, epidemie se rozjede. \
                         Vrchol nastane, když podíl vnímavých klesne na 1/R₀.",
                    );
                    if peak.day >= days - 1.0 {
                        ui.label(
                            RichText::new("Vrchol je až na konci grafu: prodluž počet dní.")
                                .color(I_COLOR),
                        );
                    }
                } else {
                    ui.label(
                        "R₀·s₀ ≤ 1: každý nemocný nakazí v průměru nejvýš jednoho dalšího. \
                         Infekčních od začátku ubývá, epidemie se nerozjede.",
                    );
                }
            });
        });
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        match scene_id {
            "l06-epidemie" => {}
            "l06-zplosteni" => self.beta = 0.2,
            "l06-ockovani-50" => self.vaccinated_percent = 50.0,
            "l06-ockovani-70" => self.vaccinated_percent = 70.0,
            other => bail!("lesson l06 has no scene {other}"),
        }
        Ok(())
    }
}
