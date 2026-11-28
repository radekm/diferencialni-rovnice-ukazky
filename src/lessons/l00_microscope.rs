//! Lekce 0: kalkulový mikroskop.
//!
//! Přibližujeme okolí bodu na grafu funkce. Čím větší zvětšení, tím víc graf vypadá
//! jako přímka (tečna). Program neumí pracovat s nekonečně malými čísly, takže místo dx
//! používá malé reálné Δx = 1 / zvětšení.

use anyhow::bail;
use egui::{Align2, Color32, RichText};
use egui_plot::{LineStyle, Plot, PlotBounds, PlotPoint, Points, Text};

use super::{Lesson, Scene, axis_label, format_number, format_significant};
use crate::math::microscope::{MicroscopeView, SampleFunction};

const SCENES: &[Scene] = &[
    Scene {
        id: "l00-mikroskop-1",
        description: "y = x² u bodu x₀ = 1 bez zvětšení (Δx = 1)",
    },
    Scene {
        id: "l00-mikroskop-10",
        description: "y = x² u bodu x₀ = 1, zvětšení 10× (Δx = 0,1)",
    },
    Scene {
        id: "l00-mikroskop-100",
        description: "y = x² u bodu x₀ = 1, zvětšení 100× (Δx = 0,01)",
    },
    Scene {
        id: "l00-exponenciala",
        description: "y = eˣ u bodu x₀ = 0, zvětšení 100×: sklon je 1",
    },
];

const CURVE_COLOR: Color32 = Color32::from_rgb(31, 119, 180);
const TANGENT_COLOR: Color32 = Color32::from_rgb(120, 120, 120);
const STEP_COLOR: Color32 = Color32::from_rgb(44, 160, 44);
const ERROR_COLOR: Color32 = Color32::from_rgb(214, 39, 40);

/// Šířka panelu s čísly vpravo od grafu.
const NUMBERS_WIDTH: f32 = 330.0;

pub struct Microscope {
    function: SampleFunction,
    x0: f64,
    /// Zvětšení mikroskopu; krok je Δx = 1 / zvětšení.
    zoom: f64,
    show_tangent: bool,
}

impl Default for Microscope {
    fn default() -> Self {
        Self {
            function: SampleFunction::Square,
            x0: 1.0,
            zoom: 1.0,
            show_tangent: true,
        }
    }
}

impl Microscope {
    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Funkce:");
            egui::ComboBox::from_id_salt("l00_function")
                .selected_text(self.function.label())
                .show_ui(ui, |ui| {
                    for function in SampleFunction::ALL {
                        ui.selectable_value(&mut self.function, function, function.label());
                    }
                });
            ui.add_space(16.0);
            ui.add(
                egui::Slider::new(&mut self.x0, -2.0..=2.0)
                    .text("bod x₀")
                    .step_by(0.1)
                    .custom_formatter(|value, _| format_number(value, 1)),
            );
            ui.add_space(16.0);
            ui.add(
                egui::Slider::new(&mut self.zoom, 1.0..=10_000.0)
                    .logarithmic(true)
                    .text("zvětšení")
                    .custom_formatter(|value, _| format!("{}×", format_significant(value, 3))),
            );
            ui.add_space(16.0);
            ui.checkbox(&mut self.show_tangent, "tečna");
        });
    }

    fn numbers(&self, ui: &mut egui::Ui, view: &MicroscopeView) {
        let row = |ui: &mut egui::Ui, name: &str, value: f64, color: Option<Color32>| {
            let mut text = RichText::new(name);
            if let Some(color) = color {
                text = text.color(color);
            }
            ui.label(text);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.monospace(format_significant(value, 4));
            });
            ui.end_row();
        };

        ui.label(RichText::new("Co vidíme pod mikroskopem").strong());
        ui.add_space(4.0);
        egui::Grid::new("l00_numbers")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                row(ui, "krok Δx", view.dx, Some(STEP_COLOR));
                row(ui, "změna Δy = f(x₀+Δx) − f(x₀)", view.dy, Some(STEP_COLOR));
                row(ui, "sklon sečny Δy/Δx", view.ratio(), None);
                row(ui, "sklon tečny f′(x₀)", view.slope, None);
                row(ui, "změna podle tečny f′(x₀)·Δx", view.tangent_dy, None);
                row(ui, "odchylka od tečny", view.error, Some(ERROR_COLOR));
                row(
                    ui,
                    "odchylka / (Δx)²",
                    view.error / (view.dx * view.dx),
                    None,
                );
            });
        ui.add_space(8.0);
        ui.label(
            "Zvětši 10× a krok Δx se zmenší 10×. Odchylka od tečny se ale zmenší zhruba \
             100×, protože je úměrná (Δx)². Pod silným mikroskopem proto křivka splyne \
             s tečnou.",
        );
    }

    fn plot(&self, ui: &mut egui::Ui, view: &MicroscopeView, width: f32, height: f32) {
        let width = width.max(200.0);
        let height = height.max(200.0);
        let aspect = f64::from(height / width);

        // Okno grafu: střed mezi body P a Q, stejné měřítko na obou osách, aby sklony
        // vypadaly tak, jak opravdu jsou. Musí se vejít oba body i s okrajem.
        let center_x = view.x0 + view.dx / 2.0;
        let center_y = view.y0 + view.dy / 2.0;
        let half_height = (1.2 * view.dx * aspect).max(0.65 * view.dy.abs());
        let half_width = half_height / aspect;
        let bounds = PlotBounds::from_min_max(
            [center_x - half_width, center_y - half_height],
            [center_x + half_width, center_y + half_height],
        );

        let function = self.function;
        let curve: Vec<[f64; 2]> = (0..=400)
            .map(|i| {
                let x = center_x - half_width + 2.0 * half_width * f64::from(i) / 400.0;
                [x, function.value(x)]
            })
            .collect();
        let x_left = center_x - half_width;
        let x_right = center_x + half_width;
        let x1 = view.x0 + view.dx;
        // Popisky kousek vedle úseček (v jednotkách grafu).
        let offset = 0.04 * half_width;

        Plot::new("l00_plot")
            .width(width)
            .height(height)
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .allow_boxed_zoom(false)
            .allow_double_click_reset(false)
            .x_axis_formatter(axis_label)
            .y_axis_formatter(axis_label)
            .show(ui, |plot_ui| {
                plot_ui.set_plot_bounds(bounds);
                plot_ui.line(
                    egui_plot::Line::new(function.label(), curve)
                        .color(CURVE_COLOR)
                        .width(2.5),
                );
                if self.show_tangent {
                    plot_ui.line(
                        egui_plot::Line::new(
                            "tečna",
                            vec![
                                [x_left, view.tangent_at(x_left)],
                                [x_right, view.tangent_at(x_right)],
                            ],
                        )
                        .color(TANGENT_COLOR)
                        .style(LineStyle::dashed_loose())
                        .width(1.5),
                    );
                    plot_ui.line(
                        egui_plot::Line::new(
                            "odchylka",
                            vec![[x1, view.y0 + view.tangent_dy], [x1, view.y0 + view.dy]],
                        )
                        .color(ERROR_COLOR)
                        .width(4.0),
                    );
                }
                // Δx a Δy jako dvě samostatné úsečky. (Lomenou čáru se svislým úsekem by
                // egui_plot bez allow_band(false) slil do vyplněného pásu.)
                for (name, segment) in [
                    ("Δx", vec![[view.x0, view.y0], [x1, view.y0]]),
                    ("Δy", vec![[x1, view.y0], [x1, view.y0 + view.dy]]),
                ] {
                    plot_ui.line(
                        egui_plot::Line::new(name, segment)
                            .color(STEP_COLOR)
                            .width(2.0),
                    );
                }
                plot_ui.points(
                    Points::new("body", vec![[view.x0, view.y0], [x1, view.y0 + view.dy]])
                        .color(Color32::BLACK)
                        .radius(5.0),
                );
                let label = |plot_ui: &mut egui_plot::PlotUi<'_>, x, y, text: &str, anchor| {
                    plot_ui.text(
                        Text::new(
                            text.to_owned(),
                            PlotPoint::new(x, y),
                            RichText::new(text).size(18.0),
                        )
                        .anchor(anchor)
                        .color(Color32::BLACK),
                    );
                };
                label(
                    plot_ui,
                    view.x0 - offset,
                    view.y0,
                    "P",
                    Align2::RIGHT_BOTTOM,
                );
                label(
                    plot_ui,
                    x1 - offset,
                    view.y0 + view.dy,
                    "Q",
                    Align2::RIGHT_BOTTOM,
                );
                label(
                    plot_ui,
                    center_x,
                    view.y0 - offset,
                    "Δx",
                    Align2::CENTER_TOP,
                );
                label(plot_ui, x1 + offset, center_y, "Δy", Align2::LEFT_CENTER);
            });
    }
}

impl Lesson for Microscope {
    fn id(&self) -> &'static str {
        "l00"
    }

    fn title(&self) -> &'static str {
        "0. Kalkulový mikroskop"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.label(
            "Bod P leží na grafu, bod Q o krok Δx dál. Zvyšuj zvětšení a sleduj, jak se \
             křivka mezi P a Q narovnává a splývá s tečnou.",
        );
        ui.add_space(6.0);
        self.controls(ui);
        ui.add_space(6.0);

        let view = MicroscopeView::new(self.function, self.x0, 1.0 / self.zoom);
        let available = ui.available_size();
        ui.horizontal_top(|ui| {
            self.plot(ui, &view, available.x - NUMBERS_WIDTH - 16.0, available.y);
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(NUMBERS_WIDTH);
                self.numbers(ui, &view);
            });
        });
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        *self = Self::default();
        match scene_id {
            "l00-mikroskop-1" => {}
            "l00-mikroskop-10" => self.zoom = 10.0,
            "l00-mikroskop-100" => self.zoom = 100.0,
            "l00-exponenciala" => {
                self.function = SampleFunction::Exp;
                self.x0 = 0.0;
                self.zoom = 100.0;
            }
            other => bail!("lesson l00 has no scene {other}"),
        }
        Ok(())
    }
}
