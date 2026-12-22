//! Pořizování screenshotů scén do učebnice.

use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::Context as _;

use crate::app::DiffEqApp;

/// Jeden požadovaný screenshot: která scéna a kam ji uložit.
pub struct ScreenshotJob {
    pub scene_id: String,
    pub path: PathBuf,
}

/// Kolik snímků se vykreslí před pořízením screenshotu. Některé prvky (grafy, rozložení)
/// se ustálí až po pár snímcích.
const SETTLE_FRAMES: u32 = 5;

/// Co má aplikace v tomto snímku udělat.
enum Step<'a> {
    /// Přepnout na lekci a nastavit scénu (první snímek nové úlohy).
    ApplyScene(&'a str),
    /// Jen vykreslit a počkat.
    Wait,
    /// Požádat integraci o screenshot.
    RequestCapture,
    /// Všechny screenshoty jsou hotové, okno se má zavřít.
    Finished,
}

/// Stavový automat, který postupně projde všechny úlohy.
struct ScreenshotRunner {
    jobs: Vec<ScreenshotJob>,
    current: usize,
    frames: u32,
    requested: bool,
    /// Sem callback screenshotu uloží obrázek.
    captured: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
}

impl ScreenshotRunner {
    pub fn new(jobs: Vec<ScreenshotJob>) -> Self {
        Self {
            jobs,
            current: 0,
            frames: 0,
            requested: false,
            captured: Arc::new(Mutex::new(None)),
        }
    }

    /// Slot, do kterého má callback screenshotu uložit obrázek.
    pub fn capture_slot(&self) -> Arc<Mutex<Option<Arc<egui::ColorImage>>>> {
        Arc::clone(&self.captured)
    }

    /// Volá se na začátku každého snímku. Uloží hotový screenshot, pokud už dorazil,
    /// a řekne, co dělat dál.
    pub fn step(&mut self) -> anyhow::Result<Step<'_>> {
        let image = self
            .captured
            .lock()
            .map_err(|_| anyhow::anyhow!("screenshot slot is poisoned"))?
            .take();
        if let Some(image) = image {
            let job = &self.jobs[self.current];
            save_png(&image, &job.path)?;
            tracing::info!(scene = %job.scene_id, path = %job.path.display(), "screenshot saved");
            self.current += 1;
            self.frames = 0;
            self.requested = false;
        }

        let Some(job) = self.jobs.get(self.current) else {
            return Ok(Step::Finished);
        };
        self.frames += 1;
        Ok(if self.frames == 1 {
            Step::ApplyScene(&job.scene_id)
        } else if self.frames > SETTLE_FRAMES && !self.requested {
            self.requested = true;
            Step::RequestCapture
        } else {
            Step::Wait
        })
    }
}

/// Místo pro chybu, kvůli které má program skončit neúspěchem.
pub type Failure = Arc<Mutex<Option<String>>>;

/// Aplikace, která sama projde zadané scény, uloží jejich obrázky a zavře se.
pub struct ScreenshotApp {
    app: DiffEqApp,
    runner: ScreenshotRunner,
    failure: Failure,
}

impl ScreenshotApp {
    pub fn new(app: DiffEqApp, jobs: Vec<ScreenshotJob>, failure: Failure) -> Self {
        Self {
            app,
            runner: ScreenshotRunner::new(jobs),
            failure,
        }
    }

    /// Jeden krok pořizování. Vrací `false`, když je hotovo a okno se má zavřít.
    fn advance(&mut self, ctx: &egui::Context) -> anyhow::Result<bool> {
        let slot = self.runner.capture_slot();
        match self.runner.step()? {
            Step::ApplyScene(scene_id) => self.app.apply_scene(scene_id)?,
            Step::Wait => {}
            Step::RequestCapture => {
                ctx.request_screenshot(move |image| {
                    if let Ok(mut slot) = slot.lock() {
                        *slot = Some(image);
                    }
                });
            }
            Step::Finished => return Ok(false),
        }
        Ok(true)
    }
}

impl eframe::App for ScreenshotApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        // Myš se na screenshotech nesmí projevit (např. zaměřovačem v grafu).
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

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        match self.advance(&ctx) {
            Ok(true) => {
                // Screenshot dorazí asynchronně, takže je potřeba pořád překreslovat.
                ctx.request_repaint();
                self.app.ui(ui, frame);
            }
            Ok(false) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(error) => {
                tracing::error!(error = format!("{error:#}"), "screenshot failed");
                if let Ok(mut failure) = self.failure.lock() {
                    *failure = Some(format!("{error:#}"));
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

/// Uloží obrázek jako PNG (8 bitů na kanál, RGBA).
fn save_png(image: &egui::ColorImage, path: &Path) -> anyhow::Result<()> {
    let [width, height] = image.resolution();
    let file =
        File::create(path).with_context(|| format!("failed to create {}", path.display()))?;
    let mut encoder = png::Encoder::new(
        BufWriter::new(file),
        u32::try_from(width).context("image is too wide")?,
        u32::try_from(height).context("image is too tall")?,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .context("failed to write PNG header")?;
    let data: Vec<u8> = image
        .pixels()
        .iter()
        .flat_map(|pixel| pixel.to_srgba_unmultiplied())
        .collect();
    writer
        .write_image_data(&data)
        .with_context(|| format!("failed to write {}", path.display()))?;
    writer.finish().context("failed to finish PNG")?;
    Ok(())
}
