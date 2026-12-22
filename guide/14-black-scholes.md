# Lekce 14: Black–Scholes

*Jak z Itôova lemmatu, zajištění a zákazu arbitráže vyroste parciální diferenciální rovnice,
proč je to přestrojená rovnice vedení tepla a jak z ní dostaneme slavný vzorec.*

## Úvod

Jsme v cíli. Všechno, co jsme se v učebnici naučili, se teď sejde v jedné rovnici:

- **diferenciály a mikroskop** (lekce 0) a **diferenciální rovnice** (lekce 1–8),
- **parciální derivace** a **rovnice vedení tepla** s jejím numerickým řešením (lekce 9),
- **náhoda, normální rozdělení** a **Brownův pohyb** (lekce 10 a 11),
- **Itôovo lemma** a **geometrický Brownův pohyb** (lekce 12),
- **opce, arbitráž a zajištění** (lekce 13).

V lekci 13 jsme cenu opce počítali stromem a viděli, že s jemnějším stromem se ustálí. Taky jsme
viděli, že zajištění je tím přesnější, čím častěji se přenastavuje. Dnes uděláme krok k limitě:
budeme zajišťovat v každém okamžiku $`dt`$. Z toho vyplyne **Black–Scholesova rovnice**, parciální
diferenciální rovnice pro cenu opce. Převedeme ji na rovnici vedení tepla, vyřešíme ji, dostaneme
**Black–Scholesův vzorec**, a výsledek ověříme třikrát: stromem, simulací Monte Carlo a numerickým
řešením na mřížce.

## 14.1 Portfolio bez rizika

Cena opce závisí na dvou věcech: na ceně akcie $`S`$ a na čase $`t`$. Je to tedy funkce dvou proměnných
$`V(t, S)`$, přesně jako teplota $`u(x, t)`$ v lekci 9. Akcie se řídí geometrickým Brownovým pohybem
z lekce 12:

```math
dS = \mu S\,dt + \sigma S\,dW.
```

**Krok 1: jak se mění cena opce.** Podle Itôova lemmatu z oddílu 12.4 s $`a = \mu S`$ a $`b = \sigma S`$:

```math
dV = \left(\frac{\partial V}{\partial t} + \mu S\,\frac{\partial V}{\partial S} + \frac12\,\sigma^2 S^2\,\frac{\partial^2 V}{\partial S^2}\right) dt + \sigma S\,\frac{\partial V}{\partial S}\,dW.
```

Změna ceny opce má předvídatelnou část (s $`dt`$) a náhodnou část (s $`dW`$).

**Krok 2: zajištění.** Vezmeme jednu opci a prodáme nakrátko $`\Delta`$ akcií. Hodnota tohoto portfolia je

```math
\Pi = V - \Delta\,S
```

a za okamžik $`dt`$ se změní o $`d\Pi = dV - \Delta\,dS`$. (Počet akcií $`\Delta`$ během okamžiku $`dt`$ držíme
pevný a přenastavíme ho až na jeho konci, jako banka v lekci 13. Rozhodujeme „před hodem mincí“,
stejně jako v Itôově počtu z oddílu 12.6.)
Dosadíme:

```math
d\Pi = \left(\frac{\partial V}{\partial t} + \mu S\,\frac{\partial V}{\partial S} + \frac12\,\sigma^2 S^2\,\frac{\partial^2 V}{\partial S^2} - \Delta\,\mu S\right) dt + \sigma S\left(\frac{\partial V}{\partial S} - \Delta\right) dW.
```

Teď ten trik. Zvolíme

```math
\Delta = \frac{\partial V}{\partial S}.
```

Náhodný člen s $`dW`$ **zmizí**. A s ním zmizí i oba členy s $`\mu`$, protože se navzájem odečtou:

```math
d\Pi = \left(\frac{\partial V}{\partial t} + \frac12\,\sigma^2 S^2\,\frac{\partial^2 V}{\partial S^2}\right) dt.
```

Portfolio „opce minus delta akcií“ se za okamžik $`dt`$ změní o předem známou částku. Je **bez rizika**.
Delta je přesně limita sečny $`(V_u - V_d)/(S_u - S_d)`$ z lekce 13: pod mikroskopem z ní je parciální
derivace.

**Krok 3: žádná arbitráž.** Portfolio bez rizika musí vydělávat přesně jako peníze v bance,
tedy $`d\Pi = r\,\Pi\,dt`$. Kdyby vydělávalo víc, půjčili bychom si v bance a koupili ho; kdyby méně,
prodali bychom ho a peníze uložili. Obojí by byla arbitráž. Tedy

```math
\left(\frac{\partial V}{\partial t} + \frac12\,\sigma^2 S^2\,\frac{\partial^2 V}{\partial S^2}\right) dt = r\left(V - S\,\frac{\partial V}{\partial S}\right) dt.
```

Vydělíme $`dt`$ a přeskládáme:

> **Věta (Black–Scholesova rovnice).** Cena evropské opce $`V(t, S)`$ splňuje
>
> ```math
> \frac{\partial V}{\partial t} + r S\,\frac{\partial V}{\partial S} + \frac12\,\sigma^2 S^2\,\frac{\partial^2 V}{\partial S^2} = r\,V
> ```
>
> s **koncovou podmínkou** $`V(T, S) = \text{výplata}`$, tedy $`\max(S - K, 0)`$ pro kupní
> a $`\max(K - S, 0)`$ pro prodejní opci.

Všimni si, kde se v odvození uplatnil člen $`\tfrac12\sigma^2 S^2\,\partial^2 V/\partial S^2`$. Je to Itôova oprava:
v obyčejném kalkulu bychom ho zahodili a dostali úplně jinou (a špatnou) rovnici. Celý model
Black–Scholes stojí na tom, že $`(dW)^2 = dt`$.

**Historická poznámka.** Fischer Black, matematik a fyzik, který skončil ve financích, a ekonom
Myron Scholes spolu na rovnici pracovali od roku 1969. Ústřední myšlenku bezrizikového portfolia
jim pomohl dotáhnout Robert Merton, který ji poctivě odvodil Itôovým počtem. Článek *The Pricing
of Options and Corporate Liabilities* dva prestižní časopisy napřed odmítly. Vyšel v květnu 1973,
měsíc po otevření Chicagské opční burzy, a během několika let podle něj obchodníci počítali
na kapesních kalkulačkách. V roce 1997 dostali Scholes a Merton Nobelovu cenu za ekonomii.
Black se jí nedožil, zemřel v roce 1995.

## 14.2 Co rovnice říká

**Drift $`\mu`$ v ní není.** Cena opce nezávisí na tom, jak rychle akcie v průměru roste. Stejné
překvapení jako v lekci 13: opce se dá zajistit, a tím se riziko i očekávání o budoucnosti
z ceny vytratí. Dva obchodníci, kteří se neshodnou, jestli akcie poroste, se přesto shodnou
na ceně opce, pokud se shodnou na volatilitě.

**Řeší se pozpátku v čase.** Známe hodnotu opce v den splatnosti (výplatu) a chceme ji dnes.
Rovnice se tedy řeší od $`T`$ zpátky k dnešku. Proto je přirozené měřit **dobu do splatnosti**
$`\tau = T - t`$. Pak $`\partial V/\partial t = -\partial V/\partial\tau`$ a rovnice dostane tvar

```math
\frac{\partial V}{\partial \tau} = \frac12\,\sigma^2 S^2\,\frac{\partial^2 V}{\partial S^2} + r S\,\frac{\partial V}{\partial S} - r\,V.
```

Člen s druhou derivací je jako v rovnici vedení tepla. Výplata s ostrým zalomením v $`K`$ je
„počáteční teplota“, a čím víc času do splatnosti zbývá, tím víc se zalomení **rozleje** do hladké
křivky. Dva další členy jsou „drobnosti“ navíc: posun ($`rS\,\partial V/\partial S`$) a pozvolné
zmenšování ($`-rV`$). Za chvíli se jich zbavíme.

**Řečtina obchodníků.** Derivace ceny opce mají vlastní jména: **delta** $`\Delta = \partial V/\partial S`$
(kolik akcií držet), **gama** $`\Gamma = \partial^2 V/\partial S^2`$ (jak rychle se delta mění, prohnutí křivky)
a **théta** $`\Theta = \partial V/\partial t`$ (jak opce ztrácí hodnotu, jak plyne čas). Rovnice pak zní

```math
\Theta + \tfrac12\,\sigma^2 S^2\,\Gamma = r\,(V - S\,\Delta).
```

Čteno lidsky: majitel zajištěné opce na zakřivení (gamě) vydělává, protože z kolísání akcie
těží (oddíl 12.2), ale platí za to tím, že opce s časem ztrácí hodnotu (théta bývá záporná). Výjimkou
je třeba prodejní opce hluboko v penězích: na jistých $`K`$ korun se u ní čeká, a čím blíž je
splatnost, tím cennější jsou, takže théta vyjde kladná.
Pravá strana je úrok z peněz vázaných v portfoliu.

## 14.3 Převod na rovnici vedení tepla

Teď ukážeme, že Black–Scholesova rovnice je přestrojená rovnice vedení tepla
$`\partial u/\partial\tau = D\,\partial^2 u/\partial x^2`$ z lekce 9. Stačí tři převleky.

1. **Čas pozpátku:** $`\tau = T - t`$. To už jsme udělali.
2. **Diskont:** $`V = e^{-r\tau}\,u`$. Hodnota opce je současná hodnota „budoucích peněz“ $`u`$. Tím
   zmizí člen $`-rV`$.
3. **Logaritmus ceny v pohyblivé soustavě:** $`x = \ln S + (r - \tfrac12\sigma^2)\,\tau`$. Logaritmus
   udělá z geometrického Brownova pohybu obyčejný (oddíl 12.5) a posun o $`(r - \tfrac12\sigma^2)\,\tau`$
   „jede“ s driftem logaritmu, takže zmizí člen s první derivací.

Ověříme to. Je $`V(\tau, S) = e^{-r\tau}\,u(x, \tau)`$ s $`x = \ln S + (r - \tfrac12\sigma^2)\tau`$. Derivace podle $`S`$
(řetízkovým pravidlem, $`\partial x/\partial S = 1/S`$):

```math
\frac{\partial V}{\partial S} = e^{-r\tau}\,\frac{1}{S}\,\frac{\partial u}{\partial x},
\qquad
\frac{\partial^2 V}{\partial S^2} = e^{-r\tau}\,\frac{1}{S^2}\left(\frac{\partial^2 u}{\partial x^2} - \frac{\partial u}{\partial x}\right).
```

(Druhou derivaci si spočítej sám jako derivaci součinu $`\frac1S \cdot \frac{\partial u}{\partial x}`$; je to cvičení 5.)
Derivace podle $`\tau`$ při pevném $`S`$ ($`\partial x/\partial\tau = r - \tfrac12\sigma^2`$):

```math
\frac{\partial V}{\partial \tau} = e^{-r\tau}\left(-r\,u + \frac{\partial u}{\partial \tau} + \big(r - \tfrac12\sigma^2\big)\,\frac{\partial u}{\partial x}\right).
```

Dosaď do rovnice z oddílu 14.2 a vyděl $`e^{-r\tau}`$:

```math
-r\,u + \frac{\partial u}{\partial \tau} + \big(r - \tfrac12\sigma^2\big)\frac{\partial u}{\partial x}
= \frac12\sigma^2\left(\frac{\partial^2 u}{\partial x^2} - \frac{\partial u}{\partial x}\right) + r\,\frac{\partial u}{\partial x} - r\,u.
```

Členy $`-ru`$ jsou na obou stranách, $`r\,\partial u/\partial x`$ taky, a $`-\tfrac12\sigma^2\,\partial u/\partial x`$ taky. Zbude:

> **Věta (Black–Scholes jako vedení tepla).** V proměnných $`\tau = T - t`$, $`x = \ln S + (r - \tfrac12\sigma^2)\,\tau`$
> a $`u = e^{r\tau}\,V`$ je Black–Scholesova rovnice rovnicí vedení tepla
>
> ```math
> \frac{\partial u}{\partial \tau} = \frac12\,\sigma^2\,\frac{\partial^2 u}{\partial x^2}
> ```
>
> s teplotní vodivostí $`D = \tfrac12\sigma^2`$ a počáteční „teplotou“ $`u(x, 0) = \text{výplata}(e^x)`$.

Opce je tedy kovová tyč, na kterou v den splatnosti „nalijeme teplotu“ podle výplaty a necháme
ji chladnout pozpátku v čase. Volatilita hraje roli teplotní vodivosti: čím větší $`\sigma`$, tím rychleji
se zalomení rozleje. Pro $`\sigma = 20\,\%`$ je $`D = 0\text{,}02`$.

## 14.4 Black–Scholesův vzorec

Rovnici vedení tepla umíme vyřešit, a to díky lekci 11. Tam jsme viděli, že hustota Brownova
pohybu je řešení rovnice vedení tepla, které začíná v jednom bodě. A obecně: hodnota $`u`$ v místě $`x`$
po čase $`\tau`$ je **průměr počáteční teploty přes místa, kam by se z $`x`$ za čas $`\tau`$ dostala
náhodně se procházející částice**. Pro vodivost $`D = \tfrac12\sigma^2`$ urazí částice vzdálenost
$`\sigma\sqrt{\tau}\,Z`$ se standardně normálním $`Z`$:

```math
u(x, \tau) = E\Big[\text{výplata}\big(e^{x + \sigma\sqrt{\tau}\,Z}\big)\Big].
```

Proč? Rovnice vedení tepla je lineární: součet dvou řešení je zase řešení. Počáteční profil si proto
můžeš představit jako součet mnoha úzkých „špiček“ tepla v různých místech $`y`$, každou o síle
podle počáteční teploty v $`y`$. Každá špička se rozlévá sama za sebe do zvonu z lekce 11, takže do
místa $`x`$ z ní doteče teplo úměrné výšce zvonu ve vzdálenosti $`x - y`$. Zvon je souměrný, takže je
to stejná váha, s jakou by částice vyšlá z $`x`$ doputovala do $`y`$. Sečteno přes všechna $`y`$: průměr
počáteční teploty přes cíle náhodné částice. (Je to totéž, co jsme viděli v lekci 11: explicitní
schéma s $`r = \tfrac12`$, tedy „průměr sousedů“, přesně odpovídalo náhodné procházce.)

Vrátíme se k $`V`$ a $`S`$: $`e^{x + \sigma\sqrt\tau Z} = S\,e^{(r - \sigma^2/2)\tau + \sigma\sqrt\tau Z}`$,
takže

> **Věta (cena jako střední hodnota).**
>
> ```math
> V = e^{-r\tau}\,E\Big[\text{výplata}\Big(S\,e^{(r - \frac12\sigma^2)\tau + \sigma\sqrt{\tau}\,Z}\Big)\Big].
> ```
>
> Cena opce je diskontovaná střední hodnota výplaty, když cena akcie roste geometrickým Brownovým
> pohybem s driftem **$`r`$** místo $`\mu`$.

To je spojitá obdoba rizikově neutrální pravděpodobnosti $`q`$ z lekce 13: ve stromu akcie v průměru
rostla bezrizikovou sazbou, tady taky. Všechny tři cesty (zajištění, strom, rovnice vedení tepla)
vedou na totéž.

**Výpočet pro kupní opci.** Označ $`Y = (r - \tfrac12\sigma^2)\tau + \sigma\sqrt\tau\,Z`$. Je to normální veličina
se střední hodnotou $`m = (r - \tfrac12\sigma^2)\tau`$ a směrodatnou odchylkou $`s = \sigma\sqrt\tau`$, s hustotou $`p(y)`$.
Výplata $`\max(S\,e^Y - K, 0)`$ je kladná, jen když $`Y > a = \ln(K/S)`$. Střední hodnota je součet obdélníčků
přes všechna $`y > a`$:

```math
E\big[\max(S\,e^Y - K, 0)\big] = \int_a^\infty (S\,e^y - K)\,p(y)\,dy = S\int_a^\infty e^y\,p(y)\,dy \;-\; K\,P(Y > a).
```

Druhý kus je pravděpodobnost z lekce 10:

```math
P(Y > a) = P\!\left(Z > \frac{a - m}{s}\right) = \Phi\!\left(\frac{m - a}{s}\right) = \Phi(d_2),
\qquad
d_2 = \frac{\ln(S/K) + (r - \tfrac12\sigma^2)\,\tau}{\sigma\sqrt{\tau}}.
```

V prvním kusu vynásob hustotu exponenciálou. Exponent je

```math
y - \frac{(y - m)^2}{2s^2} = m + \frac{s^2}{2} - \frac{(y - m - s^2)^2}{2s^2}
```

(ověř si roznásobením pravé strany). Tedy $`e^y\,p(y) = e^{m + s^2/2}\,\tilde p(y)`$, kde $`\tilde p`$ je hustota normálního
rozdělení se střední hodnotou $`m + s^2`$ a stejnou odchylkou $`s`$. Plocha pod $`\tilde p`$ od $`a`$ do nekonečna je
$`\Phi\big((m + s^2 - a)/s\big) = \Phi(d_1)`$ s $`d_1 = d_2 + \sigma\sqrt\tau`$. A protože $`m + s^2/2 = r\tau`$, je první kus
$`S\,e^{r\tau}\,\Phi(d_1)`$. Po vynásobení diskontem $`e^{-r\tau}`$:

> **Věta (Black–Scholesův vzorec).** Cena evropské kupní a prodejní opce je
>
> ```math
> C = S\,\Phi(d_1) - K\,e^{-r\tau}\,\Phi(d_2),
> \qquad
> P = K\,e^{-r\tau}\,\Phi(-d_2) - S\,\Phi(-d_1),
> ```
>
> ```math
> d_1 = \frac{\ln(S/K) + (r + \tfrac12\sigma^2)\,\tau}{\sigma\sqrt{\tau}},
> \qquad
> d_2 = d_1 - \sigma\sqrt{\tau},
> ```
>
> kde $`\Phi`$ je distribuční funkce standardního normálního rozdělení a $`\tau = T - t`$ doba do splatnosti.
> Delta kupní opce je $`\Phi(d_1)`$, prodejní $`\Phi(d_1) - 1`$.

(Prodejní opci dostaneš z parity z lekce 13; ověř si, že $`C - P = S - K\,e^{-r\tau}`$, protože
$`\Phi(z) + \Phi(-z) = 1`$. Že delta je $`\Phi(d_1)`$, dokážeš ve cvičení 4.)

**Příklad.** Naše opce z lekce 13: $`S = K = 100`$, $`r = 4\,\%`$, $`\sigma = 20\,\%`$, $`\tau = 1`$ rok. Pak

```math
d_1 = \frac{0 + (0\text{,}04 + 0\text{,}02)}{0\text{,}2} = 0\text{,}3,
\qquad
d_2 = 0\text{,}1,
```

$`\Phi(0\text{,}3) = 0\text{,}6179`$, $`\Phi(0\text{,}1) = 0\text{,}5398`$ a

```math
C = 100 \cdot 0\text{,}6179 - 96\text{,}08 \cdot 0\text{,}5398 = 9\text{,}925.
```

Strom z lekce 13 s $`2048`$ kroky dal $`9\text{,}924`$. Delta je $`0\text{,}6179`$, přesně jako delta stromu ($`0\text{,}618`$).
Prodejní opce stojí $`6\text{,}004`$. Číslo $`\Phi(d_2) = 54\,\%`$ má taky význam: je to pravděpodobnost, že opce
bude uplatněna, ale v rizikově neutrálním světě, kde akcie roste sazbou $`r`$.

## 14.5 Monte Carlo

Věta „cena je diskontovaná střední hodnota“ dává i nejjednodušší numerickou metodu: **nasimulovat**
mnoho cen akcie v den splatnosti (s driftem $`r`$!), u každé spočítat výplatu, zprůměrovat
a diskontovat. Podle zákona velkých čísel z lekce 10 se průměr blíží střední hodnotě.

Přesnost známe taky z lekce 10: průměr $`n`$ výplat se směrodatnou odchylkou $`\sigma_V`$ kolísá o
$`\sigma_V/\sqrt{n}`$. Tomu se říká **směrodatná chyba**. Pro naši opci je $`\sigma_V \approx 14`$, takže s tisícem cest
je odhad typicky o $`0\text{,}4`$ vedle, se sto tisíci o $`0\text{,}05`$. Desetkrát přesnější odhad stojí stokrát víc
práce. To je pro jednu obyčejnou opci zbytečně drahé (máme vzorec), ale Monte Carlo funguje
i pro složité opce, jejichž výplata závisí na celé cestě ceny, a pro modely, ve kterých vzorec
neexistuje. Proto ho banky používají každý den.

Metodu vymysleli kolem roku 1946 Stanisław Ulam a John von Neumann v Los Alamos. Ulam na ni přišel,
když se v nemocnici nudil u pasiánsu: místo počítání šancí, že pasiáns vyjde, si chtěl hru prostě
mnohokrát zahrát a spočítat úspěchy. Jméno podle kasina v Monaku navrhl jejich kolega Nicholas
Metropolis.

## 14.6 Rovnice vedení tepla na mřížce

Třetí cesta: vyřešit rovnici vedení tepla z oddílu 14.3 numericky, **přesně stejným explicitním
schématem jako v lekci 9**. Program pokryje proměnnou $`x`$ mřížkou od $`\ln K - 5\sigma\sqrt{T}`$ do
$`\ln K + 5\sigma\sqrt{T}`$ (tak daleko, že se tam za dobu $`T`$ „teplo“ skoro nedostane), do uzlů vloží
výplatu a krok po kroku počítá

```math
u_i^{\text{nový}} = u_i + r\,\big(u_{i+1} - 2u_i + u_{i-1}\big),
\qquad
r = \frac{D\,\Delta\tau}{(\Delta x)^2}, \quad D = \tfrac12\sigma^2.
```

Pozor, $`r`$ tu znamená poměr kroků z lekce 9, ne úrokovou sazbu. Na okrajích tyče známe hodnotu
opce skoro přesně: daleko pod $`K`$ kupní opce nevyplatí nic, daleko nad $`K`$ je skoro jistě uplatněna
a stojí $`S - K\,e^{-r\tau}`$. Nakonec se z $`u`$ zpátky spočítá $`V = e^{-rT}u`$.

A platí i poučení z lekce 9 o **stabilitě**: pro $`r > \tfrac12`$ schéma vybuchne. Mřížka je tedy omezená
stejně jako tyč, jen tentokrát je v ní místo teploty schovaná cena opce. Jak se mřížka zjemňuje,
chyba klesá: při dvakrát jemnější mřížce asi čtyřikrát (schéma má v $`\Delta x`$ řád $`2`$, viz cvičení 7).

## Vyzkoušej v programu

V programu vyber lekci **14. Black–Scholes**. Nahoře přepínáš mezi režimy *Cena opce*,
*Monte Carlo* a *Rovnice vedení tepla*. Ve všech je realizační cena $`100`$, splatnost jeden rok,
volatilita $`20\,\%`$ a sazba $`4\,\%`$.

**1. Cena kupní opce.** V režimu *Cena opce* je vybrána kupní opce.

![Cena a delta kupní opce](img/l14-cena-kupni.png)

Nahoře je cena opce podle vzorce v závislosti na dnešní ceně akcie, pro různé doby do splatnosti
od jednoho roku (modře) po desetinu roku (fialově). Černá čárkovaná lomená čára je výplata.
Čím víc času zbývá, tím víc je zalomení rozlité a tím výš křivka leží nad výplatou: přesně jako
teplo v tyči z lekce 9. Dole je delta, sklon horních křivek. Pro dobu do splatnosti blížící se
nule se z ní stává schod: daleko pod $`K`$ nula akcií, daleko nad $`K`$ jedna. V tabulce při ceně
akcie $`100`$: $`d_1 = 0\text{,}3`$, $`d_2 = 0\text{,}1`$, cena $`9\text{,}925`$ (strom $`9\text{,}924`$), delta $`0\text{,}6179`$,
gama $`0\text{,}0191`$ a rizikově neutrální pravděpodobnost uplatnění $`54\,\%`$. Posouvej volatilitu: s větší
volatilitou je opce dražší.

**2. Prodejní opce.** Vyber *prodejní opce*.

![Cena a delta prodejní opce](img/l14-cena-prodejni.png)

Cena je $`6\text{,}004`$, delta $`-0\text{,}3821`$ a pravděpodobnost uplatnění $`46\,\%`$. Všimni si, že daleko pod $`K`$ leží
modrá křivka (jeden rok) **pod** výplatou: hluboko „v penězích“ je evropská prodejní opce méně cenná
než okamžité uplatnění, protože peníze $`K`$ dostaneš až za rok. Gama je stejná jako u kupní opce
(proč? z parity).

**3. Monte Carlo s tisícem cest.** Přepni na *Monte Carlo*.

![Monte Carlo s 1000 cestami](img/l14-mc-1000.png)

Vlevo je průběžný odhad ceny podle počtu cest (vodorovná osa logaritmicky), červeně vzorec a pás
$`\pm 2`$ směrodatné chyby, který se zužuje jako $`1/\sqrt{n}`$. Černý bod je odhad z $`1000`$ cest: $`9\text{,}161`$
se směrodatnou chybou $`0\text{,}432`$. Od vzorce je vzdálený asi o $`1\text{,}8`$ směrodatné chyby, smůla, ale
pořád v pásu. Vpravo je histogram ceny akcie v den splatnosti, oranžové sloupce jsou ceny, při
kterých opce něco vyplatí ($`52\text{,}5\,\%`$ cest).

**4. Sto tisíc cest.** Posuň počet cest na $`100\,000`$.

![Monte Carlo se 100 000 cestami](img/l14-mc-100000.png)

Odhad je $`9\text{,}909`$ se směrodatnou chybou $`0\text{,}046`$, opce byla uplatněna v $`54\text{,}0\,\%`$ cest, přesně jako
$`\Phi(d_2)`$. Stokrát víc cest, desetkrát menší chyba.

**5. Špatný drift.** Zaškrtni *akcie roste skutečným driftem μ = 8 % místo r*.

![Monte Carlo se skutečným driftem](img/l14-mc-mu.png)

Teď simulace vychází $`12\text{,}58`$ a ke vzorci se nepřibližuje, ať je cest kolik chce. Není to nepřesnost,
je to odpověď na jinou otázku: kolik opce vyplatí v průměru ve skutečném světě. Cena opce ale
není průměrná výplata. Je to cena zajišťovacího portfolia, a ta se počítá v rizikově neutrálním
světě s driftem $`r`$.

**6. Rovnice vedení tepla s hrubou mřížkou.** Přepni na *Rovnice vedení tepla*. Mřížka má $`20`$ kousků
a poměr $`r = 0\text{,}4`$.

![Rovnice vedení tepla s 20 kousky](img/l14-teplo-20.png)

Vpravo je „tyč“: černě výplata jako počáteční teplota v proměnné $`x`$, barevně její rozlévání pro
$`\tau = 0\text{,}4`$ až $`1`$ (s tak hrubou mřížkou stačí pět kroků v čase). Vlevo je z toho spočítaná cena opce
(modře, body jsou uzly mřížky) a červeně vzorec. Při ceně akcie $`100`$ dává mřížka $`10\text{,}099`$, největší
chyba pro ceny od $`70`$ do $`140`$ je $`0\text{,}269`$. Dole je chyba v detailu.

**7. Jemná mřížka.** Posuň počet kousků na $`160`$.

![Rovnice vedení tepla se 160 kousky](img/l14-teplo-160.png)

Teď je potřeba $`320`$ kroků v čase, ale cena při $`S = 100`$ je $`9\text{,}929`$ a největší chyba jen $`0\text{,}0041`$. Modrá
a červená křivka splývají. Zkus postupně $`20`$, $`40`$, $`80`$ a $`160`$ kousků a sleduj, jak chyba klesá
(cvičení 7).

**8. Výbuch.** Nastav $`100`$ kousků a poměr $`0\text{,}55`$.

![Příliš dlouhý krok v čase](img/l14-teplo-vybuch.png)

Program zvolí $`91`$ kroků v čase se skutečným poměrem $`0\text{,}549`$, a to je víc než $`\tfrac12`$. Řešení vybuchne přesně
jako teplota v lekci 9: rozkmitá se zub vedle zubu a cena při $`S = 100`$ vyjde kolem $`-283\,000`$. Stabilita
nezávisí na tom, jestli v tyči je teplo, nebo opce.

## Kontrolní otázky

**1.** Proč v Black–Scholesově rovnici chybí drift $`\mu`$?

<details><summary>Řešení</summary>

Portfolio „opce minus delta akcií“ je bez rizika: náhodná část i část s $`\mu`$ se v něm vyruší.
Bezrizikové portfolio musí vydělávat bezrizikovou sazbu $`r`$, a z toho plyne rovnice. Drift
akcie, ať je jakýkoli, se zajištěním „odfiltruje“.

</details>

**2.** Jakou podmínku musí splňovat řešení Black–Scholesovy rovnice pro kupní opci a kde v čase?

<details><summary>Řešení</summary>

V den splatnosti $`t = T`$ se cena opce rovná výplatě: $`V(T, S) = \max(S - K, 0)`$. Je to koncová podmínka,
rovnice se řeší pozpátku v čase.

</details>

**3.** Proč je portfolio $`V - \Delta S`$ bez rizika jen na okamžik $`dt`$?

<details><summary>Řešení</summary>

Delta $`\partial V/\partial S`$ se s cenou akcie a časem mění. Portfolio s pevným počtem akcií je bez rizika
jen tak dlouho, dokud je $`\Delta`$ správná. Proto se musí průběžně přenastavovat, v limitě v každém
okamžiku $`dt`$, jak jsme viděli v lekci 13.

</details>

**4.** Co znamená, že Black–Scholesova rovnice je „rovnice vedení tepla pozpátku v čase“?

<details><summary>Řešení</summary>

Po převodu na dobu do splatnosti $`\tau = T - t`$ (a dvou dalších převlecích) je to rovnice vedení tepla,
ve které výplata hraje roli počáteční teploty. Od dne splatnosti zpátky k dnešku se zalomení
výplaty „rozlévá“ jako teplo v tyči.

</details>

**5.** Jakou teplotní vodivost má převedená rovnice pro akcii s volatilitou $`30\,\%`$?

<details><summary>Řešení</summary>

$`D = \tfrac12\sigma^2 = \tfrac12 \cdot 0\text{,}09 = 0\text{,}045`$ (v jednotkách „logaritmus ceny na druhou za rok“).

</details>

**6.** Co znamená číslo $`\Phi(d_2)`$ ve vzorci pro kupní opci?

<details><summary>Řešení</summary>

Pravděpodobnost, že opce bude v den splatnosti uplatněna ($`S(T) > K`$), počítaná v rizikově neutrálním
světě, kde akcie roste sazbou $`r`$. Pro naši opci $`54\,\%`$. Ve skutečném světě s driftem $`8\,\%`$ je to víc
(program ukázal $`61\text{,}7\,\%`$).

</details>

**7.** Proč se v metodě Monte Carlo simuluje akcie s driftem $`r`$, a ne se skutečným driftem $`\mu`$?

<details><summary>Řešení</summary>

Cena opce je cena zajišťovacího portfolia, a ta vyšla jako diskontovaná střední hodnota výplaty
ve světě s driftem $`r`$ (oddíl 14.4). Střední hodnota se skutečným driftem odpovídá na jinou otázku:
kolik opce v průměru vyplatí. Za tolik se ale opce prodávat nedá, protože by šlo vydělat na arbitráži.

</details>

**8.** Jak se změní cena kupní opce, když vzroste volatilita? Ověř v programu pro $`\sigma = 30\,\%`$.

<details><summary>Řešení</summary>

Vzroste. Větší volatilita znamená větší šanci na velký růst (který opce vyplatí) i na velký pokles
(který majitele opce nebolí víc, než přijít o prémii). V programu je pro $`\sigma = 30\,\%`$ cena $`13\text{,}753`$
místo $`9\text{,}925`$. V řeči tepla: větší vodivost, zalomení se rozleje víc a křivka leží výš.

</details>

## Cvičení

**1. Akcie a peníze jako řešení.** Ověř dosazením, že Black–Scholesovu rovnici splňuje
a) $`V = S`$ (akcie sama), b) $`V = K\,e^{-r(T - t)}`$ (částka $`K`$ splatná v čase $`T`$). Co z toho plyne pro
paritu kupní a prodejní opce?

<details><summary>Řešení</summary>

a) $`\partial V/\partial t = 0`$, $`\partial V/\partial S = 1`$, $`\partial^2 V/\partial S^2 = 0`$. Levá strana $`0 + rS \cdot 1 + 0 = rS = rV`$. Sedí.

b) $`\partial V/\partial t = rK\,e^{-r(T - t)} = rV`$, derivace podle $`S`$ jsou nulové. Levá strana $`rV`$. Sedí.

Rovnice je lineární: rozdíl dvou řešení je zase řešení. Rozdíl $`C - P`$ je řešení s koncovou podmínkou
$`\max(S - K, 0) - \max(K - S, 0) = S - K`$. To samé řešení je i $`S - K\,e^{-r(T - t)}`$ (podle a) a b)), takže
$`C - P = S - K\,e^{-r(T - t)}`$: parita z lekce 13.

</details>

**2. Bez úroku.** Spočítej vzorcem cenu kupní opce s $`S = K = 100`$, $`\sigma = 20\,\%`$, $`T = 1`$ rok a nulovou sazbou.
Porovnej s pravidlem obchodníků „cena opce s $`S = K`$ je zhruba $`0\text{,}4\,\sigma\sqrt{T}\,S`$“.

<details><summary>Řešení</summary>

S $`r = 0`$ je $`d_1 = 0\text{,}02/0\text{,}2 = 0\text{,}1`$ a $`d_2 = -0\text{,}1`$:

$`\displaystyle C = 100\,\big(\Phi(0\text{,}1) - \Phi(-0\text{,}1)\big) = 100\,(0\text{,}5398 - 0\text{,}4602) = 7\text{,}97.`$

Pravidlo dává $`0\text{,}4 \cdot 0\text{,}2 \cdot 100 = 8`$. Odkud se bere? Pro malé $`\sigma\sqrt T`$ je $`\Phi(z) - \Phi(-z) \approx 2z\,\varphi(0)`$ (plocha
úzkého proužku pod vrcholem zvonu), tedy $`C \approx S\,\sigma\sqrt{T}/\sqrt{2\pi} = 7\text{,}98`$, a $`1/\sqrt{2\pi} \approx 0\text{,}4`$.
Cena opce „na penězích“ ($`S = K`$) roste úměrně volatilitě a odmocnině z času.

</details>

**3. Kolik opce ztrácí za den.** Z Black–Scholesovy rovnice spočítej théta $`\Theta = \partial V/\partial t`$ pro naši kupní opci
při $`S = 100`$ (cena $`9\text{,}925`$, delta $`0\text{,}6179`$, gama $`0\text{,}0191`$). Kolik opce ztratí za jeden obchodní den,
když se cena akcie nezmění?

<details><summary>Řešení</summary>

Z rovnice $`\Theta = rV - rS\,\Delta - \tfrac12\sigma^2 S^2\,\Gamma`$:

$`\displaystyle \Theta = 0\text{,}04 \cdot 9\text{,}925 - 0\text{,}04 \cdot 100 \cdot 0\text{,}6179 - \tfrac12 \cdot 0\text{,}04 \cdot 10\,000 \cdot 0\text{,}0191`$

$`\displaystyle \approx 0\text{,}397 - 2\text{,}472 - 3\text{,}814 = -5\text{,}89\ \text{za rok}.`$

Za den ($`1/250`$ roku) ztratí asi $`2\text{,}4`$ haléře. Největší část théty je platba za gamu: majitel opce
na kolísání vydělává, a za to každý den, kdy se nic nestane, platí.

</details>

**4. Delta je Φ(d₁).** Dokaž, že $`\partial C/\partial S = \Phi(d_1)`$. Nápověda: napřed ukaž, že
$`S\,\varphi(d_1) = K\,e^{-r\tau}\,\varphi(d_2)`$, kde $`\varphi(z) = e^{-z^2/2}/\sqrt{2\pi}`$ je hustota a $`d\Phi/dz = \varphi`$.

<details><summary>Řešení</summary>

Podíl hustot: $`\varphi(d_1)/\varphi(d_2) = e^{-(d_1^2 - d_2^2)/2}`$. Protože $`d_1 - d_2 = \sigma\sqrt\tau`$ a $`d_1 + d_2 = 2\,\frac{\ln(S/K) + r\tau}{\sigma\sqrt\tau}`$,

$`\displaystyle \frac{d_1^2 - d_2^2}{2} = \frac{(d_1 - d_2)(d_1 + d_2)}{2} = \ln\frac{S}{K} + r\tau,`$

$`\displaystyle \frac{\varphi(d_1)}{\varphi(d_2)} = \frac{K}{S}\,e^{-r\tau}.`$

To je dokazovaná rovnost. Teď derivace. Obě $`d_1`$ i $`d_2`$ závisí na $`S`$ a mají stejnou derivaci
$`\partial d_1/\partial S = \partial d_2/\partial S = 1/(S\sigma\sqrt\tau)`$ (liší se jen o konstantu). Derivace součinu a řetízkové pravidlo:

$`\displaystyle \frac{\partial C}{\partial S} = \Phi(d_1) + S\,\varphi(d_1)\,\frac{\partial d_1}{\partial S} - K\,e^{-r\tau}\,\varphi(d_2)\,\frac{\partial d_2}{\partial S} = \Phi(d_1),`$

protože poslední dva členy se podle dokázané rovnosti odečtou. Delta je tedy „pravděpodobnost“ $`\Phi(d_1)`$,
mezi $`0`$ a $`1`$, jak má být.

</details>

**5. Druhá derivace při převodu.** V oddílu 14.3 jsme použili
$`\frac{\partial^2 V}{\partial S^2} = e^{-r\tau}\,\frac{1}{S^2}\big(\frac{\partial^2 u}{\partial x^2} - \frac{\partial u}{\partial x}\big)`$. Odvoď to.

<details><summary>Řešení</summary>

Vyjdi z $`\frac{\partial V}{\partial S} = e^{-r\tau}\,\frac1S\,\frac{\partial u}{\partial x}`$ a derivuj podle $`S`$ jako součin $`\frac1S`$ a $`\frac{\partial u}{\partial x}`$ ($`e^{-r\tau}`$ je
při pevném $`\tau`$ konstanta). Derivace $`\frac1S`$ je $`-\frac{1}{S^2}`$. Derivace $`\frac{\partial u}{\partial x}`$ podle $`S`$ je řetízkovým pravidlem
$`\frac{\partial^2 u}{\partial x^2} \cdot \frac{\partial x}{\partial S} = \frac{\partial^2 u}{\partial x^2} \cdot \frac1S`$. Dohromady:

$`\displaystyle \frac{\partial^2 V}{\partial S^2} = e^{-r\tau}\left(-\frac{1}{S^2}\,\frac{\partial u}{\partial x} + \frac1S \cdot \frac1S\,\frac{\partial^2 u}{\partial x^2}\right) = e^{-r\tau}\,\frac{1}{S^2}\left(\frac{\partial^2 u}{\partial x^2} - \frac{\partial u}{\partial x}\right).`$

Člen $`-\partial u/\partial x`$ je ten, který se v oddílu 14.3 vyrušil s $`-\tfrac12\sigma^2`$ z posunu $`x`$. Proto je v posunu
$`r - \tfrac12\sigma^2`$, a ne jen $`r`$: zase Itô.

</details>

**6. Kolik cest pro přesnost na haléř.** Program ukázal, že s $`1000`$ cestami je směrodatná chyba odhadu
ceny $`0\text{,}432`$. Kolik cest je potřeba na směrodatnou chybu $`0\text{,}01`$ Kč?

<details><summary>Řešení</summary>

Směrodatná chyba je $`\sigma_V/\sqrt{n}`$, takže $`\sigma_V = 0\text{,}432 \cdot \sqrt{1000} \approx 13\text{,}66`$. Pro chybu $`0\text{,}01`$:

$`\displaystyle n = \left(\frac{13\text{,}66}{0\text{,}01}\right)^2 \approx 1\text{,}9\ \text{milionu cest}.`$

Pro jednu opci je to zbytečné (vzorec je okamžitý), ale u opcí bez vzorce se takové počty opravdu
počítají. Existují triky, jak chybu zmenšit, aniž by se cest muselo přidávat tolik.

</details>

**7. Řád mřížky.** V režimu *Rovnice vedení tepla* zjisti největší chybu pro $`20`$, $`40`$, $`80`$ a $`160`$ kousků
(poměr $`0\text{,}4`$). Jakého řádu je metoda v $`\Delta x`$?

<details><summary>Řešení</summary>

Program ukáže chyby $`0\text{,}269`$, $`0\text{,}064`$, $`0\text{,}016`$ a $`0\text{,}0041`$. Při dvakrát jemnější mřížce klesne chyba
zhruba čtyřikrát, tedy jako $`(\Delta x)^2`$: řád $`2`$ (v řeči lekce 8). Krok v čase je přitom svázaný s $`\Delta x`$ přes
$`\Delta\tau = r\,(\Delta x)^2/D`$, takže v čase je metoda řádu $`1`$. Dvakrát jemnější mřížka stojí čtyřikrát víc kroků
v čase a dvakrát víc uzlů, osmkrát víc práce.

</details>

## Shrnutí

- **Zajištění + Itô + žádná arbitráž:** portfolio $`V - \frac{\partial V}{\partial S}\,S`$ je na okamžik $`dt`$ bez rizika, takže
  vydělává sazbu $`r`$. Z toho plyne **Black–Scholesova rovnice**
  $`\frac{\partial V}{\partial t} + rS\,\frac{\partial V}{\partial S} + \frac12\sigma^2 S^2\,\frac{\partial^2 V}{\partial S^2} = rV`$ s koncovou podmínkou výplaty.
- **Drift $`\mu`$ v ní není.** Cena opce závisí jen na ceně akcie, realizační ceně, době do splatnosti,
  sazbě a volatilitě.
- **Převod:** $`\tau = T - t`$, $`V = e^{-r\tau}u`$, $`x = \ln S + (r - \tfrac12\sigma^2)\tau`$ dá rovnici vedení tepla
  $`\partial u/\partial\tau = \tfrac12\sigma^2\,\partial^2 u/\partial x^2`$. Výplata je počáteční teplota.
- **Cena je diskontovaná střední hodnota výplaty** ve světě, kde akcie roste sazbou $`r`$.
- **Vzorec:** $`C = S\,\Phi(d_1) - K\,e^{-r\tau}\,\Phi(d_2)`$, $`d_{1,2} = \frac{\ln(S/K) + (r \pm \frac12\sigma^2)\tau}{\sigma\sqrt\tau}`$, delta $`\Phi(d_1)`$.
- **Tři ověření:** binomický strom (lekce 13), Monte Carlo s chybou $`\sigma_V/\sqrt{n}`$ a explicitní schéma
  na mřížce, stabilní pro $`r \le \tfrac12`$ (lekce 9).

## Ohlédnutí a co dál

Prošli jsme dlouhou cestu. Začali jsme nekonečně malým $`dx`$ a pravidlem, že jeho druhou mocninu
zahazujeme. Naučili jsme se rovnice, které popisují růst, ochlazování, epidemie, kmitání a teplo,
a jak je řešit na počítači. Pak přišla náhoda: rozptyl se sčítá, proto se náhodný pohyb za čas $`dt`$
pohne o $`\sqrt{dt}`$, proto $`(dW)^2 = dt`$ zahodit nesmíme, a z toho Itôovo lemma. A nakonec jsme
z Itôova lemmatu a jednoduché myšlenky, že zaručený zisk bez rizika neexistuje, odvodili cenu opce
a zjistili, že je to teplo rozlévající se kovovou tyčí.

**Kde model neplatí.** Black–Scholesův model je zjednodušení a obchodníci to vědí:

- **Volatilita není stálá.** Mění se v čase a trh ji neví. Když se z tržních cen opcí s různými
  realizačními cenami zpětně spočítá volatilita, nevyjde stejná: vykreslí „úsměv“ (anglicky
  *volatility smile*), který se objevil hlavně po krachu v říjnu 1987.
- **Ceny skáčou.** 19. října 1987 klesl americký akciový index za jediný den o víc než $`20\,\%`$. Podle
  normálního rozdělení s rozumnou volatilitou je to událost, která by se neměla stát za dobu
  existence vesmíru. Skutečné výnosy mají „tlustší ocasy“ než normální rozdělení.
- **Přenastavování něco stojí.** Každý nákup a prodej akcií má poplatky, takže dokonalé zajištění
  v každém okamžiku je jen ideál (lekce 13).

Model se přesto používá všude: jako společný jazyk („tahle opce stojí volatilitu $`22\,\%`$“), jako
výchozí bod pro složitější modely, a hlavně kvůli myšlence zajištění a replikace, která platí
mnohem obecněji než vzorec sám. Že na předpokladech záleží, ukázal v roce 1998 krach fondu
Long-Term Capital Management, mezi jehož zakladateli byli Scholes i Merton.

Pokud tě to chytlo, dalšími kroky by byly: obecné stochastické rovnice a modely se stochastickou
volatilitou, americké opce (strom z lekce 13 je umí), implicitní schémata pro rovnice vedení tepla,
která nemají omezení $`r \le \tfrac12`$, a Fourierova řada z lekce 9 jako další cesta k řešení. Ale to už
je jiná kniha.

---

Předchozí lekce: [13. Opce](13-opce.md) · [Obsah](README.md)
