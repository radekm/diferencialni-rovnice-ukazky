//! Úvodní stránka aplikace: co program umí a jak ho používat.

use anyhow::bail;
use egui_plot::{Legend, Line, Plot};

use super::{Lesson, Scene, axis_label, format_number};

const SCENES: &[Scene] = &[Scene {
    id: "uvod",
    description: "Úvodní stránka aplikace",
}];

/// Úvodní stránka s ukázkovým grafem: několik řešení logistické rovnice dy/dt = y(1 − y).
pub struct Intro {
    /// Počet zobrazených řešení (různých počátečních hodnot).
    curve_count: usize,
}

impl Default for Intro {
    fn default() -> Self {
        Self { curve_count: 5 }
    }
}

/// Přesné řešení logistické rovnice dy/dt = y(1 − y) s počáteční hodnotou y(0) = y0.
fn logistic(t: f64, y0: f64) -> f64 {
    1.0 / (1.0 + (1.0 - y0) / y0 * (-t).exp())
}

impl Lesson for Intro {
    fn id(&self) -> &'static str {
        "uvod"
    }

    fn title(&self) -> &'static str {
        "Úvod"
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.label(
            "Tento program patří k učebnici diferenciálních rovnic v adresáři guide. \
             Každá lekce v levém panelu má svou vizualizaci, se kterou si můžeš hrát.",
        );
        ui.add_space(8.0);
        ui.add(egui::Slider::new(&mut self.curve_count, 1..=10).text("počet křivek"));
        ui.add_space(8.0);

        Plot::new("intro_plot")
            .legend(Legend::default())
            .include_y(0.0)
            .include_y(1.1)
            // Popisky os s desetinnou čárkou.
            .x_axis_formatter(axis_label)
            .y_axis_formatter(axis_label)
            .show(ui, |plot_ui| {
                for i in 0..self.curve_count {
                    // Počáteční hodnoty rovnoměrně mezi 0 a 1 (bez krajních bodů).
                    let y0 = (i as f64 + 1.0) / (self.curve_count as f64 + 1.0);
                    let points: Vec<[f64; 2]> = (0..=200)
                        .map(|k| {
                            let t = -2.0 + 10.0 * k as f64 / 200.0;
                            [t, logistic(t, y0)]
                        })
                        .collect();
                    plot_ui.line(Line::new(
                        format!("y(0) = {}", format_number(y0, 2)),
                        points,
                    ));
                }
            });
    }

    fn scenes(&self) -> &'static [Scene] {
        SCENES
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        match scene_id {
            "uvod" => *self = Self::default(),
            other => bail!("intro has no scene {other}"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logistic_starts_at_initial_value() {
        assert!((logistic(0.0, 0.3) - 0.3).abs() < 1e-12);
    }

    #[test]
    fn logistic_satisfies_equation() {
        // Derivaci odhadneme symetrickým rozdílem a porovnáme s pravou stranou y(1 − y).
        let (t, y0, h) = (0.7, 0.2, 1e-5);
        let derivative = (logistic(t + h, y0) - logistic(t - h, y0)) / (2.0 * h);
        let y = logistic(t, y0);
        assert!((derivative - y * (1.0 - y)).abs() < 1e-8);
    }
}
