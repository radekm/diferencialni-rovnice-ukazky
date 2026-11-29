//! Lekce 9: rovnice vedení tepla. Animace teploty v tyči z volitelného (i nakresleného)
//! počátečního profilu, mapa funkce u(x, t) s parciálními derivacemi a ukázka nestability
//! explicitního schématu.

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{
    Corner, HLine, Legend, Line, LineStyle, Plot, PlotBounds, PlotImage, PlotPoint, Points,
    Polygon, VLine,
};

use super::{Lesson, Scene, axis_label, format_number, format_significant, nice_spacer};
use crate::math::pde::{self, Boundary, Profile, Rod, Simulation};

const SCENES: &[Scene] = &[
    Scene {
        id: "l09-mapa",
        description: "Funkce dvou proměnných u(x, t): fotka a teploměr, parciální derivace",
    },
    Scene {
        id: "l09-vlna",
        description: "Jedna vlna po 10 s: mřížka proti přesnému řešení",
    },
    Scene {
        id: "l09-dve-vlny",
        description: "Velká a malá vlna po 1 s: malá vlna skoro zmizela",
    },
    Scene {
        id: "l09-horky-stred",
        description: "Horký střed po 2 s: teplo se rozlévá do stran",
    },
    Scene {
        id: "l09-vrouci-voda",
        description: "Levý konec ve vroucí vodě po 10 s: blíží se k přímce",
    },
    Scene {
        id: "l09-izolovana",
        description: "Horký střed v izolované tyči po 5 s: vyrovnává se na 36 °C",
    },
    Scene {
        id: "l09-vybuch",
        description: "Krok 0,15 s je delší než hranice 0,125 s: teplota vybuchne",
    },
];

/// Délka tyče v cm.
const LENGTH: f64 = 10.0;
/// Délka simulace v sekundách.
const T_END: f64 = 60.0;
/// Počet úseků, kterými se ukládá nakreslený profil (nezávisle na mřížce).
const CUSTOM_SAMPLES: usize = 200;
/// Počet řádků obrázku mapy u(x, t).
const MAP_ROWS: usize = 300;
const SIDE_WIDTH: f32 = 320.0;
const ROD_HEIGHT: f32 = 80.0;
/// Rozsah teplot na svislé ose grafu profilu.
const Y_MIN: f64 = -10.0;
const Y_MAX: f64 = 120.0;

const NUMERIC_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const INITIAL_COLOR: Color32 = Color32::from_rgb(150, 150, 150);
const EQUILIBRIUM_COLOR: Color32 = Color32::from_rgb(44, 160, 44);
const EXACT_COLOR: Color32 = Color32::from_rgb(40, 40, 40);
const CUT_COLOR: Color32 = Color32::from_rgb(30, 30, 30);
const TANGENT_COLOR: Color32 = Color32::from_rgb(214, 39, 40);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Rod,
    Map,
}

/// Počáteční profil: jeden z připravených, nebo nakreslený myší.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    Preset(Profile),
    Custom,
}

impl Choice {
    fn label(self) -> &'static str {
        match self {
            Self::Preset(profile) => profile.label(),
            Self::Custom => "vlastní (nakreslený)",
        }
    }
}

/// Všechno, na čem závisí výsledek simulace. Když se nezmění, simulace se nepočítá znovu.
#[derive(Clone, PartialEq)]
struct SimKey {
    rod: Rod,
    boundary: Boundary,
    dt: f64,
    choice: Choice,
    custom_version: u64,
}

pub struct HeatLesson {
    mode: Mode,
    choice: Choice,
    /// Nakreslený profil: teploty v CUSTOM_SAMPLES + 1 rovnoměrně rozložených bodech.
    custom: Vec<f64>,
    custom_version: u64,
    /// Poslední bod tahu myší, aby se mezi body tahu doplnila čára.
    last_draw: Option<[f64; 2]>,
    insulated: bool,
    left: f64,
    right: f64,
    diffusivity: f64,
    segments: usize,
    dt: f64,
    time: f64,
    playing: bool,
    /// Vybraný bod mapy (x₀, t₀).
    point: [f64; 2],
    simulation: Option<(SimKey, Simulation)>,
    map_texture: Option<(SimKey, egui::TextureHandle)>,
}

impl Default for HeatLesson {
    fn default() -> Self {
        Self {
            mode: Mode::Rod,
            choice: Choice::Preset(Profile::Wave),
            custom: vec![20.0; CUSTOM_SAMPLES + 1],
            custom_version: 0,
            last_draw: None,
            insulated: false,
            left: 20.0,
            right: 20.0,
            diffusivity: 1.0,
            segments: 20,
            dt: 0.1,
            time: 0.0,
            playing: false,
            point: [2.5, 5.0],
            simulation: None,
            map_texture: None,
        }
    }
}

/// Graf bez možnosti posouvání a přibližování; rozsah os určí lekce.
fn static_plot(id: &str, width: f32, height: f32) -> Plot<'static> {
    Plot::new(id)
        .width(width.max(150.0))
        .height(height.max(60.0))
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .allow_double_click_reset(false)
        .x_axis_formatter(axis_label)
        .y_axis_formatter(axis_label)
}

/// Barva teploty: 0 °C tmavě modrá, 50 °C světle žlutá, 100 °C tmavě červená.
fn temperature_color(value: f64) -> Color32 {
    const STOPS: [(f64, [u8; 3]); 5] = [
        (0.0, [49, 54, 149]),
        (25.0, [116, 173, 209]),
        (50.0, [255, 255, 191]),
        (75.0, [244, 109, 67]),
        (100.0, [165, 0, 38]),
    ];
    if !value.is_finite() {
        return Color32::BLACK;
    }
    let v = value.clamp(0.0, 100.0);
    for pair in STOPS.windows(2) {
        let ((a, ca), (b, cb)) = (pair[0], pair[1]);
        if v <= b {
            let s = (v - a) / (b - a);
            let mix =
                |i: usize| (f64::from(ca[i]) + s * (f64::from(cb[i]) - f64::from(ca[i]))) as u8;
            return Color32::from_rgb(mix(0), mix(1), mix(2));
        }
    }
    Color32::from_rgb(165, 0, 38)
}

/// Hodnota pro graf: nekonečna a obří čísla po výbuchu ořízneme, aby se graf nerozbil.
fn plot_value(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(-1.0e4, 1.0e4)
    }
}

/// Teplota nakresleného profilu v místě x (lineární interpolace mezi uloženými body).
fn custom_value(samples: &[f64], x: f64) -> f64 {
    let position = (x / LENGTH * CUSTOM_SAMPLES as f64).clamp(0.0, CUSTOM_SAMPLES as f64);
    let i = (position.floor() as usize).min(CUSTOM_SAMPLES - 1);
    let s = position - i as f64;
    samples[i] * (1.0 - s) + samples[i + 1] * s
}

impl HeatLesson {
    fn rod(&self) -> Rod {
        Rod {
            length: LENGTH,
            diffusivity: self.diffusivity,
            segments: self.segments,
        }
    }

    fn boundary(&self) -> Boundary {
        if self.insulated {
            Boundary::Insulated
        } else {
            Boundary::Fixed {
                left: self.left,
                right: self.right,
            }
        }
    }

    fn profile_value(&self, x: f64) -> f64 {
        match self.choice {
            Choice::Preset(profile) => profile.value(x, LENGTH),
            Choice::Custom => custom_value(&self.custom, x),
        }
    }

    fn key(&self) -> SimKey {
        SimKey {
            rod: self.rod(),
            boundary: self.boundary(),
            dt: self.dt,
            choice: self.choice,
            custom_version: self.custom_version,
        }
    }

    /// Spočítá simulaci do T_END, pokud se od minula změnilo zadání.
    fn ensure_simulation(&mut self) {
        let key = self.key();
        if self.simulation.as_ref().is_some_and(|(k, _)| *k == key) {
            return;
        }
        let rod = key.rod;
        let initial = pde::initial_state(&rod, |x| self.profile_value(x), key.boundary);
        let steps = (T_END / key.dt).ceil() as usize;
        let simulation = Simulation::run(&rod, initial, key.boundary, key.dt, steps);
        tracing::debug!(
            segments = rod.segments,
            dt = key.dt,
            r = rod.ratio(key.dt),
            steps,
            "heat simulation computed"
        );
        self.simulation = Some((key, simulation));
    }

    /// Přesné řešení (součet slábnoucích vlnek), pokud ho pro dané zadání známe.
    fn exact_waves(&self) -> Option<&'static [(usize, f64)]> {
        match (self.choice, self.boundary()) {
            (
                Choice::Preset(profile),
                Boundary::Fixed {
                    left: 20.0,
                    right: 20.0,
                },
            ) => profile.sine_waves(),
            _ => None,
        }
    }

    fn select_choice(&mut self, choice: Choice) {
        if let Choice::Preset(profile) = choice {
            let (left, right) = profile.end_temperatures();
            self.left = left;
            self.right = right;
        }
        self.choice = choice;
        self.time = 0.0;
    }

    /// Zapíše tah myší do nakresleného profilu. Při prvním tahu převezme současný profil.
    fn draw_at(&mut self, point: PlotPoint) {
        if self.choice != Choice::Custom {
            self.custom = (0..=CUSTOM_SAMPLES)
                .map(|i| self.profile_value(LENGTH * i as f64 / CUSTOM_SAMPLES as f64))
                .collect();
            self.choice = Choice::Custom;
        }
        let x = point.x.clamp(0.0, LENGTH);
        let y = point.y.clamp(0.0, 100.0);
        let [x0, y0] = self.last_draw.unwrap_or([x, y]);
        // Všechny uložené body mezi předchozím a současným bodem tahu leží na úsečce.
        let to_index = |x: f64| x / LENGTH * CUSTOM_SAMPLES as f64;
        let (a, b) = (to_index(x0.min(x)), to_index(x0.max(x)));
        let first = a.floor().max(0.0) as usize;
        let last = (b.ceil() as usize).min(CUSTOM_SAMPLES);
        for i in first..=last {
            let xi = LENGTH * i as f64 / CUSTOM_SAMPLES as f64;
            let near = (xi - x).abs() <= 0.5 * LENGTH / CUSTOM_SAMPLES as f64;
            let between = (x0.min(x)..=x0.max(x)).contains(&xi);
            if near || between {
                let s = if (x - x0).abs() < 1e-12 {
                    1.0
                } else {
                    (xi - x0) / (x - x0)
                };
                self.custom[i] = y0 + s.clamp(0.0, 1.0) * (y - y0);
            }
        }
        self.last_draw = Some([x, y]);
        self.custom_version += 1;
        self.time = 0.0;
        self.playing = false;
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Počáteční teplota:");
            let mut choice = self.choice;
            egui::ComboBox::from_id_salt("l09_profile")
                .selected_text(choice.label())
                .width(180.0)
                .show_ui(ui, |ui| {
                    for profile in Profile::ALL {
                        ui.selectable_value(&mut choice, Choice::Preset(profile), profile.label());
                    }
                    ui.selectable_value(&mut choice, Choice::Custom, Choice::Custom.label());
                });
            if choice != self.choice {
                self.select_choice(choice);
            }
            ui.add_space(12.0);
            ui.checkbox(&mut self.insulated, "izolované konce");
            ui.add_space(8.0);
            let fixed = !self.insulated;
            ui.add_enabled(
                fixed,
                egui::Slider::new(&mut self.left, 0.0..=100.0)
                    .step_by(1.0)
                    .text("levý konec (°C)")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
            ui.add_enabled(
                fixed,
                egui::Slider::new(&mut self.right, 0.0..=100.0)
                    .step_by(1.0)
                    .text("pravý konec (°C)")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.diffusivity, 0.1..=2.0)
                    .step_by(0.05)
                    .text("D (cm²/s)")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(8.0);
            ui.add(egui::Slider::new(&mut self.segments, 10..=50).text("kousků mřížky"));
            ui.add_space(8.0);
            ui.add(
                egui::Slider::new(&mut self.dt, 0.01..=0.2)
                    .step_by(0.005)
                    .text("krok Δt (s)")
                    .custom_formatter(|value, _| format_number(value, 3)),
            );
        });
        if self.mode == Mode::Rod {
            ui.horizontal(|ui| {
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
                    egui::Slider::new(&mut self.time, 0.0..=T_END)
                        .text("čas t (s)")
                        .custom_formatter(|value, _| format_number(value, 2)),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new("V čase 0 můžeš v grafu myší nakreslit vlastní teplotu.").weak(),
                );
            });
        }
    }

    /// Posune animaci o čas, který uplynul od minulého snímku.
    fn advance(&mut self, ui: &egui::Ui) {
        if !self.playing {
            return;
        }
        let dt = f64::from(ui.input(|input| input.stable_dt)).min(0.1);
        self.time += dt;
        if self.time > T_END {
            self.time = T_END;
            self.playing = false;
        }
        ui.ctx().request_repaint();
    }

    fn rod_ui(&mut self, ui: &mut egui::Ui) {
        self.ensure_simulation();
        let rod = self.rod();
        let boundary = self.boundary();
        let r = rod.ratio(self.dt);
        let limit = rod.stability_limit();
        let exact = self.exact_waves();
        let drawing_allowed = self.time == 0.0;
        let Some((_, sim)) = &self.simulation else {
            return;
        };
        let (now, state) = sim.at(self.time);
        let steps_done = (now / self.dt).round() as usize;
        let state = state.to_vec();
        let initial = sim.states[0].clone();
        let nodes: Vec<f64> = (0..=rod.segments).map(|i| rod.node(i)).collect();
        let equilibrium = pde::equilibrium(&rod, &initial, boundary);

        let numeric: Vec<[f64; 2]> = nodes
            .iter()
            .zip(&state)
            .map(|(&x, &u)| [x, plot_value(u)])
            .collect();
        let initial_line: Vec<[f64; 2]> = (0..=400)
            .map(|i| {
                let x = LENGTH * f64::from(i) / 400.0;
                [x, self.profile_value(x)]
            })
            .collect();
        let equilibrium_line: Vec<[f64; 2]> = nodes
            .iter()
            .zip(&equilibrium)
            .map(|(&x, &u)| [x, u])
            .collect();
        let exact_line: Option<Vec<[f64; 2]>> = exact.map(|waves| {
            (0..=400)
                .map(|i| {
                    let x = LENGTH * f64::from(i) / 400.0;
                    [x, pde::exact_sine_series(&rod, 20.0, waves, x, now)]
                })
                .collect()
        });
        let max_error = exact.map(|waves| {
            nodes
                .iter()
                .zip(&state)
                .map(|(&x, &u)| (u - pde::exact_sine_series(&rod, 20.0, waves, x, now)).abs())
                .fold(0.0f64, f64::max)
        });
        let (min_u, max_u) = state
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &u| {
                (lo.min(u), hi.max(u))
            });

        let available = ui.available_size();
        let plot_width = available.x - SIDE_WIDTH - 16.0;
        let mut drawn: Option<PlotPoint> = None;
        let mut released = false;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                // Tyč obarvená podle teploty: každý uzel má svůj kousek široký Δx.
                let dx = rod.dx();
                static_plot("l09_rod", plot_width, ROD_HEIGHT)
                    .show_axes([false, false])
                    .show_grid([false, false])
                    .show_background(false)
                    .show(ui, |plot_ui| {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [-0.02 * LENGTH, -1.0],
                            [1.02 * LENGTH, 1.0],
                        ));
                        for (&x, &u) in nodes.iter().zip(&state) {
                            let a = (x - 0.5 * dx).max(0.0);
                            let b = (x + 0.5 * dx).min(LENGTH);
                            plot_ui.polygon(
                                Polygon::new("", vec![[a, -0.5], [b, -0.5], [b, 0.5], [a, 0.5]])
                                    .fill_color(temperature_color(u))
                                    .stroke(egui::Stroke::NONE),
                            );
                        }
                        plot_ui.line(
                            Line::new(
                                "",
                                vec![
                                    [0.0, -0.5],
                                    [LENGTH, -0.5],
                                    [LENGTH, 0.5],
                                    [0.0, 0.5],
                                    [0.0, -0.5],
                                ],
                            )
                            .color(Color32::DARK_GRAY)
                            .width(1.5)
                            .allow_band(false),
                        );
                    });
                ui.add_space(4.0);
                let response =
                    static_plot("l09_profile", plot_width, available.y - ROD_HEIGHT - 8.0)
                        .legend(Legend::default().position(Corner::RightTop))
                        .x_grid_spacer(nice_spacer(LENGTH))
                        .x_axis_label("poloha x (cm)")
                        .y_axis_label("teplota u (°C)")
                        .show(ui, |plot_ui| {
                            plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                                [0.0, Y_MIN],
                                [LENGTH, Y_MAX],
                            ));
                            plot_ui.hline(HLine::new("", 0.0).color(Color32::GRAY).width(1.0));
                            plot_ui.line(
                                Line::new("na začátku", initial_line)
                                    .color(INITIAL_COLOR)
                                    .style(LineStyle::dashed_loose())
                                    .width(1.5)
                                    .allow_band(false),
                            );
                            plot_ui.line(
                                Line::new("ustálený stav", equilibrium_line)
                                    .color(EQUILIBRIUM_COLOR)
                                    .style(LineStyle::dotted_dense())
                                    .width(2.0),
                            );
                            if let Some(line) = exact_line {
                                plot_ui.line(
                                    Line::new("přesně (Fourier)", line)
                                        .color(EXACT_COLOR)
                                        .style(LineStyle::dashed_dense())
                                        .width(1.5),
                                );
                            }
                            plot_ui.line(
                                Line::new("mřížka", numeric.clone())
                                    .color(NUMERIC_COLOR)
                                    .width(2.2)
                                    .allow_band(false),
                            );
                            plot_ui.points(
                                Points::new("mřížka", numeric)
                                    .color(NUMERIC_COLOR)
                                    .radius(3.0),
                            );
                            let pressed = plot_ui.response().is_pointer_button_down_on();
                            if pressed {
                                plot_ui.pointer_coordinate()
                            } else {
                                None
                            }
                        });
                if drawing_allowed {
                    drawn = response.inner;
                }
                released = response.inner.is_none();
            });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("∂u/∂t = D·∂²u/∂x²").strong());
                ui.label("mřížka: nové u(i) = u(i) + r·[u(i+1) − 2u(i) + u(i−1)]");
                ui.add_space(6.0);
                egui::Grid::new("l09_numbers")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("vzdálenost uzlů Δx");
                        ui.label(format!("{} cm", format_significant(rod.dx(), 4)));
                        ui.end_row();
                        ui.label("krok Δt");
                        ui.label(format!("{} s", format_significant(self.dt, 4)));
                        ui.end_row();
                        ui.label("r = D·Δt/Δx²");
                        ui.label(format_significant(r, 3));
                        ui.end_row();
                        ui.label("hranice Δx²/(2D)");
                        ui.label(format!("{} s", format_significant(limit, 4)));
                        ui.end_row();
                        ui.label("čas t");
                        ui.label(format!("{} s", format_number(now, 2)));
                        ui.end_row();
                        ui.label("počet kroků");
                        ui.label(steps_done.to_string());
                        ui.end_row();
                        ui.label("nejvyšší teplota");
                        ui.label(format!("{} °C", format_significant(max_u, 4)));
                        ui.end_row();
                        ui.label("nejnižší teplota");
                        ui.label(format!("{} °C", format_significant(min_u, 4)));
                        ui.end_row();
                        ui.label("průměrná teplota");
                        ui.label(format!(
                            "{} °C",
                            format_significant(pde::mean_temperature(&state), 4)
                        ));
                        ui.end_row();
                        if let Some(error) = max_error {
                            ui.label("největší odchylka od přesného");
                            ui.label(format!("{} °C", format_significant(error, 3)));
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                if r <= 0.5 {
                    ui.label(
                        RichText::new("r ≤ 1/2: schéma je stabilní.")
                            .strong()
                            .color(EQUILIBRIUM_COLOR),
                    );
                } else {
                    ui.label(
                        RichText::new("r > 1/2: schéma je nestabilní, pila roste.")
                            .strong()
                            .color(TANGENT_COLOR),
                    );
                    ui.label(format!(
                        "Pila se každým krokem násobí asi {}.",
                        format_significant(pde::mode_factor(&rod, self.dt, rod.segments - 1), 4)
                    ));
                }
                ui.add_space(6.0);
                color_bar(ui);
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Modrá čára jsou teploty v uzlech mřížky. Zelená tečkovaná je stav, \
                         ke kterému se tyč nakonec ustálí.",
                    )
                    .weak(),
                );
            });
        });
        if let Some(point) = drawn {
            self.draw_at(point);
        }
        if released {
            self.last_draw = None;
        }
    }

    fn map_ui(&mut self, ui: &mut egui::Ui) {
        self.ensure_simulation();
        let key = self.key();
        let rod = self.rod();
        let Some((_, sim)) = &self.simulation else {
            return;
        };

        // Obrázek mapy: sloupce jsou uzly mřížky, řádky časy od T_END (nahoře) do 0 (dole).
        if self.map_texture.as_ref().map(|(k, _)| k) != Some(&key) {
            let width = rod.segments + 1;
            let mut pixels = Vec::with_capacity(width * MAP_ROWS);
            for row in 0..MAP_ROWS {
                let t = T_END * (1.0 - (row as f64 + 0.5) / MAP_ROWS as f64);
                let (_, state) = sim.at(t);
                pixels.extend(state.iter().map(|&u| temperature_color(u)));
            }
            let image = egui::ColorImage::new([width, MAP_ROWS], pixels);
            let texture = ui
                .ctx()
                .load_texture("l09_map", image, egui::TextureOptions::NEAREST);
            self.map_texture = Some((key, texture));
        }
        let Some((_, texture)) = &self.map_texture else {
            return;
        };
        let texture_id = texture.id();

        // Vybraný bod přichytíme k nejbližšímu uzlu a kroku.
        let dx = rod.dx();
        let i = ((self.point[0] / dx).round() as usize).clamp(1, rod.segments - 1);
        let n = ((self.point[1] / self.dt).round() as usize).clamp(1, sim.states.len() - 2);
        let (x0, t0) = (rod.node(i), n as f64 * self.dt);
        let state = &sim.states[n];
        let u0 = state[i];
        let u_x = pde::central_difference(state, i, dx);
        let u_xx = pde::second_difference(state, i, dx);
        let u_t = (sim.states[n + 1][i] - sim.states[n - 1][i]) / (2.0 * self.dt);

        let snapshot: Vec<[f64; 2]> = state
            .iter()
            .enumerate()
            .map(|(j, &u)| [rod.node(j), plot_value(u)])
            .collect();
        let thermometer: Vec<[f64; 2]> = (0..=600)
            .map(|k| {
                let t = T_END * f64::from(k) / 600.0;
                let (t, s) = sim.at(t);
                [t, plot_value(s[i])]
            })
            .collect();
        let x_half = 1.5;
        let t_half = 8.0;
        let tangent_x = vec![
            [x0 - x_half, u0 - u_x * x_half],
            [x0 + x_half, u0 + u_x * x_half],
        ];
        let tangent_t = vec![
            [t0 - t_half, u0 - u_t * t_half],
            [t0 + t_half, u0 + u_t * t_half],
        ];
        let exact = self.exact_waves().map(|waves| {
            let value = |x: f64, t: f64| pde::exact_sine_series(&rod, 20.0, waves, x, t);
            let h = 1e-4;
            (
                value(x0, t0),
                (value(x0 + h, t0) - value(x0 - h, t0)) / (2.0 * h),
                (value(x0, t0 + h) - value(x0, t0 - h)) / (2.0 * h),
                (value(x0 + h, t0) - 2.0 * value(x0, t0) + value(x0 - h, t0)) / (h * h),
            )
        });

        let available = ui.available_size();
        let map_width = (available.x - SIDE_WIDTH - 24.0) * 0.5;
        let cuts_width = available.x - SIDE_WIDTH - 24.0 - map_width;
        let cut_height = (available.y - 8.0) * 0.5;
        let mut clicked: Option<PlotPoint> = None;
        ui.horizontal_top(|ui| {
            let response = static_plot("l09_map", map_width, available.y)
                .x_grid_spacer(nice_spacer(LENGTH))
                .show_grid([false, false])
                .x_axis_label("poloha x (cm)")
                .y_axis_label("čas t (s)")
                .show(ui, |plot_ui| {
                    plot_ui.set_plot_bounds(PlotBounds::from_min_max([0.0, 0.0], [LENGTH, T_END]));
                    // Sloupec obrázku je kousek tyče kolem uzlu, proto přesah o půl Δx.
                    plot_ui.image(PlotImage::new(
                        "",
                        texture_id,
                        PlotPoint::new(0.5 * LENGTH, 0.5 * T_END),
                        [(LENGTH + dx) as f32, T_END as f32],
                    ));
                    plot_ui.hline(HLine::new("", t0).color(CUT_COLOR).width(1.5));
                    plot_ui.vline(
                        VLine::new("", x0)
                            .color(CUT_COLOR)
                            .style(LineStyle::dashed_loose())
                            .width(1.5),
                    );
                    plot_ui.points(
                        Points::new("", vec![[x0, t0]])
                            .color(TANGENT_COLOR)
                            .radius(5.0),
                    );
                    let pressed = plot_ui.response().is_pointer_button_down_on();
                    if pressed {
                        plot_ui.pointer_coordinate()
                    } else {
                        None
                    }
                });
            clicked = response.inner;
            ui.add_space(12.0);
            ui.vertical(|ui| {
                static_plot("l09_snapshot", cuts_width, cut_height)
                    .legend(Legend::default().position(Corner::RightTop))
                    .x_grid_spacer(nice_spacer(LENGTH))
                    .x_axis_label("poloha x (cm)")
                    .y_axis_label("u (°C)")
                    .show(ui, |plot_ui| {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [0.0, Y_MIN],
                            [LENGTH, Y_MAX],
                        ));
                        plot_ui.line(
                            Line::new(
                                format!("fotka v čase t₀ = {} s", format_number(t0, 1)),
                                snapshot,
                            )
                            .color(NUMERIC_COLOR)
                            .width(2.0)
                            .allow_band(false),
                        );
                        plot_ui.line(
                            Line::new("sklon ∂u/∂x", tangent_x)
                                .color(TANGENT_COLOR)
                                .width(2.0),
                        );
                        plot_ui.points(
                            Points::new("", vec![[x0, u0]])
                                .color(TANGENT_COLOR)
                                .radius(4.0),
                        );
                    });
                ui.add_space(8.0);
                static_plot("l09_thermometer", cuts_width, cut_height)
                    .legend(Legend::default().position(Corner::RightTop))
                    .x_grid_spacer(nice_spacer(T_END))
                    .x_axis_label("čas t (s)")
                    .y_axis_label("u (°C)")
                    .show(ui, |plot_ui| {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [0.0, Y_MIN],
                            [T_END, Y_MAX],
                        ));
                        plot_ui.line(
                            Line::new(
                                format!("teploměr v místě x₀ = {} cm", format_number(x0, 1)),
                                thermometer,
                            )
                            .color(NUMERIC_COLOR)
                            .width(2.0)
                            .allow_band(false),
                        );
                        plot_ui.line(
                            Line::new("sklon ∂u/∂t", tangent_t)
                                .color(TANGENT_COLOR)
                                .width(2.0),
                        );
                        plot_ui.points(
                            Points::new("", vec![[t0, u0]])
                                .color(TANGENT_COLOR)
                                .radius(4.0),
                        );
                    });
            });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("u(x, t): teplota v místě x v čase t").strong());
                ui.label("Klikni do mapy a vyber bod (x₀, t₀).");
                ui.add_space(6.0);
                egui::Grid::new("l09_partials")
                    .num_columns(3)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("");
                        ui.label(RichText::new("mřížka").strong());
                        ui.label(
                            RichText::new(if exact.is_some() { "vzorec" } else { "" }).strong(),
                        );
                        ui.end_row();
                        let rows = [
                            ("u (°C)", u0, exact.map(|e| e.0)),
                            ("∂u/∂x (°C/cm)", u_x, exact.map(|e| e.1)),
                            ("∂²u/∂x² (°C/cm²)", u_xx, exact.map(|e| e.3)),
                            ("∂u/∂t (°C/s)", u_t, exact.map(|e| e.2)),
                            (
                                "D·∂²u/∂x² (°C/s)",
                                self.diffusivity * u_xx,
                                exact.map(|e| self.diffusivity * e.3),
                            ),
                        ];
                        for (label, numeric, formula) in rows {
                            ui.label(label);
                            ui.label(format_significant(numeric, 4));
                            ui.label(formula.map_or(String::new(), |v| format_significant(v, 4)));
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                ui.label(
                    "Vodorovný řez mapou je fotka tyče v jednom čase, svislý řez je záznam \
                     teploměru v jednom místě. Sklony obou řezů jsou parciální derivace.",
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Rovnice vedení tepla tvrdí, že poslední dva řádky tabulky jsou stejné.",
                    )
                    .weak(),
                );
                ui.add_space(6.0);
                color_bar(ui);
            });
        });
        if let Some(point) = clicked {
            self.point = [point.x.clamp(0.0, LENGTH), point.y.clamp(0.0, T_END)];
        }
    }
}

/// Barevná stupnice teplot 0 až 100 °C.
fn color_bar(ui: &mut egui::Ui) {
    let width = SIDE_WIDTH - 20.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 14.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let parts = 100;
    for k in 0..parts {
        let a = rect.left() + width * k as f32 / parts as f32;
        let b = rect.left() + width * (k + 1) as f32 / parts as f32;
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(a, rect.top()),
                egui::pos2(b + 0.5, rect.bottom()),
            ),
            0.0,
            temperature_color(100.0 * (f64::from(k) + 0.5) / f64::from(parts)),
        );
    }
    ui.horizontal(|ui| {
        ui.set_width(width);
        ui.label("0 °C");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label("100 °C");
            ui.add_space((width / 2.0 - 70.0).max(0.0));
            ui.label("50 °C");
        });
    });
}

impl Lesson for HeatLesson {
    fn id(&self) -> &'static str {
        "l09"
    }

    fn title(&self) -> &'static str {
        "9. Vedení tepla"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Rod, "Tyč v čase");
            ui.selectable_value(&mut self.mode, Mode::Map, "Funkce dvou proměnných");
        });
        ui.add_space(4.0);
        self.controls(ui);
        if self.mode == Mode::Rod {
            self.advance(ui);
        }
        ui.add_space(6.0);
        match self.mode {
            Mode::Rod => self.rod_ui(ui),
            Mode::Map => self.map_ui(ui),
        }
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        match scene_id {
            "l09-mapa" => self.mode = Mode::Map,
            "l09-vlna" => self.time = 10.0,
            "l09-dve-vlny" => {
                self.select_choice(Choice::Preset(Profile::TwoWaves));
                self.time = 1.0;
            }
            "l09-horky-stred" => {
                self.select_choice(Choice::Preset(Profile::HotMiddle));
                self.time = 2.0;
            }
            "l09-vrouci-voda" => {
                self.select_choice(Choice::Preset(Profile::BoilingEnd));
                self.time = 10.0;
            }
            "l09-izolovana" => {
                self.select_choice(Choice::Preset(Profile::HotMiddle));
                self.insulated = true;
                self.time = 5.0;
            }
            "l09-vybuch" => {
                self.select_choice(Choice::Preset(Profile::HotMiddle));
                self.dt = 0.15;
                self.time = 1.5;
            }
            other => bail!("lesson l09 has no scene {other}"),
        }
        Ok(())
    }
}
