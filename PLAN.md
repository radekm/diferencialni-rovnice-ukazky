# Plán projektu

Pravidla jsou v [AGENTS.md](AGENTS.md). Tento soubor říká, **co** se bude dělat a v jakém pořadí.
Odškrtnuté položky jsou hotové.

## Výstupy

1. **Učebnice** `guide/`: 14 lekcí (0–13) v Markdownu, česky, se screenshoty, kontrolními
   otázkami a cvičeními s plnými řešeními.
2. **Aplikace**: jeden Rust crate, desktopová aplikace (eframe + egui + egui_plot), v níž má každá
   lekce svou interaktivní vizualizaci. Umí taky vygenerovat screenshoty do učebnice.

## Architektura aplikace

```
Cargo.toml
src/
  main.rs            # parsování argumentů, logování, spuštění okna nebo screenshotů
  app.rs             # hlavní okno: postranní panel se seznamem lekcí + plocha lekce
  screenshot.rs      # vykreslení scény a uložení PNG (crate png)
  lessons/
    mod.rs           # trait Lesson, seznam lekcí a scén
    l00_microscope.rs
    l01_slope_field.rs
    …
  math/              # čistá numerika bez egui, s testy
    ode.rs           # Euler, Heun, RK4 pro skaláry i soustavy
    pde.rs           # explicitní schéma pro rovnici vedení tepla
    rng.rs           # vlastní PRNG (např. xoshiro256**/PCG) + normální rozdělení (Box–Muller)
    stats.rs         # průměr, rozptyl, histogram, distribuční funkce normálního rozdělení
    finance.rs       # výplaty opcí, Black–Scholes vzorec, Monte Carlo, delta hedging
guide/
  README.md          # obsah, jak používat program, slovníček
  00-…md … 13-…md
  img/               # vygenerované screenshoty
```

### Trait lekce (náčrt)

```rust
pub trait Lesson {
    fn id(&self) -> &'static str;          // "l01"
    fn title(&self) -> &'static str;       // "Směrové pole"
    fn ui(&mut self, ui: &mut egui::Ui);   // ovládací prvky + grafy
    fn scenes(&self) -> &'static [Scene];  // pojmenované přednastavené stavy
    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()>;
}
```

### Příkazová řádka

- `diffeq-lab`: spustí aplikaci.
- `diffeq-lab --list-scenes`: vypíše všechny scény.
- `diffeq-lab --screenshot <scéna> <soubor.png>`: vykreslí jednu scénu a uloží PNG.
- `diffeq-lab --screenshot-all guide/img`: vygeneruje všechny screenshoty.
- `--log-level <trace|debug|info|warn|error>`

Screenshot se pořizuje přes `ViewportCommand::Screenshot` v eframe. Okno má pevnou velikost
a světlé téma. Na serveru bez monitoru se spouští pod Xvfb; wgpu tam použije OpenGL backend se softwarovým
rendererem Mesa llvmpipe (ověřeno).

## Osnova učebnice

Ke každé lekci: výklad → vyzkoušej v programu → kontrolní otázky → cvičení → shrnutí.

| # | Lekce | Hlavní obsah | Vizualizace v programu |
|---|-------|--------------|------------------------|
| 0 | Kalkulový mikroskop (opakování infinitezimálů) | $dx$, diferenciál, derivace jako $dy/dx$, zanedbávání vyšších řádů, číslo $e$, značení | „Mikroskop“: zoom na bod grafu, křivka se mění v přímku; $dx$, $dy$, tečna |
| 1 | Co je diferenciální rovnice | rovnice pro neznámou funkci, řešení, počáteční podmínka, směrové pole | Směrové pole několika rovnic, kliknutím se zadá počáteční bod a nakreslí řešení |
| 2 | Eulerova metoda a integrál | skládání malých kroků; integrál od základu jako součet $f(x)\,dx$; hlavní věta; DR $dy/dt = f(t)$ jako integrál | Eulerovy kroky s volitelnou délkou vs. přesné řešení; obdélníčky pod křivkou a jejich součet |
| 3 | Separace proměnných, exponenciála, logaritmus | $dy/dt = ky$, $\ln$ jako integrál $1/y$; růst, rozpad, poločas; úročení n-krát ročně vs. spojitě | Růst/rozpad s posuvníkem $k$; srovnání složeného a spojitého úročení |
| 4 | Lineární rovnice 1. řádu a rovnováha | $dy/dt = a y + b$, Newtonovo ochlazování (teplota vysvětlena od nuly), rovnováha, stabilita, logistický růst, fázová přímka | Ochlazování hrnku; fázová přímka $dy/dt = f(y)$ s šipkami a rovnováhami; logistická křivka |
| 5 | Soustavy rovnic | dvě provázané veličiny, dravec–kořist (Lotka–Volterra), fázová rovina, trajektorie | Časový průběh + fázový portrét, kliknutím počáteční stav |
| 6 | Šíření nemoci (model SIR) | S, I, R; rychlost nakažení $\beta$ a uzdravení $\gamma$; reprodukční číslo $R_0$; práh epidemie; očkování | Křivky S/I/R s posuvníky $\beta$, $\gamma$, podíl očkovaných; zobrazení $R_0$ a vrcholu epidemie |
| 7 | Rovnice 2. řádu: kmitání | fyzika od nuly (poloha, rychlost, zrychlení, síla, hmotnost, Newtonův zákon), pružina, harmonický oscilátor, tlumení, převod na soustavu 1. řádu | Animace závaží na pružině + graf polohy; posuvníky $m$, $k$, tlumení |
| 8 | Jak přesné jsou numerické metody | chyba Eulerovy metody, řád metody, Heunova metoda, Runge–Kutta 4 | Porovnání metod na stejné rovnici; graf chyby vs. délky kroku (log–log) |
| 9 | Parciální derivace a rovnice vedení tepla | funkce dvou proměnných, $\partial u/\partial t$, $\partial^2 u/\partial x^2$; teplo a jeho tok od nuly; odvození rovnice vedení tepla; numerické řešení na mřížce a jeho stabilita | Animace teploty v tyči z volitelného počátečního profilu; ukázka „vybuchnutí“ při příliš dlouhém kroku |
| 10 | Náhoda a Brownův pohyb | pravděpodobnost, střední hodnota, rozptyl, normální rozdělení; náhodná procházka; Brownův pohyb; proč $dW \sim \sqrt{dt}$ | Mnoho náhodných procházek; zjemňování kroku → Brownův pohyb; histogram vs. hustota normálního rozdělení; rozptyl roste s $t$ |
| 11 | Stochastické DR a Itôovo lemma | $dS = \mu S\,dt + \sigma S\,dW$; Taylorův rozvoj do 2. řádu; $(dW)^2 = dt$ („porušení“ pravidla o zanedbávání); geometrický Brownův pohyb a jeho řešení | Simulace cest akcie; histogram $S_T$; experiment „součet $(\Delta W)^2$ → $t$“ |
| 12 | Opce | co je akcie, úrok, bezriziková sazba; kupní/prodejní opce, výplata; arbitráž; replikace a zajištění (delta hedging) | Grafy výplat; simulace zajištění: chyba zajištění vs. četnost přenastavení |
| 13 | Black–Scholes | odvození PDE (Itô + zajištění + žádná arbitráž); převod na rovnici vedení tepla; vzorec; delta; srovnání s Monte Carlo | Cena opce v závislosti na $S$ a čase; Monte Carlo vs. vzorec; numerické řešení PDE vs. vzorec |

## Fáze a úkoly

### Fáze 0: Kostra
- [x] Naplánovat projekt, sepsat `AGENTS.md` a `PLAN.md`
- [x] `Cargo.toml` s povolenými závislostmi, kostra `main.rs`, logování na stderr
- [x] Hlavní okno: postranní panel lekcí, světlé téma
- [x] Trait `Lesson` a registr lekcí a scén
- [x] Screenshoty: `--screenshot`, `--screenshot-all`, ověření pod Xvfb
- [x] `guide/README.md`: obsah, jak spustit program, slovníček (zatím prázdný)

### Fáze 1: Základy (lekce 0–4)
- [x] Lekce 0: Opakování infinitezimálů (kalkulový mikroskop)
- [x] Lekce 1: Co je diferenciální rovnice
- [x] Lekce 2: Eulerova metoda a integrál
- [ ] Lekce 3: Separace proměnných, exponenciála, logaritmus
- [ ] Lekce 4: Lineární rovnice 1. řádu a rovnováha

### Fáze 2: Soustavy a fyzika (lekce 5–8)
- [ ] Lekce 5: Soustavy rovnic
- [ ] Lekce 6: Šíření nemoci (SIR)
- [ ] Lekce 7: Rovnice 2. řádu: kmitání
- [ ] Lekce 8: Jak přesné jsou numerické metody

### Fáze 3: Parciální rovnice a náhoda (lekce 9–11)
- [ ] Lekce 9: Parciální derivace a rovnice vedení tepla
- [ ] Lekce 10: Náhoda a Brownův pohyb
- [ ] Lekce 11: Stochastické DR a Itôovo lemma

### Fáze 4: Finance (lekce 12–13)
- [ ] Lekce 12: Opce
- [ ] Lekce 13: Black–Scholes

### Každá lekce zahrnuje
- [ ] numeriku v `src/math/` s testy (porovnání s přesným řešením, kde existuje)
- [ ] vizualizaci v `src/lessons/` a aspoň jednu scénu pro screenshot
- [ ] text lekce v `guide/` (výklad, vyzkoušej v programu, kontrolní otázky, cvičení, shrnutí)
- [ ] vygenerované screenshoty
- [ ] kontrolu, že čísla v textu odpovídají programu
- [ ] odškrtnutí v tomto souboru a zpětnou vazbu od autora

## Rizika a otevřené otázky

- **Webová verze (WASM):** eframe s wgpu umí běžet i v prohlížeči (WebGPU, případně WebGL).
  Až na to dojde, bude potřeba doplnit vstupní bod pro web a pár závislostí (po domluvě);
  režim screenshotů a příkazová řádka zůstanou jen na desktopu.
- **Rozsah lekcí 9–13** je matematicky nejnáročnější. Pokud se ukáže, že některá lekce je
  na jeden soubor moc velká, rozdělí se (po domluvě s autorem).
