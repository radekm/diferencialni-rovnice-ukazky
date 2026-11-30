# Lekce 6: Šíření nemoci (model SIR)

*Co znamená „R nula“, proč epidemie skončí dřív, než onemocní všichni, a proč očkování chrání
i ty, kdo očkovaní nejsou.*

## Úvod

Během epidemie covidu se do běžné řeči dostala slova, která dřív používali jen epidemiologové:
**reprodukční číslo**, **zploštění křivky**, **kolektivní imunita**. Za všemi stojí jednoduchý
model ze tří diferenciálních rovnic, který v roce 1927 sestavili skotští vědci William Kermack
a Anderson McKendrick. Říká se mu **model SIR**.

Je to soustava, jakou umíme z lekce 5, jen místo zajíců a rysů sledujeme tři skupiny lidí.
Uvidíme, že z rovnic jde vyčíst skoro všechno důležité bez řešení: kdy se epidemie rozjede,
kdy bude vrchol, kolik lidí nakonec onemocní a kolik je potřeba očkovat. Použijeme k tomu
nástroje z předchozích lekcí: integrál (lekce 2), exponenciální rozpad (lekce 3), rovnováhu
(lekce 4) a trik s $`dy/dx`$ z lekce 5.

## 6.1 Tři skupiny lidí

Rozdělíme populaci na tři skupiny:

- **S** (anglicky *susceptible*): **vnímaví**. Zatím nemoc neprodělali a mohou se nakazit.
- **I** (*infectious*): **infekční**. Právě jsou nemocní a mohou nakazit ostatní.
- **R** (*removed*): **odstranění**. Nemoc prodělali a jsou imunní (nebo bohužel zemřeli).
  Do téže skupiny později zařadíme i očkované. Nikoho už nenakazí a nikdo je nenakazí.

Každý člověk prochází nejvýš cestou S → I → R. Místo počtů lidí budeme počítat **podíly**
populace: $`s`$ je podíl vnímavých, $`i`$ infekčních a $`r`$ odstraněných. Platí $`s + i + r = 1`$
(každý je v právě jedné skupině).

Model má několik zjednodušujících předpokladů, které je dobré znát:

- populace je velká a nikdo se nerodí ani nepřistěhuje,
- lidé se potkávají náhodně, každý s každým stejně často (populace je „dobře promíchaná“),
- kdo nemoc prodělá, je navždy imunní,
- nakažený je infekční hned a po celou dobu nemoci stejně.

## 6.2 Rovnice

**Nakažení.** Kolik lidí se nakazí za okamžik $`dt`$? K nákaze je potřeba setkání vnímavého
s infekčním. Stejně jako u zajíců a rysů je počet takových setkání úměrný **součinu**
$`s \cdot i`$: dvakrát víc nemocných znamená dvakrát víc nebezpečných setkání, a dvakrát víc
vnímavých taky. Ne každé setkání ale vede k nákaze. Všechno to, jak často se lidé potkávají
a jak snadno se nemoc přenese, schováme do jedné konstanty $`\beta`$ (řecké beta). Za okamžik
$`dt`$ se nakazí podíl populace $`\beta\,s\,i\,dt`$.

Co znamená $`\beta`$? Když je skoro celá populace vnímavá ($`s \approx 1`$), nakazí jeden infekční
člověk za den asi $`\beta`$ dalších. Při $`\beta = 0\text{,}3`$ za den jsou to tři lidé za deset dní.

**Uzdravení.** Každý nemocný má v každém okamžiku stejnou malou šanci, že se uzdraví: během
okamžiku $`dt`$ je to $`\gamma\,dt`$ (řecké gama). Přesně jako u radioaktivních atomů v lekci 3.
Za okamžik se tedy uzdraví podíl $`\gamma\,i\,dt`$.

Dohromady:

> **Model SIR.**
>
> ```math
> \frac{ds}{dt} = -\beta\,s\,i,
> \qquad
> \frac{di}{dt} = \beta\,s\,i - \gamma\,i,
> \qquad
> \frac{dr}{dt} = \gamma\,i.
> ```

Co z S ubude, to přibude v I; co z I ubude, přibude v R. Ověř si, že
$`ds + di + dr = 0`$: celková populace se nemění.

**Kolik dní trvá nemoc?** Konstanta $`\gamma`$ má přímý význam: $`1/\gamma`$ je **průměrná doba
nemoci**. Proč? Představ si skupinu, ve které na začátku onemocněl podíl $`i_0`$ a nikdo nový se
nenakazí. Pak $`di/dt = -\gamma\,i`$, takže $`i(t) = i_0\,e^{-\gamma t}`$ (lekce 3). Kolik „dní
nemoci“ dohromady všichni odstonají? V každém okamžiku $`dt`$ je nemocných $`i(t)`$, takže
přibude $`i(t)\,dt`$ člověkodnů nemoci. Sečteme přes celou dobu (integrál z lekce 2):

```math
\int_0^\infty i_0\,e^{-\gamma t}\,dt
= \Big[-\frac{i_0}{\gamma}\,e^{-\gamma t}\Big]_0^\infty
= 0 - \left(-\frac{i_0}{\gamma}\right) = \frac{i_0}{\gamma}.
```

(Horní mez $`\infty`$ znamená „po dostatečně dlouhé době“: $`e^{-\gamma t}`$ se tam blíží k nule.)
Celkem $`i_0/\gamma`$ člověkodnů na $`i_0`$ lidí, tedy průměrně $`1/\gamma`$ dne na člověka. Nemoc,
která trvá v průměru deset dní, má $`\gamma = 0\text{,}1`$ za den.

V celé lekci budeme počítat s $`\beta = 0\text{,}3`$ a $`\gamma = 0\text{,}1`$ za den a na začátku bude
nakažená jedna tisícina populace ($`i_0 = 0\text{,}001`$, tedy $`0\text{,}1\,\%`$), ostatní budou vnímaví.

## 6.3 Reprodukční číslo a práh epidemie

Kdy se epidemie rozjede? Podívej se na rovnici pro infekční a vytkni $`i`$:

```math
\frac{di}{dt} = i\,(\beta\,s - \gamma).
```

Infekčních přibývá, právě když $`\beta\,s > \gamma`$, tedy když $`s > \gamma/\beta`$. To vede
k nejslavnějšímu číslu epidemiologie:

> **Definice (základní reprodukční číslo).**
>
> ```math
> R_0 = \frac{\beta}{\gamma}.
> ```
>
> Je to počet lidí, které nakazí jeden nemocný v populaci, kde jsou všichni vnímaví.

Význam je vidět přímo: nemocný nakazí za den $`\beta`$ lidí a je nemocný $`1/\gamma`$ dní, celkem
tedy $`\beta \cdot \frac{1}{\gamma}`$ lidí. V našem příkladu $`R_0 = 0\text{,}3/0\text{,}1 = 3`$.

Když je vnímavá jen část populace, nakazí každý nemocný jen $`R_0\,s`$ lidí (zbytek setkání
připadne na imunní). Podmínka $`s > \gamma/\beta`$ je totéž co $`R_0\,s > 1`$:

> **Pravidlo (práh epidemie).** Počet nemocných roste, právě když $`R_0\,s > 1`$, tedy když
> každý nemocný nakazí v průměru víc než jednoho dalšího.

Je to jako řetězový dopis: když každý pošle dopis dál víc než jednomu člověku, dopisů přibývá;
když méně než jednomu, řetěz vymře.

**Začátek epidemie.** Na začátku je skoro každý vnímavý, $`s \approx 1`$, a rovnice je skoro
$`di/dt = (\beta - \gamma)\,i`$: exponenciální růst z lekce 3 s $`k = \beta - \gamma = 0\text{,}2`$.
Počet nemocných se zpočátku zdvojuje každých $`\ln 2 / 0\text{,}2 \approx 3\text{,}47`$ dne. Proto epidemie
dlouho vypadá nevinně a pak „najednou“ exploduje.

## 6.4 Vrchol epidemie

Exponenciální růst ale nemůže trvat věčně: každý nakažený ubere jednoho vnímavého. Jakmile $`s`$
klesne na $`1/R_0`$, přestane počet nemocných růst. To je **vrchol epidemie**. Pak už každý
nemocný nakazí méně než jednoho dalšího a nemocných ubývá, přestože vir pořád koluje.

> **Věta (vrchol epidemie).** Počet infekčních je největší v okamžiku, kdy podíl vnímavých
> klesne na $`s = 1/R_0`$.

Jak vysoký vrchol bude? Použijeme trik z lekce 5: dívej se na $`i`$ jako na funkci $`s`$ podél
trajektorie ve fázové rovině $`(s, i)`$. Sklon je podíl dvou změn za tentýž okamžik:

```math
\frac{di}{ds} = \frac{\beta\,s\,i - \gamma\,i}{-\beta\,s\,i} = -1 + \frac{\gamma}{\beta\,s}
= -1 + \frac{1}{R_0\,s}.
```

Pravá strana závisí jen na $`s`$, takže stačí najít primitivní funkci (lekce 2):

```math
i = -s + \frac{\ln s}{R_0} + C
\qquad\Longleftrightarrow\qquad
i + s - \frac{\ln s}{R_0} = C.
```

Veličina $`i + s - \frac{1}{R_0}\ln s`$ se během epidemie nemění. Konstantu určí začátek:
$`C = i_0 + s_0 - \frac{1}{R_0}\ln s_0`$. Ve vrcholu je $`s = 1/R_0`$ a $`\ln(1/R_0) = -\ln R_0`$, takže

```math
i_{\max} = i_0 + s_0 - \frac{1 + \ln(R_0\,s_0)}{R_0}.
```

V našem příkladu ($`R_0 = 3`$, $`s_0 = 0\text{,}999`$, $`i_0 = 0\text{,}001`$) vyjde $`i_{\max} \approx 30\text{,}08\,\%`$:
v nejhorší chvíli je nemocná skoro třetina populace. Když je na začátku nakažených zanedbatelně
málo ($`i_0 \to 0`$, $`s_0 \to 1`$), zjednoduší se vzorec na $`1 - (1 + \ln R_0)/R_0`$, pro $`R_0 = 3`$
asi $`30\text{,}05\,\%`$.

Vzorec dává výšku vrcholu, ne jeho čas. Ten spočítá program numericky: vrchol nastane
$`38\text{,}4`$. den.

## 6.5 Konec epidemie

Epidemie skončí, když infekční vymřou, $`i \to 0`$. Kolik vnímavých zbude? Označme to $`s_\infty`$.
Neměnná veličina musí mít na konci stejnou hodnotu jako na začátku, a na konci je $`i = 0`$:

```math
s_\infty - \frac{\ln s_\infty}{R_0} = i_0 + s_0 - \frac{\ln s_0}{R_0}.
```

Tuhle rovnici nejde vyřešit vzorcem, ale program ji snadno vyřeší numericky (zkouší čísla
$`s_\infty`$ a půlí interval, ve kterém leží řešení). V našem příkladu zbude $`s_\infty \approx 5\text{,}9\,\%`$ vnímavých: nemoc prodělá $`94\text{,}1\,\%`$ populace, ale ne všichni.

**Proč nevyhoří všichni?** Protože epidemie nekončí tím, že by zmizel vir, ale tím, že zmizí
příležitosti. Když je vnímavých málo, nemocný se uzdraví dřív, než stihne někoho nakazit.
Všimni si přitom, že epidemie „přestřelí“: vrchol nastal při $`s = 1/3`$, takže v tu chvíli už
dvě třetiny populace nebyly vnímavé (a skoro třetina byla právě nemocná). Nemoc ale ještě dlouho
dobíhala setrvačností, protože nemocných bylo v tu chvíli hodně, a $`s`$ spadlo až na $`5\text{,}9\,\%`$.

**Zploštění křivky.** Co když lidé omezí kontakty (roušky, práce z domova, zavřené školy)?
Tím klesne $`\beta`$. Při $`\beta = 0\text{,}2`$ je $`R_0 = 2`$ a:

| | $`\beta = 0\text{,}3`$ ($`R_0 = 3`$) | $`\beta = 0\text{,}2`$ ($`R_0 = 2`$) |
|---|---|---|
| zdvojení na začátku | 3,47 dne | 6,95 dne |
| vrchol | 30,08 % v den 38,4 | 15,39 % v den 67,6 |
| nemoc prodělá | 94,1 % | 79,7 % |

(Doby zdvojení počítá program s $`s_0 = 0\text{,}999`$, tedy jako $`\ln 2/(\beta s_0 - \gamma)`$. Proto je
v druhém sloupci $`6\text{,}95`$, a ne $`\ln 2/0\text{,}1 \approx 6\text{,}93`$.)

Vrchol je poloviční a přijde skoro o měsíc později. To je smysl „zploštění křivky“: nemocnice
mají omezený počet lůžek, a když je najednou nemocná třetina země, nestačí. Navíc získaný čas
se dá využít (třeba k vývoji očkování).

## 6.6 Očkování a kolektivní imunita

Očkovaní se v modelu chovají jako lidé, kteří nemoc už prodělali: jsou rovnou ve skupině R.
Když je očkovaný podíl $`p`$ populace, začíná epidemie s $`s_0 \approx 1 - p`$. Podle prahu
z oddílu 6.3 se rozjede, jen když $`R_0\,(1 - p) > 1`$. Jinak řečeno:

> **Věta (kolektivní imunita).** Epidemie se nerozjede, pokud je imunní podíl populace
>
> ```math
> p > 1 - \frac{1}{R_0}.
> ```

Pro $`R_0 = 3`$ je potřeba $`1 - 1/3 \approx 66\text{,}7\,\%`$ imunních. Spalničky jsou mnohem
nakažlivější, uvádí se u nich $`R_0`$ mezi 12 a 18, takže potřebují $`92`$ až $`94\,\%`$ očkovaných.
Proto lékaři tolik dbají na očkování dětí proti spalničkám: stačí, když klesne pár procent,
a nemoc se může znovu šířit.

**Co se stane při 50 % očkovaných?** S $`R_0 = 3`$ je $`R_0\,s_0 \approx 1\text{,}5 > 1`$, takže
epidemie se rozjede, ale mnohem mírněji: vrchol $`3\text{,}22\,\%`$ až v den $`99\text{,}6`$ a nemoc prodělá
$`29\text{,}3\,\%`$ populace. Z neočkované poloviny je to $`58\text{,}5\,\%`$, ne $`94\,\%`$ jako bez očkování.
**Očkování chrání i neočkované**, protože nemocný potkává méně lidí, které může nakazit.

**A při 70 %?** Pak $`R_0\,s_0 \approx 0\text{,}9 < 1`$ a epidemie se vůbec nerozjede. Počet
nemocných od začátku klesá a nemoc prodělá jen asi $`0\text{,}9\,\%`$ populace (přesněji $`0\text{,}87\,\%`$,
včetně těch $`0\text{,}1\,\%`$, kteří byli nemocní na začátku).

**Historická poznámka.** Za otce očkování se považuje anglický lékař Edward Jenner. Všiml si,
že dojičky, které prodělaly neškodné kravské neštovice, pravými neštovicemi neonemocní, a v roce
1796 to vyzkoušel: chlapce nakazil kravskými neštovicemi a ukázal, že je pak proti pravým
imunní. (Podobný nápad měli i jiní před ním, ale Jenner ho jako první pečlivě popsal a prosadil.) Slovo vakcína pochází z latinského *vacca*, kráva. Celosvětové
očkování pak pravé neštovice úplně vymýtilo: Světová zdravotnická organizace to vyhlásila
v roce 1980.

**Poctivé varování.** Skutečné epidemie jsou složitější: lidé se nepotkávají náhodně (rodina,
škola, práce), nemoc má inkubační dobu, imunita časem slábne a lidé mění chování. Pro každou
z těch věcí existují rozšíření modelu (třeba model SEIR s inkubační dobou). Přesto základní
SIR někdy funguje překvapivě dobře. Učebnicovým příkladem je chřipka, která v roce 1978
propukla na jedné anglické internátní škole: ze 763 chlapců jich 512 muselo ulehnout a průběh
epidemie model SIR popsal velmi věrně. Uzavřená škola, kde se potkávají všichni se všemi,
je totiž skoro přesně „dobře promíchaná populace“.

## Vyzkoušej v programu

V programu vyber lekci **6. Šíření nemoci (SIR)**. Vlevo je časový průběh $`S`$, $`I`$ a $`R`$
v procentech populace, uprostřed trajektorie ve fázové rovině $`(s, i)`$, vpravo spočítané
údaje.

**1. Epidemie bez opatření.** Je nastaveno $`\beta = 0\text{,}3`$, $`\gamma = 0\text{,}1`$, nikdo
neočkovaný a na začátku nakažených $`0\text{,}1\,\%`$.

![Epidemie s R₀ = 3 bez opatření](img/l06-epidemie.png)

Vlevo: modrá křivka vnímavých padá, červená křivka infekčních vyroste do vrcholu $`30\text{,}08\,\%`$
v den $`38\text{,}4`$ a zelená křivka uzdravených se ustálí na $`94\text{,}1\,\%`$. Šedá čárkovaná čára je
práh $`s = 1/R_0 = 33\text{,}3\,\%`$: modrá křivka ji protne přesně v den vrcholu. Uprostřed je totéž
ve fázové rovině: trajektorie začíná vpravo dole (všichni vnímaví) a jde doleva; vrchol je
přesně nad prahem. V tabulce je výška vrcholu spočítaná numericky i vzorcem z oddílu 6.4.

**2. Zploštění křivky.** Posuň $`\beta`$ na $`0\text{,}2`$.

![Zploštění křivky: β = 0,2](img/l06-zplosteni.png)

Vrchol klesl na $`15\text{,}39\,\%`$ a posunul se na den $`67\text{,}6`$. Práh je teď v $`50\,\%`$. Zkus
posunout $`\beta`$ na $`0\text{,}1`$: $`R_0 = 1`$ a epidemie se nerozjede.

**3. Polovina očkovaná.** Vrať $`\beta`$ na $`0\text{,}3`$ a posuň *očkovaní* na $`50\,\%`$.

![R₀ = 3 a polovina populace očkovaná](img/l06-ockovani-50.png)

Zelená křivka teď začíná na $`50\,\%`$ (očkovaní). Epidemie je pomalá (zdvojení za $`13\text{,}95`$ dne)
a vrchol jen $`3\text{,}22\,\%`$ v den $`99\text{,}6`$. Ve fázové rovině začíná trajektorie v $`s = 50\,\%`$,
kousek vpravo od prahu, a nad prahem udělá malý oblouček.

**4. Kolektivní imunita.** Posuň očkování na $`70\,\%`$.

![R₀ = 3 a 70 % očkovaných](img/l06-ockovani-70.png)

$`R_0\,s_0 = 0\text{,}9 < 1`$: červená křivka od začátku jen klesá. Ve fázové rovině začíná
trajektorie vlevo od prahu a jde rovnou dolů. Najdi posuvníkem, při kolika procentech se
epidemie právě přestane rozjíždět: mezi 66 a 67 %.

Vyzkoušej taky posuvník *nakažení na začátku*: větší počáteční počet nemocných epidemii
uspíší, ale výšku vrcholu a celkový počet nemocných skoro nezmění.

## Kontrolní otázky

**1.** Co znamenají písmena S, I, R? Proč je $`s + i + r`$ pořád $`1`$?

<details><summary>Řešení</summary>

S jsou vnímaví (můžou se nakazit), I infekční (jsou nemocní a nakazí ostatní), R odstranění
(uzdravení a imunní, případně očkovaní). Každý člověk je v právě jedné skupině a model jen
přesouvá lidi mezi skupinami: co ubude v jedné, přibude v jiné. Formálně
$`ds + di + dr = (-\beta s i + \beta s i - \gamma i + \gamma i)\,dt = 0`$.

</details>

**2.** Proč je v rovnici člen $`\beta\,s\,i`$ (součin) a ne třeba $`\beta\,i`$?

<details><summary>Řešení</summary>

Nákaza potřebuje setkání nemocného s vnímavým a počet takových setkání je úměrný oběma
podílům. Člen $`\beta\,i`$ by znamenal, že nemocný nakazí pořád stejně lidí, i když už skoro
nikdo vnímavý nezbyl. Pak by epidemie nikdy nedosáhla vrcholu.

</details>

**3.** Nemoc trvá v průměru 5 dní. Jaké je $`\gamma`$?

<details><summary>Řešení</summary>

$`1/\gamma = 5`$, takže $`\gamma = 0\text{,}2`$ za den.

</details>

**4.** Nemoc má $`\beta = 0\text{,}5`$ a $`\gamma = 0\text{,}25`$ za den. Jaké je $`R_0`$ a kolik procent lidí
musí být imunních, aby se nešířila?

<details><summary>Řešení</summary>

$`R_0 = 0\text{,}5/0\text{,}25 = 2`$. Kolektivní imunita: $`1 - 1/2 = 50\,\%`$.

</details>

**5.** Jaký je podíl vnímavých ve chvíli, kdy je nemocných nejvíc?

<details><summary>Řešení</summary>

$`s = 1/R_0`$. V tu chvíli je $`di/dt = i\,(\beta s - \gamma) = 0`$.

</details>

**6.** Proč epidemie skončí dřív, než onemocní všichni?

<details><summary>Řešení</summary>

Když vnímavých ubude, nemocný se uzdraví dřív, než stihne nakazit dalšího ($`R_0\,s < 1`$).
Nemocných pak ubývá až k nule a zbylí vnímaví se už nemají od koho nakazit.

</details>

**7.** Co se stane s vrcholem epidemie, když lidé omezí kontakty, tedy když klesne $`\beta`$?

<details><summary>Řešení</summary>

Klesne $`R_0`$, takže vrchol bude nižší (podle vzorce z oddílu 6.4) a přijde později (růst na
začátku je pomalejší, $`\beta - \gamma`$ je menší). Nemoc navíc celkem prodělá méně lidí.

</details>

**8.** Nemoc má $`R_0 = 0\text{,}8`$. Může vyvolat epidemii?

<details><summary>Řešení</summary>

Nemůže. I v úplně vnímavé populaci je $`R_0\,s \leq 0\text{,}8 < 1`$, takže nemocných od začátku
ubývá. Jednotlivé případy se objeví, ale řetěz nákaz rychle vyhasne.

</details>

## Cvičení

**1.** Chřipka trvá v průměru 3 dny a jeden nemocný nakazí ve vnímavé populaci $`0\text{,}9`$ člověka
za den.

a) Spočítej $`R_0`$ a práh kolektivní imunity.

b) Odhadni výšku vrcholu, když na začátku je skoro každý vnímavý.

c) Za jak dlouho se zpočátku zdvojuje počet nemocných?

<details><summary>Řešení</summary>

a) $`\gamma = 1/3`$, $`\beta = 0\text{,}9`$, takže $`R_0 = 0\text{,}9 \cdot 3 = 2\text{,}7`$. Práh:
$`1 - 1/2\text{,}7 \approx 63\text{,}0\,\%`$.

b) $`i_{\max} \approx 1 - \dfrac{1 + \ln 2\text{,}7}{2\text{,}7} \approx 1 - \dfrac{1\text{,}993}{2\text{,}7} \approx 26\text{,}2\,\%`$.

c) $`\beta - \gamma = 0\text{,}9 - 0\text{,}333 = 0\text{,}567`$ za den, zdvojení za
$`\ln 2 / 0\text{,}567 \approx 1\text{,}22`$ dne. Chřipka se šíří rychle, protože nemocný nakazí hodně
lidí za den. Krátké trvání nemoci růst naopak brzdí (zvětšuje $`\gamma`$), ale na $`\beta = 0\text{,}9`$
nestačí.

</details>

**2. Kolik lidí onemocní.** Když je na začátku nakažených zanedbatelně málo ($`s_0 = 1`$,
$`i_0 = 0`$), ukaž, že podíl vnímavých na konci splňuje rovnici
$`\ln s_\infty = R_0\,(s_\infty - 1)`$. Ověř dosazením, že pro $`R_0 = 2`$ je
$`s_\infty \approx 0\text{,}2032`$.

<details><summary>Řešení</summary>

Z rovnice v oddílu 6.5 s $`s_0 = 1`$, $`i_0 = 0`$ a $`\ln 1 = 0`$:

$`\displaystyle s_\infty - \frac{\ln s_\infty}{R_0} = 1`$

$`\displaystyle \Longrightarrow\ \ln s_\infty = R_0\,(s_\infty - 1).`$

Dosazení: $`\ln 0\text{,}2032 \approx -1\text{,}5936`$ a $`2 \cdot (0\text{,}2032 - 1) = -1\text{,}5936`$. Sedí.
Nemoc tedy prodělá asi $`79\text{,}7\,\%`$ populace, stejně jako v tabulce v oddílu 6.5 (tam bylo
na začátku nakažených $`0\text{,}1\,\%`$, což výsledek skoro nezmění).

</details>

**3.** Ověř derivováním, že veličina $`V = i + s - \dfrac{\ln s}{R_0}`$ se během epidemie nemění.

<details><summary>Řešení</summary>

$`\displaystyle dV = di + ds - \frac{1}{R_0}\,\frac{ds}{s}.`$

Dosadíme $`ds = -\beta s i\,dt`$ a $`di = (\beta s i - \gamma i)\,dt`$:

$`\displaystyle dV = (\beta s i - \gamma i - \beta s i)\,dt - \frac{\gamma}{\beta}\cdot\frac{-\beta s i}{s}\,dt`$

$`\displaystyle = -\gamma i\,dt + \gamma i\,dt = 0.`$

</details>

**4.** Nemoc má $`R_0 = 4`$ a očkovaných je $`60\,\%`$.

a) Stačí to na kolektivní imunitu?

b) Odhadni výšku vrcholu (počáteční nakažené zanedbej).

c) Ověř v programu ($`\beta = 0\text{,}4`$, $`\gamma = 0\text{,}1`$, očkovaní $`60\,\%`$). Proč vyjde trochu víc?

<details><summary>Řešení</summary>

a) Práh je $`1 - 1/4 = 75\,\%`$, takže $`60\,\%`$ nestačí. $`R_0\,s_0 = 4 \cdot 0\text{,}4 = 1\text{,}6 > 1`$.

b) Se $`s_0 = 0\text{,}4`$ a $`i_0 = 0`$:

$`\displaystyle i_{\max} = 0\text{,}4 - \frac{1 + \ln 1\text{,}6}{4} \approx 0\text{,}4 - \frac{1\text{,}470}{4} \approx 3\text{,}25\,\%.`$

c) Program ukáže $`3\text{,}31\,\%`$. Rozdíl je v tom, že program začíná s $`i_0 = 0\text{,}1\,\%`$
nemocných. Součet $`i_0 + s_0 = 0\text{,}4`$ je stejný jako v odhadu, ale vnímavých je jen
$`s_0 = 0\text{,}399`$. Člen $`\ln(R_0\,s_0) = \ln 1\text{,}596`$ je proto o kousek menší a vrchol o kousek
vyšší: $`0\text{,}4 - (1 + \ln 1\text{,}596)/4 \approx 3\text{,}31\,\%`$.

</details>

**5. Stejné R₀, jiná rychlost.** V programu nastav $`\beta = 0\text{,}6`$ a $`\gamma = 0\text{,}2`$ (nemoc
trvá 5 dní a je dvakrát nakažlivější za den). Porovnej s výchozím nastavením $`\beta = 0\text{,}3`$,
$`\gamma = 0\text{,}1`$. Co se změnilo a co ne? Proč?

<details><summary>Řešení</summary>

$`R_0 = 0\text{,}6/0\text{,}2 = 3`$ je stejné. Výška vrcholu ($`30\text{,}08\,\%`$) i podíl lidí, kteří nemoc
prodělají ($`94\text{,}1\,\%`$), jsou stejné, protože vzorce z oddílů 6.4 a 6.5 závisejí jen na $`R_0`$
(a na začátku). Vrchol ale přijde dvakrát dřív, v den $`19\text{,}2`$ místo $`38\text{,}4`$. Obě rychlosti
jsou dvojnásobné, takže se celá epidemie odehraje dvakrát rychleji: je to jako pustit stejný
film zrychleně. Ve fázové rovině $`(s, i)`$ jsou obě trajektorie totožné, protože $`di/ds`$ závisí
jen na $`R_0`$.

</details>

**6. Odhad R₀ z dat.** Na začátku epidemie se počet nemocných zdvojuje každé 3 dny a nemoc
trvá v průměru 7 dní. Odhadni $`\beta`$ a $`R_0`$.

<details><summary>Řešení</summary>

Na začátku roste $`i`$ jako $`e^{(\beta - \gamma)t}`$ s dobou zdvojení $`\ln 2/(\beta - \gamma) = 3`$,
takže $`\beta - \gamma = \ln 2 / 3 \approx 0\text{,}231`$ za den. Dále $`\gamma = 1/7 \approx 0\text{,}143`$.
Tedy $`\beta \approx 0\text{,}374`$ a

$`\displaystyle R_0 = \frac{\beta}{\gamma} \approx 0\text{,}374 \cdot 7 \approx 2\text{,}62.`$

Přesně takhle se $`R_0`$ odhaduje na začátku skutečných epidemií: z rychlosti růstu a z doby,
po kterou je člověk nakažlivý.

</details>

## Shrnutí

- **Model SIR:** $`\dfrac{ds}{dt} = -\beta\,s\,i`$, $`\dfrac{di}{dt} = \beta\,s\,i - \gamma\,i`$,
  $`\dfrac{dr}{dt} = \gamma\,i`$; $`s + i + r = 1`$.
- $`\beta`$: kolik lidí za den nakazí jeden nemocný ve vnímavé populaci. $`1/\gamma`$: průměrná
  doba nemoci (spočítaná integrálem $`\int_0^\infty i_0\,e^{-\gamma t}\,dt = i_0/\gamma`$).
- **Základní reprodukční číslo** $`R_0 = \beta/\gamma`$. Nemocných přibývá, právě když
  $`R_0\,s > 1`$.
- Na začátku je růst exponenciální s rychlostí $`\beta - \gamma`$.
- **Vrchol** nastane při $`s = 1/R_0`$ a má výšku
  $`i_{\max} = i_0 + s_0 - \dfrac{1 + \ln(R_0 s_0)}{R_0}`$. Plyne to z neměnné veličiny
  $`i + s - \frac{1}{R_0}\ln s`$.
- Epidemie skončí dřív, než onemocní všichni; zbylé vnímavé $`s_\infty`$ určuje rovnice
  $`s_\infty - \frac{\ln s_\infty}{R_0} = i_0 + s_0 - \frac{\ln s_0}{R_0}`$.
- **Zploštění křivky** (menší $`\beta`$): nižší a pozdější vrchol, méně nemocných celkem.
- **Kolektivní imunita:** epidemie se nerozjede, je-li imunní víc než $`1 - 1/R_0`$ populace.
  Očkování chrání i neočkované.

---

Předchozí lekce: [5. Soustavy rovnic](05-soustavy-rovnic.md) ·
Další lekce: [7. Rovnice 2. řádu: kmitání](07-kmitani.md)
