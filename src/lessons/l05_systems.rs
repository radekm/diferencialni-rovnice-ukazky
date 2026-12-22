//! Lekce 5: soustavy rovnic. Fázový portrét s klikáním (kroužení, spirála, sedlo,
//! dravec–kořist) a podrobný režim modelu dravec–kořist s rybolovem.

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{Arrows, Corner, HLine, Legend, Line, LineStyle, PlotBounds, Points};

use super::widgets::{number_slider, static_plot};
use super::{Lesson, Scene, format_number, format_significant, nice_spacer};
use crate::math::euler;
use crate::math::ode::{self, SystemPoint};
use crate::math::systems::{self, LotkaVolterra, NoCycle, PlaneSystem};

const SCENES: &[Scene] = &[
    Scene {
        id: "l05-krouzeni",
        description: "Kroužení x′ = −y, y′ = x: trajektorie jsou kružnice",
    },
    Scene {
        id: "l05-krouzeni-euler",
        description: "Kroužení počítané Eulerovou metodou s krokem 0,1: spirála ven",
    },
    Scene {
        id: "l05-spirala",
        description: "Spirála x′ = −0,2x − y, y′ = x − 0,2y: stabilní rovnováha",
    },
    Scene {
        id: "l05-sedlo",
        description: "Sedlo x′ = x, y′ = −y: nestabilní rovnováha",
    },
    Scene {
        id: "l05-portret-dravec-korist",
        description: "Fázový portrét modelu dravec–kořist: uzavřené smyčky",
    },
    Scene {
        id: "l05-dravec-korist",
        description: "Zajíci a rysi: časový průběh a trajektorie z (40, 10)",
    },
    Scene {
        id: "l05-rybolov",
        description: "Dravec–kořist s rybolovem ε = 0,2: průměry se posunou",
    },
];

const FIELD_COLOR: Color32 = Color32::from_rgb(150, 150, 150);
const X_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const Y_COLOR: Color32 = Color32::from_rgb(214, 39, 40);
const EQUILIBRIUM_COLOR: Color32 = Color32::from_rgb(44, 160, 44);
const GHOST_COLOR: Color32 = Color32::from_rgb(180, 180, 180);
const TRAJECTORY_COLORS: [Color32; 6] = [
    Color32::from_rgb(31, 119, 180),
    Color32::from_rgb(255, 127, 14),
    Color32::from_rgb(148, 103, 189),
    Color32::from_rgb(140, 86, 75),
    Color32::from_rgb(227, 119, 194),
    Color32::from_rgb(23, 190, 207),
];

const SIDE_WIDTH: f32 = 270.0;
/// Počet šipek pole rychlostí v každém směru.
const FIELD_CELLS: usize = 17;
/// Délka šipky pole rychlostí v pixelech.
const ARROW_PIXELS: f64 = 20.0;
/// Počet kroků RK4 pro jednu trajektorii.
const SOLVER_STEPS: usize = 2000;
/// Délka časové osy v režimu dravec–kořist (roky).
const PREDATOR_YEARS: f64 = 40.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Portrait,
    PredatorPrey,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Method {
    Exact,
    Euler,
}

pub struct SystemsLesson {
    mode: Mode,
    // Fázový portrét.
    system: PlaneSystem,
    method: Method,
    euler_step: f64,
    initial_points: Vec<[f64; 2]>,
    // Dravec–kořist.
    model: LotkaVolterra,
    x0: f64,
    y0: f64,
    fishing: f64,
}

impl Default for SystemsLesson {
    fn default() -> Self {
        Self {
            mode: Mode::Portrait,
            system: PlaneSystem::Rotation,
            method: Method::Exact,
            euler_step: 0.1,
            initial_points: Vec::new(),
            model: LotkaVolterra::DEFAULT,
            x0: 40.0,
            y0: 10.0,
            fishing: 0.0,
        }
    }
}

/// Lomená čára v grafu.
type Polyline = Vec<[f64; 2]>;

/// Rozdělí trajektorii na body (x, y) ve fázové rovině a na časové průběhy x(t) a y(t).
fn split(points: &[SystemPoint<2>]) -> (Polyline, Polyline, Polyline) {
    let phase = points.iter().map(|&(_, [x, y])| [x, y]).collect();
    let xs = points.iter().map(|&(t, [x, _])| [t, x]).collect();
    let ys = points.iter().map(|&(t, [_, y])| [t, y]).collect();
    (phase, xs, ys)
}

impl SystemsLesson {
    fn trajectory(&self, start: [f64; 2]) -> Vec<SystemPoint<2>> {
        let system = self.system;
        let window = system.window();
        // Trajektorie, které utečou daleko z výřezu, dál nepočítáme.
        let limit = 10.0
            * [window.x_min, window.x_max, window.y_min, window.y_max]
                .iter()
                .fold(0.0f64, |m, v| m.max(v.abs()));
        let f = |_: f64, s: [f64; 2]| system.velocity(s);
        match self.method {
            Method::Exact => {
                ode::solve_system(f, 0.0, start, system.duration(), SOLVER_STEPS, limit)
            }
            Method::Euler => {
                let mut points =
                    euler::euler_system(f, 0.0, start, system.duration(), self.euler_step);
                // Eulerovy body za hranicí už nekreslíme.
                if let Some(end) = points
                    .iter()
                    .position(|(_, s)| s.iter().any(|v| v.abs() > limit))
                {
                    points.truncate(end + 1);
                }
                points
            }
        }
    }

    fn portrait_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Soustava:");
            let before = self.system;
            egui::ComboBox::from_id_salt("l05_system")
                .selected_text(self.system.label())
                .width(340.0)
                .show_ui(ui, |ui| {
                    for system in PlaneSystem::ALL {
                        ui.selectable_value(&mut self.system, system, system.label());
                    }
                });
            if before != self.system {
                // Jiná soustava má jiný výřez, staré trajektorie by nedávaly smysl.
                self.initial_points.clear();
                tracing::debug!(system = self.system.label(), "system changed");
            }
            ui.add_space(12.0);
            if ui.button("Smazat trajektorie").clicked() {
                self.initial_points.clear();
            }
        });
        ui.horizontal(|ui| {
            ui.label("Metoda:");
            ui.selectable_value(&mut self.method, Method::Exact, "přesně");
            ui.selectable_value(&mut self.method, Method::Euler, "Eulerova metoda");
            if self.method == Method::Euler {
                ui.add_space(12.0);
                ui.add(
                    number_slider(&mut self.euler_step, 0.01..=0.5)
                        .step_by(0.01)
                        .text("krok Δt")
                        .custom_formatter(|value, _| format_number(value, 2)),
                );
            }
        });
    }

    fn portrait_ui(&mut self, ui: &mut egui::Ui) {
        self.portrait_controls(ui);
        ui.add_space(6.0);

        let system = self.system;
        let window = system.window();
        let trajectories: Vec<Vec<SystemPoint<2>>> = self
            .initial_points
            .iter()
            .map(|&start| self.trajectory(start))
            .collect();
        let initial_points = self.initial_points.clone();
        let equilibria = system.equilibria();
        let duration = system.duration();

        let available = ui.available_size();
        // Pod fázovým portrétem zbude řádek pro souřadnice myši.
        let height = available.y - 28.0;
        // Čtvercový výřez kreslíme čtvercově, aby kružnice nevypadaly jako elipsy.
        let phase_width = ((available.x - 16.0) * 0.6).min(height + 40.0);
        let time_width = available.x - 16.0 - phase_width;
        let mut hovered = None;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                let response = static_plot("l05_phase", phase_width, height)
                    .legend(Legend::default().position(Corner::LeftTop))
                    .x_grid_spacer(nice_spacer(window.x_max - window.x_min))
                    .x_axis_label("x")
                    .y_axis_label("y")
                    .show(ui, |plot_ui| {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [window.x_min, window.y_min],
                            [window.x_max, window.y_max],
                        ));
                        // Šipky pole rychlostí: všechny stejně dlouhé na obrazovce,
                        // ukazují jen směr pohybu.
                        let frame = plot_ui.transform().frame();
                        let px_per_x = f64::from(frame.width()) / (window.x_max - window.x_min);
                        let px_per_y = f64::from(frame.height()) / (window.y_max - window.y_min);
                        let (mut origins, mut tips) = (Vec::new(), Vec::new());
                        for i in 0..FIELD_CELLS {
                            for j in 0..FIELD_CELLS {
                                let x = window.x_min
                                    + (window.x_max - window.x_min) * (i as f64 + 0.5)
                                        / FIELD_CELLS as f64;
                                let y = window.y_min
                                    + (window.y_max - window.y_min) * (j as f64 + 0.5)
                                        / FIELD_CELLS as f64;
                                let [u, v] = system.velocity([x, y]);
                                let (du, dv) = (u * px_per_x, v * px_per_y);
                                let norm = du.hypot(dv);
                                if norm < 1e-12 {
                                    continue;
                                }
                                let half_x = 0.5 * ARROW_PIXELS * du / norm / px_per_x;
                                let half_y = 0.5 * ARROW_PIXELS * dv / norm / px_per_y;
                                origins.push([x - half_x, y - half_y]);
                                tips.push([x + half_x, y + half_y]);
                            }
                        }
                        plot_ui.arrows(
                            Arrows::new("směr pohybu", origins, tips)
                                .color(FIELD_COLOR)
                                .tip_length(6.0),
                        );
                        for (index, points) in trajectories.iter().enumerate() {
                            let (phase, _, _) = split(points);
                            plot_ui.line(
                                Line::new("", phase)
                                    .id(("l05_trajectory", index))
                                    .color(TRAJECTORY_COLORS[index % TRAJECTORY_COLORS.len()])
                                    .width(2.2)
                                    .allow_band(false),
                            );
                        }
                        plot_ui.points(
                            Points::new("rovnovážný stav", equilibria.clone())
                                .color(EQUILIBRIUM_COLOR)
                                .radius(5.5),
                        );
                        if !initial_points.is_empty() {
                            plot_ui.points(
                                Points::new("počáteční stav", initial_points.clone())
                                    .color(Color32::BLACK)
                                    .radius(4.0),
                            );
                        }
                        plot_ui.pointer_coordinate()
                    });
                if response.response.clicked()
                    && let Some(point) = response.inner
                {
                    tracing::debug!(x0 = point.x, y0 = point.y, "initial state added");
                    self.initial_points.push([point.x, point.y]);
                }
                hovered = response.inner;
                match hovered {
                    Some(point) => {
                        let [u, v] = system.velocity([point.x, point.y]);
                        ui.label(format!(
                            "Myš: x = {}, y = {}, rychlost dx/dt = {}, dy/dt = {}",
                            format_number(point.x, 2),
                            format_number(point.y, 2),
                            format_significant(u, 3),
                            format_significant(v, 3),
                        ));
                    }
                    None => {
                        ui.label(
                            RichText::new("Klikni do fázové roviny: odtud vyjde trajektorie.")
                                .weak(),
                        );
                    }
                }
            });
            ui.add_space(12.0);
            static_plot("l05_time", time_width, height)
                .legend(Legend::default().position(Corner::RightTop))
                .x_grid_spacer(nice_spacer(duration))
                .x_axis_label("t")
                .show(ui, |plot_ui| {
                    let (y_lo, y_hi) = if system == PlaneSystem::PredatorPrey {
                        (0.0, 0.75 * window.x_max)
                    } else {
                        (window.y_min, window.y_max)
                    };
                    plot_ui
                        .set_plot_bounds(PlotBounds::from_min_max([0.0, y_lo], [duration, y_hi]));
                    // Časový průběh poslední trajektorie.
                    if let Some(points) = trajectories.last() {
                        let (_, xs, ys) = split(points);
                        plot_ui.line(
                            Line::new("x(t)", xs)
                                .color(X_COLOR)
                                .width(2.2)
                                .allow_band(false),
                        );
                        plot_ui.line(
                            Line::new("y(t)", ys)
                                .color(Y_COLOR)
                                .width(2.2)
                                .allow_band(false),
                        );
                    }
                });
        });
    }

    fn predator_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                number_slider(&mut self.model.a, 0.2..=2.0)
                    .step_by(0.05)
                    .text("a")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(8.0);
            ui.add(
                number_slider(&mut self.model.b, 0.02..=0.3)
                    .step_by(0.01)
                    .text("b")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(8.0);
            ui.add(
                number_slider(&mut self.model.c, 0.005..=0.05)
                    .step_by(0.005)
                    .text("c")
                    .custom_formatter(|value, _| format_number(value, 3)),
            );
            ui.add_space(8.0);
            ui.add(
                number_slider(&mut self.model.d, 0.1..=1.5)
                    .step_by(0.05)
                    .text("d")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
        });
        ui.horizontal(|ui| {
            ui.add(
                number_slider(&mut self.x0, 1.0..=100.0)
                    .step_by(1.0)
                    .text("zajíci x(0)")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
            ui.add_space(8.0);
            ui.add(
                number_slider(&mut self.y0, 1.0..=40.0)
                    .step_by(1.0)
                    .text("rysi y(0)")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
            ui.add_space(8.0);
            // Rybolov nesmí kořisti úplně zastavit množení.
            let max_fishing = (self.model.a - 0.05).max(0.0);
            self.fishing = self.fishing.min(max_fishing);
            ui.add(
                number_slider(&mut self.fishing, 0.0..=max_fishing)
                    .step_by(0.05)
                    .text("lov ε")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
        });
    }

    fn predator_ui(&mut self, ui: &mut egui::Ui) {
        self.predator_controls(ui);
        ui.add_space(6.0);

        let base = self.model;
        let model = base.with_fishing(self.fishing);
        let start = [self.x0, self.y0];
        let solve = |m: LotkaVolterra| {
            ode::solve_system(|_, s| m.velocity(s), 0.0, start, PREDATOR_YEARS, 4000, 1e6)
        };
        let points = solve(model);
        let (phase, xs, ys) = split(&points);
        // Bez lovu pro srovnání (jen když se lovi).
        let ghost = (self.fishing > 0.0).then(|| split(&solve(base)).0);
        let equilibrium = model.equilibrium();
        // S lovem se rovnováha posune: konstanty a, d se změní na a − ε a d + ε.
        let (equilibrium_name, x_formula, y_formula, period_formula, conserved_formula) =
            if self.fishing > 0.0 {
                (
                    "rovnováha ((d+ε)/c, (a−ε)/b)",
                    "x* = (d+ε)/c",
                    "y* = (a−ε)/b",
                    "2π/√((a−ε)·(d+ε))",
                    "V = c·x − (d+ε)·ln x + b·y − (a−ε)·ln y",
                )
            } else {
                (
                    "rovnováha (d/c, a/b)",
                    "x* = d/c",
                    "y* = a/b",
                    "2π/√(a·d)",
                    "V = c·x − d·ln x + b·y − a·ln y",
                )
            };
        let cycle = systems::cycle(model, start);

        let max_of =
            |values: &[[f64; 2]], index: usize| values.iter().fold(0.0f64, |m, p| m.max(p[index]));
        let mut x_hi = max_of(&phase, 0).max(equilibrium[0]);
        let mut y_hi = max_of(&phase, 1).max(equilibrium[1]);
        if let Some(ghost) = &ghost {
            x_hi = x_hi.max(max_of(ghost, 0));
            y_hi = y_hi.max(max_of(ghost, 1));
        }
        let (x_hi, y_hi) = (1.1 * x_hi, 1.15 * y_hi);

        let available = ui.available_size();
        let plot_width = (available.x - SIDE_WIDTH - 32.0) / 2.0;
        ui.horizontal_top(|ui| {
            static_plot("l05_predator_time", plot_width, available.y)
                .legend(Legend::default().position(Corner::RightTop))
                .x_grid_spacer(nice_spacer(PREDATOR_YEARS))
                .x_axis_label("čas (roky)")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [0.0, 0.0],
                        [PREDATOR_YEARS, 1.15 * x_hi.max(y_hi)],
                    ));
                    plot_ui.hline(
                        HLine::new("", equilibrium[0])
                            .color(X_COLOR)
                            .style(LineStyle::dashed_loose())
                            .width(1.0),
                    );
                    plot_ui.hline(
                        HLine::new("", equilibrium[1])
                            .color(Y_COLOR)
                            .style(LineStyle::dashed_loose())
                            .width(1.0),
                    );
                    plot_ui.line(Line::new("kořist x (zajíci)", xs).color(X_COLOR).width(2.2));
                    plot_ui.line(Line::new("dravci y (rysi)", ys).color(Y_COLOR).width(2.2));
                });
            ui.add_space(8.0);
            static_plot("l05_predator_phase", plot_width, available.y)
                .legend(Legend::default().position(Corner::LeftTop))
                .x_grid_spacer(nice_spacer(x_hi))
                .x_axis_label("kořist x")
                .y_axis_label("dravci y")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([0.0, 0.0], [x_hi, y_hi]));
                    if let Some(ghost) = ghost {
                        plot_ui.line(
                            Line::new("bez lovu", ghost)
                                .color(GHOST_COLOR)
                                .width(1.5)
                                .allow_band(false),
                        );
                        plot_ui.points(
                            Points::new("rovnováha bez lovu", vec![base.equilibrium()])
                                .color(GHOST_COLOR)
                                .filled(false)
                                .radius(5.5),
                        );
                    }
                    plot_ui.line(
                        Line::new("trajektorie", phase)
                            .color(TRAJECTORY_COLORS[0])
                            .width(2.2)
                            .allow_band(false),
                    );
                    plot_ui.points(
                        Points::new(equilibrium_name, vec![equilibrium])
                            .color(EQUILIBRIUM_COLOR)
                            .radius(5.5),
                    );
                    plot_ui.points(
                        Points::new("počáteční stav", vec![start])
                            .color(Color32::BLACK)
                            .radius(4.0),
                    );
                });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Dravec–kořist (Lotka–Volterra)").strong());
                ui.label(format!(
                    "dx/dt = {}·x − {}·x·y",
                    format_number(model.a, 2),
                    format_number(model.b, 2)
                ));
                ui.label(format!(
                    "dy/dt = {}·x·y − {}·y",
                    format_number(model.c, 3),
                    format_number(model.d, 2)
                ));
                ui.add_space(6.0);
                ui.label(format!(
                    "Rovnováha: {} = {}, {} = {}",
                    x_formula,
                    format_significant(equilibrium[0], 4),
                    y_formula,
                    format_significant(equilibrium[1], 4)
                ));
                ui.add_space(6.0);
                match cycle {
                    Ok(c) => {
                        egui::Grid::new("l05_cycle")
                            .num_columns(3)
                            .spacing([12.0, 4.0])
                            .striped(true)
                            .show(ui, |ui| {
                                ui.label("");
                                ui.label(RichText::new("kořist x").color(X_COLOR));
                                ui.label(RichText::new("dravci y").color(Y_COLOR));
                                ui.end_row();
                                ui.label("minimum");
                                ui.label(format_number(c.x_min, 2));
                                ui.label(format_number(c.y_min, 2));
                                ui.end_row();
                                ui.label("maximum");
                                ui.label(format_number(c.x_max, 2));
                                ui.label(format_number(c.y_max, 2));
                                ui.end_row();
                                ui.label("průměr za cyklus");
                                ui.label(format_number(c.x_mean, 2));
                                ui.label(format_number(c.y_mean, 2));
                                ui.end_row();
                            });
                        ui.add_space(4.0);
                        ui.label(format!("Perioda: {} roku", format_number(c.period, 2)));
                    }
                    Err(NoCycle::AtEquilibrium) => {
                        ui.label("Počáteční stav je přímo v rovnováze: nic se nemění.");
                    }
                    Err(NoCycle::OutsideQuadrant) => {
                        ui.label("Jedna z populací chybí, takže se cyklus neopakuje.");
                    }
                    Err(NoCycle::TooLong) => {
                        ui.label(format!(
                            "Jeden oběh trvá déle než {} let, program ho nedopočítal.",
                            format_number(systems::CYCLE_MAX_TIME, 0)
                        ));
                    }
                }
                ui.label(format!(
                    "Malé kmity kolem rovnováhy: {} = {}",
                    period_formula,
                    format_number(model.small_period(), 2)
                ));
                ui.add_space(6.0);
                ui.label(format!(
                    "Neměnná veličina {} = {}",
                    conserved_formula,
                    format_number(model.conserved(start), 4)
                ));
            });
        });
    }
}

impl Lesson for SystemsLesson {
    fn id(&self) -> &'static str {
        "l05"
    }

    fn title(&self) -> &'static str {
        "5. Soustavy rovnic"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Portrait, "Fázový portrét");
            ui.selectable_value(&mut self.mode, Mode::PredatorPrey, "Dravec a kořist");
        });
        ui.add_space(6.0);
        match self.mode {
            Mode::Portrait => self.portrait_ui(ui),
            Mode::PredatorPrey => self.predator_ui(ui),
        }
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        match scene_id {
            "l05-krouzeni" => self.initial_points = vec![[1.0, 0.0], [2.0, 0.0], [2.8, 0.0]],
            "l05-krouzeni-euler" => {
                self.method = Method::Euler;
                self.initial_points = vec![[1.0, 0.0]];
            }
            "l05-spirala" => {
                self.system = PlaneSystem::Spiral;
                self.initial_points = vec![[-2.0, -2.0], [2.5, 0.0]];
            }
            "l05-sedlo" => {
                self.system = PlaneSystem::Saddle;
                self.initial_points = vec![
                    [0.05, 2.8],
                    [-0.05, -2.8],
                    [0.4, 2.8],
                    [-0.4, -2.8],
                    [-0.05, 2.8],
                    [0.05, -2.8],
                ];
            }
            "l05-portret-dravec-korist" => {
                self.system = PlaneSystem::PredatorPrey;
                self.initial_points = vec![[30.0, 10.0], [40.0, 10.0], [55.0, 10.0]];
            }
            "l05-dravec-korist" => self.mode = Mode::PredatorPrey,
            "l05-rybolov" => {
                self.mode = Mode::PredatorPrey;
                self.fishing = 0.2;
            }
            other => bail!("lesson l05 has no scene {other}"),
        }
        Ok(())
    }
}
