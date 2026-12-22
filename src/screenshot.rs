//! Pořizování screenshotů scén do učebnice.

use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::Context as _;

/// Jeden požadovaný screenshot: která scéna a kam ji uložit.
pub struct ScreenshotJob {
    pub scene_id: String,
    pub path: PathBuf,
}

/// Kolik snímků se vykreslí před pořízením screenshotu. Některé prvky (grafy, rozložení)
/// se ustálí až po pár snímcích.
const SETTLE_FRAMES: u32 = 5;

/// Co má aplikace v tomto snímku udělat.
pub enum Step<'a> {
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
pub struct ScreenshotRunner {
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

/// Uloží obrázek jako PNG (8 bitů na kanál, RGBA).
pub fn save_png(image: &egui::ColorImage, path: &Path) -> anyhow::Result<()> {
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
