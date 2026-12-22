# Lekce 12: Stochastické diferenciální rovnice a Itôovo lemma

*Proč se ve světě náhody nesmí zahodit druhá mocnina, jak vypadá přesnější model ceny akcie
a odkud se v něm bere záhadné $`-\sigma^2/2`$.*

## Úvod

Lekce 11 skončila první stochastickou diferenciální rovnicí

```math
dX = \mu\,dt + \sigma\,dW
```

a dvěma podivnými fakty o Brownově pohybu: jeho přírůstek $`dW`$ je řádu $`\sqrt{dt}`$
a čtverec $`(dW)^2`$ má střední hodnotu $`dt`$. Součet $`(\Delta W)^2`$ přes interval délky $`t`$ vyšel
skoro přesně $`t`$.

Dnes se naučíme s takovými veličinami **počítat**. Otázka zní: když se $`X`$ náhodně mění o $`dX`$,
jak se mění nějaká funkce $`f(X)`$? Třeba cena akcie, když známe, jak se mění její logaritmus,
nebo (v lekci 14) cena opce, když známe, jak se mění cena akcie. V obyčejném kalkulu na to máme
řetízkové pravidlo $`df = f'(x)\,dx`$. Ve světě náhody ale nestačí. Pravidlo o zanedbávání
vyšších řádů, které nás provází od lekce 0, se tu poprvé **zlomí**, a výsledku se říká
**Itôovo lemma**.

S ním pak sestavíme přesnější model ceny akcie, **geometrický Brownův pohyb**, vyřešíme ho
a uvidíme, proč typická akcie roste pomaleji, než říká její průměrný výnos. Nakonec se naučíme
stochastické rovnice řešit po krocích na počítači.

## 12.1 Silnější mikroskop: Taylorův rozvoj do druhého řádu

Pod kalkulovým mikroskopem z lekce 0 je hladká křivka rovná čára:

```math
f(x + dx) = f(x) + f'(x)\,dx.
```

Člen s $`(dx)^2`$ jsme zahodili, protože je vedle $`dx`$ nekonečně malý. V oddílu 9.3 jsme ale
potkali **silnější mikroskop**, který ukáže i infinitezimály druhého řádu a zahodí až třetí.
Jak pod ním vypadá $`f(x + dx)`$?

Představ si, že jdeš po grafu od $`x`$ do $`x + dx`$. Na začátku kroku má graf sklon $`f'(x)`$, na konci
sklon $`f'(x + dx)`$. Sklon je sám funkce a jeho změna je jeho diferenciál:

```math
f'(x + dx) = f'(x) + f''(x)\,dx.
```

Pod obyčejným mikroskopem je graf sklonu přímka, takže se sklon během kroku mění rovnoměrně.
Celkový přírůstek $`f`$ je „rychlost krát doba“ s **průměrným** sklonem, a průměr rovnoměrně
rostoucí veličiny je průměr začátku a konce:

```math
\text{průměrný sklon} = \frac{f'(x) + \big(f'(x) + f''(x)\,dx\big)}{2} = f'(x) + \tfrac12 f''(x)\,dx.
```

(Je to plocha lichoběžníku pod grafem sklonu, přesně podle lekce 2: přírůstek funkce je plocha
pod její derivací.) Vynásobíme délkou kroku $`dx`$:

> **Věta (Taylorův rozvoj do druhého řádu).** Pod mikroskopem, který vidí infinitezimály
> druhého řádu a zahazuje až třetí, platí
>
> ```math
> f(x + dx) = f(x) + f'(x)\,dx + \tfrac12 f''(x)\,(dx)^2.
> ```
>
> Pro malé, ale obyčejné $`\Delta x`$ platí totéž přibližně:
> $`f(x + \Delta x) \approx f(x) + f'(x)\,\Delta x + \tfrac12 f''(x)\,(\Delta x)^2`$.

Odtud pochází ta záhadná $`\tfrac12`$ z oddílu 0.7: křivka se od tečny odchyluje o
$`\tfrac12 f''(x)\,(\Delta x)^2`$. Ověř si větu na dvou funkcích, které už známe:

- $`f = x^2`$: $`(x + dx)^2 = x^2 + 2x\,dx + (dx)^2`$ a opravdu $`\tfrac12 f'' = \tfrac12 \cdot 2 = 1`$.
- $`f = x^3`$: roznásobením $`(x + dx)^3 = x^3 + 3x^2\,dx + 3x\,(dx)^2 + (dx)^3`$, a $`\tfrac12 f'' = \tfrac12 \cdot 6x = 3x`$.
  Člen $`(dx)^3`$ silnější mikroskop zahodí.

**Příklad.** Pro $`e^x`$ v bodě $`0`$ je $`f = f' = f'' = 1`$. S krokem $`\Delta x = 0\text{,}1`$:

```math
e^{0\text{,}1} = 1\text{,}10517\ldots, \qquad 1 + 0\text{,}1 = 1\text{,}1, \qquad 1 + 0\text{,}1 + \tfrac12 \cdot 0\text{,}01 = 1\text{,}105.
```

Tečna se spletla o $`0\text{,}0052`$, rozvoj do druhého řádu jen o $`0\text{,}00017`$.

**Historická poznámka.** Rozvoje funkcí do mocnin kroku znal už James Gregory a Isaac Newton
v 17. století. Obecně je v roce 1715 popsal anglický matematik Brook Taylor ve spisu
*Methodus incrementorum*, „metoda přírůstků“. Proto se jim dnes říká Taylorovy rozvoje.

## 12.2 Když je změna náhodná

Proč by nás měl zajímat druhý řád, když ho stejně zahazujeme? Protože u **náhodných** změn
se první řád v průměru vyruší a druhý zůstane.

Ať se $`x`$ změní o náhodné malé $`\Delta X`$ se střední hodnotou $`0`$ a rozptylem $`v`$. O kolik se
změní $`f`$ v průměru? Podle Taylorova rozvoje a linearity střední hodnoty z lekce 10:

```math
E\big[f(x + \Delta X)\big] - f(x) \approx f'(x)\,E[\Delta X] + \tfrac12 f''(x)\,E\big[(\Delta X)^2\big] = \tfrac12 f''(x)\,v.
```

Člen prvního řádu zmizel, protože kladné a záporné změny jsou stejně časté. Druhý řád ale
zůstal, protože $`(\Delta X)^2`$ je vždycky kladné. **Samotné kolísání posune průměr funkce**, a to
o $`\tfrac12 f''\,v`$: nahoru u funkce prohnuté jako dolík ($`f'' > 0`$), dolů u kopce ($`f'' < 0`$).

Tohle už jsme viděli ve cvičení 2 lekce 10. Hra „kostka na druhou“ ($`f = x^2`$, $`f'' = 2`$) má
střední hodnotu o rozptyl vyšší, než je druhá mocnina průměrného hodu: $`E[X^2] - (E[X])^2 = \mathrm{Var}[X]`$.
Tam to byla zajímavost. Teď z toho bude zákon.

Vezmi teď za náhodnou změnu přírůstek Brownova pohybu $`dW`$. Taylorův rozvoj o člen dál:

```math
f(W + dW) - f(W) = f'(W)\,dW + \tfrac12 f''(W)\,(dW)^2 + \tfrac16 f'''(W)\,(dW)^3 + \ldots
```

Který člen je jak velký? $`dW`$ je typicky $`\sqrt{dt}`$, takže:

| člen | typická velikost | řád (v mocninách $`dt`$) |
|---|---|---|
| $`dW`$ | $`\sqrt{dt}`$ | $`\tfrac12`$ |
| $`dt`$, $`(dW)^2`$ | $`dt`$ | $`1`$ |
| $`dt\,dW`$, $`(dW)^3`$ | $`dt\sqrt{dt}`$ | $`\tfrac32`$ |
| $`(dt)^2`$ | $`(dt)^2`$ | $`2`$ |

> **Pozor: tady se láme pravidlo z lekce 0.** Od začátku učebnice zahazujeme druhé mocniny
> infinitezimálů: $`(x + dx)^2 = x^2 + 2x\,dx`$. U Brownova pohybu to **nesmíme**. Čtverec $`(dW)^2`$
> vypadá jako člen druhého řádu, ale protože $`dW`$ sám je řádu jen $`\sqrt{dt}`$, je jeho čtverec
> řádu **prvního**, stejně velký jako $`dt`$. Kdo ho zahodí, dostane špatný výsledek, a to ne
> o nekonečně málo, ale o skutečné, pouhým okem viditelné číslo.

Co tedy pravidlo „zahazujeme vyšší řády“ doopravdy říká? Diferenciály nakonec vždycky
sčítáme přes nějaký interval, například od $`0`$ do $`t`$. To je $`n = t/dt`$ kousků, nekonečně mnoho.
Když je každý kousek řádu $`(dt)^p`$, je jejich součet zhruba $`\frac{t}{dt}\,(dt)^p = t\,(dt)^{p-1}`$:

- pro $`p > 1`$ je to infinitezimál, **v součtu z toho nezbude nic** a smíme to zahodit hned,
- pro $`p = 1`$ zbude konečné číslo, třeba $`\int_0^t f(s)\,ds`$,
- pro $`p < 1`$ by součet absolutních hodnot byl nekonečný.

U hladkých funkcí jsou druhé mocniny řádu $`p = 2`$, a proto jsme je mohli vždycky zahodit. U
Brownova pohybu mají $`p = 1`$ a zůstanou. (A $`dW`$ s řádem $`\tfrac12`$? Součet $`|dW|`$ je opravdu
nekonečný, to je jen jiný způsob, jak říct, že Brownův pohyb nemá derivaci. Součet $`dW`$ se
znaménky je ale konečný, je to $`W(t)`$, protože kladné a záporné kousky se z velké části vyruší.)

## 12.3 Itôova násobilka

Zbývá zjistit, **čemu** se $`(dW)^2`$ rovná. Je to náhodné číslo, střední hodnotu má $`dt`$. Ukážeme,
že ve výpočtech smíme rovnou psát $`dt`$, jako by náhodné nebylo.

Rozděl interval $`[0, t]`$ na $`n`$ kroků délky $`\Delta t = t/n`$. Každý přírůstek je $`\Delta W = \sqrt{\Delta t}\,Z`$
se standardně normálním $`Z`$, takže $`(\Delta W)^2 = \Delta t\,Z^2`$. O $`Z^2`$ víme:

- $`E[Z^2] = \mathrm{Var}[Z] = 1`$,
- $`\mathrm{Var}[Z^2] = E[Z^4] - (E[Z^2])^2 = 3 - 1 = 2`$. (Že $`E[Z^4] = 3`$, spočítáš ve cvičení 7.)

Součet $`(\Delta W)^2`$ přes všech $`n`$ kroků je součet $`n`$ nezávislých veličin. Podle lekce 10 se
sčítají střední hodnoty i rozptyly:

```math
E\Big[\sum (\Delta W)^2\Big] = n\,\Delta t = t,
\qquad
\mathrm{Var}\Big[\sum (\Delta W)^2\Big] = n \cdot 2\,(\Delta t)^2 = 2\,t\,\Delta t.
```

Střední hodnota je přesně délka intervalu a rozptyl se zjemňováním kroku **mizí**. Směrodatná
odchylka je $`t\sqrt{2/n}`$: se $`4`$ kroky asi $`0\text{,}71\,t`$, s $`4096`$ kroky jen $`0\text{,}022\,t`$. Je to zákon
velkých čísel z lekce 10: průměr mnoha nezávislých $`Z^2`$ se blíží jedné. S nekonečně mnoha kroky
přestane být součet náhodný:

```math
\int_0^t (dW)^2 = t = \int_0^t dt.
```

**A co vážený součet?** V Itôově lemmatu (oddíl 12.4) se nebude sčítat samotné $`(dW)^2`$, ale
$`(dW)^2`$ násobené nějakou funkcí, třeba $`f''(W)`$. Platí i tam, že smíme psát $`dt`$? Podívej se
na rozdíl, kterého se tím dopustíme:

```math
\sum_k g_k\,\big((\Delta W_k)^2 - \Delta t\big),
```

kde $`g_k`$ je váha na **začátku** $`k`$-tého kroku. Závorka má průměr nula a rozptyl $`2\,(\Delta t)^2`$
a nový přírůstek $`\Delta W_k`$ nezávisí na ničem, co se stalo před ním, tedy ani na $`g_k`$. Každý
člen součtu má proto průměr nula a rozptyl $`2\,E[g_k^2]\,(\Delta t)^2`$. Smíšený součin dvou různých
členů má průměr nula, protože pozdější závorka má průměr nula a na všem dřívějším nezávisí (stejný
trik jako u věty o rozptylu součtu v lekci 10). Rozptyly se tedy sčítají a celkem dají $`n`$ kousků
velikosti řádu $`(\Delta t)^2`$, tedy řádu $`t\,\Delta t`$. Se zjemňováním kroku rozptyl mizí a s ním i celý
rozdíl. Vážený součet $`(\Delta W)^2`$ se tak blíží váženému součtu $`\Delta t`$, tedy integrálu
$`\int_0^t g\,ds`$.

Kdekoli se tedy $`(dW)^2`$ nakonec sčítá, i s vahou, chová se přesně jako $`dt`$. Jednotlivý čtverec
kolísá, ale v součtu se kolísání vyruší. Zapisujeme to krátce:

> **Pravidlo (Itôova násobilka).** Při počítání s diferenciály platí
>
> ```math
> (dt)^2 = 0, \qquad dt\,dW = 0, \qquad (dW)^2 = dt.
> ```
>
> První dvě rovnosti jsou staré dobré zahazování vyšších řádů ($`\tfrac32`$ a $`2`$). Třetí je
> nová: čtverec přírůstku Brownova pohybu je infinitezimál prvního řádu a rovná se $`dt`$.

Součtu $`\sum (\Delta W)^2`$ se odborně říká **kvadratická variace**. Hladké funkce ji mají nulovou
(součet $`(dx)^2`$ je řádu $`dt`$), Brownův pohyb ji má rovnou uplynulému času.

**Příklad: $`d(W^2)`$.** Jak se mění druhá mocnina Brownova pohybu? Roznásobíme bez zahazování:

```math
d(W^2) = (W + dW)^2 - W^2 = 2W\,dW + (dW)^2 = 2W\,dW + dt.
```

Obyčejný kalkulus by řekl $`d(x^2) = 2x\,dx`$ a člen $`dt`$ navíc by mu chyběl. Je opravdu potřeba?
Sečti obě strany od $`0`$ do $`t`$. Levá strana se „rozloží a znovu složí“ na $`W(t)^2 - W(0)^2 = W(t)^2`$:

```math
W(t)^2 = 2\int_0^t W\,dW + t.
```

Střední hodnota levé strany je $`E[W(t)^2] = \mathrm{Var}[W(t)] = t`$. Integrál vpravo má střední
hodnotu nulovou: každý kousek $`W\,dW`$ je hodnota $`W`$ na začátku kroku krát přírůstek, který
na ní nezávisí a má průměr nula. Obě strany tedy mají průměr $`t`$, a sedí to **jen díky členu
$`dt`$**. Bez něj by vpravo vyšla nula, a druhá mocnina by měla průměr nula, což je nesmysl.

Mimochodem, rovnost $`W_{k+1}^2 - W_k^2 = 2W_k\,\Delta W_k + (\Delta W_k)^2`$ platí pro každý krok
přesně, je to jen roznásobení závorky. Součet přes všechny kroky dá $`W(t)^2 = 2\sum W_k\,\Delta W_k + \sum (\Delta W_k)^2`$
bez jakékoli chyby. Itôovo „kouzlo“ je jen v tom, že druhý součet nezmizí, ale blíží se $`t`$.

## 12.4 Itôovo lemma

Teď už jen poskládáme dohromady, co víme. Ať se $`X`$ řídí stochastickou rovnicí

```math
dX = a\,dt + b\,dW,
```

kde drift $`a`$ a síla náhody $`b`$ smějí záviset na $`X`$ i na čase. Podle Taylorova rozvoje je

```math
df(X) = f'(X)\,dX + \tfrac12 f''(X)\,(dX)^2.
```

(Třetí a vyšší mocniny $`dX`$ jsou řádu aspoň $`\tfrac32`$, ty zahodíme.) Čtverec $`dX`$ spočítáme
Itôovou násobilkou:

```math
(dX)^2 = a^2\,(dt)^2 + 2ab\,dt\,dW + b^2\,(dW)^2 = b^2\,dt.
```

> **Věta (Itôovo lemma).** Je-li $`dX = a\,dt + b\,dW`$ a $`f`$ hladká funkce, pak
>
> ```math
> df(X) = f'(X)\,dX + \tfrac12 f''(X)\,b^2\,dt
> = \Big(a\,f'(X) + \tfrac12 b^2 f''(X)\Big)\,dt + b\,f'(X)\,dW.
> ```
>
> Pro funkci času a $`X`$ přibude parciální derivace podle času:
>
> ```math
> df(t, X) = \left(\frac{\partial f}{\partial t} + a\,\frac{\partial f}{\partial x} + \frac12\,b^2\,\frac{\partial^2 f}{\partial x^2}\right) dt + b\,\frac{\partial f}{\partial x}\,dW.
> ```

Porovnej druhý vzorec s úplným diferenciálem z oddílu 9.2,
$`df = \frac{\partial f}{\partial t}\,dt + \frac{\partial f}{\partial x}\,dx`$. Itôovo lemma je úplný diferenciál
**plus jeden člen navíc**: $`\tfrac12 b^2\,\frac{\partial^2 f}{\partial x^2}\,dt`$. (Ostatní členy druhého řádu,
$`(dt)^2`$ a $`dt\,dX`$, jsou řádu $`\tfrac32`$ a víc a zmizí.) Je to přesně „posun průměru kolísáním“
z oddílu 12.2: druhá derivace krát rozptyl změny za okamžik, který je $`b^2\,dt`$.

V tom členu navíc je druhá derivace podle $`x`$, stejně jako v rovnici vedení tepla. To není
náhoda. V lekci 14 bude $`f`$ cena opce, $`X`$ cena akcie, a právě tenhle člen udělá z rovnice pro
cenu opce příbuznou rovnice vedení tepla.

**Kontrola.** Pro $`X = W`$ je $`a = 0`$, $`b = 1`$, a pro $`f = x^2`$ dává lemma
$`d(W^2) = \tfrac12 \cdot 2\,dt + 2W\,dW`$. Přesně jako v příkladu výše.

**Historická poznámka.** Kijoši Itô (1915–2008, v angličtině Kiyosi Itô) vystudoval matematiku
v Tokiu a v letech 1939–1943 pracoval jako úředník na japonském statistickém úřadě. Tam, uprostřed války a skoro bez spojení
se zbytkem světa, vybudoval počet s Brownovým pohybem. První práci publikoval v roce 1942 japonsky
v málo známém univerzitním časopise, stochastický integrál v roce 1944 a vzorec, kterému dnes
říkáme Itôovo lemma, v roce 1951. Dlouho si ho všímali jen specialisté na pravděpodobnost. Když
v roce 2006 dostal jako vůbec první laureát Gaussovu cenu za matematiku s dopadem mimo matematiku,
bylo mu devadesát let a do Madridu už necestoval. Cenu za něj od španělského krále převzala
jeho dcera.

Stejný vzorec měl ale už v roce 1940 v rukou Wolfgang Doeblin, syn německého spisovatele Alfreda
Döblina, jehož rodina utekla před nacisty do Francie. (Doeblin si mimochodem v letech 1936–1938
dopisoval o náhodných procesech s brněnským matematikem Bohuslavem Hostinským.) Jako francouzský
voják poslal v únoru 1940 z fronty Francouzské akademii věd zapečetěnou obálku s rukopisem
o náhodném pohybu. V červnu 1940, když jeho jednotku obklíčili Němci, si dvacetipětiletý vzal
život. Obálka zůstala zapečetěná šedesát let. Otevřeli ji v roce 2000 a našli v ní verzi
Itôova vzorce. Proto se mu někdy říká **Itôova–Doeblinova věta**.

## 12.5 Geometrický Brownův pohyb: přesnější model akcie

V oddílu 11.5 jsme brali změnu ceny akcie v procentech jako $`\mu t + \sigma W(t)`$. Mělo to dvě
vady. Procenta se ve skutečnosti **nesčítají**, ale skládají: $`+10\,\%`$ a pak zase $`+10\,\%`$ je
$`1\text{,}1 \cdot 1\text{,}1 = 1\text{,}21`$, tedy $`+21\,\%`$, ne $`+20\,\%`$. Jako u složeného úročení v lekci 3.
A cena podle toho modelu mohla klesnout pod nulu, což skutečná akcie neumí.

Lepší je předpokládat, že stálé chování má **relativní změna** ceny za okamžik, které se ve
financích říká **výnos**: akcie za 1000 Kč se během dne hne o desítky korun, akcie za 10 Kč
o desítky haléřů, ale v procentech jsou ty pohyby podobné. Výnos za okamžik $`dt`$ má předvídatelnou
část $`\mu\,dt`$ a náhodnou část $`\sigma\,dW`$:

```math
\frac{dS}{S} = \mu\,dt + \sigma\,dW,
\qquad\text{tedy}\qquad
dS = \mu S\,dt + \sigma S\,dW.
```

Tohle je **geometrický Brownův pohyb**. Bez náhody ($`\sigma = 0`$) je to rovnice $`dS/dt = \mu S`$ z lekce 3
s řešením $`S_0\,e^{\mu t}`$: spojité úročení sazbou $`\mu`$.

**Pokus o řešení.** Co takhle k exponentu prostě přidat náhodu, $`S = S_0\,e^{\mu t + \sigma W}`$? Ověříme
Itôovým lemmatem. Je to $`f(X) = S_0\,e^X`$ pro $`X = \mu t + \sigma W`$, tedy $`a = \mu`$, $`b = \sigma`$.
Exponenciála je sama sobě derivací, $`f' = f'' = f = S`$:

```math
dS = \Big(\mu S + \tfrac12 \sigma^2 S\Big)\,dt + \sigma S\,dW.
```

Drift vyšel o $`\tfrac12\sigma^2`$ **větší**, než chceme. Kolísání exponenciálu v průměru nafukuje
(exponenciála je prohnutá jako dolík). Oprava se nabízí sama: odečíst v exponentu $`\tfrac12\sigma^2 t`$.
Pro $`X = (\mu - \tfrac12\sigma^2)\,t + \sigma W`$ dá stejný výpočet drift $`(\mu - \tfrac12\sigma^2 + \tfrac12\sigma^2)\,S = \mu S`$.

> **Věta (geometrický Brownův pohyb).** Řešení rovnice $`dS = \mu S\,dt + \sigma S\,dW`$
> s počáteční hodnotou $`S(0) = S_0`$ je
>
> ```math
> S(t) = S_0\,\exp\!\Big(\big(\mu - \tfrac12\sigma^2\big)\,t + \sigma\,W(t)\Big).
> ```

**Jiná cesta: přes logaritmus.** V lekci 3 jsme rovnici $`dS/S = \mu\,dt`$ řešili separací:
$`d(\ln S) = dS/S`$, takže $`\ln S`$ roste rychlostí $`\mu`$. Zkusme totéž tady, ale poctivě
s Itôovým lemmatem. Pro $`f = \ln`$ je $`f' = 1/S`$, $`f'' = -1/S^2`$ a $`(dS)^2 = \sigma^2 S^2\,dt`$:

```math
d(\ln S) = \frac{dS}{S} - \frac12\,\frac{(dS)^2}{S^2} = \mu\,dt + \sigma\,dW - \tfrac12\sigma^2\,dt.
```

Logaritmus ceny je tedy Brownův pohyb s driftem $`\mu - \tfrac12\sigma^2`$ a volatilitou $`\sigma`$, přesně
model z lekce 11, jen pro **logaritmus** ceny. Sečtením od $`0`$ do $`t`$:
$`\ln S(t) - \ln S_0 = (\mu - \tfrac12\sigma^2)\,t + \sigma\,W(t)`$. Stejný výsledek.

**Odkud se bere $`-\sigma^2/2`$.** Pokus z každodenního života: akcie jeden den stoupne o $`10\,\%`$
a druhý den klesne o $`10\,\%`$. Je zpátky? Ne: $`1\text{,}1 \cdot 0\text{,}9 = 0\text{,}99`$, ztratila procento. Obecně
$`(1 + r)(1 - r) = 1 - r^2`$. Stejně velký pohyb nahoru a dolů v procentech vždycky něco sebere,
a to úměrně **čtverci** pohybu. Za okamžik $`dt`$ se cena vynásobí $`1 + u`$, kde $`u = \mu\,dt + \sigma\,dW`$,
a logaritmus se podle Taylorova rozvoje ($`\ln(1 + u) = u - \tfrac12 u^2`$) změní o

```math
\ln(1 + u) = \mu\,dt + \sigma\,dW - \tfrac12\sigma^2\,(dW)^2 = \big(\mu - \tfrac12\sigma^2\big)\,dt + \sigma\,dW.
```

Členu $`-\tfrac12\sigma^2`$ se ve financích říká **ztráta kolísáním** (anglicky *volatility drag*).

**Medián a střední hodnota.** $`\ln S(t)`$ má normální rozdělení se střední hodnotou
$`\ln S_0 + (\mu - \tfrac12\sigma^2)\,t`$ a směrodatnou odchylkou $`\sigma\sqrt{t}`$. Polovina cest proto skončí pod
hodnotou a polovina nad hodnotou

```math
\text{medián} = S_0\,e^{(\mu - \sigma^2/2)\,t}.
```

Tak roste **typická** cesta. Jak roste **průměr** všech cest? Vezmi střední hodnotu obou stran
rovnice: $`E[dS] = \mu\,E[S]\,dt + \sigma\,E[S\,dW]`$. Přírůstek $`dW`$ nezávisí na dosavadní ceně $`S`$
a má průměr nula, takže poslední člen zmizí. Pro $`m(t) = E[S(t)]`$ zbude $`dm/dt = \mu\,m`$, a tedy

```math
E[S(t)] = S_0\,e^{\mu t}.
```

Průměr roste tempem $`\mu`$, typická cesta jen tempem $`\mu - \tfrac12\sigma^2`$. Průměr táhnou nahoru
vzácné cesty, které vyletěly hodně vysoko. Rozdělení ceny je nesouměrné, s dlouhým ocasem
doprava.

**Rozdělení ceny.** Logaritmus ceny je normální, ceně samotné se proto říká, že má
**logaritmicko-normální rozdělení**. Jeho hustotu dostaneme z hustoty logaritmu: cena padne do
$`[s, s + ds]`$, právě když logaritmus padne do $`[\ln s, \ln s + ds/s]`$, protože $`d(\ln s) = ds/s`$.
Proto je hustota ceny hustota logaritmu dělená $`s`$:

```math
p(s) = \frac{1}{s\,\sigma\sqrt{2\pi t}}\;\exp\!\left(-\frac{\big(\ln(s/S_0) - (\mu - \tfrac12\sigma^2)\,t\big)^2}{2\sigma^2 t}\right).
```

Je to přirozené i z pohledu lekce 10. Roční změna ceny je **součin** mnoha denních činitelů
$`(1 + r_1)(1 + r_2)\cdots`$. Logaritmus součinu je součet logaritmů, a součet mnoha nezávislých
náhod má podle centrální limitní věty normální rozdělení.

**Příklad: akcie.** Stejná akcie jako v lekci 11: $`S_0 = 100`$, $`\mu = 8\,\%`$, $`\sigma = 20\,\%`$ ročně. Typická
cesta roste tempem $`0\text{,}08 - 0\text{,}02 = 6\,\%`$.

- **Za rok:** medián $`100\,e^{0\text{,}06} = 106\text{,}18`$, průměr $`100\,e^{0\text{,}08} = 108\text{,}33`$. Ztráta nastane,
  když $`\ln S(1) < \ln 100`$, tedy $`0\text{,}06 + 0\text{,}2\,W(1) < 0`$, a to má pravděpodobnost
  $`\Phi(-0\text{,}06/0\text{,}2) = \Phi(-0\text{,}3) = 38\text{,}2\,\%`$. Zjednodušený model z lekce 11 dával $`34\text{,}5\,\%`$.
- **Za 25 let:** medián $`100\,e^{1\text{,}5} = 448\text{,}17`$, průměr $`100\,e^{2} = 738\text{,}91`$, pravděpodobnost
  ztráty $`\Phi(-1\text{,}5/1) = 6\text{,}7\,\%`$ (lekce 11 slibovala $`2\text{,}3\,\%`$).

Rozdíl proti lekci 11 dělá právě $`-\tfrac12\sigma^2`$: typická cesta neroste o $`8\,\%`$, ale o $`6\,\%`$ ročně.

**Historická poznámka.** Bachelierův model z roku 1900 byl aritmetický, jako náš model z lekce 11,
a cena v něm mohla klesnout pod nulu. Americký fyzik Maury Osborne v roce 1959 ukázal, že jako
Brownův pohyb se chovají spíš **logaritmy** cen. Ekonom Paul Samuelson, který pomohl
Bachelierovu práci znovu objevit, pak v roce 1965 navrhl geometrický Brownův pohyb jako model
ceny akcie. Tenhle model použili v roce 1973 Fischer Black, Myron Scholes a Robert Merton,
a k jejich vzorci se dostaneme v lekci 14.

## 12.6 Numerické řešení: Eulerova–Maruyamova metoda

Geometrický Brownův pohyb jsme vyřešili vzorcem. Většina stochastických rovnic ale vzorec nemá,
stejně jako většina obyčejných. Pomůže stará známá Eulerova metoda z lekce 2: krok po kroku
přičítat změnu. K obyčejnému kroku $`a\,\Delta t`$ přidáme náhodný kousek $`b\,\Delta W`$, kde
$`\Delta W = \sqrt{\Delta t}\,Z`$ je nový náhodný přírůstek Brownova pohybu:

> **Eulerova–Maruyamova metoda.** Pro $`dX = a(X)\,dt + b(X)\,dW`$ s krokem $`\Delta t`$:
>
> ```math
> X_{k+1} = X_k + a(X_k)\,\Delta t + b(X_k)\,\Delta W_k,
> \qquad \Delta W_k = \sqrt{\Delta t}\;Z_k,
> ```
>
> kde $`Z_k`$ jsou nezávislá standardně normální čísla. Drift i síla náhody se berou
> na **začátku** kroku.

Proč na začátku? Protože jen tak je přírůstek $`\Delta W_k`$ nezávislý na tom, čím ho násobíme. Stejný
předpoklad jsme použili u $`\int W\,dW`$ i u střední hodnoty $`E[S\,dW] = 0`$. Itôův počet je počet,
ve kterém se „rozhoduje před hodem mincí“, jako investor, který musí nakoupit dřív, než se cena
pohne.

Pro akcii je krok $`S_{k+1} = S_k + \mu S_k\,\Delta t + \sigma S_k\,\Delta W_k = S_k\,(1 + \mu\,\Delta t + \sigma\,\Delta W_k)`$.
Metoda o žádném $`-\sigma^2/2`$ neví. Najde ho ale sama! Po $`n`$ krocích je cena součin
$`S_0 \prod (1 + \mu\,\Delta t + \sigma\,\Delta W_k)`$ a její logaritmus podle Taylorova rozvoje logaritmu

```math
\ln\frac{S_n}{S_0} \approx \sum \Big(\mu\,\Delta t + \sigma\,\Delta W_k - \tfrac12\sigma^2(\Delta W_k)^2\Big)
= \mu T + \sigma\,W(T) - \tfrac12\sigma^2 \sum (\Delta W_k)^2.
```

A protože $`\sum (\Delta W_k)^2 \to T`$, vyjde se zjemňováním kroku přesně $`(\mu - \tfrac12\sigma^2)\,T + \sigma\,W(T)`$.
Experiment „součet $`(\Delta W)^2`$ jde k $`t`$“ z oddílu 12.3 je tedy přesně to, co z poctivého
skládání malých kroků vyrobí Itôovu opravu.

**Jak je metoda přesná?** Chybu měříme tak, že metodu i přesné řešení pustíme po **téže** cestě
Brownova pohybu (stejné $`\Delta W`$) a porovnáme konce. Chyba je náhodná, proto ji zprůměrujeme přes
mnoho cest. V lekci 8 měla Eulerova metoda řád $`1`$: desetkrát kratší krok, desetkrát menší chyba.
Eulerova–Maruyamova metoda má řád jen $`\tfrac12`$: chyba klesá jako $`\sqrt{\Delta t}`$, takže stokrát
kratší krok ji zmenší jen desetkrát. Důvod je zase $`(dW)^2`$. Metoda v každém kroku zanedbá kousek
velikosti zhruba $`\tfrac12\sigma^2 S\,\big((\Delta W)^2 - \Delta t\big)`$. Ten je řádu $`\Delta t`$, ale náhodný s průměrem
nula, takže se $`n`$ takových chyb sčítá jako náhodná procházka: celkem $`\sqrt{n}\,\Delta t = \sqrt{T\,\Delta t}`$.

**Historická poznámka.** Metodu popsal v roce 1955 japonský matematik Gisiro Maruyama, který stavěl
na Itôových pracích, v článku o stochastických rovnicích. Dnes je to nejjednodušší a pořád nejpoužívanější
způsob, jak stochastické rovnice simulovat.

## Vyzkoušej v programu

V programu vyber lekci **12. Itôovo lemma**. Nahoře přepínáš mezi režimy *Cesty akcie*,
*Součet (ΔW)²* a *Euler–Maruyama*.

**1. Cesty akcie za rok.** Je nastaveno $`S_0 = 100`$, drift $`8\,\%`$, volatilita $`20\,\%`$ a doba $`T = 1`$ rok.
Program spočítá $`10\,000`$ cest přesného řešení po $`250`$ krocích (jeden krok na obchodní den).

![Cesty akcie s μ = 8 % a σ = 20 % za rok](img/l12-cesty.png)

Barevné čáry jsou prvních třicet cest. Plná černá čára je medián $`S_0\,e^{(\mu - \sigma^2/2)t}`$, čárkovaná
střední hodnota $`S_0\,e^{\mu t}`$. Mezi červenými čárkovanými čarami skončí $`95\,\%`$ cest. Vpravo je
otočený histogram ceny na konci a logaritmicko-normální hustota. Za rok se medián a průměr skoro
neliší ($`106\text{,}18`$ a $`108\text{,}33`$), simulace dala $`106\text{,}13`$ a $`108\text{,}53`$. Se ztrátou skončilo
$`38\text{,}5\,\%`$ cest (teorie $`38\text{,}2\,\%`$). Histogram je jen mírně nesouměrný, horní okraj pásu je od
mediánu dál než dolní.

**2. Za 25 let.** Posuň dobu na $`25`$ let.

![Cesty akcie za 25 let](img/l12-cesty-25.png)

Teď se čáry rozešly: medián $`448\text{,}17`$ (simulace $`447\text{,}13`$), průměr $`738\text{,}91`$ (simulace $`757\text{,}17`$).
Histogram má dlouhý ocas nahoru a hrb dole. Několik cest vyletělo nad $`2000`$ a ty táhnou průměr
vzhůru, zatímco typická cesta skončila kolem $`450`$. Ztrátu má po 25 letech $`6\text{,}8\,\%`$ cest
(teorie $`6\text{,}7\,\%`$). Všimni si taky, že simulovaný průměr kolísá víc než medián: závisí na pár
vzácných obrech.

**3. Hodně kolísavá akcie.** Nastav volatilitu $`50\,\%`$ a dobu $`10`$ let.

![Volatilita 50 % za 10 let](img/l12-cesty-volatilni.png)

Teď je $`\mu - \tfrac12\sigma^2 = 0\text{,}08 - 0\text{,}125 = -4\text{,}5\,\%`$. Plná čára mediánu **klesá** na $`63\text{,}76`$
(simulace $`63\text{,}53`$), zatímco čárkovaná čára průměru stoupá na $`222\text{,}55`$ (simulace $`237\text{,}34`$).
Se ztrátou skončilo $`60\text{,}8\,\%`$ cest (teorie $`61\text{,}2\,\%`$). Průměrná akcie vydělává,
typická prodělává. Pár cest vyletělo nad tisíc, většina se plíží u dna.

**4. Součet $`(\Delta W)^2`$ se čtyřmi kroky.** Přepni na *Součet (ΔW)²*. Interval má délku $`t = 1`$
a je rozdělený na $`4`$ kroky.

![Součet (ΔW)² se 4 kroky](img/l12-kvadraticka-4.png)

Vlevo je průběžný součet $`(\Delta W)^2`$ pro tři cesty Brownova pohybu a černá čárkovaná úhlopříčka,
uplynulý čas. Se čtyřmi kroky jsou součty hrubé lomené čáry daleko od úhlopříčky. Vpravo je
konečný součet pro osm cest a všechny počty kroků od $`1`$ do $`65\,536`$, modrá tečka je první cesta
se $`4`$ kroky: $`1\text{,}397`$, zatímco teorie říká $`1 \pm 0\text{,}71`$.

**5. Se 4096 kroky.** Posuň počet kroků na $`4096`$.

![Součet (ΔW)² s 4096 kroky](img/l12-kvadraticka-4096.png)

Průběžné součty se přimkly k úhlopříčce a konečný součet první cesty je $`1\text{,}021`$, teorie
$`1 \pm 0\text{,}022`$. Vpravo se všech osm cest stahuje k jedničce uvnitř červeného trychtýře
$`t \pm 2t\sqrt{2/n}`$. V tabulce porovnej tři součty: $`\sum |\Delta W| = 51\text{,}64`$ (teorie
$`51\text{,}06`$) roste se zjemňováním nade všechny meze, $`\sum (\Delta W)^2`$ zůstává u jedničky
a $`\sum |\Delta W|^3 = 0\text{,}0256`$ (teorie $`0\text{,}0249`$) mizí. Řády $`\tfrac12`$, $`1`$ a $`\tfrac32`$
z oddílu 12.2 v praxi. Vyzkoušej i jinou délku intervalu: součet se pokaždé blíží $`t`$.

**6. Euler–Maruyama s osmi kroky.** Přepni na *Euler–Maruyama* a nastav volatilitu $`50\,\%`$
(velká volatilita ukáže rozdíly zřetelně). Počet kroků je $`8`$.

![Euler–Maruyama s 8 kroky](img/l12-euler-8.png)

Modrá čára je přesné řešení po jedné cestě Brownova pohybu se $`4096`$ kroky, oranžová lomená čára
Eulerova–Maruyamova metoda s $`8`$ kroky po **téže** cestě (každý její přírůstek je součet $`512`$
jemných). Fialová čára je „řešení“ $`S_0\,e^{\mu t + \sigma W}`$ bez Itôovy opravy. V čase $`1`$ je přesně
$`71\text{,}41`$, metoda dala $`75\text{,}54`$ a řešení bez opravy $`80\text{,}92`$. Vpravo je průměrná chyba v čase
$`1`$ přes $`1000`$ cest (obě osy logaritmicky): s $`8`$ kroky $`5\text{,}11`$.

**7. Euler–Maruyama s 512 kroky.** Posuň počet kroků na $`512`$.

![Euler–Maruyama s 512 kroky](img/l12-euler-512.png)

Oranžová čára skoro splývá s modrou, metoda dala $`71\text{,}64`$. Průměrná chyba klesla na $`0\text{,}673`$:
při $`64`$-krát jemnějším kroku jen asi $`7\text{,}6`$-krát, blízko $`\sqrt{64} = 8`$. Oranžové body vpravo leží
na přímce rovnoběžné s šedou přímkou se sklonem $`-\tfrac12`$: řád $`\tfrac12`$. Fialová čárkovaná
čára vpravo, průměrná chyba „řešení“ bez opravy, stojí na $`14\text{,}33`$ a s jemnějším krokem se nezlepší, protože to není
nepřesné řešení, ale řešení jiné rovnice.

## Kontrolní otázky

**1.** Odkud se v Taylorově rozvoji $`f(x + dx) = f(x) + f'(x)\,dx + \tfrac12 f''(x)\,(dx)^2`$ bere $`\tfrac12`$?

<details><summary>Řešení</summary>

Během kroku se sklon mění rovnoměrně z $`f'(x)`$ na $`f'(x) + f''(x)\,dx`$. Přírůstek funkce je průměrný
sklon krát $`dx`$ a průměr je uprostřed: $`f'(x) + \tfrac12 f''(x)\,dx`$. Geometricky je to plocha
lichoběžníku pod grafem sklonu.

</details>

**2.** Seřaď podle řádu (velikosti): $`dt`$, $`dW`$, $`(dW)^2`$, $`dt\,dW`$, $`(dt)^2`$, $`(dW)^3`$. Které smíme
při počítání zahodit?

<details><summary>Řešení</summary>

$`dW`$ má řád $`\tfrac12`$; $`dt`$ a $`(dW)^2`$ řád $`1`$; $`dt\,dW`$ a $`(dW)^3`$ řád $`\tfrac32`$; $`(dt)^2`$ řád $`2`$.
Zahodit smíme to, co má řád větší než $`1`$: $`dt\,dW`$, $`(dW)^3`$ a $`(dt)^2`$. Po sečtení přes interval
z nich nic nezbude.

</details>

**3.** Každý čtverec $`(\Delta W)^2`$ je náhodný. Proč smíme psát $`(dW)^2 = dt`$, jako by náhodný nebyl?

<details><summary>Řešení</summary>

Diferenciály se nakonec vždycky sčítají přes mnoho (nekonečně mnoho) kroků. Součet $`(\Delta W)^2`$
přes interval délky $`t`$ má střední hodnotu $`t`$ a rozptyl $`2t\,\Delta t`$, který se zjemňováním mizí.
Kolísání jednotlivých čtverců se v součtu vyruší (zákon velkých čísel), takže se v součtu chovají
přesně jako $`dt`$.

</details>

**4.** Čím se liší Itôovo lemma od obyčejného řetízkového pravidla $`df = f'(x)\,dx`$?

<details><summary>Řešení</summary>

Má navíc člen $`\tfrac12 f''(X)\,(dX)^2 = \tfrac12 b^2 f''(X)\,dt`$. Ten pochází z druhého řádu Taylorova
rozvoje, který u hladkých funkcí zahazujeme, ale u Brownova pohybu je $`(dW)^2 = dt`$ prvního řádu.

</details>

**5.** Spočítej $`d(W^3)`$.

<details><summary>Řešení</summary>

Pro $`f = x^3`$ je $`f' = 3x^2`$, $`f'' = 6x`$, a pro $`X = W`$ je $`b = 1`$:

$`\displaystyle d(W^3) = 3W^2\,dW + \tfrac12 \cdot 6W\,dt = 3W^2\,dW + 3W\,dt.`$

Stejně to vyjde roznásobením $`(W + dW)^3 - W^3 = 3W^2\,dW + 3W\,(dW)^2 + (dW)^3`$, kde $`(dW)^2 = dt`$
a $`(dW)^3`$ zahodíme.

</details>

**6.** Akcie má drift $`\mu = 10\,\%`$ a volatilitu $`\sigma = 30\,\%`$ ročně. Jakým tempem roste její medián?
A průměr?

<details><summary>Řešení</summary>

Medián tempem $`\mu - \tfrac12\sigma^2 = 0\text{,}10 - 0\text{,}045 = 5\text{,}5\,\%`$ ročně, průměr tempem $`\mu = 10\,\%`$.

</details>

**7.** Proč je u geometrického Brownova pohybu střední hodnota ceny vyšší než medián?

<details><summary>Řešení</summary>

Rozdělení ceny je nesouměrné. Cena nemůže klesnout pod nulu, ale nahoru může vyletět libovolně
vysoko. Několik vzácných cest, které skončí hodně vysoko, zvedne průměr, kdežto medián (hodnota,
pod kterou skončí polovina cest) si jich nevšimne.

</details>

**8.** Kolikrát se zmenší průměrná chyba Eulerovy–Maruyamovy metody, když zdvojnásobíš počet kroků?

<details><summary>Řešení</summary>

Metoda má řád $`\tfrac12`$, chyba je úměrná $`\sqrt{\Delta t}`$. Poloviční krok zmenší chybu
$`\sqrt{2} \approx 1\text{,}41`$-krát, tedy asi o $`29\,\%`$. Na desetkrát menší chybu je potřeba stokrát víc kroků.

</details>

## Cvičení

**1. Odmocnina bez kalkulačky.** Odhadni $`\sqrt{4\text{,}1}`$ Taylorovým rozvojem kolem $`x = 4`$, napřed jen
do prvního řádu (tečnou), pak do druhého. Porovnej se skutečnou hodnotou $`2\text{,}0248457`$.

<details><summary>Řešení</summary>

Pro $`f(x) = \sqrt{x} = x^{1/2}`$ je

$`\displaystyle f'(x) = \frac{1}{2\sqrt{x}}, \qquad f''(x) = -\frac{1}{4\,x^{3/2}}.`$

V bodě $`4`$: $`f = 2`$, $`f' = \tfrac14`$, $`f'' = -\tfrac{1}{4 \cdot 8} = -\tfrac{1}{32}`$. S krokem $`\Delta x = 0\text{,}1`$:

$`\displaystyle \text{1. řád: } 2 + \tfrac14 \cdot 0\text{,}1 = 2\text{,}025,`$

$`\displaystyle \text{2. řád: } 2\text{,}025 - \tfrac12 \cdot \tfrac{1}{32} \cdot 0\text{,}01 = 2\text{,}025 - 0\text{,}00015625 = 2\text{,}02484375.`$

Tečna se spletla o $`0\text{,}000154`$, rozvoj do druhého řádu jen o $`0\text{,}0000019`$, osmdesátkrát méně.
Druhá derivace je záporná (odmocnina je kopec), proto tečna přestřelí a oprava ubírá.

</details>

**2. Průměr exponenciály.** Pomocí Itôova lemmatu spočítej $`d(e^{W})`$ a z toho střední hodnotu
$`E[e^{W(t)}]`$. Porovnej s $`e^{E[W(t)]}`$.

<details><summary>Řešení</summary>

Pro $`f = e^x`$ je $`f' = f'' = e^x`$, a pro $`X = W`$ je $`a = 0`$, $`b = 1`$:

$`\displaystyle d(e^W) = e^W\,dW + \tfrac12\,e^W\,dt.`$

Střední hodnota: $`E[e^W\,dW] = 0`$ (přírůstek nezávisí na dosavadní hodnotě a má průměr nula).
Pro $`m(t) = E[e^{W(t)}]`$ tedy platí $`dm = \tfrac12\,m\,dt`$ s $`m(0) = 1`$, a podle lekce 3

$`\displaystyle E\big[e^{W(t)}\big] = e^{t/2}.`$

Kdežto $`e^{E[W(t)]} = e^0 = 1`$. Průměr exponenciály je větší než exponenciála průměru, protože
exponenciála je prohnutá jako dolík. Odtud je taky $`E[S(t)] = S_0\,e^{(\mu - \sigma^2/2)t}\,E[e^{\sigma W(t)}] = S_0\,e^{(\mu - \sigma^2/2)t}\,e^{\sigma^2 t/2} = S_0\,e^{\mu t}`$.
(Že $`E[e^{\sigma W(t)}] = e^{\sigma^2 t/2}`$, ukáže stejný výpočet pro $`f = e^{\sigma x}`$.)

</details>

**3. Nahoru a dolů.** Investice v každém období střídavě vzroste o $`10\,\%`$ a klesne o $`10\,\%`$. Kolik
z ní zbude po $`100`$ obdobích ($`50`$ dvojicích)? Porovnej s odhadem přes ztrátu kolísáním
$`e^{-\frac12\sigma^2 n}`$, kde $`\sigma^2 = 0\text{,}01`$ je čtverec pohybu za jedno období a $`n = 100`$.

<details><summary>Řešení</summary>

Každá dvojice vynásobí investici $`1\text{,}1 \cdot 0\text{,}9 = 0\text{,}99`$. Po $`50`$ dvojicích:

$`\displaystyle 0\text{,}99^{50} \approx 0\text{,}605.`$

Investice ztratila skoro $`40\,\%`$, přestože průměrný pohyb byl nula. Odhad:
$`e^{-\frac12 \cdot 0\text{,}01 \cdot 100} = e^{-0\text{,}5} \approx 0\text{,}607`$. Skoro přesně. Ztráta kolísáním
$`\tfrac12\sigma^2`$ za období není výmysl spojitého modelu, je to obyčejná aritmetika procent.

</details>

**4. Odmocnina z ceny.** Cena se řídí rovnicí $`dS = \mu S\,dt + \sigma S\,dW`$. Ukaž Itôovým lemmatem, že
$`Y = \sqrt{S}`$ je zase geometrický Brownův pohyb, a najdi jeho drift a volatilitu. Ověř výsledek
na přesném řešení.

<details><summary>Řešení</summary>

Pro $`f(s) = \sqrt{s}`$ je $`f' = \frac{1}{2\sqrt{s}}`$ a $`f'' = -\frac{1}{4\,s^{3/2}}`$. Tady $`a = \mu S`$ a $`b = \sigma S`$:

$`\displaystyle dY = \left(\mu S \cdot \frac{1}{2\sqrt{S}} - \frac12\,\sigma^2 S^2 \cdot \frac{1}{4\,S^{3/2}}\right) dt + \sigma S \cdot \frac{1}{2\sqrt{S}}\,dW`$

$`\displaystyle = \left(\frac{\mu}{2} - \frac{\sigma^2}{8}\right) Y\,dt + \frac{\sigma}{2}\,Y\,dW.`$

Je to geometrický Brownův pohyb s driftem $`\mu' = \tfrac12\mu - \tfrac18\sigma^2`$ a volatilitou $`\sigma' = \tfrac12\sigma`$.

Ověření: z přesného řešení je $`\sqrt{S} = \sqrt{S_0}\,\exp\big((\tfrac12\mu - \tfrac14\sigma^2)\,t + \tfrac12\sigma\,W\big)`$.
Geometrický Brownův pohyb s parametry $`\mu'`$, $`\sigma'`$ má v exponentu
$`\mu' - \tfrac12\sigma'^2 = \tfrac12\mu - \tfrac18\sigma^2 - \tfrac18\sigma^2 = \tfrac12\mu - \tfrac14\sigma^2`$. Sedí.

</details>

**5. Kdy medián klesá.** Akcie má drift $`\mu = 8\,\%`$. Od jaké volatility začne medián její ceny
klesat? Ověř v programu.

<details><summary>Řešení</summary>

Medián klesá, když $`\mu - \tfrac12\sigma^2 < 0`$, tedy $`\sigma^2 > 2\mu = 0\text{,}16`$, $`\sigma > 40\,\%`$.

V programu nastav v režimu *Cesty akcie* volatilitu $`40\,\%`$: plná čára mediánu je vodorovná na
$`100`$ a v tabulce je průměr $`\ln(S(T)/S_0)`$ roven nule. Průměr přitom pořád roste tempem $`8\,\%`$.
S volatilitou $`45\,\%`$ už medián klesá.

</details>

**6. Euler–Maruyama ručně.** Akcie má $`S_0 = 100`$, $`\mu = 8\,\%`$, $`\sigma = 20\,\%`$. Udělej dva kroky
Eulerovy–Maruyamovy metody s $`\Delta t = 0\text{,}25`$ roku, když generátor dal $`Z_1 = 1`$ a $`Z_2 = -0\text{,}5`$.
Porovnej s přesným řešením pro tutéž cestu a s „řešením“ bez Itôovy opravy.

<details><summary>Řešení</summary>

Přírůstky Brownova pohybu jsou $`\Delta W = \sqrt{0\text{,}25}\,Z = 0\text{,}5\,Z`$, tedy $`0\text{,}5`$ a $`-0\text{,}25`$.

$`\displaystyle S_1 = 100 + 100 \cdot 0\text{,}08 \cdot 0\text{,}25 + 100 \cdot 0\text{,}2 \cdot 0\text{,}5 = 100 + 2 + 10 = 112,`$

$`\displaystyle S_2 = 112 + 112 \cdot 0\text{,}02 + 112 \cdot 0\text{,}2 \cdot (-0\text{,}25) = 112 + 2\text{,}24 - 5\text{,}6 = 108\text{,}64.`$

Cesta skončila v $`W(0\text{,}5) = 0\text{,}5 - 0\text{,}25 = 0\text{,}25`$. Přesné řešení:

$`\displaystyle S(0\text{,}5) = 100\,\exp\big(0\text{,}06 \cdot 0\text{,}5 + 0\text{,}2 \cdot 0\text{,}25\big) = 100\,e^{0\text{,}08} \approx 108\text{,}33.`$

Bez opravy by vyšlo $`100\,e^{0\text{,}04 + 0\text{,}05} = 100\,e^{0\text{,}09} \approx 109\text{,}42`$. Dva hrubé kroky se od přesného
řešení liší o $`0\text{,}31`$. Hlavní důvod: metoda si podle oddílu 12.6 „vyrobí“ opravu
$`-\tfrac12\sigma^2 \sum (\Delta W)^2`$, a součet čtverců je tu jen $`0\text{,}25 + 0\text{,}0625 = 0\text{,}3125`$ místo
$`T = 0\text{,}5`$. Se dvěma kroky má součet $`(\Delta W)^2`$ ještě daleko k délce intervalu.

</details>

**7. Čtvrtá mocnina.** V oddílu 12.3 jsme potřebovali, že standardně normální $`Z`$ má $`E[Z^4] = 3`$.

a) Hoď $`n`$ mincemi $`\pm 1`$ a označ součet $`S = X_1 + X_2 + \cdots + X_n`$. Ukaž, že
$`E[S^4] = 3n^2 - 2n`$. (Nápověda: roznásob $`S^4`$ na součet součinů $`X_i X_j X_k X_l`$ a rozmysli si, které
z nich mají nenulovou střední hodnotu.) Proč z toho plyne $`E[Z^4] = 3`$?

b) Spočítej Itôovým lemmatem $`d(W^4)`$ a z toho $`E[W(t)^4]`$. Souhlasí to s částí a)?

<details><summary>Řešení</summary>

a) Roznásobením vznikne $`n^4`$ součinů $`X_i X_j X_k X_l`$ (každý z indexů od $`1`$ do $`n`$). Mince jsou
nezávislé a mají průměr nula. Objeví-li se v součinu některý index **jen jednou**, je průměr součinu
nula: ten činitel je nezávislý na ostatních, průměr součinu je součin průměrů (jako u věty o rozptylu
součtu v lekci 10) a $`E[X_i] = 0`$. Nenulové jsou jen dva druhy:

- všechny čtyři indexy stejné: $`X_i^4 = 1`$, takových součinů je $`n`$,
- dva různé indexy, každý dvakrát: $`X_i^2 X_j^2 = 1`$. Dvojice pozic jdou spárovat třemi způsoby
  (první s druhou, první se třetí, první se čtvrtou) a pro dvojici různých indexů je $`n\,(n - 1)`$
  možností, celkem $`3n\,(n - 1)`$.

Tedy $`E[S^4] = n + 3n\,(n - 1) = 3n^2 - 2n`$. (Ověř si na tabulce ze cvičení 1 lekce 11: pro $`n = 4`$
je $`E[S^4] = (256 + 4 \cdot 16 + 0 + 4 \cdot 16 + 256)/16 = 40 = 3 \cdot 16 - 8`$.)

Podle centrální limitní věty má $`S/\sqrt{n}`$ pro velké $`n`$ skoro standardně normální rozdělení a

$`\displaystyle E\left[\left(\frac{S}{\sqrt n}\right)^4\right] = \frac{3n^2 - 2n}{n^2} = 3 - \frac2n,`$

což se pro velké $`n`$ blíží $`3`$. Proto $`E[Z^4] = 3`$.

b) Pro $`f = x^4`$ je $`f' = 4x^3`$, $`f'' = 12x^2`$, a pro $`X = W`$ je $`a = 0`$, $`b = 1`$:

$`\displaystyle d(W^4) = 4W^3\,dW + \tfrac12 \cdot 12\,W^2\,dt = 4W^3\,dW + 6W^2\,dt.`$

Střední hodnota prvního členu je nula. Pro $`m(t) = E[W(t)^4]`$ tedy $`dm/dt = 6\,E[W(t)^2] = 6t`$
s $`m(0) = 0`$, takže $`m(t) = 3t^2`$. Protože $`W(t) = \sqrt{t}\,Z`$, je $`E[W(t)^4] = t^2\,E[Z^4]`$, a tedy
$`E[Z^4] = 3`$. Souhlasí. Je to ale spíš kontrola, že do sebe všechno zapadá: Itôovo lemma samo stojí
na $`(dW)^2 = dt`$, a k tomu jsme $`E[Z^4] = 3`$ potřebovali. Poctivý výpočet je ten v části a).

</details>

## Shrnutí

- **Taylorův rozvoj do druhého řádu:** $`f(x + dx) = f(x) + f'(x)\,dx + \tfrac12 f''(x)\,(dx)^2`$. Polovina
  pochází z průměrného sklonu na kroku.
- U náhodné změny s průměrem nula se první řád v průměru vyruší, druhý zůstane: kolísání posune
  průměr funkce o $`\tfrac12 f''\cdot\text{rozptyl}`$.
- **$`dW`$ je řádu $`\tfrac12`$, $`(dW)^2`$ řádu $`1`$.** Pravidlo o zanedbávání se tu láme: $`(dW)^2`$ zahodit
  nesmíme. Zahazujeme jen to, co je řádu vyššího než $`1`$.
- **Itôova násobilka:** $`(dt)^2 = 0`$, $`dt\,dW = 0`$, $`(dW)^2 = dt`$. Součet $`(\Delta W)^2`$ přes interval délky $`t`$
  se blíží $`t`$ s odchylkou $`t\sqrt{2/n}`$.
- **Itôovo lemma:** pro $`dX = a\,dt + b\,dW`$ je
  $`df(t, X) = \big(\frac{\partial f}{\partial t} + a\,\frac{\partial f}{\partial x} + \frac12 b^2\,\frac{\partial^2 f}{\partial x^2}\big)\,dt + b\,\frac{\partial f}{\partial x}\,dW`$.
- **Geometrický Brownův pohyb** $`dS = \mu S\,dt + \sigma S\,dW`$ má řešení
  $`S(t) = S_0\,e^{(\mu - \sigma^2/2)t + \sigma W(t)}`$. Cena má logaritmicko-normální rozdělení, medián
  $`S_0\,e^{(\mu - \sigma^2/2)t}`$ a průměr $`S_0\,e^{\mu t}`$.
- **$`-\sigma^2/2`$ je ztráta kolísáním:** $`+r`$ a pak $`-r`$ dá $`1 - r^2`$.
- **Eulerova–Maruyamova metoda:** $`X_{k+1} = X_k + a\,\Delta t + b\,\Delta W_k`$ s $`\Delta W_k = \sqrt{\Delta t}\,Z_k`$, drift
  i síla náhody na začátku kroku. Má řád $`\tfrac12`$.

---

Předchozí lekce: [11. Náhodná procházka a Brownův pohyb](11-brownuv-pohyb.md) ·
Další lekce: [13. Opce](13-opce.md)
