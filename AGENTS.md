# Pravidla projektu

Tento soubor popisuje pravidla, kterými se řídí každý, kdo na projektu pracuje (člověk i AI agent).
Plán práce je v [PLAN.md](PLAN.md).

## Cíl projektu

Učebnice základů diferenciálních rovnic (adresář `guide/`, česky) a k ní aplikace v Rustu
s knihovnou egui (desktopová i webová), která obsahuje interaktivní vizualizace. Učebnice postupně dojde až
k odvození modelu Black–Scholes pro oceňování opcí.

Čtenář zná derivace (učil se z knihy *Full Frontal Calculus* od Setha Bravera, infinitezimální
přístup), integrálům rozumí jen tak, že „je to plocha pod křivkou“, a fyzice moc nerozumí.

## Jazyk

- Komunikace s autorem: **česky**.
- Učebnice a dokumentace (`guide/`, `README.md`, tento soubor, `PLAN.md`): **česky**.
- Kód (identifikátory, názvy souborů s kódem, texty chyb v kódu): **anglicky**, americká angličtina
  (`color`, `behavior`, `initialize`, …).
- Komentáře v kódu: **česky**.
- Texty v uživatelském rozhraní aplikace: **česky** (aplikace patří k české učebnici).
- Commit messages: anglicky, krátký první řádek v rozkazovacím způsobu (`Add slope field lesson`).

## Git

- Používá se **pouze větev `master`**. Žádné další větve se nezakládají.
- Commity malé a soudržné (jedna lekce, jedna funkce, jedna oprava).
- Před commitem musí projít `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  `cargo test` a `cargo clippy --target wasm32-unknown-unknown -- -D warnings`. Totéž po pushi kontroluje GitHub Actions.

## Závislosti

- Nová závislost se **nikdy nepřidává bez výslovného svolení autora**. Kdo ji potřebuje,
  napřed se zeptá a vysvětlí proč.
- Verze se připínají přesně (`=x.y.z`).
- Povolené závislosti:

  ```toml
  anyhow = "=1.0.105"
  tracing = "=0.1.45"
  tracing-subscriber = "=0.3.24"
  tracing-appender = "=0.2.6"
  egui = "=0.38.1"
  egui_plot = "=0.39.0"
  eframe = { version = "=0.38.1", default-features = false, features = ["wgpu", "x11"] }
  png = "=0.18.1"
  wasm-bindgen-futures = "=0.4.80"   # jen webová verze
  ```

  K sestavení webu se navíc používá nástroj `wasm-bindgen` ve stejné verzi, jakou má crate
  `wasm-bindgen` v `Cargo.lock`. Při aktualizaci je potřeba změnit i verzi a kontrolní součet
  v `.github/workflows/ci.yml` a verzi v `README.md`.

- Co jde rozumně napsat ručně, píšeme ručně: generátor pseudonáhodných čísel, normální
  rozdělení, numerické řešiče a podobně. Je to zároveň učební materiál.

## Licence

- Program je pod licencí zlib (`LICENSE`), učebnice v `guide/` pod CC BY 4.0 (`guide/LICENSE`),
  držitelem práv je Radek Micek. Písmo Inter má vlastní licenci SIL OFL.
- Cizí kód, texty ani obrázky se nepřidávají bez svolení autora.

## Kód

- Jazyk Rust (edice 2024), jeden crate v kořeni repozitáře.
- **Numerika je oddělená od UI.** Modul `src/math/` neobsahuje nic z egui. Jsou to čisté funkce
  a struktury pokryté unit testy, ideálně porovnáním s přesným (analytickým) řešením.
- Každá lekce má vlastní modul v `src/lessons/` a implementuje společný trait. Lekce nemají sdílený
  měnitelný stav.
- Chyby se v `main` a v I/O ošetřují přes `anyhow`. `unwrap()` a `expect()` jen v testech nebo tam,
  kde je zřejmé, že chyba nastat nemůže (s komentářem proč).
- Rozhraní se testuje bez okna (`widgets::testing`): test vykreslí všechny scény, i s posuvníky na
  krajních hodnotách, a hlídá, aby se nikde neobjevilo `NaN` nebo dvě znaménka za sebou.
- Determinismus: náhodné simulace používají generátor s explicitním semínkem (seed), aby šly
  screenshoty i testy zopakovat.

## Webová verze

- Lekce, numerika a `src/app.rs` jsou společné pro počítač i web a nesmějí používat soubory, vlákna
  ani systémové hodiny (`std::time::Instant`). Co je jen pro počítač, patří do `src/native.rs`
  a `src/screenshot.rs`, co je jen pro web, do `src/web.rs` a `web/`.
- Web se sestavuje skriptem `web/build.sh` a na GitHub Pages ho nasazuje výhradně GitHub Actions.
- WebAssembly běží v jednom vlákně: dlouhý výpočet zasekne stránku, proto má být každý přepočet
  hotový do zlomku sekundy.

## Písmo a čísla v aplikaci

- Aplikace používá písmo **Inter** (`assets/fonts/Inter-Regular.ttf`, licence SIL OFL v
  `assets/fonts/Inter-OFL.txt`). Má češtinu, řečtinu i matematické symboly. Jiné písmo se
  nepřidává bez domluvy.
- Desetinná čísla v rozhraní se píšou s **desetinnou čárkou** (`format_number`, popisky os
  grafů přes `axis_label`) a s typografickým minusem (−), které `format_number` doplní samo. Druhý
  sčítanec ve vzorci se formátuje přes `format_term`, aby nevzniklo „20 + −15“.
- Posuvníky se vytvářejí **vždy** přes `number_slider` nebo `power_slider` (`src/lessons/widgets.rs`),
  nikdy přímo přes `egui::Slider::new`: ten neumí přečíst napsanou desetinnou čárku.

## Grafy (egui_plot)

- Čáry, které mají svislé úseky (schody, lomené čáry s vodorovným a svislým krokem), se
  kreslí s `.allow_band(false)`. Jinak je egui_plot optimalizací „band“ slije do vyplněného
  pásu.
- Grafy ve vizualizacích mají vypnuté posouvání a přibližování myší, pokud lekce výslovně
  nepotřebuje opak; rozsah os určuje lekce. Vytvářejí se přes `static_plot`
  (`src/lessons/widgets.rs`).

## Logování

- Strukturované logování přes `tracing`, výstup na **stderr** (`tracing-subscriber` fmt). Webová
  verze stderr nemá, píše do konzole prohlížeče.
- Hodnoty se logují jako pole, ne vkládáním do textu:
  `info!(lesson = id, steps, "simulation finished")`, ne `info!("lesson {id} finished")`.
- `println!` jen pro skutečný výstup příkazové řádky (například výpis scén).
- Úroveň logování jde nastavit parametrem `--log-level` (výchozí `info`).

## Screenshoty

- Každá lekce definuje pojmenované **scény**: přednastavené parametry vizualizace. Scény slouží
  pro screenshoty do učebnice.
- Screenshoty generuje sama aplikace: `cargo run --release -- --screenshot <scéna> <soubor.png>`,
  případně hromadně všechny scény. Obrázky se nikdy needitují ručně, vždy se přegenerují.
- Screenshoty jsou vždy ve **světlém tématu**.
- Obrázky se ukládají do `guide/img/`, pojmenované podle scény (`l01-smerove-pole.png`).

## Učebnice (`guide/`)

### Formát

- Markdown pro GitHub. Vzorce v textu se píšou **vždy** jako `` $`...`$ ``, celé na jednom
  řádku. Samostatné vzorce jsou v bloku ` ```math ` (spolehlivější než `$$` na GitHubu).
  Obyčejný zápis `$...$` GitHub napřed zpracuje jako markdown: z `\,` udělá čárku, hvězdička
  v `y^*` může zapnout kurzívu a vzorec uvnitř kurzívy se vůbec nevykreslí. Hlídá to test
  `guide_check`.
- Násobení se v učebnici zapisuje tak, že činitelé stojí vedle sebe, oddělení úzkou mezerou `\,`
  ($`k\,y`$, $`f(x)\,dx`$). Středová tečka `\cdot` se dává mezi čísla ($`2 \cdot 3\text{,}5`$) a tam,
  kde by bez ní zápis nebyl jasný.
- Desetinná čárka ve vzorcích se píše `\text{,}` (`0\text{,}05`). Obvyklý trik `{,}` na GitHubu
  nefunguje: MathJax 3 za čárku i tak přidá mezeru a vypadá to jako „0, 05“. Hlídá to test
  `guide_check`.
- Blok ` ```math ` nesmí být odsazený v odrážce seznamu: GitHub ho tam nevykreslí a ukáže
  ho jako kód. V seznamu se vzorec píše inline ($`\dfrac{dT}{dt} = \ldots`$), nebo se seznam
  ukončí a blok stojí samostatně. Hlídá to test `guide_check`.
- Uvnitř `<details>` (řešení otázek a cvičení) GitHub blok ` ```math ` nevykreslí a ukáže ho jako
  kód; nefunguje tam ani `$$`. Samostatný vzorec se v řešení píše jako vlastní odstavec
  `` $`\displaystyle …`$ `` (celý na jednom řádku), delší výpočet jako několik takových odstavců
  pod sebou. Hlídá to test `guide_check`.
- GitHub nepovoluje makro `\operatorname`. Názvy funkcí a operátorů se píšou přes `\mathrm`
  (`\mathrm{Var}[X]`, `\mathrm{arctg}`).
- Jeden soubor na lekci: `guide/NN-nazev-bez-diakritiky.md`. Obsah je v `guide/README.md`.
- Řešení kontrolních otázek a cvičení jsou schovaná v `<details><summary>Řešení</summary> … </details>`,
  aby se čtenář mohl nejdřív otestovat sám. Uvnitř `<details>` musí být kolem markdownu
  prázdné řádky.

- Učebnice **neobsahuje příkazy pro spuštění programu** (`cargo …` apod.). Čtenář program spustit
  umí. Text jen říká, kterou lekci v programu otevřít a co v ní nastavit. Technické pokyny patří
  do kořenového `README.md`.

### Struktura každé lekce

1. **Úvod**: proč nás to zajímá, na co navazujeme.
2. **Výklad**: látka po malých krocích, s řešenými příklady.
3. **Vyzkoušej v programu**: konkrétní postup („otevři lekci 3, nastav k = 0,5, klikni…“),
   screenshot a co si všimnout.
4. **Kontrolní otázky**: krátké otázky na porozumění, každá s plným řešením.
5. **Cvičení**: delší úlohy (výpočet, odvození, experiment s programem), každé s plným řešením
   krok za krokem.
6. **Shrnutí**: nejdůležitější vzorce a myšlenky.

### Styl (navazuje na *Full Frontal Calculus*)

Učebnice přebírá **přístup a značení** knihy Full Frontal Calculus, **ne její text**. Z knihy se
nic necituje ani nepřekládá. Všechny výklady, příklady a cvičení jsou vlastní.

- **Infinitezimály otevřeně.** $`dx`$ je nekonečně malé číslo: menší než jakékoli kladné reálné
  číslo, ale větší než nula. Nepoužíváme limity jako hlavní nástroj. Když se hodí, zmíníme
  je jen jako „formální ekvivalent“.
- **„Kalkulový mikroskop“.** Pracujeme s představou mikroskopu, který zvětší infinitezimály
  prvního řádu tak, že jsou vidět, ale infinitezimály vyšších řádů jsou pro něj neviditelné.
  Pod mikroskopem je hladká křivka rovná čára.
- **Diferenciál jako rozdíl.** $`d(f(x)) = f(x + dx) - f(x)`$. Derivaci počítáme jako podíl
  dvou infinitezimálních změn $`dy/dx`$.
- **Zanedbávání vyšších řádů.** Infinitezimály druhého a vyššího řádu ($`(dx)^2`$, $`du\,dv`$) vedle
  infinitezimálů prvního řádu zahazujeme, jako by to byly nuly. Například
  $`(x+dx)^2 = x^2 + 2x\,dx`$. (Tohle pravidlo se v lekci o Itôově lemmatu záměrně a dramaticky
  „poruší“: $`dW`$ je řádu $`\sqrt{dt}`$, takže $`(dW)^2 = dt`$ je prvního řádu a zahodit se nesmí.
  Na tento rozdíl je třeba výslovně upozornit a dobře ho vysvětlit.)
- **Leibnizova notace** ($`dy/dx`$, $`dy/dt`$) má přednost. Čárková notace ($`y'`$) se používá jako
  zkratka. U druhé derivace upozornit, že $`d^2y/dx^2`$ není skutečný podíl.
- **Integrál jako nekonečný součet.** $`\int_a^b f(x)\,dx`$ je součet nekonečně mnoha
  nekonečně tenkých obdélníčků $`f(x)\,dx`$; znak $`\int`$ je protažené S („součet“). Myšlenka:
  rozbít celek na infinitezimální kousky, na nich je všechno *lokálně konstantní*, a pak je
  zase sečíst (rozložit a znovu složit). Integrál neslouží jen k výpočtu plochy (dráha z rychlosti,
  celkový přírůstek z rychlosti růstu…).
- **Hlavní věta** v podobě „změna akumulační funkce za okamžik $`dx`$ je obdélníček $`f(x)\,dx`$“,
  tedy derivace akumulace je původní funkce, a odtud $`\int_a^b dF = F(b) - F(a)`$.
- **Číslo $`e`$** je základ té exponenciály, jejíž sklon v nule je 1; odtud $`e = (1 + dx)^{1/dx}`$
  a $`(1 + x/r)^r \approx e^x`$ pro velké $`r`$ (most ke spojitému úročení).
- **Dva pohledy:** „pouhým okem“ (reálná čísla, výsledky) a „pod mikroskopem“ (infinitezimály,
  důvody). Rozlišujeme $`=`$ a $`\approx`$ (liší se o infinitezimál nebo jen přibližně v reálném světě).
- **Tón:** živý, osobní, s nadhledem a občasným humorem nebo historickou poznámkou. Text oslovuje
  čtenáře přímo („všimni si“, „ověř si sám“, tykání). „Ověř si“ není řečnický obrat: čtenář má
  vynechané algebraické kroky opravdu dopočítat.
- **Krátce a k věci.** Raději víc malých kroků než jeden velký skok.
- **Klíčové výsledky** se zvýrazňují jako citace:
  `> **Věta (název).** …` nebo `> **Pravidlo.** …`.
- **Fyzika a finance od nuly.** Každý fyzikální pojem (síla, hmotnost, zrychlení, energie,
  teplota, tok tepla…) a každý finanční pojem (úrok, opce, arbitráž, zajištění…) se před použitím
  vysvětlí na každodenním příkladu. Nic se nepředpokládá.
- **Nové matematické nástroje** (exponenciála a logaritmus v roli řešení, parciální derivace,
  pravděpodobnost, střední hodnota, rozptyl, normální rozdělení, Taylorův rozvoj do druhého řádu)
  se zavádějí ve chvíli, kdy jsou potřeba, a vysvětlují se stejným infinitezimálním stylem.

### Terminologie

Česká terminologie se drží jednotně (ve slovníčku v `guide/README.md` se doplňuje průběžně), např.:
diferenciální rovnice (DR), obyčejná / parciální / stochastická DR, směrové pole, počáteční
podmínka, řešení, rovnovážný stav (rovnováha), stabilní / nestabilní, fázová přímka, fázový
portrét, Eulerova metoda, krok, Brownův pohyb, Itôovo lemma, opce (kupní / prodejní),
realizační cena, výplata, arbitráž, zajištění (hedging).

## Postup práce

- Když si nejsi něčím jistý, **zeptej se autora**, nehádej.
- Lekce se dělají postupně podle `PLAN.md`. Po dokončení lekce se v `PLAN.md` odškrtne
  a autor dostane prostor na zpětnou vazbu dřív, než se začne další.
- Matematika v učebnici musí sedět s programem. Čísla uvedená v textu (například výsledek
  příkladu) se ověří výpočtem v kódu nebo testem.
