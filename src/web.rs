//! Webová verze: spuštění aplikace v plátně na stránce `web/index.html` a logování do konzole
//! prohlížeče.

use std::io::{self, Write};

use anyhow::{Context as _, anyhow};
use eframe::wasm_bindgen::{JsCast as _, JsValue};
use eframe::web_sys;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::prelude::*;

use crate::app::DiffEqApp;

/// Identifikátory prvků na stránce `web/index.html`.
const CANVAS_ID: &str = "app";
const STATUS_ID: &str = "status";

/// Vstupní bod webové aplikace.
pub fn main() {
    initialize_logging();
    wasm_bindgen_futures::spawn_local(async {
        match start().await {
            Ok(()) => {
                tracing::info!("web application started");
                // Aplikace už kreslí, text „Načítám“ může pryč.
                if let Some(status) = element(STATUS_ID) {
                    status.remove();
                }
            }
            Err(error) => {
                tracing::error!(error = format!("{error:#}"), "web application failed");
                if let Some(status) = element(STATUS_ID) {
                    status.set_text_content(Some(
                        "Aplikaci se nepodařilo spustit. Prohlížeč musí podporovat WebGPU nebo \
                         WebGL 2. Zkus novější prohlížeč, nebo zapni hardwarovou akceleraci.",
                    ));
                }
            }
        }
    });
}

async fn start() -> anyhow::Result<()> {
    let canvas = element(CANVAS_ID)
        .context("canvas element not found")?
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .map_err(|_| anyhow!("element is not a canvas"))?;
    eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(|cc| Ok(Box::new(DiffEqApp::new(cc)))),
        )
        .await
        .map_err(|error| anyhow!("failed to start eframe: {error:?}"))
}

fn element(id: &str) -> Option<web_sys::Element> {
    web_sys::window()?.document()?.get_element_by_id(id)
}

/// Stejné strukturované logování jako na počítači, jen místo stderr do konzole prohlížeče.
/// Bez časů: čas ke zprávám přidává konzole a systémové hodiny ve WebAssembly nejsou.
fn initialize_logging() {
    let filter = Targets::new()
        .with_target(env!("CARGO_CRATE_NAME"), LevelFilter::INFO)
        .with_default(LevelFilter::WARN);
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(ConsoleWriter::default)
                .with_ansi(false)
                .without_time(),
        )
        .with(filter)
        .init();
}

/// Nasbírá jednu zprávu a při zahození ji vypíše do konzole.
#[derive(Default)]
struct ConsoleWriter(Vec<u8>);

impl Write for ConsoleWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for ConsoleWriter {
    fn drop(&mut self) {
        let message = String::from_utf8_lossy(&self.0);
        web_sys::console::log_1(&JsValue::from_str(message.trim_end()));
    }
}
