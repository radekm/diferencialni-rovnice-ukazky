//! Lekce 7: kmitání. Animace závaží na pružině, graf polohy v čase a fázová rovina (x, v).

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{
    Arrows, Corner, HLine, Legend, Line, LineStyle, PlotBounds, Points, Polygon, VLine,
};

use super::widgets::{number_slider, static_plot};
use super::{Lesson, Scene, format_number, format_significant, nice_spacer};
use crate::math::ode::SystemPoint;
use crate::math::oscillator::{self, Oscillator, Regime};

const SCENES: &[Scene] = &[
    Scene {
        id: "l07-pruzina",
        description: "Závaží 1 kg na pružině 4 N/m bez tlumení",
    },
    Scene {
        id: "l07-tlumeni",
        description: "Slabé tlumení c = 0,4 kg/s: tlumené kmity",
    },
    Scene {
        id: "l07-kriticke",
        description: "Kritické tlumení c = 4 kg/s",
    },
    Scene {
        id: "l07-silne",
        description: "Silné tlumení c = 10 kg/s",
    },
];

const POSITION_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const ENVELOPE_COLOR: Color32 = Color32::from_rgb(255, 127, 14);
const FORCE_COLOR: Color32 = Color32::from_rgb(214, 39, 40);
const SPRING_COLOR: Color32 = Color32::from_rgb(90, 90, 90);
const MASS_FILL: Color32 = Color32::from_rgb(158, 202, 225);
const NOW_COLOR: Color32 = Color32::from_rgb(214, 39, 40);

const SIDE_WIDTH: f32 = 290.0;
/// Délka simulace v sekundách.
const T_END: f64 = 20.0;
/// Počet kroků RK4 (krok 0,005 s).
const STEPS: usize = 4000;
/// Výška pásu s animací v pixelech.
const ANIMATION_HEIGHT: f32 = 170.0;
/// Počet závitů nakreslené pružiny.
const COILS: usize = 12;

pub struct OscillatorLesson {
    oscillator: Oscillator,
    x0: f64,
    v0: f64,
    /// Čas, ve kterém právě stojí animace.
    time: f64,
    playing: bool,
}

impl Default for OscillatorLesson {
    fn default() -> Self {
        Self {
            oscillator: Oscillator {
                mass: 1.0,
                stiffness: 4.0,
                damping: 0.0,
            },
            x0: 0.2,
            v0: 0.0,
            time: 0.0,
            playing: false,
        }
    }
}

/// Body klikaté čáry pružiny od stěny `from` k závaží `to` (ve výšce 0, rozkmit `half_height`).
fn spring_points(from: f64, to: f64, half_height: f64) -> Vec<[f64; 2]> {
    let length = to - from;
    // Krátké rovné kousky na obou koncích, mezi nimi klikatice.
    let lead = 0.08 * length;
    let zig = (length - 2.0 * lead) / (2 * COILS) as f64;
    let mut points = vec![[from, 0.0], [from + lead, 0.0]];
    for i in 0..2 * COILS {
        let x = from + lead + zig * (i as f64 + 0.5);
        let y = if i % 2 == 0 {
            half_height
        } else {
            -half_height
        };
        points.push([x, y]);
    }
    points.push([to - lead, 0.0]);
    points.push([to, 0.0]);
    points
}

impl OscillatorLesson {
    fn controls(&mut self, ui: &mut egui::Ui) {
        let osc = &mut self.oscillator;
        ui.horizontal(|ui| {
            ui.add(
                number_slider(&mut osc.mass, 0.1..=5.0)
                    .step_by(0.1)
                    .text("hmotnost m (kg)")
                    .custom_formatter(|value, _| format_number(value, 1)),
            );
            ui.add_space(8.0);
            ui.add(
                number_slider(&mut osc.stiffness, 0.5..=20.0)
                    .step_by(0.5)
                    .text("tuhost k (N/m)")
                    .custom_formatter(|value, _| format_number(value, 1)),
            );
            ui.add_space(8.0);
            ui.add(
                number_slider(&mut osc.damping, 0.0..=20.0)
                    .step_by(0.1)
                    .text("tlumení c (kg/s)")
                    // Kritické tlumení nebývá násobek 0,1. Posuvník proto smí zaokrouhlit jen
                    // hodnotu, kterou nastaví čtenář, ne tu, kterou nastaví tlačítko.
                    .clamping(egui::SliderClamping::Edits)
                    .custom_formatter(|value, _| format_significant(value, 4)),
            );
            if ui.button("kritické").clicked() {
                osc.damping = osc.critical_damping();
            }
        });
        ui.horizontal(|ui| {
            ui.add(
                number_slider(&mut self.x0, -0.5..=0.5)
                    .step_by(0.01)
                    .text("x(0) (m)")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(8.0);
            ui.add(
                number_slider(&mut self.v0, -2.0..=2.0)
                    .step_by(0.05)
                    .text("v(0) (m/s)")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(8.0);
            let label = if self.playing {
                "⏸ Zastavit"
            } else {
                "▶ Spustit"
            };
            if ui.button(label).clicked() {
                self.playing = !self.playing;
            }
            if ui.button("Od začátku").clicked() {
                self.time = 0.0;
            }
            ui.add(
                number_slider(&mut self.time, 0.0..=T_END)
                    .text("čas t (s)")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
        });
    }

    /// Posune animaci o čas, který uplynul od minulého snímku.
    fn advance(&mut self, ui: &egui::Ui) {
        if !self.playing {
            return;
        }
        let dt = f64::from(ui.input(|input| input.stable_dt)).min(0.1);
        self.time += dt;
        if self.time > T_END {
            self.time = 0.0;
        }
        ui.ctx().request_repaint();
    }
}

impl Lesson for OscillatorLesson {
    fn id(&self) -> &'static str {
        "l07"
    }

    fn title(&self) -> &'static str {
        "7. Kmitání"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        self.controls(ui);
        self.advance(ui);
        ui.add_space(6.0);

        let osc = self.oscillator;
        let start = [self.x0, self.v0];
        let points: Vec<SystemPoint<2>> = osc.simulate(start, T_END, STEPS);
        let index = ((self.time / T_END * STEPS as f64).round() as usize).min(points.len() - 1);
        let (now, [x_now, v_now]) = points[index];

        // Rozsah poloh a rychlostí pro všechny grafy.
        let x_range = points
            .iter()
            .fold(0.0f64, |m, &(_, [x, _])| m.max(x.abs()))
            .max(0.05)
            * 1.15;
        let v_range = points
            .iter()
            .fold(0.0f64, |m, &(_, [_, v])| m.max(v.abs()))
            .max(0.05)
            * 1.15;

        let alpha = osc.decay_rate();
        let regime = osc.regime();
        // Obálka tlumených kmitů ±A·e^(−α t).
        let envelope = osc
            .damped_omega()
            .filter(|_| regime == Regime::Underdamped)
            .map(|w| {
                let amplitude =
                    (self.x0.powi(2) + ((self.v0 + alpha * self.x0) / w).powi(2)).sqrt();
                let upper: Vec<[f64; 2]> = (0..=400)
                    .map(|i| {
                        let t = T_END * f64::from(i) / 400.0;
                        [t, amplitude * (-alpha * t).exp()]
                    })
                    .collect();
                let lower: Vec<[f64; 2]> = upper.iter().map(|&[t, y]| [t, -y]).collect();
                (upper, lower)
            });
        let x_curve: Vec<[f64; 2]> = points.iter().map(|&(t, [x, _])| [t, x]).collect();
        let phase: Vec<[f64; 2]> = points.iter().map(|&(_, [x, v])| [x, v]).collect();

        let available = ui.available_size();
        let left_width = available.x - SIDE_WIDTH - 16.0;
        let lower_height = available.y - ANIMATION_HEIGHT - 8.0;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                // Animace: stěna vlevo, pružina, závaží. Svisle jen kreslíme, osa y se neukazuje.
                let wall = -1.6 * x_range;
                let half_block = 0.12 * x_range;
                static_plot("l07_animation", left_width, ANIMATION_HEIGHT)
                    .show_axes([true, false])
                    .show_grid([false, false])
                    .x_axis_label("poloha x (m)")
                    .show(ui, |plot_ui| {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [wall - 0.1 * x_range, -1.0],
                            [1.3 * x_range, 1.0],
                        ));
                        plot_ui.vline(
                            VLine::new("", 0.0)
                                .color(Color32::GRAY)
                                .style(LineStyle::dashed_loose())
                                .width(1.0),
                        );
                        plot_ui.line(
                            Line::new("", vec![[wall, -0.6], [1.3 * x_range, -0.6]])
                                .color(Color32::DARK_GRAY)
                                .width(1.5),
                        );
                        plot_ui.line(
                            Line::new("", vec![[wall, -0.9], [wall, 0.9]])
                                .color(Color32::DARK_GRAY)
                                .width(5.0)
                                .allow_band(false),
                        );
                        plot_ui.line(
                            Line::new("", spring_points(wall, x_now - half_block, 0.25))
                                .color(SPRING_COLOR)
                                .width(2.0)
                                .allow_band(false),
                        );
                        plot_ui.polygon(
                            Polygon::new(
                                "",
                                vec![
                                    [x_now - half_block, -0.6],
                                    [x_now + half_block, -0.6],
                                    [x_now + half_block, 0.6],
                                    [x_now - half_block, 0.6],
                                ],
                            )
                            .fill_color(MASS_FILL)
                            .stroke(egui::Stroke::new(1.5, POSITION_COLOR)),
                        );
                        // Šipka síly (pružina + tlumení), délka v metrech F/k.
                        let force = -osc.stiffness * x_now - osc.damping * v_now;
                        let arrow = force / osc.stiffness;
                        if arrow.abs() > 0.02 * x_range {
                            // Šipka v egui_plot je tenká, tělo proto kreslíme silnější čarou.
                            plot_ui.line(
                                Line::new("", vec![[x_now, 0.0], [x_now + arrow, 0.0]])
                                    .color(FORCE_COLOR)
                                    .width(3.0),
                            );
                            plot_ui.arrows(
                                Arrows::new("", vec![[x_now, 0.0]], vec![[x_now + arrow, 0.0]])
                                    .color(FORCE_COLOR)
                                    .tip_length(10.0),
                            );
                        }
                    });
                ui.add_space(8.0);
                ui.horizontal_top(|ui| {
                    let time_width = (left_width - 8.0) * 0.6;
                    static_plot("l07_position", time_width, lower_height)
                        .legend(Legend::default().position(Corner::RightTop))
                        .x_grid_spacer(nice_spacer(T_END))
                        .x_axis_label("čas t (s)")
                        .y_axis_label("poloha x (m)")
                        .show(ui, |plot_ui| {
                            plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                                [0.0, -x_range],
                                [T_END, x_range],
                            ));
                            plot_ui.hline(HLine::new("", 0.0).color(Color32::GRAY).width(1.0));
                            if let Some((upper, lower)) = envelope {
                                plot_ui.line(
                                    Line::new("obálka ±A·e^(−αt)", upper)
                                        .color(ENVELOPE_COLOR)
                                        .style(LineStyle::dashed_loose())
                                        .width(1.2),
                                );
                                plot_ui.line(
                                    Line::new("obálka ±A·e^(−αt)", lower)
                                        .id("l07_envelope_lower")
                                        .color(ENVELOPE_COLOR)
                                        .style(LineStyle::dashed_loose())
                                        .width(1.2),
                                );
                            }
                            plot_ui
                                .line(Line::new("x(t)", x_curve).color(POSITION_COLOR).width(2.2));
                            plot_ui.points(
                                Points::new("teď", vec![[now, x_now]])
                                    .color(NOW_COLOR)
                                    .radius(5.0),
                            );
                        });
                    ui.add_space(8.0);
                    static_plot("l07_phase", left_width - 8.0 - time_width, lower_height)
                        .legend(Legend::default().position(Corner::RightTop))
                        // Úzký graf: hrubší krok popisků osy x, aby se vešly.
                        .x_grid_spacer(nice_spacer(4.0 * x_range))
                        .x_axis_label("poloha x (m)")
                        .y_axis_label("rychlost v (m/s)")
                        .show(ui, |plot_ui| {
                            plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                                [-x_range, -v_range],
                                [x_range, v_range],
                            ));
                            plot_ui.hline(HLine::new("", 0.0).color(Color32::GRAY).width(1.0));
                            plot_ui.vline(VLine::new("", 0.0).color(Color32::GRAY).width(1.0));
                            plot_ui.line(
                                Line::new("trajektorie", phase)
                                    .color(POSITION_COLOR)
                                    .width(2.0)
                                    .allow_band(false),
                            );
                            plot_ui.points(
                                Points::new("teď", vec![[x_now, v_now]])
                                    .color(NOW_COLOR)
                                    .radius(5.0),
                            );
                        });
                });
            });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("m·x″ = −k·x − c·x′").strong());
                ui.label("jako soustava: x′ = v, v′ = (−k·x − c·v)/m");
                ui.add_space(6.0);
                egui::Grid::new("l07_numbers")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("ω₀ = √(k/m)");
                        ui.label(format!("{} 1/s", format_significant(osc.omega0(), 4)));
                        ui.end_row();
                        ui.label("perioda bez tlumení");
                        ui.label(format!("{} s", format_number(osc.period(), 3)));
                        ui.end_row();
                        ui.label("kritické tlumení 2√(km)");
                        ui.label(format!("{} kg/s", format_number(osc.critical_damping(), 2)));
                        ui.end_row();
                        ui.label("útlum α = c/(2m)");
                        ui.label(format!("{} 1/s", format_significant(alpha, 4)));
                        ui.end_row();
                        if let (Regime::Underdamped, Some(w)) = (regime, osc.damped_omega()) {
                            ui.label("perioda tlumených kmitů");
                            ui.label(format!(
                                "{} s",
                                format_number(2.0 * std::f64::consts::PI / w, 3)
                            ));
                            ui.end_row();
                        }
                        ui.label("ustálení na 1 % x(0)");
                        let settle = oscillator::settling_time(
                            osc,
                            start,
                            0.01 * self.x0.abs(),
                            60.0,
                            60_000,
                        );
                        ui.label(match settle {
                            Some(t) if self.x0 != 0.0 => format!("{} s", format_number(t, 2)),
                            _ => "—".to_owned(),
                        });
                        ui.end_row();
                        ui.label("x teď (numericky)");
                        ui.label(format!("{} m", format_number(x_now, 4)));
                        ui.end_row();
                        ui.label("x teď (vzorec)");
                        ui.label(format!(
                            "{} m",
                            format_number(osc.exact_position(start, now), 4)
                        ));
                        ui.end_row();
                        ui.label("energie na začátku");
                        ui.label(format!("{} J", format_significant(osc.energy(start), 4)));
                        ui.end_row();
                        ui.label("energie teď");
                        ui.label(format!(
                            "{} J",
                            format_significant(osc.energy([x_now, v_now]), 4)
                        ));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(RichText::new(regime.label()).strong());
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Červená šipka u závaží je síla pružiny a tlumení. \
                         Míří vždy k rovnováze nebo proti pohybu.",
                    )
                    .weak(),
                );
            });
        });
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        match scene_id {
            "l07-pruzina" => self.time = 0.6,
            "l07-tlumeni" => {
                self.oscillator.damping = 0.4;
                self.time = 2.0;
            }
            "l07-kriticke" => {
                self.oscillator.damping = 4.0;
                self.time = 0.5;
            }
            "l07-silne" => {
                self.oscillator.damping = 10.0;
                self.time = 2.0;
            }
            other => bail!("lesson l07 has no scene {other}"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tlačítko „kritické“ nastaví přesnou hodnotu a posuvník ji nesmí zaokrouhlit.
    #[test]
    fn critical_damping_survives_slider() {
        for (mass, stiffness) in [(1.0, 4.0), (2.0, 4.0), (1.0, 3.0), (0.5, 10.0)] {
            let mut lesson = OscillatorLesson::default();
            lesson.oscillator.mass = mass;
            lesson.oscillator.stiffness = stiffness;
            lesson.oscillator.damping = lesson.oscillator.critical_damping();
            super::super::widgets::testing::render(&mut lesson);
            assert_eq!(lesson.oscillator.regime(), Regime::Critical);
        }
    }
}
