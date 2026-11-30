# Lekce 3: Separace proměnných, exponenciála, logaritmus

*Jak vyřešit rovnici rozdělením na dvě strany, proč mají radioaktivní látky poločas
a co má číslo e společného s bankou.*

## Úvod

Zatím jsme řešení buď uhodli a ověřili dosazením (lekce 1), nebo jsme řešili rovnice
$`dy/dt = f(t)`$ integrálem (lekce 2). Dnes přidáme první skutečnou metodu, jak řešení *najít*:
**separaci proměnných**. Funguje pro rovnice, ve kterých jde pravá strana rozdělit na „část
s $`t`$“ krát „část s $`y`$“.

Nejdůležitější taková rovnice je

```math
\frac{dy}{dt} = k\,y,
```

rychlost změny úměrná velikosti. Popisuje růst peněz na účtu, rozpad radioaktivních látek,
odbourávání léku v krvi i (na začátku) šíření epidemie. Uvidíme, proč se v takových dějích
objevuje *doba zdvojení* a *poločas*, a jak z této rovnice vyrůstá spojité úročení. To budeme potřebovat
až u Black–Scholese.

## 3.1 Separace proměnných

Vezmi rovnici, jejíž pravá strana je součin funkce času a funkce $`y`$:

```math
\frac{dy}{dt} = g(t)\,h(y).
```

Vynásob $`dt`$ a vyděl $`h(y)`$:

```math
\frac{dy}{h(y)} = g(t)\,dt.
```

Všechno s $`y`$ je vlevo, všechno s $`t`$ vpravo. Proměnné jsme **oddělili** (separovali).

Co ta rovnost znamená? V každém okamžiku se změní čas o $`dt`$ a hodnota o $`dy`$. Levá strana je
nekonečně malý kousek $`dy/h(y)`$, pravá kousek $`g(t)\,dt`$, a ty dva jsou v každém okamžiku
stejné. Když je sečteme přes všechny okamžiky od začátku ($`t = 0`$, hodnota $`y_0`$) až do času
$`t`$ (hodnota $`y(t)`$), musí být stejné i součty:

```math
\int_{y_0}^{y(t)} \frac{dy}{h(y)} = \int_0^t g(s)\,ds.
```

Vlevo sčítáme kousky „podle $`y`$“, vpravo „podle času“, ale jsou to tytéž kousky, jen jinak
pojmenované. Oba integrály pak spočítáme hlavní větou z lekce 2.

V praxi se meze často vynechávají, obě strany se zintegrují „neurčitě“ a konstanta se dopočítá
z počáteční podmínky:

> **Postup (separace proměnných).**
> 1. Převeď rovnici na tvar $`\dfrac{dy}{h(y)} = g(t)\,dt`$.
> 2. Najdi primitivní funkce obou stran a přidej jednu konstantu $`C`$.
> 3. Vyjádři $`y`$.
> 4. Konstantu $`C`$ urči z počáteční podmínky.
>
> **Pozor:** dělit $`h(y)`$ smíme jen tam, kde $`h(y) \neq 0`$. Je-li $`h(y_0) = 0`$, je řešením
> konstanta $`y = y_0`$ (rovnovážný stav z lekce 1).

## 3.2 Rovnice dy/dt = k·y

**Logaritmus v kostce.** Přirozený logaritmus $`\ln`$ je funkce inverzní k $`e^x`$:
$`\ln a`$ je to číslo, na které musíš umocnit $`e`$, abys dostal $`a`$. Platí $`e^{\ln a} = a`$,
$`\ln(e^x) = x`$, $`\ln(ab) = \ln a + \ln b`$ a $`\ln(a^b) = b \ln a`$. V lekci 0 jsme odvodili
$`d(\ln y) = dy/y`$ (pro $`y > 0`$). Pro záporné $`y`$ platí totéž s $`\ln|y|`$ (ověř si derivací
$`\ln(-y)`$ řetízkovým pravidlem). Primitivní funkce k $`1/y`$ je tedy $`\ln|y|`$.

Teď separace. Z $`dy/dt = k\,y`$ dostaneme

```math
\frac{dy}{y} = k\,dt
\qquad\Longrightarrow\qquad
\ln|y| = k\,t + C.
```

Umocníme $`e`$ na obě strany: $`|y| = e^{kt + C} = e^C\,e^{kt}`$. Číslo $`e^C`$ je nějaká kladná
konstanta, a když dovolíme i znaménko, můžeme psát $`y = A\,e^{kt}`$. (Dělili jsme $`y`$, takže
jsme přišli o řešení $`y = 0`$. To ale dostaneme volbou $`A = 0`$.) Z počáteční podmínky
$`y(0) = y_0`$ je $`A = y_0`$:

> **Věta (exponenciální růst a rozpad).** Řešení rovnice $`\dfrac{dy}{dt} = k\,y`$ s počáteční
> podmínkou $`y(0) = y_0`$ je
>
> ```math
> y(t) = y_0\,e^{kt}.
> ```
>
> Pro $`k > 0`$ jde o **růst**, pro $`k < 0`$ o **rozpad** (hodnota se blíží k nule).

Totéž jsme v lekci 1 uhodli. Teď jsme to odvodili.

**Ještě jeden příklad, ve kterém se něco pokazí.** Rovnice $`dy/dt = y^2`$, $`y(0) = 1`$. Separace:

```math
\frac{dy}{y^2} = dt
\qquad\Longrightarrow\qquad
-\frac{1}{y} = t + C.
```

Z $`y(0) = 1`$ je $`C = -1`$, takže $`-1/y = t - 1`$, tedy

```math
y = \frac{1}{1 - t}.
```

V čase $`t = 0\text{,}5`$ je $`y = 2`$, v čase $`0\text{,}9`$ je $`y = 10`$, v čase $`0\text{,}99`$ je $`y = 100`$, a v čase
$`t = 1`$ řešení **uteče do nekonečna**. Čím víc $`y`$, tím rychleji roste ($`y^2`$ roste rychleji než
$`y`$), a to tak prudce, že nekonečna dosáhne za konečný čas. U $`dy/dt = k\,y`$ se to stát nemůže:
exponenciála roste rychle, ale konečná je v každém čase. Diferenciální rovnice umí překvapit,
a proto se vyplatí řešení opravdu spočítat, ne ho jen odhadnout od oka.

## 3.3 Doba zdvojení a poločas

U rovnice $`dy/dt = k\,y`$ s $`k > 0`$ si polož otázku: za jak dlouho se hodnota zdvojnásobí?
Hledáme $`T`$, pro které $`y(t + T) = 2\,y(t)`$:

```math
y_0\,e^{k(t + T)} = 2\,y_0\,e^{kt}
\quad\Longleftrightarrow\quad
e^{kT} = 2
\quad\Longleftrightarrow\quad
T = \frac{\ln 2}{k}.
```

$`T`$ **nezávisí na $`t`$ ani na $`y_0`$**. Ať je na účtu tisíc nebo milion, zdvojení trvá stejně
dlouho. To je podpis exponenciálního růstu. Pro rozpad ($`k < 0`$) vyjde stejně **poločas**, doba,
za kterou klesne hodnota na polovinu: $`T = \ln 2 / |k|`$.

Protože $`\ln 2 \approx 0\text{,}693`$, používá se v praxi **pravidlo 70**: když něco roste o $`p`$
procent za rok, zdvojí se zhruba za $`70/p`$ let. Při spojitém růstu 5 % ročně ($`k = 0\text{,}05`$)
je to přesně $`\ln 2 / 0\text{,}05 \approx 13\text{,}86`$ roku, pravidlo dává 14. (Když se 5 % připisuje
jednou ročně, jako v oddílu 3.4, trvá zdvojení o něco déle, $`\ln 2 / \ln 1\text{,}05 \approx 14\text{,}21`$
roku.)

### Radioaktivní rozpad

Všechno kolem nás se skládá z nepředstavitelně malých částeček, **atomů**. Většina atomů je
stálá, ale některé druhy jsou nestálé: v náhodném okamžiku se samy od sebe přemění na jiný
druh atomu a přitom vyzáří kousek energie. Tomu se říká **radioaktivní rozpad**. Příkladem je
uhlík 14, který vzniká v atmosféře a dostává se do všech živých organismů.

Klíčová vlastnost: každý takový atom má v každém okamžiku *stejnou* malou šanci, že se rozpadne,
bez ohledu na to, jak je starý. Šance, že se rozpadne během okamžiku $`dt`$, je $`\lambda\,dt`$
(řecké písmeno lambda, nějaká konstanta). Máme-li $`N`$ atomů, rozpadne se jich za okamžik
v průměru $`\lambda N\,dt`$, takže

```math
dN = -\lambda\,N\,dt.
```

To je naše rovnice s $`k = -\lambda`$. Počet atomů klesá exponenciálně a má poločas
$`T = \ln 2 / \lambda`$. U uhlíku 14 je poločas asi 5730 let.

Na tom stojí **radiouhlíkové datování**. Živý organismus má v sobě stále stejný podíl uhlíku 14,
protože ho průběžně doplňuje (dýcháním, potravou). Po smrti doplňování skončí a uhlík 14 se jen
rozpadá. Když v kosti zbývá čtvrtina původního množství, uplynuly dva poločasy, tedy asi
11 460 let.

Stejně se chovají i **léky v krvi**: tělo každou hodinu odbourá zhruba stejný *podíl* toho, co
v krvi je. Lék s poločasem 4 hodiny, kterého je na začátku 200 mg, má po 12 hodinách (tři
poločasy) v krvi $`200 / 8 = 25`$ mg.

## 3.4 Úročení

Teď finance, od úplného začátku.

**Úrok** je odměna za půjčení peněz. Když uložíš peníze do banky, banka si je od tebe vlastně
půjčuje a platí ti za to úrok. Výše úroku se udává jako **roční úroková sazba**, například
5 % ročně: kdo uloží 1000 Kč na rok, dostane na konci roku 50 Kč navíc.

Co když peníze necháš v bance déle? Po prvním roce máš 1050 Kč a ve druhém roce se úrok počítá
z 1050 Kč, ne z 1000. Dostaneš $`52\text{,}50`$ Kč, tedy i úrok z loňského úroku. Tomu se říká
**složené úročení**. Za $`t`$ let máš $`1000 \cdot 1\text{,}05^t`$ Kč.

**Častější připisování.** Banka může úrok připisovat i častěji, třeba měsíčně. Pak každý měsíc
přidá dvanáctinu sazby, $`5\,\% / 12`$, ale úrok z úroku začne vydělávat dřív. Při připisování
$`n`$-krát ročně a sazbě $`r`$ (jako desetinné číslo, $`5\,\% = 0\text{,}05`$) je zůstatek po $`t`$ letech

```math
P \left(1 + \frac{r}{n}\right)^{n t},
```

kde $`P`$ je počáteční vklad.

**Spojité úročení.** A co kdyby banka připisovala úrok v každém okamžiku? Za okamžik $`dt`$
přibude úrok $`r\,y\,dt`$ ze současného zůstatku $`y`$:

```math
dy = r\,y\,dt
\qquad\Longleftrightarrow\qquad
\frac{dy}{dt} = r\,y.
```

To je naše rovnice s $`k = r`$, takže zůstatek je $`P\,e^{rt}`$. Stejný výsledek dává i vzorec pro
$`n`$-krát ročně s nekonečně velkým $`n`$: podle lekce 0 je $`(1 + r/n)^n \approx e^r`$.

Pro 1000 Kč při 5 % na 10 let:

| připisování | zůstatek po 10 letech |
|---|---|
| ročně | 1628,89 Kč |
| čtvrtletně | 1643,62 Kč |
| měsíčně | 1647,01 Kč |
| denně | 1648,66 Kč |
| spojitě | 1648,72 Kč |

Častější připisování pomáhá, ale čím dál méně. Spojité úročení je strop, přes který se nedostaneš.
Za jeden rok přinese spojité úročení s $`r = 5\,\%`$ přírůstek $`e^{0\text{,}05} - 1 \approx 5\text{,}127\,\%`$.

**Historická poznámka.** Přesně touhle otázkou se v roce 1683 zabýval Jacob Bernoulli: kolik
získám za rok z jedné koruny (tehdy samozřejmě ne koruny) při úroku 100 %, když budu úrok
připisovat čím dál častěji? Ročně dostane 2, měsíčně $`2\text{,}61`$, denně $`2\text{,}71`$…
Bernoulli ukázal, že výsledek s častějším připisováním roste, ale nikdy nepřekročí 3. Dnes víme,
že se blíží k $`e \approx 2\text{,}718`$. Bývá to považováno za první objevení čísla $`e`$. Přesnou
hodnotu a písmeno $`e`$ mu ale dal až Leonhard Euler o několik desetiletí později.

**Pohled dozadu: diskontování.** Kolik musím uložit dnes, abych měl za $`t`$ let částku $`K`$? Při
spojitém úročení $`P\,e^{rt} = K`$, takže $`P = K\,e^{-rt}`$. Tomu se říká **současná hodnota**
budoucí částky a v lekcích 13 a 14 o opcích ji budeme potřebovat pořád.

## Vyzkoušej v programu

V programu vyber lekci **3. Růst, rozpad a úročení**.

**1. Růst.** V režimu *Růst a rozpad* je nastaveno $`k = 0\text{,}3`$ a $`y(0) = 1`$. Červené body ukazují
hodnotu po každé době zdvojení.

![Exponenciální růst s k = 0,3](img/l03-rust.png)

Doba zdvojení je $`\ln 2 / 0\text{,}3 \approx 2\text{,}31`$. Body leží ve výškách $`2, 4, 8, 16`$ a jsou od sebe
vodorovně stejně daleko. Změň $`y(0)`$: všechno se přeškáluje, ale doba zdvojení zůstane.

**2. Rozpad.** Posuň $`k`$ na $`-0\text{,}5`$ a $`y(0)`$ na $`4`$.

![Exponenciální rozpad s k = −0,5](img/l03-rozpad.png)

Poločas je $`\ln 2 / 0\text{,}5 \approx 1\text{,}386`$. Po každém poločasu je hodnota poloviční: $`2, 1, 0\text{,}5`$…

**3. Úročení.** Přepni na režim *Úročení*. Vklad 1000 Kč, 5 % ročně, 10 let.

![Úročení: ročně, měsíčně a spojitě](img/l03-uroceni.png)

Oranžové schody jsou roční připisování: celý rok se nic neděje, pak zůstatek poskočí. Zelené
měsíční schůdky skoro splývají s modrou křivkou spojitého úročení. Tabulka vpravo je stejná
jako v oddílu 3.4.

**4. Bernoulliho otázka.** Nastav vklad 1 Kč, úrok 100 % a 1 rok.

![Úročení 100 % po dobu jednoho roku](img/l03-uroceni-100.png)

Ročně $`2`$, čtvrtletně $`2\text{,}44`$, měsíčně $`2\text{,}61`$, denně $`2\text{,}71`$, spojitě $`e \approx 2\text{,}72`$.

## Kontrolní otázky

**1.** Které z rovnic jde řešit separací proměnných?
a) $`dy/dt = t\,y^2`$, b) $`dy/dt = t + y`$, c) $`dy/dt = e^{t + y}`$.

<details><summary>Řešení</summary>

a) Ano: $`g(t) = t`$, $`h(y) = y^2`$.

b) Ne: součet $`t + y`$ nejde zapsat jako součin funkce $`t`$ a funkce $`y`$. (Tuhle rovnici,
$`dy/dt = t - y`$ apod., vyřešíme jinou metodou v lekci 4.)

c) Ano: $`e^{t + y} = e^t \cdot e^y`$.

</details>

**2.** Jaká je doba zdvojení pro $`k = 0\text{,}1`$?

<details><summary>Řešení</summary>

$`T = \ln 2 / 0\text{,}1 \approx 6\text{,}93`$.

</details>

**3.** Jaká část radioaktivní látky zbude po třech poločasech?

<details><summary>Řešení</summary>

Po každém poločasu polovina, takže $`\frac12 \cdot \frac12 \cdot \frac12 = \frac18`$.

</details>

**4.** Proč poločas nezávisí na tom, kolik látky je na začátku?

<details><summary>Řešení</summary>

Protože rychlost rozpadu je úměrná množství. Dvojnásobek látky se rozpadá dvojnásobnou
rychlostí, takže poloviny dosáhne za stejnou dobu. Ve vzorci: z $`e^{kT} = \frac12`$ vypadne
$`y_0`$ i $`t`$.

</details>

**5.** Co je výhodnější: 5 % ročně s ročním připisováním, nebo 4,9 % se spojitým úročením?

<details><summary>Řešení</summary>

Spojité úročení se sazbou $`4\text{,}9\,\%`$ dá za rok $`e^{0\text{,}049} - 1 \approx 5\text{,}022\,\%`$, což je
víc než $`5\,\%`$. Výhodnější je tedy spojité úročení se sazbou 4,9 %.

</details>

**6.** Co se stane s řešením $`y = y_0\,e^{kt}`$ pro $`k < 0`$, když čas poroste nade všechny meze?

<details><summary>Řešení</summary>

Blíží se k nule (ale nikdy jí nedosáhne, pokud $`y_0 \neq 0`$).

</details>

**7.** Při separaci $`dy/dt = k\,y`$ jsme dělili $`y`$. O které řešení jsme tím mohli přijít
a proč nám nakonec neuteklo?

<details><summary>Řešení</summary>

O řešení $`y = 0`$ (tam bychom dělili nulou). Ve výsledku $`y = A\,e^{kt}`$ ho ale dostaneme volbou
$`A = 0`$.

</details>

## Cvičení

**1.** Vyřeš rovnici $`dy/dt = t\,y`$ s počáteční podmínkou $`y(0) = 2`$ a spočítej $`y(2)`$.

<details><summary>Řešení</summary>

Separace: $`\dfrac{dy}{y} = t\,dt`$. Integrací $`\ln|y| = \dfrac{t^2}{2} + C`$, tedy
$`y = A\,e^{t^2/2}`$. Z $`y(0) = A = 2`$:

$`\displaystyle y = 2\,e^{t^2/2},`$

$`\displaystyle y(2) = 2\,e^{2} \approx 14\text{,}78.`$

Ověř dosazením: $`\dfrac{dy}{dt} = 2\,e^{t^2/2} \cdot t = t\,y`$.

</details>

**2.** Pro rovnici $`dy/dt = y^2`$ s $`y(0) = 1`$ jsme odvodili $`y = 1/(1 - t)`$. Ověř dosazením, že
je to opravdu řešení. Kdy uteče do nekonečna řešení s $`y(0) = 2`$?

<details><summary>Řešení</summary>

$`y = (1 - t)^{-1}`$, takže podle řetízkového pravidla
$`\dfrac{dy}{dt} = -(1 - t)^{-2} \cdot (-1) = \dfrac{1}{(1 - t)^2} = y^2`$. A $`y(0) = 1`$.

Pro $`y(0) = 2`$: z $`-1/y = t + C`$ a $`y(0) = 2`$ je $`C = -\frac12`$, takže
$`y = \dfrac{1}{\frac12 - t}`$. Do nekonečna uteče v čase $`t = \frac12`$, dvakrát dřív. Čím víc
máme na začátku, tím dřív to „vybuchne“.

</details>

**3.** V kosti zbývá 30 % původního množství uhlíku 14 (poločas 5730 let). Jak je kost stará?

<details><summary>Řešení</summary>

$`\lambda = \ln 2 / 5730`$. Hledáme $`t`$, pro které $`e^{-\lambda t} = 0\text{,}3`$:

$`\displaystyle t = \frac{\ln(1/0\text{,}3)}{\lambda} = 5730 \cdot \frac{\ln(1/0\text{,}3)}{\ln 2} \approx 9953\ \text{let}.`$

Kontrola rozumnosti: 30 % je trochu víc než čtvrtina (dva poločasy, 11 460 let), takže kost je
o něco mladší než 11 460 let.

</details>

**4.** Za jak dlouho se zdvojnásobí vklad při spojitém úročení 7 % ročně? Porovnej
s pravidlem 70.

<details><summary>Řešení</summary>

$`T = \ln 2 / 0\text{,}07 \approx 9\text{,}90`$ let. Pravidlo 70 dává $`70 / 7 = 10`$ let, což je velmi
blízko.

</details>

**5.** Kolik musíš dnes uložit při spojitém úročení 5 % ročně, abys měl za 10 let přesně
1000 Kč?

<details><summary>Řešení</summary>

Současná hodnota:

$`\displaystyle P = 1000\,e^{-0\text{,}05 \cdot 10} = 1000\,e^{-0\text{,}5} \approx 606\text{,}53\ \text{Kč}.`$

Kontrola: $`606\text{,}53 \cdot e^{0\text{,}5} \approx 1000`$. (A podle tabulky v oddílu 3.4 se z 1000 Kč
stane 1648,72 Kč, a $`1000 / 1648\text{,}72 \approx 0\text{,}6065`$.)

</details>

**6.** Lék má poločas 4 hodiny. Pacient dostane 200 mg. Napiš diferenciální rovnici pro
množství léku $`L(t)`$ v krvi a vyřeš ji. Kolik léku zbude po 10 hodinách?

<details><summary>Řešení</summary>

Rovnice: $`dL/dt = -\lambda L`$, kde $`\lambda = \ln 2 / 4 \approx 0\text{,}173`$ za hodinu. Řešení
$`L(t) = 200\,e^{-\lambda t}`$, nebo hezčeji pomocí poločasu:

$`\displaystyle L(t) = 200 \cdot \left(\tfrac12\right)^{t/4}.`$

(Oba zápisy jsou stejné, protože $`e^{-\lambda t} = e^{-\ln 2 \cdot t/4} = 2^{-t/4}`$.)
Po 10 hodinách: $`200 \cdot 2^{-2\text{,}5} \approx 35\text{,}4`$ mg.

</details>

## Shrnutí

- **Separace proměnných:** z $`\dfrac{dy}{dt} = g(t)\,h(y)`$ udělej $`\dfrac{dy}{h(y)} = g(t)\,dt`$
  a obě strany zintegruj. Pozor na body, kde $`h(y) = 0`$: tam jsou konstantní řešení.
- $`\displaystyle\int \frac{dy}{y} = \ln|y| + C`$.
- Rovnice $`\dfrac{dy}{dt} = k\,y`$ má řešení $`y = y_0\,e^{kt}`$: růst pro $`k > 0`$, rozpad pro
  $`k < 0`$.
- **Doba zdvojení / poločas** $`T = \dfrac{\ln 2}{|k|}`$ nezávisí na tom, kolik toho je.
  Pravidlo 70: při růstu $`p`$ % ročně je $`T \approx 70/p`$ let.
- Radioaktivní rozpad a odbourávání léků se řídí $`dN = -\lambda N\,dt`$.
- **Úročení** $`n`$-krát ročně: $`P(1 + r/n)^{nt}`$. **Spojité úročení:** $`\dfrac{dy}{dt} = r\,y`$,
  zůstatek $`P\,e^{rt}`$.
- **Současná hodnota** částky $`K`$ splatné za $`t`$ let je $`K\,e^{-rt}`$.
- Řešení může utéct do nekonečna za konečný čas (např. $`dy/dt = y^2`$).

---

Předchozí lekce: [2. Eulerova metoda a integrál](02-eulerova-metoda-a-integral.md) ·
Další lekce: [4. Lineární rovnice 1. řádu a rovnováha](04-linearni-rovnice-a-rovnovaha.md)
