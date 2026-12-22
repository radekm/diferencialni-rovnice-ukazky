# Plán projektu

Pravidla jsou v [AGENTS.md](AGENTS.md). Tento soubor říká, **co** se bude dělat a v jakém pořadí.
Odškrtnuté položky jsou hotové.

## Výstupy

1. **Učebnice** `guide/`: 15 lekcí (0–14) v Markdownu, česky, se screenshoty, kontrolními
   otázkami a cvičeními s plnými řešeními.
2. **Aplikace**: jeden Rust crate, aplikace (eframe + egui + egui_plot) pro počítač i prohlížeč, v níž má každá
   lekce svou interaktivní vizualizaci. Umí taky vygenerovat screenshoty do učebnice.

## Architektura aplikace

```
Cargo.toml
src/
  main.rs            # seznam modulů, výběr vstupního bodu podle cíle překladu
  native.rs          # počítač: parsování argumentů, logování, spuštění okna nebo screenshotů
  web.rs             # prohlížeč: spuštění v plátně na stránce, logování do konzole
  app.rs             # hlavní okno: postranní panel se seznamem lekcí + plocha lekce
  screenshot.rs      # počítač: vykreslení scén a uložení PNG (crate png)
  lessons/
    mod.rs           # trait Lesson, seznam lekcí a scén, formátování čísel
    widgets.rs       # společné prvky: posuvníky, grafy s pevným výřezem, semínko, cesty
    l00_microscope.rs
    l01_slope_field.rs
    …
  math/              # čistá numerika bez egui, s testy
    ode.rs           # Euler, Heun, RK4 pro skaláry i soustavy
    pde.rs           # explicitní schéma pro rovnici vedení tepla
    rng.rs           # vlastní PRNG (např. xoshiro256**/PCG) + normální rozdělení (Box–Muller)
    stats.rs         # průměr, rozptyl, histogram, distribuční funkce normálního rozdělení
    finance.rs       # výplaty opcí, binomický strom, delta hedging
    black_scholes.rs # Black–Scholesův vzorec, Monte Carlo, převod na vedení tepla
    …
web/
  index.html         # stránka webové verze
  build.sh           # sestavení webové verze
guide/
  README.md          # obsah, jak používat program, slovníček
  00-…md … 14-…md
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
| 0 | Kalkulový mikroskop (opakování infinitezimálů) | $`dx`$, diferenciál, derivace jako $`dy/dx`$, zanedbávání vyšších řádů, číslo $`e`$, značení | „Mikroskop“: zoom na bod grafu, křivka se mění v přímku; $`dx`$, $`dy`$, tečna |
| 1 | Co je diferenciální rovnice | rovnice pro neznámou funkci, řešení, počáteční podmínka, směrové pole | Směrové pole několika rovnic, kliknutím se zadá počáteční bod a nakreslí řešení |
| 2 | Eulerova metoda a integrál | skládání malých kroků; integrál od základu jako součet $`f(x)\,dx`$; hlavní věta; DR $`dy/dt = f(t)`$ jako integrál | Eulerovy kroky s volitelnou délkou vs. přesné řešení; obdélníčky pod křivkou a jejich součet |
| 3 | Separace proměnných, exponenciála, logaritmus | $`dy/dt = ky`$, $`\ln`$ jako integrál $`1/y`$; růst, rozpad, poločas; úročení n-krát ročně vs. spojitě | Růst/rozpad s posuvníkem $`k`$; srovnání složeného a spojitého úročení |
| 4 | Lineární rovnice 1. řádu a rovnováha | $`dy/dt = a y + b`$, Newtonovo ochlazování (teplota vysvětlena od nuly), rovnováha, stabilita, logistický růst, fázová přímka | Ochlazování hrnku; fázová přímka $`dy/dt = f(y)`$ s šipkami a rovnováhami; logistická křivka |
| 5 | Soustavy rovnic | dvě provázané veličiny, dravec–kořist (Lotka–Volterra), fázová rovina, trajektorie | Časový průběh + fázový portrét, kliknutím počáteční stav |
| 6 | Šíření nemoci (model SIR) | S, I, R; rychlost nakažení $`\beta`$ a uzdravení $`\gamma`$; reprodukční číslo $`R_0`$; práh epidemie; očkování | Křivky S/I/R s posuvníky $`\beta`$, $`\gamma`$, podíl očkovaných; zobrazení $`R_0`$ a vrcholu epidemie |
| 7 | Rovnice 2. řádu: kmitání | fyzika od nuly (poloha, rychlost, zrychlení, síla, hmotnost, Newtonův zákon), pružina, harmonický oscilátor, tlumení, převod na soustavu 1. řádu | Animace závaží na pružině + graf polohy; posuvníky $`m`$, $`k`$, tlumení |
| 8 | Jak přesné jsou numerické metody | chyba Eulerovy metody, řád metody, Heunova metoda, Runge–Kutta 4 | Porovnání metod na stejné rovnici; graf chyby vs. délky kroku (log–log) |
| 9 | Parciální derivace a rovnice vedení tepla | funkce dvou proměnných, $`\partial u/\partial t`$, $`\partial^2 u/\partial x^2`$; teplo a jeho tok od nuly; odvození rovnice vedení tepla; numerické řešení na mřížce a jeho stabilita | Animace teploty v tyči z volitelného počátečního profilu; ukázka „vybuchnutí“ při příliš dlouhém kroku |
| 10 | Náhoda | pravděpodobnost, náhodná veličina, střední hodnota, rozptyl, směrodatná odchylka; součet nezávislých náhod (rozptyly se sčítají, odchylka roste jako $`\sqrt{n}`$); zákon velkých čísel; centrální limitní věta; spojité veličiny a hustota (pravděpodobnost jako plocha pod křivkou); normální rozdělení; pseudonáhodná čísla | Histogram součtu kostek/mincí/rovnoměrných čísel vs. hustota normálního rozdělení; běžící průměr hodů; plocha pod normální křivkou |
| 11 | Náhodná procházka a Brownův pohyb | náhodná procházka; zjemňování kroku → Brownův pohyb; proč $`dW \sim \sqrt{dt}`$; rozptyl roste s $`t`$; souvislost s rovnicí vedení tepla (Einstein) | Mnoho náhodných procházek; zjemňování kroku → Brownův pohyb; histogram polohy vs. hustota; rozptyl roste s $`t`$ |
| 12 | Stochastické DR a Itôovo lemma | $`dS = \mu S\,dt + \sigma S\,dW`$; Taylorův rozvoj do 2. řádu; $`(dW)^2 = dt`$ („porušení“ pravidla o zanedbávání); Itôovo lemma; geometrický Brownův pohyb a jeho řešení; Eulerova–Maruyamova metoda | Simulace cest akcie; histogram $`S_T`$; experiment „součet $`(\Delta W)^2`$ → $`t`$“; Euler–Maruyama proti přesnému řešení |
| 13 | Opce | co je akcie, úrok, bezriziková sazba; kupní/prodejní opce, výplata; arbitráž, parita; replikace v jednom kroku, rizikově neutrální pravděpodobnost; binomický strom; zajištění (delta hedging) | Grafy výplat; binomický strom a konvergence ceny; simulace zajištění: chyba zajištění vs. četnost přenastavení |
| 14 | Black–Scholes | odvození PDE (Itô + zajištění + žádná arbitráž); převod na rovnici vedení tepla; vzorec; delta; srovnání s Monte Carlo | Cena opce v závislosti na $`S`$ a čase; Monte Carlo vs. vzorec; numerické řešení PDE vs. vzorec |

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
- [x] Lekce 3: Separace proměnných, exponenciála, logaritmus
- [x] Lekce 4: Lineární rovnice 1. řádu a rovnováha

### Fáze 2: Soustavy a fyzika (lekce 5–8)
- [x] Lekce 5: Soustavy rovnic
- [x] Lekce 6: Šíření nemoci (SIR)
- [x] Lekce 7: Rovnice 2. řádu: kmitání
- [x] Lekce 8: Jak přesné jsou numerické metody

### Fáze 3: Parciální rovnice a náhoda (lekce 9–12)
- [x] Lekce 9: Parciální derivace a rovnice vedení tepla
- [x] Lekce 10: Náhoda
- [x] Lekce 11: Náhodná procházka a Brownův pohyb
- [x] Lekce 12: Stochastické DR a Itôovo lemma

### Fáze 4: Finance (lekce 13–14)
- [x] Lekce 13: Opce
- [x] Lekce 14: Black–Scholes

### Každá lekce zahrnuje (kontrolní seznam pro případné další lekce)
- [ ] numeriku v `src/math/` s testy (porovnání s přesným řešením, kde existuje)
- [ ] vizualizaci v `src/lessons/` a aspoň jednu scénu pro screenshot
- [ ] text lekce v `guide/` (výklad, vyzkoušej v programu, kontrolní otázky, cvičení, shrnutí)
- [ ] vygenerované screenshoty
- [ ] kontrolu, že čísla v textu odpovídají programu
- [ ] odškrtnutí v tomto souboru a zpětnou vazbu od autora

## Poznámky pro pokračování

Praktické zkušenosti z lekcí 0–14, aby je další práce nemusela objevovat znovu.

- **Vzor lekce:** hotové lekce 0–14 (`guide/0*.md`, `src/lessons/l0*.rs`, `src/math/*.rs`) jsou
  vzorem pro rozsah, tón a strukturu. Typicky: 4–6 oddílů výkladu, 4–5 screenshotů,
  7–8 kontrolních otázek, 6 cvičení, shrnutí, odkazy na předchozí a další lekci.
- **Zpětná vazba autora:** styl lekcí 0–3 schválil („je to skvělé“). Do učebnice nepatří příkazy
  `cargo` (viz AGENTS.md).
- **Postup u lekce:** numerika v `src/math/` s testy, které hlídají čísla uvedená v textu (test
  s komentářem „Čísla z textu lekce N“) → vizualizace v `src/lessons/lNN_*.rs` se scénami
  `lNN-…` → registrace v `src/lessons/mod.rs` a `src/math/mod.rs` → screenshoty → text →
  aktualizace `guide/README.md` (obsah + slovníček), odkazu „Další lekce“ v předchozí lekci
  a tohoto souboru → `cargo fmt`, `clippy`, `test` → commit a push na `master`.
- **Screenshoty bez monitoru:**
  `xvfb-run -a -s "-screen 0 1600x1000x24" ./target/release/diffeq-lab --screenshot-all guide/img`
  (napřed `cargo build --release`). Každý screenshot je potřeba prohlédnout.
- **API egui 0.38 / eframe 0.38:** `eframe::App::ui(&mut self, ui, frame)` (ne `update`),
  panely přes `egui::Panel::left(...).show(ui, …)` a `egui::CentralPanel::default().show(ui, …)`,
  screenshot přes `ctx.request_screenshot(callback)`.
- **egui_plot 0.39:** čáry se svislými úseky vyžadují `.allow_band(false)`; položka s prázdným
  jménem se nezobrazí v legendě; pevný výřez přes `plot_ui.set_plot_bounds(...)`, kliknutí přes
  `response.response.clicked()` a `plot_ui.pointer_coordinate()`.
- **Formátování čísel v UI:** `format_number`, `format_significant` (bez koncových nul,
  malá čísla jako `5·10⁻⁵`) a `axis_label` v `src/lessons/mod.rs`.
- **Dostupná numerika:** `math::ode` (RK4, `solve` dopředu i dozadu), `math::euler`,
  `math::integral` (levé součty), `math::growth`, `math::slope_field::FieldEquation`
  (rovnice `k·y`, `t − y`, `y(1 − y)`, `t`), `math::linear` (`a·y + b`, ochlazování,
  logistické řešení, odezva na periodické okolí), `math::phase_line` (autonomní rovnice,
  rovnováhy a jejich stabilita), soustavy: `ode::solve_system` / `rk4_step_system` (RK4 pro
  vektor `[f64; N]`), `euler::euler_system`, `math::systems` (kroužení, spirála, sedlo,
  Lotka–Volterra s oběhem, průměry a neměnnou veličinou), `math::sir` (model SIR, vrchol,
  konečná velikost epidemie, kolektivní imunita), `math::oscillator` (tlumený oscilátor:
  přesná řešení všech režimů, energie, doba ustálení), `math::methods` (Euler, Heun, RK4
  jednotným rozhraním, testovací rovnice s přesným řešením, odhad řádu).
- **Logaritmické osy** (lekce 8): egui_plot je nemá, kreslí se hodnoty `log10` s popisky
  `10ᵏ` (`log_label` v `src/lessons/mod.rs`) a mřížkou po celých číslech. Drahé výpočty (graf
  chyby až se 10⁵ kroky) se v lekci kešují podle vstupu.
- **Animace** (lekce 7): čas animace je stav lekce, posouvá se o `stable_dt` jen při
  `playing`, scény nastavují `playing = false` a pevný čas, takže screenshoty jsou
  deterministické. Šipka v egui_plot je tenká: tělo šipky kreslit zvlášť silnější čarou.
- **Čísla v programu a v testech** musí počítat se stejným krokem (např. den vrcholu
  epidemie), jinak se v posledním desetinném místě rozejdou s textem.
- **Autor má rád historické zmínky** (schváleno u lekce 5); patří do každé lekce, kde se hodí.
- **Popisky os v úzkých grafech:** egui_plot kreslí popisky osy x jen tehdy, jsou-li od sebe
  aspoň 60 px, a standardní mřížka jde po mocninách deseti. U úzkých grafů pak popisky chybí;
  pomůže vlastní mřížka (`nice_spacer` v `src/lessons/mod.rs`, kroky 1, 2, 5, 10…).
- **Fázová rovina se čtvercovým výřezem** musí mít i čtvercový graf v pixelech, jinak jsou
  kružnice elipsy (viz šířka grafu v `l05_systems.rs`).
- **Screenshoty starších lekcí se mění** s každou novou lekcí, protože postranní panel ukazuje
  seznam lekcí. Je to v pořádku, přegenerované obrázky se commitují s novou lekcí.
- **Rovnice vedení tepla** (lekce 9, `math::pde`): tyč 10 cm, $`D = 1`$ cm²/s, 20 kousků
  ($`\Delta x = 0\text{,}5`$), krok 0,1 s ($`r = 0\text{,}4`$), hranice stability 0,125 s. `Simulation`
  ukládá všechny stavy, `mode_factor` a `mode_decay_rate` dávají zesílení vlnky za krok
  numericky a přesně, `exact_sine_series` přesné řešení pro součet sinů. Lekce 14 může
  explicitní schéma znovu použít pro Black–Scholes (po převodu na rovnici vedení tepla).
  Profil „horký střed“ má na hranách skoku průměrnou hodnotu (60 °C), aby průměr na mřížce
  vyšel přesně 36 °C.
- **Mapa funkce dvou proměnných** (lekce 9): obrázek `ColorImage` jako textura v
  `egui_plot::PlotImage`, kešovaný podle zadání (`SimKey`). Barevná stupnice teplot
  `temperature_color` (0 °C modrá → 100 °C červená) a `color_bar` jsou v `l09_heat.rs`;
  kdyby je potřebovala další lekce, přesunout do `lessons/mod.rs`.
- **Kreslení myší do grafu** (lekce 9): uvnitř `show` vrátit `plot_ui.pointer_coordinate()`,
  když `plot_ui.response().is_pointer_button_down_on()`; mezi body tahu doplnit úsečku.
- **Náhoda** (lekce 10): `math::rng::Rng` (xoshiro256** se SplitMix64, `uniform`, `die`,
  `coin`, `standard_normal` Box–Mullerem) a `math::stats` (průměr, rozptyl, `Histogram`
  s hustotou, `normal_pdf`, `standard_normal_cdf` Simpsonem, `normal_probability`,
  `Experiment`, přesné rozdělení součtu konvolucí, `simulate_sums`, `running_die_means`).
  Čísla ze simulací v textu jsou vždy pro semínko 1 a 10 000 opakování a hlídá je test.
  Rozptyl dělí počtem hodnot n (ne n − 1), text o tom nemluví.
- **Mřížka os ve vysokých grafech** (lekce 10): u hustot by standardní mřížka popsala každou
  setinu; `coarse_spacer` v `src/lessons/mod.rs` dělá hlavní čáry po čtvrtinách rozsahu a vedlejší po
  pětinách (polovina kroku 0,05 by dala popisek 0,025 zaokrouhlený na 0,03).
- **Plocha pod křivkou** (lekce 10): `egui_plot::FilledArea` (přidává se `plot_ui.add`).
  Polygon by u nekonvexního tvaru nefungoval.
- **Brownův pohyb** (lekce 11, `math::brownian`): `random_walks` (mince ±1), `Scaling`
  a `scaled_walks` (stejné hody mincí, jen jiná délka kroku), `brownian_path` (přírůstky
  √Δt·Z), `drift_paths` (μt + σW), `heat_kernel`, `quadratic_variation`. Pro lekci 12 jsou
  připravené: Itôovo lemma má stavět na tom, že $`(dW)^2 = dt`$ a součet $`(\Delta W)^2 \to t`$
  (v lekci 11 je to jen naznačené v oddílu 11.4 a v režimu *Mikroskop*). Model akcie v lekci 11
  je zjednodušený aritmetický (změna v procentech μt + σW); text slibuje přesnější model
  v lekci 12. Rozdělení procházky se vyvíjí přesně jako explicitní schéma s r = 1/2 (test).
- **Itôovo lemma** (lekce 12, `math::sde`): `Gbm` (přesné řešení `exact`, chybné `naive` bez
  −σ²/2, `mean`, `median`, `quantile`, `std_dev`, `probability_below`, logaritmicko-normální
  `density`, `simulate` s 10 000 cestami po 250 krocích, `euler_maruyama`), obecná
  `euler_maruyama` pro dX = a(X)dt + b(X)dW, `coarsen` (hrubší cesta = každý k-tý bod jemné,
  takže jde o tutéž cestu), `power_variation` (součty |ΔW|^p), `strong_errors` (průměrná chyba
  Eulera–Maruyamy přes 1000 cest, řád ½). Model akcie v lekcích 12–14: $`S_0 = 100`$, $`\mu = 8\,\%`$,
  $`\sigma = 20\,\%`$ ročně. Text lekce 12 slibuje lekci 14: druhá derivace v Itôově lemmatu udělá
  z rovnice pro cenu opce příbuznou rovnice vedení tepla; investor „rozhoduje před hodem mincí“
  (Itô = hodnoty na začátku kroku), což se hodí u zajištění v lekci 13. Pojmy výnos, medián,
  logaritmicko-normální rozdělení a ztráta kolísáním jsou zavedené.
- **Opce** (lekce 13, `math::finance`): `OptionKind` (výplaty), `one_step` (replikace v jednom
  kroku: delta, peníze v bance, cena, q), `Contract`, `BinomialTree` (Cox–Ross–Rubinstein,
  u = e^(σ√Δt), d = 1/u; hodnoty ve všech uzlech, `delta`, interpolace `value_at`/`delta_at`
  v logaritmu ceny), `binomial_price`, `hedge` (zajištění po jedné cestě, delta z jemného stromu),
  `stock_paths`, `hedge_results` (2000 cest, semínko 1, μ = 8 %). Standardní příklad: S₀ = 100,
  K = 100, T = 1, r = 4 %, σ = 20 %: kupní 9,92 (strom 512), limita 9,924 (2048), prodejní 6,00.
  Testy `finance.rs` porovnávají strom s Black–Scholesovým vzorcem z `math::black_scholes`.
  Lekce 13 vede k lekci 14: dokonalé zajištění v limitě dt → portfolio „opce minus delta akcií“
  je bez rizika → Black–Scholesova rovnice; chyba zajištění pochází z členu ½·∂²V/∂S²·(ΔS)².
- **Black–Scholes** (lekce 14, `math::black_scholes`): vzorec `price`, `delta`, `gamma`, `d1_d2`
  (pro nulovou dobu do splatnosti výplata), Monte Carlo `simulate_prices` + `discounted_payoffs`
  (100 000 cest, semínko 1), `HeatSolution` (rovnice vedení tepla v x = ln S + (r − σ²/2)τ
  explicitním schématem z `math::pde`, mřížka ln K ± 5σ√T, okrajové podmínky z asymptotiky,
  snímky pro τ = 0, T/4, …, T). Lekcí 14 učebnice končí podle osnovy; závěrečný oddíl
  „Ohlédnutí a co dál“ shrnuje celou cestu a meze modelu.
- **Histogram vedle grafu cest** (lekce 11): `BarChart::horizontal()` a stejný svislý rozsah
  jako graf cest.
- **Čas animace a krok:** `floor(t/Δt)` potřebuje malou rezervu (`+1e-9`), jinak 3/0,15
  vyjde jako 19 kroků.
- **Kontrola celé učebnice** (listopad 2026, po dokončení všech lekcí) proběhla ve třech částech:
  README a lekce 0–4, 5–9 a 10–14. **Je hotová.** Kontrolovala se matematika (přepočítat i kroky
  „ověř si“), čísla a screenshoty proti programu a testům, zápis pro GitHub, návaznost a odkazy,
  slovníček, jazyk a historické poznámky. Opravy jsou commitnuté po lekcích. Kontroly
  v `guide_check` přidané během kontroly: části úloh „a) … b) …“ oddělené prázdným řádkem;
  v bloku ```math žádný vzorec `$…$` uvnitř `\text{…}`; žádný vzorec v nadpisu (oddíl 12.3 se
  proto jmenuje „Itôova násobilka“); žádné svislítko `|` ve vzorci v řádku tabulky; žádný blok
  ```math uvnitř `<details>` (GitHub ho tam ukáže jako kód, nefunguje ani `$$`; autor ověřil, že
  funguje jen odstavec $`\displaystyle …`$, na který se převedlo všech 94 bloků v řešeních).
  Typické nálezy v celé učebnici: chybějící kroky ve vysvětlení (proč nekonečně mnoho chyb
  druhého řádu nevadí v 5.3 a 8.1, proč se i *vážený* součet $`(dW)^2`$ chová jako $`dt`$ v 12.3,
  proč je řešení rovnice vedení tepla průměrem přes náhodné cíle v 14.4), tvrzení, která program
  nesplňoval („program ověřuje E[Z⁴] = 3“, nové cvičení 7 v lekci 12), překlepy a aritmetika
  v řešeních, drobná gramatika, obrácená logika, pojmy použité dřív, než byly vysvětlené (akcie
  od lekce 10, „na penězích“) a přehnaná historická tvrzení (Jenner, Huygens, Fourierova cena,
  F = m·a až od Eulera, de Méré jako šlechtic, burzovní opce až od 1973). V lekci 13 graf
  zajištění kreslil portfolio mezi přenastaveními jako úsečku; teď ho kreslí podél jemné cesty
  (`HedgeTrace::portfolio_along`). Vědomě neopraveno: text lekce 13
  mluví o „limitě 9,924“ (strom s 2048 kroky), přesná limita podle vzorce je 9,925.
- **Review celého projektu** (prosinec 2026): nálezy v programu i v učebnici jsou opravené. Hlavní
  poučení: egui `Slider` bez vlastního parseru tiše zahodí číslo s desetinnou čárkou; posuvník
  s `custom_formatter`, který ukazuje mocninu, bere napsané číslo jako exponent (proto
  `power_slider`); posuvník s `step_by` zaokrouhluje hodnotu v každém snímku, i když ji nastavilo
  tlačítko (proto `SliderClamping::Edits` u tlumení v lekci 7). Čísla je potřeba zkoušet i na krajích
  posuvníků: strom v lekci 13 má při σ√Δt < rΔt arbitráž (`tree_is_arbitrage_free`) a mřížka v lekci 14
  při malé volatilitě nepokryje celý graf (mimo ni platí okrajová podmínka). Hlídají to testy
  `scenes_survive_extreme_sliders` a testy v `math`.
- **Pozor na hromadné úpravy skriptem:** `cargo fmt` přeformátuje kód a pozdější textová náhrada
  pak tiše nenajde cíl. Po úpravě vždy ověřit (`grep`), že se změna provedla.

## Rizika a otevřené otázky

- **Webová verze (WASM)** je hotová a nasazuje se na GitHub Pages. Kreslí přes WebGPU, případně
  WebGL 2. Režim screenshotů a příkazová řádka jsou jen na počítači. Rozložení lekcí počítá
  s větší obrazovkou, na telefonu se nevejde.
- **Rozsah lekcí 9–14** je matematicky nejnáročnější. Původní lekce 10 (Náhoda a Brownův pohyb)
  se po domluvě s autorem rozdělila na lekce 10 a 11, další lekce se posunuly. Pokud se ukáže, že některá lekce je
  na jeden soubor moc velká, rozdělí se (po domluvě s autorem).
