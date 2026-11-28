# Diferenciální rovnice: učebnice a ukázky

Česká učebnice základů diferenciálních rovnic (od směrového pole až k modelu Black–Scholes)
a k ní desktopová aplikace s interaktivními vizualizacemi (Rust, egui).

- Učebnice: [guide/README.md](guide/README.md)
- Pravidla projektu: [AGENTS.md](AGENTS.md), plán: [PLAN.md](PLAN.md)

## Spuštění

```sh
cargo run --release                                        # aplikace
cargo run --release -- --list-scenes                       # seznam scén pro screenshoty
cargo run --release -- --screenshot <scéna> <soubor.png>   # screenshot jedné scény
cargo run --release -- --screenshot-all guide/img          # všechny screenshoty
cargo run --release -- --log-level debug                   # podrobnější logování na stderr
```

Na počítači bez monitoru se screenshoty generují pod Xvfb:
`xvfb-run -a -s "-screen 0 1600x1000x24" cargo run --release -- --screenshot-all guide/img`.
