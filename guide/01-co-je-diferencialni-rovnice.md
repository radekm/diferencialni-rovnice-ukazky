# Lekce 1: Co je diferenciální rovnice

*Rovnice, jejíž neznámou je celá funkce, a směrové pole, ve kterém je řešení vidět dřív,
než ho spočítáme.*

## Úvod

Obyčejná rovnice jako $`x^2 = 4`$ se ptá na **číslo**: které $`x`$ ji splní? Diferenciální rovnice se
ptá na **funkci**. Neříká přímo, jaká ta funkce je. Říká jen, *jak rychle se mění*, a to
v závislosti na tom, kde právě je.

Takový popis je v přírodě i v ekonomii nejběžnější. Málokdy známe vzorec pro to, kolik bude
čeho za rok. Často ale víme, jak se věci mění *teď*: peníze na účtu přibývají tím rychleji,
čím víc jich tam je; horký čaj chladne tím rychleji, čím je teplejší než pokoj; nemoc se šíří
tím rychleji, čím víc lidí je nakažených. Každá z těch vět je diferenciální rovnice.

V lekci 0 jsme si připravili větu *pod mikroskopem je křivka přímka*. Dnes uvidíme, že díky ní
jde řešení diferenciální rovnice doslova vidět ještě dřív, než ho spočítáme.

## 1.1 Rovnice, jejíž neznámou je funkce

Podívej se na rovnici

```math
\frac{dy}{dt} = 0\text{,}05\,y.
```

Neznámá je funkce $`y(t)`$, kde $`t`$ je čas. Přečteno slovy: *rychlost, jakou se $`y`$ mění, je
v každém okamžiku rovna pěti setinám současné hodnoty $`y`$.*

Kdyby $`y`$ byly koruny na účtu a $`t`$ roky, říká rovnice, že účet roste rychlostí 5 % ze
zůstatku za rok. Na tisícikoruně přibývá rychlostí 50 Kč za rok, na dvou tisících rychlostí
100 Kč za rok. Čím víc peněz, tím rychleji přibývají. (Takhle se chová úrok, který banka
připisuje „průběžně“. Podrobně se mu budeme věnovat v lekci 3.)

Zapsat totéž můžeme i infinitezimálně. Vynásobíme obě strany $`dt`$:

```math
dy = 0\text{,}05\,y\,dt.
```

*Za okamžik $`dt`$ přibude $`0\text{,}05\,y\,dt`$.* Tenhle zápis budeme používat často, protože
přesně popisuje, co se děje „teď“.

**Další příklady** (zatím jen pro představu; každému se budeme věnovat později):

- Hrnek čaje o teplotě $`T`$ (ve stupních Celsia) v pokoji s teplotou $`20\,^\circ\mathrm{C}`$:
  $`\dfrac{dT}{dt} = -k\,(T - 20)`$.
  Čím je čaj teplejší než pokoj, tím rychleji chladne. Znaménko minus říká, že teplota klesá.
  (Lekce 4.)
- Počet nakažených lidí při epidemii roste tím rychleji, čím víc je nakažených *a zároveň* čím
  víc je ještě zdravých lidí, které mohou nakazit. (Lekce 6.)

> **Definice.** **Diferenciální rovnice** je rovnice, ve které vystupuje neznámá funkce a její
> derivace. Pokud neznámá funkce závisí jen na jedné proměnné (u nás většinou na čase $`t`$),
> mluvíme o **obyčejné** diferenciální rovnici. **Řád** rovnice je řád nejvyšší derivace,
> která se v ní objeví.

V této a několika dalších lekcích se budeme věnovat rovnicím **prvního řádu** ve tvaru

```math
\frac{dy}{dt} = f(t, y),
```

kde $`f`$ je nějaký předpis, který z času a současné hodnoty spočítá rychlost změny.
U rovnice $`dy/dt = 0\text{,}05\,y`$ je $`f(t, y) = 0\text{,}05\,y`$; čas $`t`$ v předpisu vůbec nevystupuje.

## 1.2 Co je řešení

**Řešení** diferenciální rovnice je funkce, která po dosazení rovnici splní, a to v každém
okamžiku $`t`$.

**Příklad.** Je $`y = e^{0\text{,}05 t}`$ řešením rovnice $`dy/dt = 0\text{,}05\,y`$?

Spočítáme derivaci. Podle řetízkového pravidla (s $`u = 0\text{,}05\,t`$, takže $`du/dt = 0\text{,}05`$):

```math
\frac{dy}{dt} = \frac{d\left(e^u\right)}{du} \cdot \frac{du}{dt} = e^{0\text{,}05 t} \cdot 0\text{,}05 = 0\text{,}05\,y.
```

Levá strana se rovná pravé pro každé $`t`$, takže ano, je to řešení.

Stejně tak je řešením $`y = 1000\,e^{0\text{,}05 t}`$, $`y = 7\,e^{0\text{,}05 t}`$ nebo $`y = -3\,e^{0\text{,}05 t}`$.
Obecně $`y = C\,e^{0\text{,}05 t}`$ pro libovolnou konstantu $`C`$ (ověř si to). Speciálně pro $`C = 0`$
dostaneme řešení $`y = 0`$: na prázdném účtu nic nepřibývá.

**Příklad, který nevyjde.** Je řešením $`y = 1 + 0\text{,}05\,t`$? Derivace je $`dy/dt = 0\text{,}05`$, ale
pravá strana je $`0\text{,}05\,y = 0\text{,}05 + 0\text{,}0025\,t`$. Ty se rovnají jen pro $`t = 0`$, ne pro
každé $`t`$. Není to řešení. (Je to „úrok“, který se počítá pořád jen z původní částky, takže
neroste s rostoucím zůstatkem.)

## 1.3 Počáteční podmínka

Diferenciální rovnice má obvykle **nekonečně mnoho řešení**. To dává smysl: rovnice
$`dy = 0\text{,}05\,y\,dt`$ popisuje, *jak se* účet vyvíjí, ale neříká, kolik na něm bylo na začátku.
Tuhle chybějící informaci dodá **počáteční podmínka**, například

```math
y(0) = 1000.
```

Z řešení $`y = C\,e^{0\text{,}05 t}`$ dosazením $`t = 0`$ dostaneme $`y(0) = C\,e^0 = C`$, takže $`C = 1000`$
a řešení je

```math
y = 1000\,e^{0\text{,}05 t}.
```

Rovnice je jako návod „v každé chvíli jdi tímhle směrem a tak rychle“; počáteční podmínka říká,
kde stojíš na startu. Teprve obojí dohromady určuje cestu.

## 1.4 Směrové pole

Teď to hlavní. Vezmi rovnici $`dy/dt = f(t, y)`$ a nějaký bod $`(t, y)`$ v rovině. Pokud nějaké
řešení tímhle bodem prochází, rovnice nám přesně řekne, jaký sklon v něm má: $`f(t, y)`$.

**Příklad.** Pro rovnici $`dy/dt = t - y`$ v bodě $`(1, 3)`$ je sklon $`1 - 3 = -2`$. Řešení, které
prochází bodem $`(1, 3)`$, tam klesá se sklonem $`-2`$.

Nakreslíme do mnoha bodů roviny krátkou úsečku se sklonem $`f(t, y)`$. Vznikne **směrové pole**.

Proč je to užitečné? Připomeň si lekci 0: pod mikroskopem je graf každé hladké funkce přímka,
a to přímka se sklonem rovným derivaci. Graf řešení je tedy pod mikroskopem v každém bodě
přesně taková úsečka, jakou jsme do toho bodu nakreslili. Infinitezimálně řečeno: z bodu
$`(t, y)`$ se řešení posune do bodu

```math
\big(t + dt,\; y + f(t, y)\,dt\big).
```

V tom novém bodě dostane od rovnice nový sklon, posune se o další okamžik, a tak dál.

> **Pravidlo (směrové pole).** Graf řešení se v každém bodě dotýká úsečky směrového pole.
> Řešení se nechává polem unášet jako list na hladině potoka: kam ho položíš (počáteční
> podmínka), odtud pluje po proudu (rovnice).

Ze směrového pole vidíš tvar řešení, aniž bys cokoli spočítal. Tohle „unášení po malých
krocích“ budeme v lekci 2 dělat i ručně a s konečnými kroky. Tak vznikne Eulerova metoda.

## 1.5 Co se dá vyčíst z pole bez vzorců

**Konstantní řešení.** Kde je pravá strana nulová podél celé vodorovné přímky, tam je sama
ta přímka řešením. U $`dy/dt = 0\text{,}05\,y`$ je to $`y = 0`$. U $`dy/dt = y(1 - y)`$ jsou to $`y = 0`$
a $`y = 1`$. Takovým řešením se říká **rovnovážné stavy** a budou hlavní postavou lekce 4.

**Rovnice bez $`t`$ na pravé straně.** Když $`f`$ závisí jen na $`y`$ (jako $`0\text{,}05\,y`$ nebo
$`y(1 - y)`$), je sklon pro dané $`y`$ v každém čase stejný. Pole pak vypadá v každém svislém
sloupci stejně a řešení jsou navzájem jen posunutá v čase. Takovým rovnicím se říká
**autonomní**.

**Řešení se nekříží.** U rozumných rovnic (všech, které v učebnici potkáme) se grafy dvou
různých řešení nikdy neprotnou. Představ si, že by se dvě řešení potkala v bodě $`(t, y)`$.
V tom bodě by obě dostala od rovnice stejný sklon, za okamžik by byla ve stejném bodě, tam by
zase dostala stejný sklon… a pokračovala by společně navždy. Nemohla by tedy být různá.
(Přesně to říká *věta o jednoznačnosti řešení*; důkaz vynecháme.)

Z toho plyne užitečný trik. Když víš, že $`y = 1`$ je řešení rovnice $`dy/dt = y(1 - y)`$, víš
také, že žádné řešení, které začíná pod jedničkou, se přes jedničku nikdy nedostane.

## Vyzkoušej v programu

V programu vyber lekci **1. Směrové pole**. Program kreslí řešení numericky a velmi přesně;
jak se to dělá, uvidíme v lekcích 2 a 8.

**1. Pole bez řešení.** Na začátku je zvolená rovnice $`dy/dt = k\,y`$ s $`k = 0\text{,}5`$.

![Směrové pole rovnice dy/dt = 0,5 y](img/l01-smerove-pole.png)

Všimni si, že nad osou $`t`$ úsečky stoupají a pod ní klesají. Čím dál od osy, tím jsou strmější.
Na ose samé jsou vodorovné. Když najedeš myší do grafu, pod grafem uvidíš souřadnice a sklon
v tom místě. Zkus bod $`t = 0`$, $`y = 2`$: sklon je $`0\text{,}5 \cdot 2 = 1`$.

**2. Řešení.** Klikni do grafu do několika bodů na svislé ose ($`t = 0`$). Z každého bodu vyjde
řešení dopředu i dozadu v čase.

![Několik řešení rovnice dy/dt = 0,5 y](img/l01-reseni-rustu.png)

Řešení s $`y(0) = 0`$ je vodorovná přímka. Kladná řešení rostou čím dál rychleji, záporná čím dál
rychleji klesají. Žádná dvě se neprotínají. Teď posuň posuvník $`k`$ do záporných hodnot: z růstu
se stane rozpad a všechna řešení se blíží k nule.

**3. Rovnice $`dy/dt = t - y`$.** Vyber ji v nabídce *Rovnice* a naklikej několik řešení.

![Řešení rovnice dy/dt = t − y](img/l01-t-minus-y.png)

Tady pravá strana závisí i na čase, takže pole se zleva doprava mění. Ať začneš kdekoli, řešení
se časem přimkne k jedné šikmé přímce. Která to je, zjistíš v cvičení 2.

**4. Rovnice $`dy/dt = y(1 - y)`$.**

![Řešení rovnice dy/dt = y(1 − y)](img/l01-logisticka.png)

Vodorovné přímky $`y = 0`$ a $`y = 1`$ jsou řešení. Řešení mezi nimi mají tvar písmene S a blíží se
k jedničce. Řešení nad jedničkou k ní klesají. Řešení pod nulou utíkají dolů. Tuhle rovnici
potkáme znovu v lekci 4 jako model růstu populace s omezenými zdroji.

**5. Rovnice $`dy/dt = t`$.** Naklikej několik řešení. Všechna vypadají stejně, jen jsou
posunutá nahoru nebo dolů. Proč, uvidíš v cvičení 5.

## Kontrolní otázky

**1.** Co je neznámou v diferenciální rovnici?

<details><summary>Řešení</summary>

Funkce (například $`y(t)`$), ne číslo. Rovnice předepisuje, jak se ta funkce mění.

</details>

**2.** Je $`y = e^{2t}`$ řešením rovnice $`dy/dt = 2y`$? A je jím $`y = t^2`$?

<details><summary>Řešení</summary>

$`y = e^{2t}`$: derivace je $`2e^{2t} = 2y`$, takže ano.

$`y = t^2`$: derivace je $`2t`$, ale $`2y = 2t^2`$. To se rovná jen pro $`t = 0`$ a $`t = 1`$, ne pro
každé $`t`$, takže to řešení není.

</details>

**3.** Jaký sklon má v bodě $`(1, 3)`$ řešení rovnice $`dy/dt = t - y`$? Roste tam, nebo klesá?

<details><summary>Řešení</summary>

Sklon je $`f(1, 3) = 1 - 3 = -2`$. Je záporný, takže řešení tam klesá.

</details>

**4.** Kolik řešení má rovnice $`dy/dt = 0\text{,}05\,y`$? Co z nich vybere jedno konkrétní?

<details><summary>Řešení</summary>

Nekonečně mnoho, $`y = C\,e^{0\text{,}05 t}`$ pro každé $`C`$. Jedno konkrétní vybere počáteční
podmínka, třeba $`y(0) = 1000`$ dá $`C = 1000`$.

</details>

**5.** Mohou se grafy dvou různých řešení rovnice $`dy/dt = y(1 - y)`$ protnout? Proč?

<details><summary>Řešení</summary>

Nemohou. V průsečíku by obě řešení měla stejnou hodnotu, a tedy od rovnice dostala stejný
sklon. Za okamžik by byla zase ve stejném bodě a tak dál, takže by šla stále spolu a nebyla
by různá.

</details>

**6.** Proč vypadá směrové pole rovnice $`dy/dt = y(1 - y)`$ v každém svislém sloupci stejně?

<details><summary>Řešení</summary>

Protože pravá strana nezávisí na $`t`$. Sklon v bodě $`(t, y)`$ závisí jen na $`y`$, takže pro
pevné $`y`$ je v každém čase stejný. Je to autonomní rovnice.

</details>

**7.** Které konstantní funkce $`y = c`$ jsou řešením rovnice $`dy/dt = y(1 - y)`$? A rovnice
$`dy/dt = t - y`$?

<details><summary>Řešení</summary>

Konstanta má derivaci $`0`$, takže potřebujeme, aby pravá strana byla nulová pro všechna $`t`$.

U $`y(1 - y)`$: $`c(1 - c) = 0`$, takže $`c = 0`$ nebo $`c = 1`$.

U $`t - y`$: $`t - c = 0`$ by muselo platit pro každé $`t`$, což nejde. Tahle rovnice žádné konstantní
řešení nemá.

</details>

## Cvičení

**1.** Ověř, že $`y = C\,e^{kt}`$ je řešením rovnice $`dy/dt = k\,y`$ pro každou konstantu $`C`$.
Pak najdi řešení rovnice $`dy/dt = 0\text{,}5\,y`$ s počáteční podmínkou $`y(0) = 3`$ a spočítej $`y(2)`$.

<details><summary>Řešení</summary>

Podle řetízkového pravidla je

$`\displaystyle \frac{dy}{dt} = C \cdot k\,e^{kt} = k \cdot C\,e^{kt} = k\,y.`$

Pro $`k = 0\text{,}5`$ a $`y(0) = 3`$: $`y(0) = C\,e^0 = C`$, takže $`C = 3`$ a $`y = 3\,e^{0\text{,}5 t}`$.

$`\displaystyle y(2) = 3\,e^{0\text{,}5 \cdot 2} = 3e \approx 8\text{,}15.`$

</details>

**2.** Ověř, že $`y = t - 1 + C\,e^{-t}`$ je řešením rovnice $`dy/dt = t - y`$ pro každé $`C`$.

a) Najdi řešení s $`y(0) = 2`$.

b) Které řešení je přímka? Proč se k ní ostatní řešení přimknou?

c) Ve kterém bodě má řešení z části a) minimum?

<details><summary>Řešení</summary>

Derivace: $`\dfrac{dy}{dt} = 1 - C\,e^{-t}`$. Pravá strana:

$`\displaystyle t - y = t - \left(t - 1 + C\,e^{-t}\right) = 1 - C\,e^{-t}.`$

Obě strany se rovnají, takže je to řešení.

a) $`y(0) = 0 - 1 + C = 2`$, tedy $`C = 3`$ a $`y = t - 1 + 3\,e^{-t}`$.

b) Pro $`C = 0`$ dostaneme přímku $`y = t - 1`$. U ostatních řešení se od ní liší člen $`C\,e^{-t}`$,
a ten s rostoucím časem rychle mizí (třeba $`e^{-5} \approx 0\text{,}007`$). Proto se všechna řešení
k přímce $`y = t - 1`$ přimknou. Na obrázku výše (bod 3 v části *Vyzkoušej v programu*) je to červené
řešení s $`y(0) = -1`$.

c) Minimum je tam, kde je sklon nulový: $`dy/dt = t - y = 0`$, tedy $`y = t`$. Zároveň
$`dy/dt = 1 - 3\,e^{-t} = 0`$, tedy $`e^{-t} = 1/3`$ a $`t = \ln 3 \approx 1\text{,}10`$. Pak
$`y = t = \ln 3 \approx 1\text{,}10`$. Minimum leží v bodě $`(\ln 3, \ln 3)`$. Ověř si to na
stejném obrázku: fialové řešení s $`y(0) = 2`$ má nejnižší bod kousek vpravo od $`t = 1`$ ve výšce asi $`1\text{,}1`$.

</details>

**3.** Bez programu: nakresli si na papír směrové pole rovnice $`dy/dt = -y`$ v bodech, kde
$`t \in \{0, 1, 2\}`$ a $`y \in \{-1, 0, 1, 2\}`$. Načrtni několik řešení a odhadni jejich vzorec.

<details><summary>Řešení</summary>

Sklon je $`-y`$ a nezávisí na $`t`$, takže v každém sloupci je stejný:

| $`y`$ | $`2`$ | $`1`$ | $`0`$ | $`-1`$ |
|---|---|---|---|---|
| sklon | $`-2`$ | $`-1`$ | $`0`$ | $`1`$ |

Nad osou úsečky klesají, pod osou stoupají, na ose jsou vodorovné. Všechna řešení se proto
blíží k nule, a čím jsou blíž, tím pomaleji. Podle cvičení 1 s $`k = -1`$ je to $`y = C\,e^{-t}`$.
V programu si to ověříš rovnicí $`dy/dt = k\,y`$ s $`k = -1`$.

</details>

**4.** Účet se spořením se řídí rovnicí $`dy/dt = 0\text{,}05\,y`$, kde $`y`$ je zůstatek v korunách
a $`t`$ čas v letech.

a) V jakých jednotkách je $`dy/dt`$? Jakou rychlostí roste účet se zůstatkem 1000 Kč a jakou se
zůstatkem 2000 Kč?

b) Na začátku je na účtu 1000 Kč. Kolik tam bude za 10 let?

<details><summary>Řešení</summary>

a) $`dy/dt`$ je v korunách za rok (Kč lomeno rok, jak napovídá Leibnizův zápis). Při 1000 Kč je
$`dy/dt = 0\text{,}05 \cdot 1000 = 50`$ Kč za rok, při 2000 Kč je to 100 Kč za rok.

b) Řešení s $`y(0) = 1000`$ je $`y = 1000\,e^{0\text{,}05 t}`$, takže

$`\displaystyle y(10) = 1000\,e^{0\text{,}5} \approx 1648\text{,}72\ \text{Kč}.`$

Kdyby účet rostl pořád jen o 50 Kč ročně, měl bys 1500 Kč. Těch 148,72 Kč navíc je „úrok
z úroků“, protože rychlost přírůstku roste s rostoucím zůstatkem.

</details>

**5.** Najdi všechna řešení rovnice $`dy/dt = t`$ a vysvětli, proč jsou v programu všechna
stejná, jen posunutá. Které řešení prochází bodem $`(0, -2)`$?

<details><summary>Řešení</summary>

Hledáme funkce, jejichž derivace je $`t`$. Jednou z nich je $`t^2/2`$, protože
$`\frac{d}{dt}\left(t^2/2\right) = t`$. Přičtením konstanty se derivace nezmění, takže řešením je
každá funkce

$`\displaystyle y = \frac{t^2}{2} + C.`$

(Že jiná řešení nejsou, uvidíme v lekci 2.) Různá $`C`$ jen posouvají parabolu nahoru a dolů,
proto řešení vypadají stejně. Pravá strana tu nezávisí na $`y`$, takže sklon v daném čase je
pro všechna řešení stejný a řešení jdou „rovnoběžně“.

Bodem $`(0, -2)`$ prochází řešení s $`C = -2`$, tedy $`y = t^2/2 - 2`$.

Rovnice typu $`dy/dt = f(t)`$ (pravá strana bez $`y`$) jsou vlastně otázka „najdi funkci, když
znáš její derivaci“. Tomu se říká integrování a v lekci 2 ho poskládáme z nekonečně malých
kousků.

</details>

**6.** Rovnice $`dy/dt = y(1 - y)`$, počáteční podmínka $`y(0) = 0\text{,}1`$. Bez počítání, jen
z vlastností z oddílu 1.5, zdůvodni, že řešení stále roste, ale nikdy nepřekročí $`1`$.

<details><summary>Řešení</summary>

Řešení nepřekročí $`1`$: konstanta $`y = 1`$ je řešení a různá řešení se nekříží. Ze stejného
důvodu neklesne pod $`0`$. Pro $`0 < y < 1`$ je $`y > 0`$ i $`1 - y > 0`$, takže sklon $`y(1 - y)`$ je
kladný a řešení pořád roste. Roste tedy a zároveň zůstává pod jedničkou, takže se k ní musí
čím dál víc blížit. (Na začátku je sklon $`0\text{,}1 \cdot 0\text{,}9 = 0\text{,}09`$, u $`y = 0\text{,}5`$ je
největší, $`0\text{,}25`$, a u jedničky klesá k nule. Proto tvar písmene S.)

</details>

## Shrnutí

- **Diferenciální rovnice** je rovnice pro neznámou funkci, ve které vystupuje její derivace.
  Rovnice prvního řádu má tvar $`\dfrac{dy}{dt} = f(t, y)`$, infinitezimálně
  $`dy = f(t, y)\,dt`$.
- **Řešení** je funkce, která rovnici splní v každém okamžiku. Ověřuje se dosazením.
- Rovnice má obvykle nekonečně mnoho řešení. Jedno vybere **počáteční podmínka** $`y(t_0) = y_0`$.
- **Směrové pole** ukazuje v každém bodě sklon $`f(t, y)`$. Graf řešení se úseček pole dotýká;
  řešení se polem nechá unášet.
- Konstantní řešení (**rovnovážné stavy**) leží tam, kde je pravá strana pro všechna $`t`$ nulová.
- Rovnice bez $`t`$ na pravé straně je **autonomní**: pole je v každém sloupci stejné.
- Dvě různá řešení se nekříží.
- $`\dfrac{d}{dt}\left(C\,e^{kt}\right) = k\,C\,e^{kt}`$, takže $`y = C\,e^{kt}`$ řeší
  $`\dfrac{dy}{dt} = k\,y`$.

---

Předchozí lekce: [0. Kalkulový mikroskop](00-kalkulovy-mikroskop.md) ·
Další lekce: [2. Eulerova metoda a integrál](02-eulerova-metoda-a-integral.md)
