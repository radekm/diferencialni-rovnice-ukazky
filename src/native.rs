//! Desktopová aplikace: příkazová řádka, logování na stderr, okno a pořizování screenshotů.

use std::io::IsTerminal as _;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context as _, bail};
use tracing::info;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::prelude::*;

use crate::screenshot::{Failure, ScreenshotApp, ScreenshotJob};
use crate::{app, lessons};

/// Velikost okna. Při pořizování screenshotů je pevná, aby obrázky v učebnici měly stejný rozměr.
const WINDOW_SIZE: [f32; 2] = [1280.0, 800.0];

/// Co má program udělat podle argumentů příkazové řádky.
enum Command {
    RunApp,
    ListScenes,
    Screenshots(Vec<ScreenshotJob>),
}

struct Args {
    log_level: LevelFilter,
    command: Command,
}

const USAGE: &str = "\
Použití:
  diffeq-lab [--log-level <úroveň>]
  diffeq-lab --list-scenes
  diffeq-lab --screenshot <scéna> <soubor.png>
  diffeq-lab --screenshot-all <adresář>

Úroveň logování: trace, debug, info (výchozí), warn, error.";

fn parse_args(mut args: impl Iterator<Item = String>) -> anyhow::Result<Args> {
    let mut log_level = LevelFilter::INFO;
    let mut command = Command::RunApp;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--log-level" => {
                let value = args.next().context("--log-level expects a value")?;
                log_level = value
                    .parse()
                    .with_context(|| format!("invalid log level: {value}"))?;
            }
            "--list-scenes" => command = Command::ListScenes,
            "--screenshot" => {
                let scene = args.next().context("--screenshot expects a scene id")?;
                let path = args.next().context("--screenshot expects an output file")?;
                lessons::find_scene(&scene)?;
                command = Command::Screenshots(vec![ScreenshotJob {
                    scene_id: scene,
                    path: PathBuf::from(path),
                }]);
            }
            "--screenshot-all" => {
                let dir = PathBuf::from(
                    args.next()
                        .context("--screenshot-all expects a directory")?,
                );
                let jobs = lessons::all_scene_ids()
                    .into_iter()
                    .map(|scene_id| ScreenshotJob {
                        path: dir.join(format!("{scene_id}.png")),
                        scene_id: scene_id.to_owned(),
                    })
                    .collect();
                command = Command::Screenshots(jobs);
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other => bail!("unknown argument: {other}\n\n{USAGE}"),
        }
    }

    Ok(Args { log_level, command })
}

/// Vstupní bod desktopové aplikace a příkazové řádky.
pub fn main() -> anyhow::Result<()> {
    let args = parse_args(std::env::args().skip(1))?;

    // Strukturované logování na stderr. Naše zprávy podle zvolené úrovně,
    // knihovny (wgpu, winit, …) jen varování a chyby, jinak jsou moc upovídané.
    let (writer, _log_guard) = tracing_appender::non_blocking(std::io::stderr());
    let filter = Targets::new()
        .with_target(env!("CARGO_CRATE_NAME"), args.log_level)
        .with_default(LevelFilter::WARN);
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(writer)
                // Barvy jen do terminálu, ne do souboru nebo roury.
                .with_ansi(std::io::stderr().is_terminal()),
        )
        .with(filter)
        .init();

    match args.command {
        Command::ListScenes => {
            for lesson in lessons::all_lessons() {
                for scene in lesson.scenes() {
                    println!("{}\t{}", scene.id, scene.description);
                }
            }
            Ok(())
        }
        Command::RunApp => run_window(None),
        Command::Screenshots(jobs) => {
            if jobs.is_empty() {
                bail!("there are no scenes to capture");
            }
            for job in &jobs {
                if let Some(parent) = job.path.parent() {
                    std::fs::create_dir_all(parent).with_context(|| {
                        format!("failed to create directory {}", parent.display())
                    })?;
                }
            }
            info!(count = jobs.len(), "capturing screenshots");
            run_window(Some(jobs))
        }
    }
}

/// Otevře okno aplikace. Když jsou zadané screenshoty, pořídí je a okno zase zavře.
fn run_window(screenshot_jobs: Option<Vec<ScreenshotJob>>) -> anyhow::Result<()> {
    let capturing = screenshot_jobs.is_some();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Diferenciální rovnice")
        .with_inner_size(WINDOW_SIZE);
    if capturing {
        viewport = viewport.with_resizable(false);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    // Chyba při ukládání screenshotu se musí dostat ven z okna, aby program skončil s chybou.
    let failure = Failure::default();
    let failure_for_app = Arc::clone(&failure);

    eframe::run_native(
        "diffeq-lab",
        options,
        Box::new(move |cc| {
            let app = app::DiffEqApp::new(cc);
            Ok(match screenshot_jobs {
                Some(jobs) => Box::new(ScreenshotApp::new(app, jobs, failure_for_app)),
                None => Box::new(app),
            })
        }),
    )
    .map_err(|err| anyhow::anyhow!("failed to run the window: {err}"))?;

    let failure = failure
        .lock()
        .map_err(|_| anyhow::anyhow!("screenshot failure state is poisoned"))?
        .take();
    if let Some(message) = failure {
        bail!(message);
    }
    if capturing {
        info!("all screenshots saved");
    }
    Ok(())
}
