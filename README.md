# Diferenciální rovnice: učebnice a ukázky

Česká učebnice základů diferenciálních rovnic (od směrového pole až k modelu Black–Scholes)
a k ní desktopová aplikace s interaktivními vizualizacemi (Rust, egui).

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

## Kontroly

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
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
