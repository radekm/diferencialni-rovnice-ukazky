# Diferenciální rovnice: učebnice s programem

Tahle učebnice tě provede základy diferenciálních rovnic, od úplného začátku až k modelu
Black–Scholes pro oceňování opcí. Předpokládá jen, že víš, co je derivace. Všechno ostatní
(integrály, fyziku, pravděpodobnost, finance) si vysvětlíme cestou.

Ke každé lekci patří vizualizace v programu `diffeq-lab`. Učebnice ti vždy řekne, co si v něm
máš vyzkoušet.

## Obsah

| # | Lekce |
|---|-------|
| 0 | [Kalkulový mikroskop (opakování infinitezimálů)](00-kalkulovy-mikroskop.md) |
| 1 | Co je diferenciální rovnice |
| 2 | Eulerova metoda a integrál |
| 3 | Separace proměnných, exponenciála, logaritmus |
| 4 | Lineární rovnice 1. řádu a rovnováha |
| 5 | Soustavy rovnic |
| 6 | Šíření nemoci (model SIR) |
| 7 | Rovnice 2. řádu: kmitání |
| 8 | Jak přesné jsou numerické metody |
| 9 | Parciální derivace a rovnice vedení tepla |
| 10 | Náhoda a Brownův pohyb |
| 11 | Stochastické diferenciální rovnice a Itôovo lemma |
| 12 | Opce |
| 13 | Black–Scholes |

Hotové lekce budou v tabulce odkazované.

## Jak číst

Každá lekce má stejnou stavbu:

1. **Výklad**: čti pomalu, s tužkou a papírem. Když text řekne „ověř si“, opravdu si to
   dopočítej.
2. **Vyzkoušej v programu**: otevři v programu danou lekci a udělej, co text popisuje.
3. **Kontrolní otázky**: krátké otázky na porozumění. Řešení je schované pod „Řešení“,
   rozklikni ho až po tom, co si odpovíš sám.
4. **Cvičení**: delší úlohy, taky s plným řešením.
5. **Shrnutí**: to nejdůležitější na jednom místě.

## Jak spustit program

Potřebuješ [Rust](https://www.rust-lang.org/tools/install). V kořeni repozitáře spusť:

```sh
cargo run --release
```

V levém panelu si vybereš lekci, v hlavní části okna je její vizualizace.

Další možnosti (hlavně pro tvorbu učebnice):

```sh
cargo run --release -- --list-scenes                       # seznam scén pro screenshoty
cargo run --release -- --screenshot <scéna> <soubor.png>   # screenshot jedné scény
cargo run --release -- --screenshot-all guide/img          # všechny screenshoty
cargo run --release -- --log-level debug                   # podrobnější logování na stderr
```

## Slovníček

Doplňuje se postupně s každou lekcí.

| Pojem | Význam |
|-------|--------|
| infinitezimál | nekonečně malé číslo: větší než nula, ale menší než jakékoli kladné reálné číslo (lekce 0) |
| nekonečně blízká čísla | čísla, která se liší jen o infinitezimál; pouhé oko je nerozliší (lekce 0) |
| řád infinitezimálu | $dx$ je prvního řádu, $(dx)^2$ nebo $du\,dv$ druhého; vyšší řády vedle prvního zahazujeme (lekce 0) |
| diferenciál | nekonečně malá změna funkce: $d(f(x)) = f(x+dx) - f(x)$ (lekce 0) |
| derivace | poměr $dy/dx$; když je proměnnou čas, rychlost změny (lekce 0) |
| tečna | přímka, se kterou graf pod kalkulovým mikroskopem splývá; má sklon $f'(x)$ (lekce 0) |
| sečna | přímka procházející dvěma body grafu; její sklon je $\Delta y/\Delta x$ (lekce 0) |
| $\Delta x$ (delta x) | malá, ale obyčejná (reálná) změna; program ji používá místo $dx$ (lekce 0) |
