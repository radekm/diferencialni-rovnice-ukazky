# Diferenciální rovnice: učebnice a ukázky

Česká učebnice základů diferenciálních rovnic (od směrového pole až k modelu Black–Scholes)
a k ní aplikace s interaktivními vizualizacemi (Rust, egui) pro počítač i webový prohlížeč.

- **[Spustit aplikaci v prohlížeči](https://radekm.github.io/diferencialni-rovnice-ukazky/)**
  (bez instalace; potřebuje WebGPU nebo WebGL 2 a hodí se větší obrazovka)
- Učebnice: [guide/README.md](guide/README.md)
- Pravidla projektu: [AGENTS.md](AGENTS.md), plán: [PLAN.md](PLAN.md)

![Úvodní stránka aplikace](guide/img/uvod.png)

## Spuštění

Potřebuješ Rust 1.95 nebo novější. Na Linuxu aplikace používá X11; pod Waylandem běží přes XWayland.

```sh
cargo run --release                                        # aplikace
cargo run --release -- --list-scenes                       # seznam scén pro screenshoty
cargo run --release -- --screenshot <scéna> <soubor.png>   # screenshot jedné scény
cargo run --release -- --screenshot-all guide/img          # všechny screenshoty
cargo run --release -- --log-level debug                   # podrobnější logování na stderr
```

Na počítači bez monitoru se screenshoty generují pod Xvfb:
`xvfb-run -a -s "-screen 0 1600x1000x24" cargo run --release -- --screenshot-all guide/img`.

### Webová verze

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
web/build.sh                                               # výsledek je v target/web
python3 -m http.server -d target/web 8000                  # http://localhost:8000
```

Verze `wasm-bindgen-cli` musí být stejná jako verze `wasm-bindgen` v `Cargo.lock`. Po pushi na
`master` web sestaví a nasadí na GitHub Pages GitHub Actions, pokud projdou všechny kontroly.

## Kontroly

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings   # webová verze
```

Stejné kontroly spouští GitHub Actions po každém pushi na `master` (`.github/workflows/ci.yml`).
Testy mimo jiné vykreslí všechny scény bez okna a zkontrolují zápis vzorců v učebnici.

## Licence

© 2026 Radek Micek

- **Program** (všechno kromě níže uvedených adresářů): [licence zlib](LICENSE).
- **Učebnice** (adresář `guide/`, texty i obrázky):
  [Creative Commons Uveďte původ 4.0 Mezinárodní (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/deed.cs),
  plné znění je v [guide/LICENSE](guide/LICENSE).
- **Písmo Inter** (`assets/fonts/`): [SIL Open Font License](assets/fonts/Inter-OFL.txt), autoři písma Inter.
