//! Lekce 3: exponenciální růst a rozpad, doba zdvojení a poločas, úročení.

use anyhow::bail;
use egui::{Color32, RichText};
use egui_plot::{Legend, Line, LineStyle, Plot, Points};

use super::{Lesson, Scene, axis_label, format_number, format_significant};
use crate::math::growth;

const SCENES: &[Scene] = &[
    Scene {
        id: "l03-rust",
        description: "Exponenciální růst s k = 0,3 a doby zdvojení",
    },
    Scene {
        id: "l03-rozpad",
        description: "Exponenciální rozpad s k = −0,5 a poločasy",
    },
    Scene {
        id: "l03-uroceni",
        description: "1000 Kč na 10 let při 5 %: roční, měsíční a spojité úročení",
    },
    Scene {
        id: "l03-uroceni-100",
        description: "1 Kč na 1 rok při 100 %: úročení se blíží číslu e",
    },
];

const CURVE_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const MARK_COLOR: Color32 = Color32::from_rgb(214, 39, 40);
const YEARLY_COLOR: Color32 = Color32::from_rgb(255, 127, 14);
const MONTHLY_COLOR: Color32 = Color32::from_rgb(44, 160, 44);
const CONTINUOUS_COLOR: Color32 = Color32::from_rgb(31, 119, 180);

const SIDE_WIDTH: f32 = 330.0;
/// Konec časové osy v režimu růstu a rozpadu.
const T_MAX: f64 = 10.0;
/// Nejvýš tolik zdvojení (poločasů) se vyznačí v grafu.
const MAX_MARKS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Growth,
    Interest,
}

pub struct GrowthLesson {
    mode: Mode,
    // Růst a rozpad.
    k: f64,
    y0: f64,
    // Úročení.
    principal: f64,
    /// Roční úroková sazba v procentech.
    rate_percent: f64,
    years: f64,
}

impl Default for GrowthLesson {
    fn default() -> Self {
        Self {
            mode: Mode::Growth,
            k: 0.3,
            y0: 1.0,
            principal: 1000.0,
            rate_percent: 5.0,
            years: 10.0,
        }
    }
}

/// Graf bez možnosti posouvání a přibližování (rozsah se přizpůsobí datům).
fn static_plot(id: &str, width: f32, height: f32) -> Plot<'static> {
    Plot::new(id)
        .width(width.max(200.0))
        .height(height.max(200.0))
        .legend(Legend::default())
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .x_axis_formatter(axis_label)
        .y_axis_formatter(axis_label)
}

impl GrowthLesson {
    fn growth_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.k, -1.0..=1.0)
                    .step_by(0.01)
                    .text("k")
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
            ui.add_space(16.0);
            ui.add(
                egui::Slider::new(&mut self.y0, 0.5..=5.0)
                    .step_by(0.1)
                    .text("y(0)")
                    .custom_formatter(|value, _| format_number(value, 1)),
            );
        });
        ui.add_space(6.0);

        let (k, y0) = (self.k, self.y0);
        let curve: Vec<[f64; 2]> = (0..=400)
            .map(|i| {
                let t = T_MAX * f64::from(i) / 400.0;
                [t, growth::exponential(y0, k, t)]
            })
            .collect();
        let period = growth::doubling_time(k);
        // Body po každém zdvojení (poločasu): y0·2^m nebo y0/2^m.
        let marks: Vec<[f64; 2]> = (1..=MAX_MARKS)
            .map(|m| m as f64 * period)
            .take_while(|&t| t <= T_MAX)
            .map(|t| [t, growth::exponential(y0, k, t)])
            .collect();

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            static_plot(
                "l03_growth_plot",
                available.x - SIDE_WIDTH - 16.0,
                available.y,
            )
            .include_y(0.0)
            .x_axis_label("t")
            .y_axis_label("y")
            .show(ui, |plot_ui| {
                for &[t, y] in &marks {
                    // Tečkované vodítko od osy t k bodu a od bodu k ose y.
                    plot_ui.line(
                        Line::new("", vec![[t, 0.0], [t, y], [0.0, y]])
                            .color(MARK_COLOR)
                            .style(LineStyle::dotted_loose())
                            .width(1.0),
                    );
                }
                plot_ui.line(
                    Line::new(
                        format!("y = {}·e^({}·t)", format_number(y0, 1), format_number(k, 2)),
                        curve,
                    )
                    .color(CURVE_COLOR)
                    .width(2.5),
                );
                if !marks.is_empty() {
                    let name = if k > 0.0 {
                        "po každém zdvojení"
                    } else {
                        "po každém poločasu"
                    };
                    plot_ui.points(
                        Points::new(name, marks.clone())
                            .color(MARK_COLOR)
                            .radius(4.5),
                    );
                }
            });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                ui.label(RichText::new("Rovnice dy/dt = k·y").strong());
                let kind = if k > 0.0 {
                    "k > 0: růst"
                } else if k < 0.0 {
                    "k < 0: rozpad"
                } else {
                    "k = 0: nic se nemění"
                };
                ui.label(kind);
                ui.add_space(6.0);
                if k != 0.0 {
                    let name = if k > 0.0 {
                        "doba zdvojení"
                    } else {
                        "poločas"
                    };
                    ui.label(format!(
                        "{name}: T = ln 2 / |k| = {}",
                        format_significant(period, 4)
                    ));
                    ui.add_space(6.0);
                    egui::Grid::new("l03_marks")
                        .num_columns(2)
                        .spacing([14.0, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            ui.label(RichText::new("t").strong());
                            ui.label(RichText::new("y").strong());
                            ui.end_row();
                            ui.label("0");
                            ui.label(format_significant(y0, 4));
                            ui.end_row();
                            for &[t, y] in &marks {
                                ui.label(format_significant(t, 4));
                                ui.label(format_significant(y, 4));
                                ui.end_row();
                            }
                        });
                    ui.add_space(6.0);
                    ui.label(if k > 0.0 {
                        "Za každou dobu zdvojení se hodnota zdvojnásobí, ať je jakkoli velká."
                    } else {
                        "Za každý poločas klesne hodnota na polovinu, ať je jakkoli velká."
                    });
                }
            });
        });
    }

    fn interest_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::Slider::new(&mut self.principal, 1.0..=10_000.0)
                    .logarithmic(true)
                    .text("vklad (Kč)")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
            ui.add_space(16.0);
            ui.add(
                egui::Slider::new(&mut self.rate_percent, 0.0..=100.0)
                    .step_by(0.5)
                    .text("úrok % ročně")
                    .custom_formatter(|value, _| format_number(value, 1)),
            );
            ui.add_space(16.0);
            ui.add(
                egui::Slider::new(&mut self.years, 1.0..=30.0)
                    .step_by(1.0)
                    .text("let")
                    .custom_formatter(|value, _| format_number(value, 0)),
            );
        });
        ui.add_space(6.0);

        let (principal, rate, years) = (self.principal, self.rate_percent / 100.0, self.years);
        let yearly = growth::compound_staircase(principal, rate, 1, years);
        let monthly = growth::compound_staircase(principal, rate, 12, years);
        let continuous: Vec<[f64; 2]> = (0..=400)
            .map(|i| {
                let t = years * f64::from(i) / 400.0;
                [t, growth::continuous(principal, rate, t)]
            })
            .collect();

        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            static_plot(
                "l03_interest_plot",
                available.x - SIDE_WIDTH - 16.0,
                available.y,
            )
            .x_axis_label("roky")
            .y_axis_label("Kč")
            .show(ui, |plot_ui| {
                // Schody mají svislé úseky; bez allow_band(false) je egui_plot slije
                // do vyplněného pásu.
                plot_ui.line(
                    Line::new("ročně", yearly)
                        .color(YEARLY_COLOR)
                        .width(2.0)
                        .allow_band(false),
                );
                plot_ui.line(
                    Line::new("měsíčně", monthly)
                        .color(MONTHLY_COLOR)
                        .width(2.0)
                        .allow_band(false),
                );
                plot_ui.line(
                    Line::new("spojitě", continuous)
                        .color(CONTINUOUS_COLOR)
                        .width(2.0),
                );
            });
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(SIDE_WIDTH);
                // „po 1 roce“, ale „po 2 letech“, „po 10 letech“
                let period = if years == 1.0 {
                    "po 1 roce".to_owned()
                } else {
                    format!("po {} letech", format_number(years, 0))
                };
                ui.label(RichText::new(format!("Zůstatek {period}")).strong());
                ui.add_space(4.0);
                egui::Grid::new("l03_interest_table")
                    .num_columns(2)
                    .spacing([14.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        for (name, per_year, color) in [
                            ("ročně", 1, Some(YEARLY_COLOR)),
                            ("čtvrtletně", 4, None),
                            ("měsíčně", 12, Some(MONTHLY_COLOR)),
                            ("denně", 365, None),
                        ] {
                            let mut text = RichText::new(name);
                            if let Some(color) = color {
                                text = text.color(color);
                            }
                            ui.label(text);
                            ui.label(format_number(
                                growth::compound(principal, rate, per_year, years),
                                2,
                            ));
                            ui.end_row();
                        }
                        ui.label(RichText::new("spojitě").color(CONTINUOUS_COLOR));
                        ui.label(format_number(growth::continuous(principal, rate, years), 2));
                        ui.end_row();
                    });
                ui.add_space(8.0);
                ui.label(format!(
                    "Spojité úročení: dy/dt = {}·y. Za rok přibude e^{} − 1 = {} %.",
                    format_number(rate, 3),
                    format_number(rate, 3),
                    format_number(100.0 * (rate.exp() - 1.0), 3),
                ));
            });
        });
    }
}

impl Lesson for GrowthLesson {
    fn id(&self) -> &'static str {
        "l03"
    }

    fn title(&self) -> &'static str {
        "3. Růst, rozpad a úročení"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.mode, Mode::Growth, "Růst a rozpad");
            ui.selectable_value(&mut self.mode, Mode::Interest, "Úročení");
        });
        ui.add_space(6.0);
        match self.mode {
            Mode::Growth => self.growth_ui(ui),
            Mode::Interest => self.interest_ui(ui),
        }
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        match scene_id {
            "l03-rust" => {}
            "l03-rozpad" => {
                self.k = -0.5;
                self.y0 = 4.0;
            }
            "l03-uroceni" => self.mode = Mode::Interest,
            "l03-uroceni-100" => {
                self.mode = Mode::Interest;
                self.principal = 1.0;
                self.rate_percent = 100.0;
                self.years = 1.0;
            }
            other => bail!("lesson l03 has no scene {other}"),
        }
        Ok(())
    }
}
