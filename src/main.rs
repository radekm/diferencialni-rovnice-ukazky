//! Diffeq Lab: interaktivní vizualizace k učebnici diferenciálních rovnic.
//!
//! Program běží na počítači (`native`) i v prohlížeči (`web`, přeložený do WebAssembly).
//! Lekce a numerika jsou pro obě varianty stejné.

// Scény a jejich popisy používá jen příkazová řádka, která ve webové verzi není.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

mod app;
mod guide_check;
mod lessons;
mod math;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
mod screenshot;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> anyhow::Result<()> {
    native::main()
}

#[cfg(target_arch = "wasm32")]
fn main() {
    web::main();
}
