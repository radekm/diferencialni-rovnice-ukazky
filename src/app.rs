//! Hlavní okno aplikace: postranní panel se seznamem lekcí a plocha vybrané lekce.

use std::sync::Arc;

use crate::lessons::{self, Lesson};

pub struct DiffEqApp {
    lessons: Vec<Box<dyn Lesson>>,
    selected: usize,
}

impl DiffEqApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Učebnice používá světlé téma, aplikace taky.
        cc.egui_ctx.set_theme(egui::Theme::Light);
        cc.egui_ctx.set_fonts(font_definitions());
        Self {
            lessons: lessons::all_lessons(),
            selected: 0,
        }
    }

    /// Vybere lekci, do které scéna patří, a nastaví ji.
    pub fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
        let index = lessons::find_scene(scene_id)?;
        self.selected = index;
        self.lessons[index].apply_scene(scene_id)?;
        tracing::debug!(scene = scene_id, "scene applied");
        Ok(())
    }
}

/// Písmo Inter (licence SIL OFL, viz `assets/fonts/Inter-OFL.txt`). Má češtinu, řečtinu
/// i matematické symboly (∂, ∫, √, ≈, …), které v lekcích potřebujeme.
const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");

/// Inter se použije pro proporcionální i neproporcionální text. Písmo s pevnou šířkou
/// znaků zatím nepotřebujeme.
pub fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::empty();
    fonts.font_data.insert(
        "inter".to_owned(),
        Arc::new(egui::FontData::from_static(INTER_REGULAR)),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts.families.insert(family, vec!["inter".to_owned()]);
    }
    fonts
}

impl eframe::App for DiffEqApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("lesson_list")
            .resizable(false)
            .exact_size(220.0)
            .show(ui, |ui| {
                ui.add_space(8.0);
                ui.heading("Lekce");
                ui.separator();
                for (index, lesson) in self.lessons.iter().enumerate() {
                    if ui
                        .selectable_label(self.selected == index, lesson.title())
                        .clicked()
                        && self.selected != index
                    {
                        self.selected = index;
                        tracing::info!(lesson = lesson.id(), "lesson selected");
                    }
                }
            });

        egui::CentralPanel::default().show(ui, |ui| {
            let lesson = &mut self.lessons[self.selected];
            ui.heading(lesson.title());
            ui.separator();
            lesson.ui(ui);
        });
    }
}
