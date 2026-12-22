//! Lekce 4: lineární rovnice prvního řádu a rovnováha. Ochlazování hrnku, fázová přímka,
//! logistický růst a dům, kolem kterého se mění venkovní teplota.

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{Arrows, Corner, HLine, Legend, Line, LineStyle, MarkerShape, PlotBounds, Points};

use super::widgets::{number_slider, static_plot};
use super::{Lesson, Scene, format_number, format_significant, format_term, nice_spacer};
use crate::math::linear;
use crate::math::ode;
use crate::math::phase_line::{AutonomousEquation, Stability};

const SCENES: &[Scene] = &[
    Scene {
        id: "l04-ochlazovani",
        description: "Čaj 90 °C v pokoji 20 °C, k = 0,1 za minutu, cíl 60 °C",
    },
    Scene {
        id: "l04-ochlazovani-stabilita",
        description: "Ochlazování a ohřívání z různých počátečních teplot",
    },
    Scene {
        id: "l04-fazova-linearni",
        description: "Fázová přímka rovnice dy/dt = −0,5·y + 1",
    },
    Scene {
        id: "l04-fazova-logisticka",
        description: "Fázová přímka logistické rovnice, K = 1000, r = 1, bez odlovu",
    },
    Scene {
        id: "l04-fazova-odlov",
        description: "Fázová přímka logistické rovnice s odlovem 160 ryb za rok",
    },
    Scene {
        id: "l04-logisticky-rust",
        description: "Logistický růst N(0) = 50, r = 1, K = 1000 a srovnání s exponenciálou",
    },
    Scene {
        id: "l04-dum",
        description: "Teplota v domě s k = 0,2 za hodinu při kolísání venkovní teploty",
    },
];

const MAIN_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const OTHER_COLOR: Color32 = Color32::from_rgb(170, 170, 170);
const EQUILIBRIUM_COLOR: Color32 = Color32::from_rgb(214, 39, 40);
const TARGET_COLOR: Color32 = Color32::from_rgb(44, 160, 44);
const EXPONENTIAL_COLOR: Color32 = Color32::from_rgb(255, 127, 14);
const OUTSIDE_COLOR: Color32 = Color32::from_rgb(255, 127, 14);
const ARROW_COLOR: Color32 = Color32::from_rgb(60, 60, 60);
const STABLE_COLOR: Color32 = Color32::from_rgb(44, 160, 44);
const UNSTABLE_COLOR: Color32 = Color32::from_rgb(214, 39, 40);
const SEMI_STABLE_COLOR: Color32 = Color32::from_rgb(148, 103, 189);
const SOLUTION_COLORS: [Color32; 6] = [
    Color32::from_rgb(31, 119, 180),
    Color32::from_rgb(23, 190, 207),
    Color32::from_rgb(148, 103, 189),
    Color32::from_rgb(140, 86, 75),
    Color32::from_rgb(227, 119, 194),
    Color32::from_rgb(127, 127, 127),
];

const SIDE_WIDTH: f32 = 330.0;
/// Fázová přímka má dva grafy vedle sebe, panel s textem je proto užší.
const PHASE_SIDE_WIDTH: f32 = 270.0;
/// Délka časové osy při ochlazování (minuty).
const COOLING_MINUTES: f64 = 60.0;
/// Délka časové osy u domu (hodiny, čtyři dny).
const HOUSE_HOURS: f64 = 96.0;
/// Konec časové osy u logistického růstu (roky).
const LOGISTIC_YEARS: f64 = 10.0;
/// Počet šipek na fázové přímce.
const ARROW_CELLS: usize = 16;
/// Počet řešení v grafu vedle fázové přímky.
const PHASE_SOLUTIONS: usize = 11;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Cooling,
    PhaseLine,
    Logistic,
    House,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PhaseKind {
    Affine,
    Logistic,
    Cubic,
}

impl PhaseKind {
    fn label(self) -> &'static str {
        match self {
            Self::Affine => "dy/dt = a·y + b",
            Self::Logistic => "dy/dt = r·y·(1 − y/K) − h",
            Self::Cubic => "dy/dt = y − y³",
        }
    }
}

pub struct LinearLesson {
    mode: Mode,
    // Ochlazování.
    initial_temp: f64,
    ambient: f64,
    cooling_k: f64,
    target: f64,
    show_others: bool,
    // Fázová přímka.
    phase_kind: PhaseKind,
    a: f64,
    b: f64,
    phase_r: f64,
    phase_capacity: f64,
    harvest: f64,
    // Logistický růst.
    r: f64,
    capacity: f64,
    n0: f64,
    show_exponential: bool,
    // Dům.
    house_k: f64,
    house_initial: f64,
}

impl Default for LinearLesson {
    fn default() -> Self {
        Self {
            mode: Mode::Cooling,
            initial_temp: 90.0,
            ambient: 20.0,
            cooling_k: 0.1,
            target: 60.0,
            show_others: false,
            phase_kind: PhaseKind::Affine,
            a: -0.5,
            b: 1.0,
            phase_r: 1.0,
            phase_capacity: 1000.0,
            harvest: 0.0,
            r: 1.0,
            capacity: 1000.0,
            n0: 50.0,
            show_exponential: true,
            house_k: 0.2,
            house_initial: 15.0,
        }
    }
}

/// Navzorkuje funkci na intervalu [from, to].
fn sample(from: f64, to: f64, count: usize, f: impl Fn(f64) -> f64) -> Vec<[f64; 2]> {
    (0..=count)
        .map(|i| {
            let x = from + (to - from) * i as f64 / count as f64;
            [x, f(x)]
        })
        .collect()
}

/// Tečkované vodítko od osy x k bodu a od bodu k ose y.
fn guide_line(x: f64, y: f64, x_axis_at: f64, y_axis_at: f64, color: Color32) -> Line<'static> {
    Line::new("", vec![[x, x_axis_at], [x, y], [y_axis_at, y]])
        .color(color)
        .style(LineStyle::dotted_loose())
        .width(1.0)
        .allow_band(false)
}

/// Čas v hodinách (může být přes půlnoc) jako hodiny a minuty, např. 17:30.
fn clock_time(hours: f64) -> String {
    let minutes = (hours.rem_euclid(24.0) * 60.0).round() as u32 % (24 * 60);
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

fn stability_color(stability: Stability) -> Color32 {
    match stability {
        Stability::Stable => STABLE_COLOR,
        Stability::Unstable => UNSTABLE_COLOR,
        Stability::SemiStable => SEMI_STABLE_COLOR,
    }
}

impl LinearLesson {
    fn cooling_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                number_slider(&mut self.initial_temp, 0.0..=100.0)
                    .step_by(1.0)
                    .text("T(0) °C"),
            );
            ui.add_space(12.0);
            ui.add(
                number_slider(&mut self.ambient, -10.0..=40.0)
                    .step_by(1.0)
                    .text("okolí °C")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
            ui.add_space(12.0);
            ui.add(
                number_slider(&mut self.cooling_k, 0.01..=0.5)
                    .step_by(0.01)
                    .text("k (za minutu)")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
        });
        ui.horizontal(|ui| {
            ui.add(
                number_slider(&mut self.target, 0.0..=100.0)
                    .step_by(1.0)
                    .text("cílová teplota °C"),
            );
            ui.add_space(12.0);
            ui.checkbox(&mut self.show_others, "ukázat i jiné počáteční teploty");
        });
        ui.add_space(6.0);

        let (initial, ambient, k, target) =
            (self.initial_temp, self.ambient, self.cooling_k, self.target);
        let curve = sample(0.0, COOLING_MINUTES, 400, |t| {
            linear::cooling(initial, ambient, k, t)
        });
        let target_time =
            linear::cooling_time_to(initial, ambient, k, target).filter(|&t| t <= COOLING_MINUTES);
        let y_min = ambient.min(0.0) - 5.0;
        let bounds = PlotBounds::from_min_max([0.0, y_min], [COOLING_MINUTES, 105.0]);
        let show_others = self.show_others;

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            static_plot("l04_cooling", available.x - SIDE_WIDTH - 16.0, available.y)
                .legend(Legend::default())
                .x_axis_label("čas (min)")
                .y_axis_label("teplota (°C)")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(bounds);
                    if show_others {
                        for i in 0..=10 {
                            let start = 10.0 * f64::from(i);
                            let other = sample(0.0, COOLING_MINUTES, 200, |t| {
                                linear::cooling(start, ambient, k, t)
                            });
                            let name = if i == 0 {
                                "jiné počáteční teploty"
                            } else {
                                ""
                            };
                            plot_ui.line(
                                Line::new(name, other)
                                    .id(("l04_other", i))
                                    .color(OTHER_COLOR)
                                    .width(1.2),
                            );
                        }
                    }
                    plot_ui.hline(
                        HLine::new("rovnováha: teplota okolí", ambient)
                            .color(EQUILIBRIUM_COLOR)
                            .style(LineStyle::dashed_loose())
                            .width(1.5),
                    );
                    if let Some(t) = target_time {
                        plot_ui.line(guide_line(t, target, y_min, 0.0, TARGET_COLOR));
                        plot_ui.points(
                            Points::new("cílová teplota", vec![[t, target]])
                                .color(TARGET_COLOR)
                                .radius(5.0),
                        );
                    }
                    plot_ui.line(Line::new("T(t)", curve).color(MAIN_COLOR).width(2.5));
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Newtonův zákon ochlazování").strong());
                ui.label(format!(
                    "dT/dt = −{}·(T {})",
                    format_number(k, 2),
                    // Pro 0 °C zůstane „T − 0“.
                    if ambient == 0.0 {
                        "− 0".to_owned()
                    } else {
                        format_term(-ambient, |v| format_number(v, 0))
                    }
                ));
                ui.add_space(4.0);
                ui.label(RichText::new("Řešení").strong());
                ui.label(format!(
                    "T(t) = {} {}·e^(−{}·t)",
                    format_number(ambient, 0),
                    format_term(initial - ambient, |v| format_number(v, 0)),
                    format_number(k, 2)
                ));
                ui.add_space(6.0);
                egui::Grid::new("l04_cooling_table")
                    .num_columns(2)
                    .spacing([14.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(RichText::new("t (min)").strong());
                        ui.label(RichText::new("T (°C)").strong());
                        ui.end_row();
                        for t in [0.0, 5.0, 10.0, 20.0, 30.0, 60.0] {
                            ui.label(format_number(t, 0));
                            ui.label(format_number(linear::cooling(initial, ambient, k, t), 2));
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                match linear::cooling_time_to(initial, ambient, k, target) {
                    Some(t) => ui.label(
                        RichText::new(format!(
                            "{} °C bude za {} min.",
                            format_number(target, 0),
                            format_number(t, 2)
                        ))
                        .color(TARGET_COLOR),
                    ),
                    None => ui.label(
                        RichText::new(format!(
                            "{} °C nebude nikdy: cíl neleží mezi T(0) a teplotou okolí.",
                            format_number(target, 0)
                        ))
                        .color(TARGET_COLOR),
                    ),
                };
                ui.add_space(6.0);
                ui.label(format!(
                    "Rovnováha T = {} °C je stabilní: rozdíl od okolí se každou minutu \
                     zmenší na e^(−{}) = {} původní hodnoty.",
                    format_number(ambient, 0),
                    format_number(k, 2),
                    format_number((-k).exp(), 3),
                ));
            });
        });
    }

    fn phase_equation(&self) -> AutonomousEquation {
        match self.phase_kind {
            PhaseKind::Affine => AutonomousEquation::Affine {
                a: self.a,
                b: self.b,
            },
            PhaseKind::Logistic => AutonomousEquation::Logistic {
                r: self.phase_r,
                capacity: self.phase_capacity,
                harvest: self.harvest,
            },
            PhaseKind::Cubic => AutonomousEquation::Cubic,
        }
    }

    /// Výřez hodnot y a délka časové osy pro zvolenou rovnici.
    fn phase_window(&self) -> (f64, f64, f64) {
        match self.phase_kind {
            PhaseKind::Affine => (-4.0, 4.0, 8.0),
            PhaseKind::Logistic => (
                -0.1 * self.phase_capacity,
                1.5 * self.phase_capacity,
                8.0 / self.phase_r,
            ),
            PhaseKind::Cubic => (-2.0, 2.0, 6.0),
        }
    }

    fn phase_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Rovnice:");
            egui::ComboBox::from_id_salt("l04_phase_equation")
                .selected_text(self.phase_kind.label())
                .width(200.0)
                .show_ui(ui, |ui| {
                    for kind in [PhaseKind::Affine, PhaseKind::Logistic, PhaseKind::Cubic] {
                        ui.selectable_value(&mut self.phase_kind, kind, kind.label());
                    }
                });
            ui.add_space(16.0);
            match self.phase_kind {
                PhaseKind::Affine => {
                    ui.add(
                        number_slider(&mut self.a, -1.0..=1.0)
                            .step_by(0.05)
                            .text("a")
                            .custom_formatter(|value, _| format_number(value, 2)),
                    );
                    ui.add_space(12.0);
                    ui.add(
                        number_slider(&mut self.b, -2.0..=2.0)
                            .step_by(0.1)
                            .text("b")
                            .custom_formatter(|value, _| format_number(value, 1)),
                    );
                }
                PhaseKind::Logistic => {
                    ui.add(
                        number_slider(&mut self.phase_r, 0.2..=2.0)
                            .step_by(0.1)
                            .text("r")
                            .custom_formatter(|value, _| format_number(value, 1)),
                    );
                    ui.add_space(12.0);
                    ui.add(
                        number_slider(&mut self.phase_capacity, 100.0..=2000.0)
                            .step_by(50.0)
                            .text("K"),
                    );
                    ui.add_space(12.0);
                    let max_harvest = 0.5 * self.phase_r * self.phase_capacity;
                    ui.add(
                        number_slider(&mut self.harvest, 0.0..=max_harvest)
                            .step_by(5.0)
                            .text("odlov h"),
                    );
                }
                PhaseKind::Cubic => {}
            }
        });
    }

    fn phase_ui(&mut self, ui: &mut egui::Ui) {
        self.phase_controls(ui);
        ui.add_space(6.0);

        let equation = self.phase_equation();
        let (y_min, y_max, t_max) = self.phase_window();
        let equilibria = equation.equilibria();
        let rate_curve = sample(y_min, y_max, 400, |y| equation.rate(y));
        let (mut f_min, mut f_max) = rate_curve
            .iter()
            .fold((0.0f64, 0.0f64), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
        // Zajímavé je okolí nuly: hluboko záporné hodnoty na okrajích výřezu ořízneme.
        if f_max > 0.0 {
            f_min = f_min.max(-2.0 * f_max);
        } else {
            f_max = 0.15 * f_min.abs();
        }
        let margin = 0.08 * (f_max - f_min).max(1e-9);
        f_min -= margin;
        f_max += margin;

        // Šipky na ose: v každé buňce jedna, směr podle znaménka f.
        let cell = (y_max - y_min) / ARROW_CELLS as f64;
        let (mut origins, mut tips) = (Vec::new(), Vec::new());
        for i in 0..ARROW_CELLS {
            let center = y_min + cell * (i as f64 + 0.5);
            let rate = equation.rate(center);
            let near_equilibrium = equilibria.iter().any(|e| (e.y - center).abs() < 0.3 * cell);
            if rate == 0.0 || near_equilibrium {
                continue;
            }
            let half = 0.3 * cell * rate.signum();
            origins.push([center - half, 0.0]);
            tips.push([center + half, 0.0]);
        }

        // Řešení y(t) z rovnoměrně rozložených počátečních hodnot.
        let y_limit = 3.0 * y_max.abs().max(y_min.abs());
        // Záporná populace nedává smysl, u logistické rovnice začínáme od nuly.
        let start_min = if self.phase_kind == PhaseKind::Logistic {
            0.0
        } else {
            y_min
        };
        let solutions: Vec<Vec<[f64; 2]>> = (0..PHASE_SOLUTIONS)
            .map(|i| {
                let y0 =
                    start_min + (y_max - start_min) * (i as f64 + 0.5) / PHASE_SOLUTIONS as f64;
                match equation {
                    // Lineární rovnici známe přesně, ostatní řešíme numericky.
                    AutonomousEquation::Affine { a, b } => {
                        sample(0.0, t_max, 400, |t| linear::affine_solution(a, b, y0, t))
                            .into_iter()
                            .take_while(|p| p[1].abs() <= y_limit)
                            .collect()
                    }
                    _ => ode::solve(|_, y| equation.rate(y), 0.0, y0, t_max, 800, y_limit),
                }
            })
            .collect();

        let available = ui.available_size();
        let plot_width = (available.x - PHASE_SIDE_WIDTH - 40.0) / 2.0;
        ui.horizontal_top(|ui| {
            static_plot("l04_phase_line", plot_width, available.y)
                .legend(Legend::default().position(Corner::LeftBottom))
                .x_grid_spacer(nice_spacer(y_max - y_min))
                .x_axis_label("y")
                .y_axis_label("dy/dt = f(y)")
                .show(ui, |plot_ui| {
                    plot_ui
                        .set_plot_bounds(PlotBounds::from_min_max([y_min, f_min], [y_max, f_max]));
                    plot_ui.hline(HLine::new("", 0.0).color(Color32::BLACK).width(1.0));
                    plot_ui.line(Line::new("f(y)", rate_curve).color(MAIN_COLOR).width(2.5));
                    plot_ui.arrows(
                        Arrows::new("směr pohybu y", origins, tips)
                            .color(ARROW_COLOR)
                            .tip_length(9.0),
                    );
                    for stability in [
                        Stability::Stable,
                        Stability::Unstable,
                        Stability::SemiStable,
                    ] {
                        let points: Vec<[f64; 2]> = equilibria
                            .iter()
                            .filter(|e| e.stability == stability)
                            .map(|e| [e.y, 0.0])
                            .collect();
                        if points.is_empty() {
                            continue;
                        }
                        let shape = if stability == Stability::SemiStable {
                            MarkerShape::Square
                        } else {
                            MarkerShape::Circle
                        };
                        plot_ui.points(
                            Points::new(format!("{} rovnováha", stability.label()), points)
                                .shape(shape)
                                .color(stability_color(stability))
                                .filled(stability != Stability::Unstable)
                                .radius(6.0),
                        );
                    }
                });
            ui.add_space(8.0);
            static_plot("l04_phase_solutions", plot_width, available.y)
                .legend(Legend::default())
                .x_grid_spacer(nice_spacer(t_max))
                .x_axis_label("t")
                .y_axis_label("y")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([0.0, y_min], [t_max, y_max]));
                    for e in &equilibria {
                        plot_ui.hline(
                            HLine::new("", e.y)
                                .color(stability_color(e.stability))
                                .style(LineStyle::dashed_loose())
                                .width(1.5),
                        );
                    }
                    for (index, points) in solutions.into_iter().enumerate() {
                        plot_ui.line(
                            Line::new("", points)
                                .id(("l04_solution", index))
                                .color(SOLUTION_COLORS[index % SOLUTION_COLORS.len()])
                                .width(1.8),
                        );
                    }
                });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.set_width(PHASE_SIDE_WIDTH);
                ui.label(RichText::new("Fázová přímka").strong());
                ui.label(
                    "Vlevo graf pravé strany f(y). Kde je f(y) > 0, y roste (šipka doprava), \
                     kde f(y) < 0, klesá (šipka doleva). Vpravo řešení y(t) z různých \
                     počátečních hodnot.",
                );
                ui.add_space(6.0);
                if equation.is_identically_zero() {
                    ui.label(RichText::new("Rovnovážný stav je každé y.").strong());
                    ui.label("Pro a = 0 a b = 0 se nic nemění: dy/dt = 0.");
                } else if equilibria.is_empty() {
                    ui.label(RichText::new("Žádný rovnovážný stav.").strong());
                } else {
                    ui.label(RichText::new("Rovnovážné stavy").strong());
                    egui::Grid::new("l04_equilibria")
                        .num_columns(3)
                        .spacing([14.0, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            ui.label(RichText::new("y*").strong());
                            ui.label(RichText::new("f′(y*)").strong());
                            ui.label(RichText::new("typ").strong());
                            ui.end_row();
                            for e in &equilibria {
                                ui.label(format_significant(e.y, 4));
                                ui.label(format_significant(equation.rate_slope(e.y), 3));
                                ui.label(
                                    RichText::new(e.stability.label())
                                        .color(stability_color(e.stability)),
                                );
                                ui.end_row();
                            }
                        });
                    if equilibria.iter().any(|e| e.y < y_min || e.y > y_max) {
                        ui.label(RichText::new("Některá rovnováha leží mimo výřez.").weak());
                    }
                }
                ui.add_space(6.0);
                if self.phase_kind == PhaseKind::Logistic {
                    ui.label(format!(
                        "Největší udržitelný odlov: r·K/4 = {}",
                        format_number(self.phase_r * self.phase_capacity / 4.0, 0)
                    ));
                }
                ui.label(RichText::new("f′(y*) < 0: stabilní, f′(y*) > 0: nestabilní.").weak());
            });
        });
    }

    fn logistic_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                number_slider(&mut self.r, 0.1..=2.0)
                    .step_by(0.05)
                    .text("r (za rok)")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(12.0);
            ui.add(
                number_slider(&mut self.capacity, 100.0..=2000.0)
                    .step_by(50.0)
                    .text("K"),
            );
            ui.add_space(12.0);
            ui.add(
                number_slider(&mut self.n0, 1.0..=2000.0)
                    .logarithmic(true)
                    .step_by(1.0)
                    .text("N(0)"),
            );
            ui.add_space(12.0);
            ui.checkbox(&mut self.show_exponential, "porovnat s růstem bez omezení");
        });
        ui.add_space(6.0);

        let (r, capacity, n0) = (self.r, self.capacity, self.n0);
        let curve = sample(0.0, LOGISTIC_YEARS, 400, |t| {
            linear::logistic(n0, r, capacity, t)
        });
        let y_max = 1.6 * capacity.max(n0);
        // Exponenciálu kreslíme jen do chvíle, kdy opustí graf.
        let exponential: Vec<[f64; 2]> = sample(0.0, LOGISTIC_YEARS, 400, |t| n0 * (r * t).exp())
            .into_iter()
            .take_while(|p| p[1] <= y_max * 1.05)
            .collect();
        let half_time = linear::logistic_time_to(n0, r, capacity, capacity / 2.0)
            .filter(|&t| t <= LOGISTIC_YEARS);
        let show_exponential = self.show_exponential;

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            static_plot("l04_logistic", available.x - SIDE_WIDTH - 16.0, available.y)
                .legend(Legend::default())
                .x_axis_label("čas (roky)")
                .y_axis_label("N")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                        [0.0, 0.0],
                        [LOGISTIC_YEARS, y_max],
                    ));
                    plot_ui.hline(
                        HLine::new("kapacita K (stabilní rovnováha)", capacity)
                            .color(STABLE_COLOR)
                            .style(LineStyle::dashed_loose())
                            .width(1.5),
                    );
                    if show_exponential && exponential.len() > 1 {
                        plot_ui.line(
                            Line::new("bez omezení: N(0)·e^(r·t)", exponential)
                                .color(EXPONENTIAL_COLOR)
                                .style(LineStyle::dashed_dense())
                                .width(2.0),
                        );
                    }
                    if let Some(t) = half_time {
                        plot_ui.line(guide_line(t, capacity / 2.0, 0.0, 0.0, MAIN_COLOR));
                        plot_ui.points(
                            Points::new("N = K/2: nejrychlejší růst", vec![[t, capacity / 2.0]])
                                .color(EQUILIBRIUM_COLOR)
                                .radius(5.0),
                        );
                    }
                    plot_ui.line(
                        Line::new("logistický růst N(t)", curve)
                            .color(MAIN_COLOR)
                            .width(2.5),
                    );
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Logistická rovnice").strong());
                ui.label(format!(
                    "dN/dt = {}·N·(1 − N/{})",
                    format_number(r, 2),
                    format_number(capacity, 0)
                ));
                ui.add_space(4.0);
                ui.label(RichText::new("Řešení").strong());
                ui.label(format!(
                    "N(t) = {} / (1 {}·e^(−{}·t))",
                    format_number(capacity, 0),
                    format_term((capacity - n0) / n0, |v| format_significant(v, 4)),
                    format_number(r, 2)
                ));
                ui.add_space(6.0);
                egui::Grid::new("l04_logistic_table")
                    .num_columns(3)
                    .spacing([14.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(RichText::new("t").strong());
                        ui.label(RichText::new("N(t)").strong());
                        ui.label(RichText::new("bez omezení").strong());
                        ui.end_row();
                        for t in [0.0, 1.0, 2.0, 3.0, 5.0, 10.0] {
                            ui.label(format_number(t, 0));
                            ui.label(format_number(linear::logistic(n0, r, capacity, t), 1));
                            ui.label(format_number(n0 * (r * t).exp(), 0));
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                match linear::logistic_time_to(n0, r, capacity, capacity / 2.0) {
                    Some(t) => ui.label(format!(
                        "Polovinu kapacity ({}) dosáhne v čase {}.",
                        format_number(capacity / 2.0, 0),
                        format_number(t, 2)
                    )),
                    None => ui.label("Populace začíná nad polovinou kapacity."),
                };
                ui.label(format!(
                    "Největší přírůstek r·K/4 = {} za rok je při N = K/2.",
                    format_number(r * capacity / 4.0, 0)
                ));
            });
        });
    }

    fn house_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                number_slider(&mut self.house_k, 0.02..=1.0)
                    .step_by(0.01)
                    .text("k (za hodinu)")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(12.0);
            ui.add(
                number_slider(&mut self.house_initial, 0.0..=30.0)
                    .step_by(1.0)
                    .text("T(0) °C")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
        });
        ui.add_space(6.0);

        let (k, initial) = (self.house_k, self.house_initial);
        let outside = |t: f64| linear::daily_outside(15.0, 10.0, t);
        let inside = ode::solve(
            |t, temp| -k * (temp - outside(t)),
            0.0,
            initial,
            HOUSE_HOURS,
            2000,
            1e9,
        );
        let outside_curve = sample(0.0, HOUSE_HOURS, 800, outside);
        let (ratio, lag) = linear::periodic_response(k, linear::DAILY_OMEGA);
        // Maxima ve čtvrtém dni: venku ve 14 h, uvnitř o zpoždění později.
        let outside_peak = 72.0 + 14.0;
        let inside_peak = outside_peak + lag;

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            static_plot("l04_house", available.x - SIDE_WIDTH - 16.0, available.y)
                .legend(Legend::default().position(Corner::LeftTop))
                .x_axis_label("čas (hodiny)")
                .y_axis_label("teplota (°C)")
                .show(ui, |plot_ui| {
                    plot_ui
                        .set_plot_bounds(PlotBounds::from_min_max([0.0, 0.0], [HOUSE_HOURS, 30.0]));
                    plot_ui.line(
                        Line::new("venku", outside_curve)
                            .color(OUTSIDE_COLOR)
                            .width(2.0),
                    );
                    plot_ui.line(Line::new("v domě", inside).color(MAIN_COLOR).width(2.5));
                    for (x, color) in [(outside_peak, OUTSIDE_COLOR), (inside_peak, MAIN_COLOR)] {
                        plot_ui.line(
                            Line::new("", vec![[x, 0.0], [x, 30.0]])
                                .color(color)
                                .style(LineStyle::dotted_loose())
                                .width(1.0)
                                .allow_band(false),
                        );
                    }
                });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Dům a venkovní teplota").strong());
                ui.label(format!("dT/dt = −{}·(T − T_venku(t))", format_number(k, 2)));
                ui.label("T_venku(t) = 15 + 10·sin(2π·(t − 8)/24)");
                ui.label("Venku je nejtepleji ve 14:00 (25 °C), nejchladněji ve 2:00 (5 °C).");
                ui.add_space(6.0);
                ui.label(RichText::new("Po ustálení").strong());
                egui::Grid::new("l04_house_table")
                    .num_columns(2)
                    .spacing([14.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("kolísání venku");
                        ui.label("± 10 °C");
                        ui.end_row();
                        ui.label("kolísání v domě");
                        ui.label(format!("± {} °C", format_number(10.0 * ratio, 2)));
                        ui.end_row();
                        ui.label("zpoždění");
                        ui.label(format!("{} h", format_number(lag, 2)));
                        ui.end_row();
                        ui.label("v domě nejtepleji");
                        ui.label(clock_time(14.0 + lag));
                        ui.end_row();
                    });
                ui.add_space(6.0);
                ui.label(
                    "Menší k (lepší izolace): dům kolísá méně a s větším zpožděním. \
                     Svislé tečkované čáry ukazují maxima ve čtvrtém dni.",
                );
            });
        });
    }
}

impl Lesson for LinearLesson {
    fn id(&self) -> &'static str {
        "l04"
    }

    fn title(&self) -> &'static str {
        "4. Lineární rovnice a rovnováha"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Cooling, "Ochlazování");
            ui.selectable_value(&mut self.mode, Mode::PhaseLine, "Fázová přímka");
            ui.selectable_value(&mut self.mode, Mode::Logistic, "Logistický růst");
            ui.selectable_value(&mut self.mode, Mode::House, "Proměnné okolí");
        });
        ui.add_space(6.0);
        match self.mode {
            Mode::Cooling => self.cooling_ui(ui),
            Mode::PhaseLine => self.phase_ui(ui),
            Mode::Logistic => self.logistic_ui(ui),
            Mode::House => self.house_ui(ui),
        }
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        match scene_id {
            "l04-ochlazovani" => {}
            "l04-ochlazovani-stabilita" => self.show_others = true,
            "l04-fazova-linearni" => self.mode = Mode::PhaseLine,
            "l04-fazova-logisticka" => {
                self.mode = Mode::PhaseLine;
                self.phase_kind = PhaseKind::Logistic;
            }
            "l04-fazova-odlov" => {
                self.mode = Mode::PhaseLine;
                self.phase_kind = PhaseKind::Logistic;
                self.harvest = 160.0;
            }
            "l04-logisticky-rust" => self.mode = Mode::Logistic,
            "l04-dum" => self.mode = Mode::House,
            other => bail!("lesson l04 has no scene {other}"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_time_formats_hours() {
        assert_eq!(clock_time(14.0 + 3.508), "17:30");
        assert_eq!(clock_time(25.5), "1:30");
    }

    fn rendered(mut lesson: LinearLesson) -> Vec<String> {
        super::super::widgets::testing::render(&mut lesson)
    }

    #[test]
    fn formulas_have_single_sign() {
        let texts = rendered(LinearLesson {
            initial_temp: 5.0,
            ambient: -5.0,
            ..Default::default()
        });
        assert!(texts.iter().any(|t| t == "dT/dt = −0,10·(T + 5)"));
        assert!(texts.iter().any(|t| t == "T(t) = −5 + 10·e^(−0,10·t)"));
    }

    #[test]
    fn zero_equation_has_every_equilibrium() {
        let texts = rendered(LinearLesson {
            mode: Mode::PhaseLine,
            a: 0.0,
            b: 0.0,
            ..Default::default()
        });
        assert!(texts.iter().any(|t| t == "Rovnovážný stav je každé y."));
    }
}
