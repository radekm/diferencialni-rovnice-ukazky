//! Hlavní okno aplikace: postranní panel se seznamem lekcí a plocha vybrané lekce.

use std::sync::{Arc, Mutex};

use crate::lessons::{self, Lesson};
use crate::screenshot::{ScreenshotJob, ScreenshotRunner, Step};

pub struct DiffEqApp {
    lessons: Vec<Box<dyn Lesson>>,
    selected: usize,
    /// Je nastavené jen v režimu pořizování screenshotů.
    screenshots: Option<ScreenshotRunner>,
    /// Sem se zapíše chyba, kvůli které má program skončit neúspěchem.
    failure: Arc<Mutex<Option<String>>>,
}

impl DiffEqApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        screenshot_jobs: Option<Vec<ScreenshotJob>>,
        failure: Arc<Mutex<Option<String>>>,
    ) -> Self {
        // Učebnice používá světlé téma, aplikace taky.
        cc.egui_ctx.set_theme(egui::Theme::Light);
        cc.egui_ctx.set_fonts(font_definitions());
        Self {
            lessons: lessons::all_lessons(),
            selected: 0,
            screenshots: screenshot_jobs.map(ScreenshotRunner::new),
            failure,
        }
    }

    /// Zaznamená chybu a zavře okno.
    fn fail(&self, ctx: &egui::Context, error: &anyhow::Error) {
        tracing::error!(error = format!("{error:#}"), "screenshot failed");
        if let Ok(mut failure) = self.failure.lock() {
            *failure = Some(format!("{error:#}"));
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Jeden krok režimu screenshotů. Vrací `false`, pokud se má okno zavřít.
    fn screenshot_step(&mut self, ctx: &egui::Context) -> bool {
        let Some(runner) = self.screenshots.as_mut() else {
            return true;
        };
        let slot = runner.capture_slot();
        let step = match runner.step() {
            Ok(step) => step,
            Err(error) => {
                self.fail(ctx, &error);
                return false;
            }
        };
        match step {
            Step::ApplyScene(scene_id) => {
                let scene_id = scene_id.to_owned();
                if let Err(error) = self.apply_scene(&scene_id) {
                    self.fail(ctx, &error);
                    return false;
                }
            }
            Step::Wait => {}
            Step::RequestCapture => {
                ctx.request_screenshot(move |image| {
                    if let Ok(mut slot) = slot.lock() {
                        *slot = Some(image);
                    }
                });
            }
            Step::Finished => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return false;
            }
        }
        // Screenshot dorazí asynchronně, takže je potřeba pořád překreslovat.
        ctx.request_repaint();
        true
    }

    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()> {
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
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        // Při pořizování screenshotů se myš nesmí projevit (např. zaměřovačem v grafu).
        if self.screenshots.is_some() {
            raw_input.events.retain(|event| {
                !matches!(
                    event,
                    egui::Event::PointerMoved(_)
                        | egui::Event::MouseMoved(_)
                        | egui::Event::PointerButton { .. }
                        | egui::Event::MouseWheel { .. }
                )
            });
            raw_input.events.push(egui::Event::PointerGone);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.screenshot_step(&ctx) {
            return;
        }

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
