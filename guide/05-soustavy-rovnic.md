# Lekce 5: Soustavy rovnic

*Když se dvě veličiny ovlivňují navzájem: zajíci, rysi a obrázek, ve kterém je vidět celý
jejich osud najednou.*

## Úvod

Zatím jsme sledovali vždycky jednu veličinu: teplotu čaje, počet ryb, peníze na účtu. Ve
skutečnosti se ale věci často ovlivňují navzájem. Zajíci jsou potrava pro rysy: čím víc zajíců,
tím líp se rysům daří. A čím víc rysů, tím hůř se daří zajícům. Ani jednu veličinu nejde
popsat samotnou, protože rychlost změny každé z nich závisí na obou.

Takovou situaci popisuje **soustava diferenciálních rovnic**. Dnes se naučíme dvě věci.
Zaprvé, že se soustava řeší úplně stejně jako jedna rovnice, jen se místo jednoho čísla
posouvá **bod**. Zadruhé, že se na ni dá dívat ve **fázové rovině**, kde je celý vývoj vidět
jako jedna křivka. Na konci uvidíme, proč populace zvířat v přírodě pravidelně kolísají
a proč rybolov může paradoxně pomoct žralokům.

Soustavy budeme potřebovat i dál: v lekci 6 na šíření nemoci (tři provázané skupiny lidí)
a v lekci 7 na kmitání pružiny.

## 5.1 Dvě veličiny, které se ovlivňují

Soustava dvou rovnic prvního řádu vypadá takto:

```math
\frac{dx}{dt} = f(x, y),
\qquad
\frac{dy}{dt} = g(x, y).
```

Neznámé jsou teď **dvě funkce** $`x(t)`$ a $`y(t)`$. Rychlost změny každé z nich závisí na
současných hodnotách obou. Infinitezimálně: za okamžik $`dt`$ se $`x`$ změní o $`f(x, y)\,dt`$
a $`y`$ o $`g(x, y)\,dt`$.

**Řešení** je dvojice funkcí, která splní obě rovnice v každém okamžiku. **Počáteční podmínka**
musí určit obě hodnoty na začátku, $`x(0)`$ i $`y(0)`$.

**Příklad: kroužení.** Vezmi soustavu

```math
\frac{dx}{dt} = -y,
\qquad
\frac{dy}{dt} = x,
\qquad
x(0) = 1,\ y(0) = 0.
```

Tvrdím, že řešením je $`x = \cos t`$, $`y = \sin t`$. Ověř dosazením: $`\frac{d}{dt}\cos t = -\sin t = -y`$ a $`\frac{d}{dt}\sin t = \cos t = x`$. A v čase $`0`$ je $`\cos 0 = 1`$, $`\sin 0 = 0`$.

Bod $`(x, y) = (\cos t, \sin t)`$ obíhá po kružnici s poloměrem $`1`$. Proč, je vidět i bez vzorců.
Bod $`(x, y)`$ se za okamžik posune o $`(-y\,dt,\ x\,dt)`$. Ten posun je **kolmý** na spojnici
s počátkem $`(x, y)`$ (skalární součin $`x \cdot (-y) + y \cdot x = 0`$, nebo si to nakresli:
pro bod $`(1, 0)`$ je posun $`(0, dt)`$, přímo nahoru). Kdo se v každém okamžiku pohybuje kolmo
ke směru od středu, ten se od středu nevzdaluje ani nepřibližuje. Obíhá po kružnici, jako
kámen na provázku.

Pod mikroskopem to jde i spočítat. Druhá mocnina vzdálenosti od počátku je $`r^2 = x^2 + y^2`$
a její diferenciál je

```math
d(x^2 + y^2) = 2x\,dx + 2y\,dy = 2x\,(-y\,dt) + 2y\,(x\,dt) = 0.
```

Vzdálenost se nemění.

## 5.2 Fázová rovina

U jedné rovnice jsme kreslili graf $`y(t)`$. U soustavy můžeme nakreslit dva grafy, $`x(t)`$
a $`y(t)`$ nad sebou. To je **časový průběh**. Je tu ale ještě jiný pohled, často užitečnější.

**Stav** soustavy v daném okamžiku je dvojice čísel $`(x, y)`$, tedy **bod v rovině**. Této
rovině se říká **fázová rovina**. Jak běží čas, bod se pohybuje a kreslí křivku, které se
říká **trajektorie**. Na trajektorii nevidíš, *kdy* byl bod kde, ale vidíš, *kudy* šel.

V každém bodě roviny nám soustava říká, kterým směrem a jak rychle se stav pohne: o vektor
$`(f(x, y),\ g(x, y))`$ krát $`dt`$. Když do mnoha bodů nakreslíme šipku ve směru tohoto vektoru,
dostaneme **pole rychlostí**. Je to dvourozměrná obdoba směrového pole z lekce 1.

> **Pravidlo (fázová rovina).** Trajektorie se v každém bodě dotýká šipky pole rychlostí.
> Bod se nechává unášet polem jako loďka proudem.

Fázová rovina má stejné výhody jako směrové pole:

- **Trajektorie se nekříží.** Pokud pravé strany nezávisejí přímo na čase (soustava je
  **autonomní**, jako všechny soustavy v této lekci), pak z každého bodu vede jediný směr
  dál. Dvě trajektorie, které by se protnuly, by od průsečíku pokračovaly stejně, takže by
  to byla jedna a táž trajektorie.
- **Rovnovážný stav** je bod, ve kterém jsou obě rychlosti nulové: $`f(x^*, y^*) = 0`$
  a zároveň $`g(x^*, y^*) = 0`$. Kdo v něm začne, zůstane v něm navždy.

U kroužení je jedinou rovnováhou počátek $`(0, 0)`$ a trajektorie kolem něj jsou kružnice.
Rovnováha v rovině ale může vypadat i jinak:

- **Spirála** (stabilní): soustava $`dx/dt = -0\text{,}2\,x - y`$, $`dy/dt = x - 0\text{,}2\,y`$ je kroužení
  s malou brzdou. Trajektorie krouží a zároveň se stahují do počátku. (Tohle uvidíme v lekci 7
  u tlumeného kmitání.)
- **Sedlo** (nestabilní): soustava $`dx/dt = x`$, $`dy/dt = -y`$. Ve směru $`y`$ trajektorie
  k počátku přicházejí, ve směru $`x`$ od něj utíkají. Do rovnováhy dojdou jen ty, které začnou
  přesně na ose $`y`$; všechny ostatní nakonec odletí.

## 5.3 Eulerova metoda pro soustavy

Soustavu řešíme numericky přesně tak jako jednu rovnici. Z bodu $`(x_n, y_n)`$ uděláme krok
délky $`\Delta t`$ ve směru, který předepisuje rovnice:

```math
x_{n+1} = x_n + f(x_n, y_n)\,\Delta t,
\qquad
y_{n+1} = y_n + g(x_n, y_n)\,\Delta t.
```

Obě složky se posunou naráz, obě podle starých hodnot. Program tak (jen přesnější metodou)
kreslí všechny trajektorie v této lekci.

**Pozor na Eulera u kroužení.** Krok z bodu $`(x, y)`$ vede do bodu $`(x - y\,\Delta t,\ y + x\,\Delta t)`$. Jak daleko je od počátku? Podle Pythagorovy věty

```math
(x - y\,\Delta t)^2 + (y + x\,\Delta t)^2 = (x^2 + y^2)\,(1 + \Delta t^2)
```

(roznásob a ověř si to: smíšené členy $`-2xy\,\Delta t`$ a $`+2xy\,\Delta t`$ se vyruší). Každý
krok tedy vzdálenost od středu zvětší $`\sqrt{1 + \Delta t^2}`$-krát. Euler jde po tečně
a tečna se od kružnice vždycky trochu vzdálí. Místo kružnice vyjde spirála ven.

S krokem $`\Delta t = 0\text{,}1`$ potřebuje jedna otáčka ($`2\pi`$ času) asi $`63`$ kroků a vzdálenost
od středu vzroste za ni asi $`1\text{,}368`$-krát. S krokem $`0\text{,}01`$ je to $`628`$ kroků a jen asi
$`1\text{,}032`$-krát.

Pod mikroskopem, s krokem $`dt`$, se druhá mocnina vzdálenosti za krok zvětší
$`(1 + (dt)^2)`$-krát, tedy jen o infinitezimál druhého řádu. Kroků na jednu otáčku je sice
nekonečně mnoho ($`2\pi/dt`$), ale ani dohromady nenadělají skoro nic. S číslem $`e`$ z lekce 0:

```math
\big(1 + (dt)^2\big)^{2\pi/dt} = \Big(\big(1 + (dt)^2\big)^{1/(dt)^2}\Big)^{2\pi\,dt} \approx e^{2\pi\,dt} \approx 1 + 2\pi\,dt.
```

Za celou otáčku se tedy vzdálenost změní jen o infinitezimál, který pouhé oko nevidí. Proto je
přesné řešení opravdu kružnice. U reálného kroku se ale chyby sčítají a za dlouhou dobu narostou.
Jak to dělat lépe, ukáže lekce 8.

## 5.4 Dravec a kořist

V kanadských lesích žijí zajíci a rysi, kteří se zajíci živí. Obchodníci s kožešinami ze
Společnosti Hudsonova zálivu si skoro sto let zapisovali, kolik kožešin od lovců vykoupili.
V záznamech je vidět něco pozoruhodného: počty zajíců i rysů pravidelně kolísají, zhruba
s desetiletou periodou, a vrcholy rysů přicházejí pár let po vrcholech zajíců.

Sestavíme jednoduchý model. Ať $`x`$ je počet zajíců a $`y`$ počet rysů (obojí třeba v tisících).

**Zajíci.** Bez rysů by se zajíci množili exponenciálně (trávy je dost): $`dx/dt = a\,x`$.
Rysi ale zajíce loví. Kolik zajíců za okamžik padne? To záleží na tom, jak často se rys se
zajícem potká. Když je zajíců dvakrát víc, každý rys potká dvakrát víc zajíců. Když je dvakrát
víc rysů, je i dvakrát víc setkání. Počet setkání je tedy úměrný **součinu** $`x\,y`$. Ulovených
zajíců je za okamžik $`b\,x\,y\,dt`$, kde $`b`$ říká, jak dobří jsou rysi lovci:

```math
\frac{dx}{dt} = a\,x - b\,x\,y.
```

**Rysi.** Bez potravy rysi hynou, opět exponenciálně: $`dy/dt = -d\,y`$. Z každého snědeného
zajíce ale vyroste kousek nového rysa (rysice odchová víc mláďat, když má co jíst). Přírůstek
rysů je tedy úměrný počtu ulovených zajíců, tedy zase $`x\,y`$:

```math
\frac{dy}{dt} = c\,x\,y - d\,y.
```

> **Model dravec–kořist (Lotka–Volterra).**
>
> ```math
> \frac{dx}{dt} = a\,x - b\,x\,y,
> \qquad
> \frac{dy}{dt} = c\,x\,y - d\,y.
> ```
>
> $`a`$: množení kořisti, $`b`$: úspěšnost lovu, $`c`$: přírůstek dravců z potravy, $`d`$: hynutí
> dravců. Všechny čtyři konstanty jsou kladné.

Model nezávisle na sobě sestavili americký chemik Alfred Lotka (1925) a italský matematik Vito
Volterra (1926). Volterru k tomu přivedl jeho budoucí zeť, biolog Umberto D'Ancona, který si
všiml záhady v rybářských statistikách z Jadranu. K ní se vrátíme v oddílu 5.6.

Celou lekci budeme počítat s $`a = 1`$, $`b = 0\text{,}1`$, $`c = 0\text{,}02`$, $`d = 0\text{,}5`$ (čas v letech).

**Rovnováhy.** Hledáme body, kde jsou obě rychlosti nulové:

```math
x\,(a - b\,y) = 0,
\qquad
y\,(c\,x - d) = 0.
```

Buď $`x = 0`$ a $`y = 0`$ (prázdný les), nebo

```math
x^* = \frac{d}{c} = \frac{0\text{,}5}{0\text{,}02} = 25,
\qquad
y^* = \frac{a}{b} = \frac{1}{0\text{,}1} = 10.
```

Při $`25`$ tisících zajících a $`10`$ tisících rysech se rysi přesně uživí a zajíci přesně
nahrazují ulovené. Jenže v přírodě takovou klidnou rovnováhu nevidíme. Co se stane, když
začneme jinde?

**Příběh jednoho cyklu.** Začneme s $`40`$ tisíci zajíci a $`10`$ tisíci rysy. Zajíců je víc, než
kolik odpovídá rovnováze, takže rysi mají hojnost a jejich počet roste. Čím víc rysů, tím víc
zajíců ulovenou, a zajíců začne ubývat. Když zajíců ubude pod $`25`$, rysi už se neuživí a začnou
hynout. Když rysů ubude pod $`10`$, zajíci si oddechnou a znovu se množí. A jsme zpátky na
začátku.

## 5.5 Proč se cyklus opakuje přesně

Ve fázové rovině ten příběh vypadá jako smyčka kolem rovnováhy $`(25, 10)`$. Ale je to opravdu
uzavřená smyčka? Nemohla by to být spirála, která se pomalu stahuje (jako u spirály
z oddílu 5.2), nebo rozšiřuje? Program kreslí smyčky, ale program počítá s konečnými kroky,
a v oddílu 5.3 jsme viděli, že se na něj nedá slepě spoléhat.

Odpověď dá separace proměnných, trikem, který stojí za zapamatování. Na trajektorii se
$`x`$ i $`y`$ mění současně, takže $`y`$ můžeme brát jako funkci $`x`$. Jeho sklon je podíl dvou
infinitezimálních změn za tentýž okamžik $`dt`$:

```math
\frac{dy}{dx} = \frac{dy/dt}{dx/dt} = \frac{y\,(c\,x - d)}{x\,(a - b\,y)}.
```

To je rovnice, kterou jde separovat (lekce 3)! Převedeme všechno s $`y`$ doleva a s $`x`$ doprava:

```math
\frac{a - b\,y}{y}\,dy = \frac{c\,x - d}{x}\,dx
\qquad\Longleftrightarrow\qquad
\left(\frac{a}{y} - b\right) dy = \left(c - \frac{d}{x}\right) dx.
```

Integrací: $`a \ln y - b\,y = c\,x - d \ln x + C`$. Neboli:

> **Věta (neměnná veličina).** Podél každé trajektorie modelu dravec–kořist (s $`x, y > 0`$)
> je konstantní veličina
>
> ```math
> V(x, y) = c\,x - d\ln x + b\,y - a\ln y.
> ```

Trajektorie tedy leží na křivce $`V(x, y) = \text{konstanta}`$. Funkce $`V`$ má nejmenší hodnotu
v rovnováze $`(25, 10)`$ a od ní všemi směry roste (jako dno misky), takže křivky stejné
hodnoty kolem rovnováhy jsou uzavřené smyčky, něco jako vrstevnice kolem dna údolí. Bod
po smyčce obíhá a vrací se přesně tam, kde začal. Pohyb je **periodický**: opakuje se
s pevnou **periodou**.

Pro start $`(40, 10)`$ program spočítá:

- perioda je $`9\text{,}03`$ roku (v přírodě asi deset let, takže model není úplně mimo),
- zajíců je mezi $`14\text{,}32`$ a $`40`$ tisíci, rysů mezi $`6\text{,}81`$ a $`14\text{,}05`$ tisíci,
- rysi mají maximum asi $`1\text{,}86`$ roku po maximu zajíců. Dravci se zpožďují za kořistí,
  přesně jak to ukazují kožešinové záznamy.

Smyčky blízko rovnováhy jsou skoro elipsy a jejich perioda je skoro $`2\pi/\sqrt{a\,d} \approx 8\text{,}89`$ roku (proč, uvidíš v cvičení 4). Větší smyčky trvají o něco déle.

## 5.6 Průměry a rybolov

Zpátky k D'Anconově záhadě. Během první světové války se na Jadranu skoro nerybařilo. Po válce
si D'Ancona všiml, že v úlovcích z válečných let je nápadně **větší podíl žraloků a dravých
ryb** a menší podíl ryb, které jim slouží za potravu. Proč by menší rybolov měl pomoct dravcům víc než
kořisti?

Napřed spočítáme, kolik je zajíců a rysů **v průměru** za jeden cyklus. Trik: podívej se na
logaritmus počtu zajíců. Podle lekce 0 je $`d(\ln x) = dx/x`$, takže

```math
\frac{d(\ln x)}{dt} = \frac{1}{x}\,\frac{dx}{dt} = a - b\,y.
```

Sečti obě strany přes jeden celý cyklus, od $`0`$ do periody $`T`$. Vlevo je součet všech
změn $`\ln x`$, tedy podle hlavní věty $`\ln x(T) - \ln x(0) = 0`$, protože po celém cyklu je $`x`$
zpátky. Vpravo:

```math
0 = \int_0^T (a - b\,y)\,dt = a\,T - b \int_0^T y\,dt
\qquad\Longrightarrow\qquad
\frac{1}{T}\int_0^T y\,dt = \frac{a}{b}.
```

Vlevo je průměrná hodnota $`y`$ za cyklus (součet hodnot vydělený délkou). Stejně z rovnice
pro $`\ln y`$ vyjde průměr $`x`$:

> **Věta (průměry za cyklus).** Průměrný počet kořisti za jeden cyklus je $`d/c`$ a průměrný
> počet dravců $`a/b`$, tedy přesně souřadnice rovnováhy. Nezávisí na tom, jak velký cyklus je.

Teď rybolov. Rybáři loví síťemi, které neberou ohled na to, jestli je ryba dravec, nebo
kořist: z obou populací vyloví za rok stejný podíl $`\varepsilon`$ (řecké epsilon). Kořisti tím
ubývá navíc rychlostí $`\varepsilon x`$, dravcům rychlostí $`\varepsilon y`$:

```math
\frac{dx}{dt} = (a - \varepsilon)\,x - b\,x\,y,
\qquad
\frac{dy}{dt} = c\,x\,y - (d + \varepsilon)\,y.
```

Je to stejný model, jen s $`a - \varepsilon`$ místo $`a`$ a $`d + \varepsilon`$ místo $`d`$. Průměry
jsou tedy

```math
\bar{x} = \frac{d + \varepsilon}{c},
\qquad
\bar{y} = \frac{a - \varepsilon}{b}.
```

> **Volterrův princip.** Rybolov, který bere stejný podíl z dravců i z kořisti, v průměru
> **zvýší** počet kořisti a **sníží** počet dravců. Méně rybolovu naopak pomůže dravcům.

S našimi čísly a $`\varepsilon = 0\text{,}2`$ stoupne průměr kořisti z $`25`$ na $`35`$ a průměr dravců
klesne z $`10`$ na $`8`$. To je přesně D'Anconova válečná záhada: když se přestalo rybařit,
dravců přibylo. Stejný princip má nepříjemnou podobu u postřiků proti hmyzu: postřik, který
hubí škůdce i jejich přirozené nepřátele, může škůdcům v průměru pomoct.

**Poctivé varování.** Model Lotky a Volterry je velmi zjednodušený. Například bez rysů by
v něm zajíců přibývalo exponenciálně donekonečna (realističtější by bylo dát jim logistickou
brzdu z lekce 4). Je ale krásnou ukázkou toho, jak málo stačí, aby z jednoduchých pravidel
vzniklo pravidelné kolísání.

## Vyzkoušej v programu

V programu vyber lekci **5. Soustavy rovnic**. Nahoře přepínáš mezi režimy *Fázový portrét*
a *Dravec a kořist*.

**1. Kroužení.** V režimu *Fázový portrét* je zvolena soustava $`x' = -y`$, $`y' = x`$. Klikni do
fázové roviny na několik míst: z každého vyjde trajektorie. Vpravo je časový průběh $`x(t)`$
a $`y(t)`$ poslední trajektorie.

![Kroužení: trajektorie jsou kružnice](img/l05-krouzeni.png)

Šedé šipky jsou pole rychlostí (všechny stejně dlouhé, ukazují jen směr). Trajektorie jsou
kružnice kolem zeleného rovnovážného stavu. V časovém průběhu jsou $`x(t)`$ a $`y(t)`$ kosinus
a sinus, posunuté o čtvrt otáčky. Když najedeš myší do roviny, pod grafem uvidíš rychlosti
v tom bodě.

**2. Euler se ztrácí.** Smaž trajektorie, přepni metodu na *Eulerova metoda* (krok $`0\text{,}1`$)
a klikni do bodu $`(1, 0)`$.

![Kroužení počítané Eulerovou metodou](img/l05-krouzeni-euler.png)

Místo kružnice vyjde spirála ven. Za dvě otáčky (konec grafu) je vzdálenost od středu skoro
dvojnásobná. Zmenšuj krok a sleduj, jak se spirála blíží ke kružnici.

**3. Spirála.** Přepni metodu zpět na *přesně* a vyber soustavu *spirála*.

![Spirála: trajektorie se stahují do rovnováhy](img/l05-spirala.png)

Trajektorie krouží a stahují se do počátku. V časovém průběhu kmitají $`x`$ i $`y`$ s čím dál
menším rozkmitem. Tak vypadá stabilní rovnováha v rovině.

**4. Sedlo.** Vyber soustavu *sedlo*.

![Sedlo: trajektorie přicházejí podél osy y a odcházejí podél osy x](img/l05-sedlo.png)

Trajektorie, které začínají nahoře nebo dole, napřed sjíždějí k počátku, ale pak se stočí
a utečou doleva nebo doprava. Čím blíž ose $`y`$ začnou, tím déle váhají. Zkus kliknout přesně
na osu $`y`$: trajektorie dojede do rovnováhy (v programu skoro, protože přesně se trefit nejde).

**5. Fázový portrét dravce a kořisti.** Vyber soustavu *dravec–kořist*.

![Fázový portrét modelu dravec–kořist](img/l05-portret-dravec-korist.png)

Trajektorie z bodů $`(30, 10)`$, $`(40, 10)`$ a $`(55, 10)`$ jsou uzavřené smyčky kolem rovnováhy
$`(25, 10)`$, obíhané proti směru hodinových ručiček. Šipky na ose $`x`$ (bez rysů) míří doprava:
zajíci bez dravců rostou. Šipky na ose $`y`$ (bez zajíců) míří dolů: rysi bez potravy hynou.
V časovém průběhu poslední trajektorie vidíš ostré vrcholy zajíců a po nich nižší, plošší
vrcholy rysů.

**6. Dravec a kořist podrobně.** Přepni na režim *Dravec a kořist*. Je nastaveno $`a = 1`$,
$`b = 0\text{,}1`$, $`c = 0\text{,}02`$, $`d = 0\text{,}5`$ a start $`(40, 10)`$.

![Zajíci a rysi: časový průběh a trajektorie](img/l05-dravec-korist.png)

V tabulce vpravo najdeš čísla z oddílu 5.5: perioda $`9\text{,}03`$ roku, zajíci mezi $`14\text{,}32`$
a $`40`$, rysi mezi $`6\text{,}81`$ a $`14\text{,}05`$. Průměry za cyklus jsou přesně $`25`$ a $`10`$.
Čárkované čáry v časovém průběhu jsou rovnovážné hodnoty: křivky se kolem nich vlní. Zkus měnit
počáteční stav: smyčka se zvětší nebo zmenší, ale průměry zůstanou. Hodnota neměnné veličiny
$`V`$ dole je spočítaná z počátečního stavu; podle oddílu 5.5 má stejnou hodnotu v každém bodě
smyčky.

**7. Rybolov.** Posuň *lov ε* na $`0\text{,}2`$.

![Dravec a kořist s rybolovem ε = 0,2](img/l05-rybolov.png)

Šedá smyčka je původní cyklus bez lovu, modrá cyklus s lovem. Rovnováha se posunula
doprava dolů, na $`(35, 8)`$: zajíců (kořisti) je v průměru víc, rysů (dravců) méně. To je
Volterrův princip.

## Kontrolní otázky

**1.** Jaký je rozdíl mezi časovým průběhem a trajektorií?

<details><summary>Řešení</summary>

Časový průběh jsou grafy $`x(t)`$ a $`y(t)`$: na vodorovné ose je čas. Trajektorie je křivka, kterou
bod $`(x(t), y(t))`$ kreslí ve fázové rovině: čas na ní není vidět, ale je vidět, jak spolu
$`x`$ a $`y`$ souvisí. Obojí popisuje totéž řešení.

</details>

**2.** Najdi rovnovážný stav soustavy $`dx/dt = x - y`$, $`dy/dt = x + y - 2`$.

<details><summary>Řešení</summary>

Obě pravé strany musí být nulové: $`x - y = 0`$ a $`x + y - 2 = 0`$. Z první je $`x = y`$, dosazením
do druhé $`2x = 2`$. Rovnováha je $`(1, 1)`$.

</details>

**3.** Proč je v modelu dravec–kořist člen $`x\,y`$ (součin) a ne třeba $`x + y`$?

<details><summary>Řešení</summary>

Lov se odehrává při setkání zajíce s rysem. Počet setkání je úměrný jak počtu zajíců, tak
počtu rysů: zdvojnásobením kteréhokoli se zdvojnásobí. To dělá součin. Součet by navíc
znamenal, že zajíci mizí i v lese bez rysů ($`y = 0`$), což nedává smysl.

</details>

**4.** V modelu s $`a = 1`$, $`b = 0\text{,}1`$, $`c = 0\text{,}02`$, $`d = 0\text{,}5`$ je stav $`(25, 5)`$. Kterým
směrem se pohne?

<details><summary>Řešení</summary>

$`dx/dt = 25 \cdot (1 - 0\text{,}1 \cdot 5) = 12\text{,}5`$, $`dy/dt = 5 \cdot (0\text{,}02 \cdot 25 - 0\text{,}5) = 0`$.
Pohne se vodorovně doprava: zajíců přibývá (rysů je málo), počet rysů se právě v tuhle chvíli
nemění (zajíců je přesně tolik, kolik rysi potřebují).

</details>

**5.** Proč se trajektorie autonomní soustavy nemohou protnout?

<details><summary>Řešení</summary>

V průsečíku by obě trajektorie byly ve stejném stavu a soustava by jim předepsala stejnou
rychlost. Za okamžik by byly zase ve stejném bodě a tak dál, takže by od průsečíku šly spolu.
Byla by to jedna trajektorie.

</details>

**6.** Proč Eulerova metoda u kroužení dává spirálu ven, a ne kružnici?

<details><summary>Řešení</summary>

Každý Eulerův krok jde po tečně ke kružnici, a tečna vede kousek ven z kružnice. Vzdálenost od
středu se každým krokem zvětší $`\sqrt{1 + \Delta t^2}`$-krát a tyhle malé chyby se sčítají.

</details>

**7.** Co se v modelu dravec–kořist stane se zajíci, když rysi úplně vyhynou? Je to realistické?

<details><summary>Řešení</summary>

S $`y = 0`$ zbude $`dx/dt = a\,x`$: zajíci rostou exponenciálně donekonečna. Realistické to není,
protože by jim časem došla potrava. Model nemá žádnou kapacitu prostředí (lekce 4).

</details>

**8.** Rybolov bere z dravců i kořisti stejný podíl. Co se stane s průměrným počtem dravců?

<details><summary>Řešení</summary>

Klesne: průměr dravců je $`(a - \varepsilon)/b`$. Průměr kořisti naopak stoupne na
$`(d + \varepsilon)/c`$.

</details>

## Cvičení

**1.** Ověř, že $`x = e^{-0\text{,}2t}\cos t`$, $`y = e^{-0\text{,}2t}\sin t`$ je řešením spirály
$`dx/dt = -0\text{,}2\,x - y`$, $`dy/dt = x - 0\text{,}2\,y`$ s počátečním stavem $`(1, 0)`$. Kolik zbude
ze vzdálenosti od středu po dvou otáčkách ($`t = 4\pi`$)?

<details><summary>Řešení</summary>

Podle pravidla pro součin:

$`\displaystyle \frac{dx}{dt} = -0\text{,}2\,e^{-0\text{,}2t}\cos t - e^{-0\text{,}2t}\sin t = -0\text{,}2\,x - y,`$

$`\displaystyle \frac{dy}{dt} = -0\text{,}2\,e^{-0\text{,}2t}\sin t + e^{-0\text{,}2t}\cos t = -0\text{,}2\,y + x.`$

V čase $`0`$ je $`x = 1`$, $`y = 0`$. Vzdálenost od středu je
$`\sqrt{x^2 + y^2} = e^{-0\text{,}2t}\sqrt{\cos^2 t + \sin^2 t} = e^{-0\text{,}2t}`$. Po dvou otáčkách
$`e^{-0\text{,}8\pi} \approx 0\text{,}081`$, tedy asi 8 % původní vzdálenosti. Bod obíhá jako u kroužení,
a přitom se vzdálenost zmenšuje jako u rozpadu z lekce 3.

</details>

**2.** Soustava sedla $`dx/dt = x`$, $`dy/dt = -y`$.

a) Vyřeš ji s počátečním stavem $`(x_0, y_0)`$. (Nápověď: rovnice spolu nesouvisí.)

b) Ukaž, že součin $`x\,y`$ se podél trajektorie nemění. Jaké křivky jsou trajektorie?

c) Které trajektorie dojdou do rovnováhy $`(0, 0)`$?

<details><summary>Řešení</summary>

a) Každá rovnice je rovnice z lekce 3: $`x = x_0\,e^{t}`$, $`y = y_0\,e^{-t}`$.

b) $`x\,y = x_0\,e^t \cdot y_0\,e^{-t} = x_0\,y_0`$, konstanta. Trajektorie leží na křivkách
$`x\,y = \text{konst.}`$, což jsou hyperboly (graf funkce $`y = k/x`$). Pro $`x_0 y_0 = 0`$ jsou to
osy.

c) Do počátku dojde $`x`$ jen pro $`x_0 = 0`$ (jinak $`x_0 e^t`$ roste nade všechny meze). Do
rovnováhy tedy dojdou jen trajektorie, které začínají na ose $`y`$. Ty se k počátku blíží
po ose; všechny ostatní dřív či později utečou. Proto je sedlo nestabilní, i když některé
trajektorie do něj vedou.

</details>

**3.** Spočítej ručně dva kroky Eulerovy metody pro kroužení $`dx/dt = -y`$, $`dy/dt = x`$ z bodu
$`(1, 0)`$ s krokem $`\Delta t = 0\text{,}5`$. Ověř, že druhá mocnina vzdálenosti od středu roste
s každým krokem $`(1 + \Delta t^2)`$-krát.

<details><summary>Řešení</summary>

Krok 1: z $`(1;\ 0)`$ je rychlost $`(-y;\ x) = (0;\ 1)`$, nový bod $`(1 + 0 \cdot 0\text{,}5;\ 0 + 1 \cdot 0\text{,}5) = (1;\ 0\text{,}5)`$.

Krok 2: z $`(1;\ 0\text{,}5)`$ je rychlost $`(-0\text{,}5;\ 1)`$, nový bod $`(1 - 0\text{,}25;\ 0\text{,}5 + 0\text{,}5) = (0\text{,}75;\ 1)`$.

Druhé mocniny vzdáleností: $`1`$, $`1 + 0\text{,}25 = 1\text{,}25`$, $`0\text{,}5625 + 1 = 1\text{,}5625 = 1\text{,}25^2`$.
Každým krokem se násobí $`1 + 0\text{,}5^2 = 1\text{,}25`$. Přesné řešení by po čase $`1`$ bylo v bodě
$`(\cos 1, \sin 1) \approx (0\text{,}54;\ 0\text{,}84)`$, stále ve vzdálenosti $`1`$.

</details>

**4. Malé kmity.** Model dravec–kořist s $`a = 1`$, $`b = 0\text{,}1`$, $`c = 0\text{,}02`$, $`d = 0\text{,}5`$.
Označ odchylky od rovnováhy $`u = x - 25`$, $`v = y - 10`$.

a) Ukaž, že pro malé odchylky je $`du/dt \approx -2\text{,}5\,v`$ a $`dv/dt \approx 0\text{,}2\,u`$.

b) Ověř, že $`u = A\cos(\omega t)`$, $`v = B\sin(\omega t)`$ s $`\omega = \sqrt{0\text{,}5}`$
a $`B = A\,\omega / 2\text{,}5`$ tyto přibližné rovnice splňuje. Jaká je perioda?

<details><summary>Řešení</summary>

a) Dosadíme $`x = 25 + u`$, $`y = 10 + v`$:

$`\displaystyle \frac{du}{dt} = (25 + u)\,\big(1 - 0\text{,}1\,(10 + v)\big) = (25 + u)(-0\text{,}1\,v) = -2\text{,}5\,v - 0\text{,}1\,u\,v,`$

$`\displaystyle \frac{dv}{dt} = (10 + v)\,\big(0\text{,}02\,(25 + u) - 0\text{,}5\big) = (10 + v)(0\text{,}02\,u) = 0\text{,}2\,u + 0\text{,}02\,u\,v.`$

Pro malé odchylky je součin $`u\,v`$ malý vedle $`u`$ a $`v`$ samotných (jako $`du\,dv`$ vedle $`du`$
pod mikroskopem), takže ho zanedbáme. To je linearizace z lekce 4, jen pro dvě veličiny.

b) $`\dfrac{du}{dt} = -A\,\omega\sin(\omega t)`$ a $`-2\text{,}5\,v = -2\text{,}5\,B\sin(\omega t) = -A\,\omega\sin(\omega t)`$. Sedí. $`\dfrac{dv}{dt} = B\,\omega\cos(\omega t) = \dfrac{A\,\omega^2}{2\text{,}5}\cos(\omega t) = \dfrac{0\text{,}5}{2\text{,}5}\,A\cos(\omega t) = 0\text{,}2\,u`$.
Sedí taky.

Funkce $`\cos(\omega t)`$ se opakuje, když $`\omega t`$ vzroste o $`2\pi`$, takže perioda je
$`2\pi/\omega = 2\pi/\sqrt{0\text{,}5} \approx 8\text{,}89`$ roku. Obecně $`\omega^2 = b\,x^* \cdot c\,y^* = b\,\frac{d}{c} \cdot c\,\frac{a}{b} = a\,d`$, odtud vzorec $`2\pi/\sqrt{a\,d}`$ z oddílu 5.5.

</details>

**5.** Ověř přímo derivováním, že $`V(x, y) = c\,x - d\ln x + b\,y - a\ln y`$ se podél řešení
modelu dravec–kořist nemění.

<details><summary>Řešení</summary>

Diferenciál $`V`$ za okamžik $`dt`$ (každý člen zvlášť, $`d(\ln x) = dx/x`$):

$`\displaystyle dV = c\,dx - \frac{d}{x}\,dx + b\,dy - \frac{a}{y}\,dy`$

$`\displaystyle = \left(c - \frac{d}{x}\right) dx + \left(b - \frac{a}{y}\right) dy.`$

Dosadíme $`dx = x\,(a - b\,y)\,dt`$ a $`dy = y\,(c\,x - d)\,dt`$:

$`\displaystyle dV = (c\,x - d)(a - b\,y)\,dt + (b\,y - a)(c\,x - d)\,dt = 0.`$

(V prvním členu jsme roznásobili $`\left(c - \frac{d}{x}\right) x = c\,x - d`$, ve druhém
$`\left(b - \frac{a}{y}\right) y = b\,y - a`$. Druhý člen je přesně minus první.)

</details>

**6.** Jak velký musí být lov $`\varepsilon`$, aby průměrný počet rysů klesl na polovinu,
tedy na $`5`$? Kolik bude průměrně zajíců? Ověř v programu.

<details><summary>Řešení</summary>

Průměr rysů je $`(a - \varepsilon)/b = (1 - \varepsilon)/0\text{,}1 = 5`$, takže $`\varepsilon = 0\text{,}5`$.
Průměr zajíců je pak $`(d + \varepsilon)/c = (0\text{,}5 + 0\text{,}5)/0\text{,}02 = 50`$. Tak silný lov sníží
průměr rysů na polovinu a průměr zajíců zdvojnásobí.

V programu nastav *lov ε* na $`0\text{,}5`$: rovnováha v tabulce i průměry za cyklus vyjdou $`50`$ a $`5`$.

</details>

## Shrnutí

- **Soustava** $`\dfrac{dx}{dt} = f(x, y)`$, $`\dfrac{dy}{dt} = g(x, y)`$: rychlost změny každé
  veličiny závisí na obou. Počáteční podmínka určuje obě hodnoty.
- **Fázová rovina:** stav je bod $`(x, y)`$, s časem kreslí **trajektorii**. **Pole rychlostí**
  ukazuje v každém bodě směr pohybu. Trajektorie autonomní soustavy se nekříží.
- **Rovnovážný stav:** $`f(x^*, y^*) = 0`$ a $`g(x^*, y^*) = 0`$. V rovině může být obklopen
  kružnicemi (kroužení), spirálou dovnitř (stabilní) nebo vypadat jako sedlo (nestabilní).
- **Eulerova metoda** pro soustavy posouvá všechny složky naráz. U kroužení každým krokem
  zvětší vzdálenost od středu $`\sqrt{1 + \Delta t^2}`$-krát, takže z kružnice udělá spirálu.
- **Model dravec–kořist:** $`\dfrac{dx}{dt} = a\,x - b\,x\,y`$, $`\dfrac{dy}{dt} = c\,x\,y - d\,y`$.
  Rovnováha $`(d/c,\ a/b)`$.
- Veličina $`V = c\,x - d\ln x + b\,y - a\ln y`$ se nemění, takže trajektorie jsou uzavřené
  smyčky a populace kolísají periodicky. Dravci se zpožďují za kořistí.
- **Průměry za cyklus** jsou přesně rovnovážné hodnoty $`d/c`$ a $`a/b`$.
- **Volterrův princip:** rybolov úměrný oběma populacím zvýší průměr kořisti a sníží průměr
  dravců.

---

Předchozí lekce: [4. Lineární rovnice 1. řádu a rovnováha](04-linearni-rovnice-a-rovnovaha.md) ·
Další lekce: [6. Šíření nemoci (model SIR)](06-sireni-nemoci.md)
