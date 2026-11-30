# Lekce 4: Lineární rovnice 1. řádu a rovnováha

*Proč hrnek čaje nikdy nevychladne pod teplotu pokoje, kam až může vyrůst populace ryb
v rybníce a jak vyřešit rovnici, kterou nejde rozdělit na dvě strany.*

## Úvod

V lekci 3 jsme vyřešili rovnici $`dy/dt = k\,y`$. Její řešení buď roste nade všechny meze, nebo
mizí k nule. Ve skutečném světě se ale spousta věcí neblíží k nule, ani neroste donekonečna:
blíží se k nějaké **rovnováze**. Čaj chladne k teplotě pokoje, ne k nule. Ryby v rybníce se
množí, dokud jim stačí potrava. Lék z kapačky se v krvi ustálí na nějaké hladině.

Dnes uvidíme, že stačí k rovnici z lekce 3 přičíst konstantu a místo nuly se objeví jiná
rovnovážná hodnota. Pak se naučíme o rovnováhách mluvit obecně: které přitahují (jsou
**stabilní**) a které odpuzují (jsou **nestabilní**). Pomůže nám s tím jednoduchý obrázek,
**fázová přímka**. Nakonec splníme slib z lekce 3 a vyřešíme rovnici $`dy/dt = t - y`$, kterou
separací vyřešit nejde. Naučíme se na ni trik zvaný **integrační faktor**.

## 4.1 Teplota a teplo

Než začneme chladit čaj, potřebujeme dva pojmy z fyziky. Oba znáš z každodenního života,
jen je trochu zpřesníme.

**Teplota** říká, jak je něco teplé nebo studené. Měří se teploměrem, u nás ve stupních
Celsia ($`^\circ\mathrm{C}`$): voda mrzne při $`0\,^\circ\mathrm{C}`$, vaří se při
$`100\,^\circ\mathrm{C}`$, zdravý člověk má asi $`37\,^\circ\mathrm{C}`$ a v pokoji bývá kolem
$`20\,^\circ\mathrm{C}`$.

**Teplo** je něco jiného než teplota. Je to energie, která sama od sebe **přetéká z teplejší
věci do studenější**. Když chytíš do studených rukou horký hrnek, teplo přetéká z hrnku do
rukou: ruce se ohřívají a hrnek chladne. Opačně to samo od sebe nikdy nejde. Teplo se měří
v joulech, ale jednotky teď potřebovat nebudeme.

Rozdíl mezi teplotou a teplem dobře ukazuje vana a hrnek. Vana vody o $`40\,^\circ\mathrm{C}`$
a hrnek vody o $`40\,^\circ\mathrm{C}`$ mají stejnou teplotu, ale ve vaně je mnohem víc tepla.
Abys hrnek ohřál o jeden stupeň, stačí ho chvilku podržet nad plamenem; vanu takhle ohřeješ
jen těžko. Kolik tepla je potřeba na ohřátí o jeden stupeň, se jmenuje **tepelná kapacita**.
Velká věc nebo hodně vody má velkou tepelnou kapacitu.

Potřebujeme dvě pozorování:

1. **Teplo mění teplotu.** Když věc za okamžik $`dt`$ přijme malé množství tepla $`dQ`$, změní se
   její teplota o $`dT = dQ / C`$, kde $`C`$ je její tepelná kapacita. Když teplo odevzdá
   ($`dQ < 0`$), teplota klesne.
2. **Teplo teče tím rychleji, čím větší je rozdíl teplot.** Hrnek o $`90\,^\circ\mathrm{C}`$
   v pokoji o $`20\,^\circ\mathrm{C}`$ ztrácí teplo zhruba dvakrát rychleji než hrnek
   o $`55\,^\circ\mathrm{C}`$ (rozdíl $`70`$ proti $`35`$ stupňům). Toho si všiml už Isaac Newton
   a pro hrnek na stole to platí docela dobře.

## 4.2 Newtonův zákon ochlazování

Dejme to dohromady. Hrnek má teplotu $`T`$, okolí (pokoj) teplotu $`T_o`$. Podle druhého
pozorování odteče za okamžik $`dt`$ teplo úměrné rozdílu teplot:

```math
dQ = -h\,(T - T_o)\,dt,
```

kde $`h`$ je nějaká kladná konstanta (tenký porcelán ji má velkou, termoska malou). Minus říká,
že je-li hrnek teplejší než okolí ($`T > T_o`$), teplo z něj ubývá. Podle prvního pozorování je
$`dT = dQ/C`$, takže

```math
dT = -\frac{h}{C}\,(T - T_o)\,dt.
```

Obě konstanty spojíme do jedné, $`k = h/C`$, a dostaneme rovnici, kterou jsme v lekci 1 jen
naznačili:

> **Newtonův zákon ochlazování.**
>
> ```math
> \frac{dT}{dt} = -k\,(T - T_o).
> ```
>
> Teplota se mění rychlostí úměrnou rozdílu od teploty okolí.

Konstanta $`k`$ je velká u malého hrnku s tenkou stěnou (malá kapacita, teplo teče snadno)
a malá u velkého hrnce nebo termosky. Má jednotku „za minutu“ (nebo „za hodinu“), protože
$`k\,(T - T_o)`$ musí vyjít ve stupních za minutu.

**Řešení.** Rovnici bychom mohli řešit separací, ale je tu hezčí trik. Nezajímá nás tolik
teplota sama, jako spíš **rozdíl** $`u = T - T_o`$ od teploty okolí. Protože $`T_o`$ je konstanta,
je $`du = dT`$, a rovnice se změní na

```math
\frac{du}{dt} = -k\,u.
```

To je rovnice z lekce 3! Rozdíl teplot tedy klesá exponenciálně: $`u = u_0\,e^{-kt}`$. Vrátíme
se k teplotě:

```math
T(t) = T_o + (T_0 - T_o)\,e^{-kt},
```

kde $`T_0`$ je počáteční teplota. (Pozor na značení: $`T_o`$ s písmenkem „o“ je okolí, $`T_0`$
s nulou je začátek.)

**Příklad.** Čaj o $`90\,^\circ\mathrm{C}`$ v pokoji o $`20\,^\circ\mathrm{C}`$, $`k = 0\text{,}1`$ za
minutu. Pak

```math
T(t) = 20 + 70\,e^{-0\text{,}1 t}.
```

Po deseti minutách je $`T(10) = 20 + 70\,e^{-1} \approx 45\text{,}75\,^\circ\mathrm{C}`$, po půl
hodině $`20 + 70\,e^{-3} \approx 23\text{,}49\,^\circ\mathrm{C}`$. A kdy bude mít čaj příjemných
$`60\,^\circ\mathrm{C}`$? Řešíme $`20 + 70\,e^{-0\text{,}1 t} = 60`$, tedy $`e^{-0\text{,}1 t} = 40/70`$:

```math
t = \frac{\ln(70/40)}{0\text{,}1} \approx 5\text{,}60\ \text{minuty}.
```

Všimni si, že rozdíl od pokoje se každou minutu zmenší na stejný zlomek, $`e^{-0\text{,}1} \approx 0\text{,}905`$ původní hodnoty. Rozdíl teplot má tedy „poločas“ $`\ln 2 / 0\text{,}1 \approx 6\text{,}9`$ minuty,
stejně jako radioaktivní látka z lekce 3.

## 4.3 Rovnice dy/dt = a·y + b

Newtonův zákon je zvláštní případ obecnější rovnice. Roznásob pravou stranu:
$`-k\,(T - T_o) = -k\,T + k\,T_o`$. To je „číslo krát $`T`$ plus konstanta“. Obecně:

```math
\frac{dy}{dt} = a\,y + b.
```

**Rovnovážný stav.** Konstantní řešení $`y = y^*`$ má nulovou derivaci, takže musí platit
$`a\,y^* + b = 0`$:

```math
y^* = -\frac{b}{a} \qquad (a \neq 0).
```

**Řešení.** Stejný trik jako u čaje: sledujeme odchylku od rovnováhy, $`u = y - y^*`$. Protože
$`b = -a\,y^*`$, je $`a\,y + b = a\,(y - y^*) = a\,u`$, a tedy $`du/dt = a\,u`$.

> **Věta (lineární rovnice s konstantními koeficienty).** Řešení rovnice
> $`\dfrac{dy}{dt} = a\,y + b`$ s počáteční podmínkou $`y(0) = y_0`$ je
>
> ```math
> y(t) = y^* + (y_0 - y^*)\,e^{at}, \qquad y^* = -\frac{b}{a}.
> ```
>
> Odchylka od rovnováhy se chová přesně jako v lekci 3: pro $`a < 0`$ mizí, pro $`a > 0`$ roste.

Dva příklady, které s teplotou nemají nic společného:

**Kapačka.** Do krve kape lék rychlostí $`3`$ mg za hodinu a tělo každou hodinu odbourá
zhruba $`0\text{,}2`$ (tedy 20 %) toho, co v krvi je. Množství léku $`L`$ se řídí rovnicí

```math
\frac{dL}{dt} = -0\text{,}2\,L + 3.
```

Rovnováha je $`L^* = 3 / 0\text{,}2 = 15`$ mg. Tam přítok přesně vyrovná odbourávání. Na začátku je
v krvi nula, takže $`L(t) = 15 - 15\,e^{-0\text{,}2 t}`$. Devadesáti procent rovnováhy ($`13\text{,}5`$ mg)
dosáhne, když $`e^{-0\text{,}2 t} = 0\text{,}1`$, tedy za $`\ln 10 / 0\text{,}2 \approx 11\text{,}51`$ hodiny.
Zajímavost: tahle doba nezávisí na rychlosti kapání. Dvojnásobná rychlost dá dvojnásobnou
rovnováhu, ale stejně rychlé přiblížení. Lékaři to vědí: ustálení trvá několik poločasů léku,
ať kapou jakkoli.

**Účet, ze kterého se vybírá.** Na účtu je spojité úročení $`5\,\%`$ ročně a každý rok z něj
vybíráš (rovnoměrně během roku) $`50`$ Kč:

```math
\frac{dy}{dt} = 0\text{,}05\,y - 50.
```

Rovnováha je $`y^* = 50 / 0\text{,}05 = 1000`$ Kč: úroky z tisícikoruny jsou přesně $`50`$ Kč ročně
a ty vybíráš. Tady je ale $`a = 0\text{,}05 > 0`$, takže odchylka od rovnováhy **roste**. Kdo začne
s $`1200`$ Kč, má za deset let $`1000 + 200\,e^{0\text{,}5} \approx 1329\text{,}74`$ Kč a dál bohatne. Kdo
začne s $`800`$ Kč, má $`y = 1000 - 200\,e^{0\text{,}05 t}`$, a ten se dostane na nulu, když
$`e^{0\text{,}05 t} = 5`$, tedy za $`\ln 5 / 0\text{,}05 \approx 32\text{,}19`$ let. Stejná rovnováha, a přitom
úplně jiný charakter než u kapačky.

## 4.4 Rovnováha a stabilita

Ten rozdíl má jméno.

> **Definice.** Rovnovážný stav $`y^*`$ je **stabilní**, když se řešení, která začnou blízko
> něj, k němu časem vracejí. Je **nestabilní**, když od něj řešení začínající libovolně blízko
> (ale ne přímo v něm) utíkají.

U rovnice $`dy/dt = a\,y + b`$ to vidíme přímo ze vzorce: odchylka je $`(y_0 - y^*)\,e^{at}`$.

- $`a < 0`$: odchylka mizí, rovnováha je **stabilní** (čaj, kapačka).
- $`a > 0`$: odchylka roste, rovnováha je **nestabilní** (účet s výběry).

Stabilní rovnováha je jako kulička na dně misky: když do ní šťouchneš, vrátí se. Nestabilní
je jako kulička na vršku obrácené misky: teoreticky tam může ležet věčně, ale nejmenší
postrčení ji pošle pryč. Proto stabilní rovnováhy v přírodě vidíme pořád (čaj na stole po
hodině vždycky najdeš vychladlý na teplotu pokoje), kdežto nestabilní skoro nikdy (nikdo
nemá na účtu přesně tisíc korun navždy).

## 4.5 Fázová přímka

Rovnice, jejíž pravá strana závisí jen na $`y`$, tedy $`dy/dt = f(y)`$, je **autonomní** (lekce 1).
O jejích řešeních se dá skoro všechno zjistit z obrázku, aniž bychom cokoli řešili.

Nakresli osu hodnot $`y`$ (třeba vodorovně) a nad ni graf funkce $`f(y)`$. Pak:

- Kde je $`f(y) > 0`$, tam $`y`$ roste. Na ose nakresli šipku doprava (k větším $`y`$).
- Kde je $`f(y) < 0`$, tam $`y`$ klesá. Šipka doleva.
- Kde je $`f(y) = 0`$, tam je rovnovážný stav. Nakresli puntík.

Osa se šipkami a puntíky je **fázová přímka**. Řešení se po ní pohybuje ve směru šipek,
a protože se řešení nekříží (lekce 1), nikdy nepřeskočí rovnováhu. Musí se k ní tedy jen
blížit, nebo od ní utíkat, nebo zmizet za okrajem.

> **Pravidlo (stabilita z fázové přímky).** Šipky z obou stran míří k rovnováze: stabilní.
> Šipky z obou stran míří od ní: nestabilní. Šipky z jedné strany k ní, z druhé od ní:
> **polostabilní** (řešení z jedné strany se vrací, z druhé utíká).

**Pohled pod mikroskopem.** Proč stačí dívat se na šipky? Podívej se na graf $`f`$ těsně kolem
rovnováhy $`y^*`$ kalkulovým mikroskopem. Uvidíš přímku procházející nulou se sklonem $`f'(y^*)`$.
Pro malé odchylky $`u = y - y^*`$ je tedy

```math
f(y^* + u) \approx f(y^*) + f'(y^*)\,u = f'(y^*)\,u,
\qquad\text{takže}\qquad
\frac{du}{dt} \approx f'(y^*)\,u.
```

Zblízka vypadá **každá** autonomní rovnice kolem rovnováhy jako lineární rovnice z lekce 3,
s $`k = f'(y^*)`$. Odtud jednoduchý test:

> **Věta (linearizace).** Je-li $`f(y^*) = 0`$, pak rovnovážný stav $`y^*`$ je
> - stabilní, když $`f'(y^*) < 0`$,
> - nestabilní, když $`f'(y^*) > 0`$.
>
> Když $`f'(y^*) = 0`$, test nerozhodne a je potřeba se podívat na znaménko $`f`$ po obou stranách.

Číslo $`|f'(y^*)|`$ navíc říká, jak rychle se řešení k rovnováze vrací (nebo od ní utíká).
U čaje je $`f(T) = -k\,(T - T_o)`$, $`f'(T_o) = -k`$: čím větší $`k`$, tím rychleji čaj vychladne.

## 4.6 Logistický růst

V rybníce žijí ryby. Kdyby měly potravy a místa nekonečně, množily by se podle lekce 3:
$`dN/dt = r\,N`$, kde $`N`$ je počet ryb a $`r`$ jejich rychlost množení. Za pár let by jich byl
plný oceán. To se neděje, protože rybník uživí jen určitý počet ryb, říkejme mu $`K`$
(**kapacita prostředí**). Čím víc se rybník plní, tím víc se množení zpomaluje.

Nejjednodušší rovnice, která tohle popisuje, přidá k růstu brzdu $`(1 - N/K)`$:

> **Logistická rovnice.**
>
> ```math
> \frac{dN}{dt} = r\,N\left(1 - \frac{N}{K}\right).
> ```

Brzda je skoro $`1`$, dokud je ryb málo ($`N \ll K`$), a růst je skoro exponenciální. Když se
$`N`$ blíží ke $`K`$, brzda se blíží k nule a růst se zastaví. Nad $`K`$ je brzda záporná a ryb
ubývá (nemají co jíst). Je to stejná rovnice jako $`dy/dt = y\,(1 - y)`$ z lekce 1, jen s obecným
$`r`$ a $`K`$. Už to není lineární rovnice ($`N`$ se v ní násobí samo sebou), ale fázová přímka
funguje i tak.

**Fázová přímka.** $`f(N) = r\,N\,(1 - N/K)`$ je parabola s nulovými body $`N = 0`$ a $`N = K`$.
Mezi nimi je kladná, jinde záporná. Šipky: pod nulou doleva, mezi $`0`$ a $`K`$ doprava, nad $`K`$
doleva. Takže **$`K`$ je stabilní** (šipky k ní z obou stran) a **$`0`$ je nestabilní** (pár ryb
v prázdném rybníce se rozmnoží). Linearizace to potvrdí: $`f'(N) = r\,(1 - 2N/K)`$, takže
$`f'(0) = r > 0`$ a $`f'(K) = -r < 0`$.

Ještě jedna věc je vidět z paraboly: největší je $`f`$ uprostřed, v $`N = K/2`$, kde
$`f(K/2) = rK/4`$. Populace tedy **roste nejrychleji, když je rybník zpola plný**.

**Vzorec.** Logistickou rovnici jde vyřešit separací. Pro $`0 < N < K`$:

```math
\frac{dN}{N\,(1 - N/K)} = r\,dt.
```

Levá strana se dá rozložit na dva jednodušší zlomky: $`\dfrac{1}{N(1 - N/K)} = \dfrac{K}{N(K - N)} = \dfrac{1}{N} + \dfrac{1}{K - N}`$ (ověř si to převedením na společného jmenovatele). Primitivní
funkce k $`1/N`$ je $`\ln N`$ a k $`1/(K - N)`$ je $`-\ln(K - N)`$ (ověř derivací řetízkovým
pravidlem). Takže

```math
\ln N - \ln(K - N) = r\,t + C
\qquad\Longrightarrow\qquad
\frac{N}{K - N} = B\,e^{rt},
```

kde $`B = e^C`$ určíme z $`N(0) = N_0`$: $`B = N_0/(K - N_0)`$. Zbývá vyjádřit $`N`$ (zkus si to sám,
je to jen pár úprav):

> **Věta (logistický růst).** Řešení logistické rovnice s $`N(0) = N_0`$ je
>
> ```math
> N(t) = \frac{K}{1 + \dfrac{K - N_0}{N_0}\,e^{-rt}}.
> ```

Když $`t`$ roste, $`e^{-rt}`$ mizí a $`N(t)`$ se blíží ke $`K`$. Graf má tvar písmene S, kterému se
říká **logistická křivka**: pomalý začátek, prudký růst kolem $`K/2`$, pomalé dojíždění ke $`K`$.

**Příklad.** Do rybníka s kapacitou $`K = 1000`$ ryb vypustíme $`N_0 = 50`$ ryb, $`r = 1`$ za rok.
Pak $`N(t) = 1000 / (1 + 19\,e^{-t})`$. Po roce je v rybníce asi $`125`$ ryb, po pěti letech
asi $`887`$. Polovinu kapacity ($`500`$) mají ryby v čase, kdy $`19\,e^{-t} = 1`$, tedy
$`t = \ln 19 \approx 2\text{,}94`$ roku. Bez omezení by jich po pěti letech bylo $`50\,e^5 \approx 7421`$.

### Odlov

Rybář chce z rybníka každý rok vylovit $`h`$ ryb. Rovnice dostane navíc úbytek:

```math
\frac{dN}{dt} = r\,N\left(1 - \frac{N}{K}\right) - h.
```

Na fázové přímce to znamená, že parabolu posuneme o $`h`$ dolů. Pro $`K = 1000`$, $`r = 1`$
a $`h = 160`$ ryb za rok hledáme rovnováhy z $`N - N^2/1000 = 160`$, tedy
$`N^2 - 1000\,N + 160\,000 = 0`$:

```math
N^* = 500 \pm \sqrt{250\,000 - 160\,000} = 500 \pm 300.
```

Rovnováhy jsou $`200`$ (nestabilní) a $`800`$ (stabilní). Když je v rybníce víc než $`200`$ ryb,
populace se ustálí na $`800`$ a rybář může lovit věčně. Když jich je méně než $`200`$, odlov je
rychlejší než množení a ryby vymřou.

Čím větší odlov, tím víc se parabola posouvá dolů a obě rovnováhy se k sobě přibližují. Při
$`h = rK/4 = 250`$ se slijí v jednu polostabilní rovnováhu $`500`$ a při ještě větším odlovu
zmizí úplně: ryby vymřou vždycky, ať jich je na začátku kolik chce. Číslo $`rK/4`$ se jmenuje
**největší udržitelný odlov**. Lovit přesně na této hranici je ale hazard: stačí jeden špatný
rok, populace klesne pod polostabilní rovnováhu, a už se nevzpamatuje. Podobným mechanismem
(i když skutečnost byla složitější než náš model) se v roce 1992 zhroutil lov tresek
u kanadského ostrova Newfoundland.

## 4.7 Obecná lineární rovnice: integrační faktor

V lekci 3 jsme narazili na rovnici $`dy/dt = t - y`$, kterou separací vyřešit nejde: pravá strana
je součet, ne součin. Patří ale do rodiny **lineárních rovnic prvního řádu**:

```math
\frac{dy}{dt} + p(t)\,y = q(t).
```

„Lineární“ znamená, že $`y`$ i $`dy/dt`$ se v ní vyskytují jen samotné (ne na druhou, ne pod
odmocninou, ne násobené mezi sebou), nanejvýš vynásobené funkcemi času. Rovnice
$`dy/dt = a\,y + b`$ je zvláštní případ s $`p = -a`$ a $`q = b`$. Rovnice $`dy/dt = t - y`$ je
$`dy/dt + y = t`$, tedy $`p = 1`$, $`q = t`$.

**Nápad.** Zapiš rovnici infinitezimálně, vynásobením $`dt`$:

```math
dy + p\,y\,dt = q\,dt.
```

Levá strana trochu připomíná diferenciál součinu. Z lekce 0 víme, že
$`d(\mu\,y) = \mu\,dy + y\,d\mu`$. Co kdybychom celou rovnici vynásobili nějakou šikovně zvolenou
funkcí $`\mu(t)`$?

```math
\mu\,dy + \mu\,p\,y\,dt = \mu\,q\,dt.
```

Levá strana by byla přesně $`d(\mu\,y) = \mu\,dy + y\,d\mu`$, kdyby platilo
$`y\,d\mu = \mu\,p\,y\,dt`$, tedy

```math
d\mu = p\,\mu\,dt.
```

A tuhle rovnici pro $`\mu`$ už umíme! Je to $`d\mu/dt = p\,\mu`$ z lekce 3 (s proměnným $`p`$,
ale separace funguje stejně: $`d\mu/\mu = p\,dt`$). Řešení je

```math
\mu(t) = e^{P(t)}, \qquad P(t) = \int_0^t p(s)\,ds.
```

Pro konstantní $`p`$ je to prostě $`\mu = e^{pt}`$. Funkci $`\mu`$ se říká **integrační faktor**.

S ní se rovnice změní na

```math
d\big(\mu\,y\big) = \mu\,q\,dt.
```

To je tvar „nekonečně malá změna = obdélníček“ z lekce 2. Sečteme všechny okamžiky od $`0`$ do
$`t`$ a podle hlavní věty dostaneme celkovou změnu součinu $`\mu\,y`$ (a protože $`\mu(0) = e^0 = 1`$):

```math
\mu(t)\,y(t) - y(0) = \int_0^t \mu(s)\,q(s)\,ds.
```

> **Postup (integrační faktor).** Rovnici $`\dfrac{dy}{dt} + p(t)\,y = q(t)`$ řešíme takto:
> 1. Spočítej $`\mu(t) = e^{P(t)}`$, kde $`P(t) = \int_0^t p(s)\,ds`$ je primitivní funkce k $`p`$
>    s $`P(0) = 0`$. Pak $`\mu(0) = 1`$, na čemž stojí krok 3.
> 2. Rovnice se změní na $`d(\mu\,y) = \mu\,q\,dt`$.
> 3. Zintegruj obě strany: $`\mu(t)\,y(t) = y(0) + \displaystyle\int_0^t \mu(s)\,q(s)\,ds`$.
> 4. Vyděl $`\mu(t)`$.

**Příklad: rovnice dy/dt = t − y s y(0) = 2.** Tady $`p = 1`$, $`q = t`$, $`\mu = e^t`$. Rovnice se
změní na

```math
d\big(e^t\,y\big) = t\,e^t\,dt.
```

Potřebujeme primitivní funkci k $`t\,e^t`$. V tabulce z lekce 2 není, ale můžeme ji uhodnout
a ověřit. Derivace součinu $`t\,e^t`$ je $`e^t + t\,e^t`$, tedy o $`e^t`$ víc, než chceme. Zkusíme
odečíst $`e^t`$: funkce $`(t - 1)\,e^t`$ má derivaci $`e^t + (t - 1)\,e^t = t\,e^t`$. Sedí. Takže

```math
e^t\,y(t) - 2 = \Big[(s - 1)\,e^s\Big]_0^t = (t - 1)\,e^t + 1,
```

a po vydělení $`e^t`$:

```math
y(t) = t - 1 + 3\,e^{-t}.
```

To je přesně řešení, které jsme v lekci 1 (cvičení 2) dostali hotové a jen ověřili dosazením.
Teď jsme ho odvodili.

### Jiný pohled: každý příspěvek slábne

Pro konstantní $`p = k`$ se dá výsledek přepsat do tvaru, který stojí za zapamatování.
Z $`e^{kt}\,y(t) = y(0) + \int_0^t e^{ks}\,q(s)\,ds`$ po vydělení $`e^{kt}`$ dostaneme

```math
y(t) = y(0)\,e^{-kt} + \int_0^t e^{-k\,(t - s)}\,q(s)\,ds.
```

Přečti si to po infinitezimálních kouscích. V okamžiku $`s`$ přibude do $`y`$ maličký příspěvek
$`q(s)\,ds`$. Od té chvíle ho rovnice $`dy/dt = -k\,y`$ nechává exponenciálně slábnout, a do času
$`t`$ (za dobu $`t - s`$) z něj zbude $`e^{-k(t - s)}\,q(s)\,ds`$. Řešení je součet všech těch
zeslabených příspěvků plus zeslabená počáteční hodnota. Rozložit a znovu složit, jako vždycky.
(Připomíná to současnou hodnotu z lekce 3, jen se nediskontuje do minulosti, ale „zapomíná“
do budoucnosti.)

Takový systém si tedy **pamatuje** svou minulost, ale čerstvé příspěvky víc než staré. Hezky
je to vidět na domě. Teplota v domě $`T`$ se řídí Newtonovým zákonem, jen teplota venku není
konstantní, ale během dne kolísá:

```math
\frac{dT}{dt} = -k\,\big(T - T_{\text{venku}}(t)\big)
\qquad\Longleftrightarrow\qquad
\frac{dT}{dt} + k\,T = k\,T_{\text{venku}}(t).
```

To je lineární rovnice s $`p = k`$ a $`q(t) = k\,T_{\text{venku}}(t)`$. Teplota v domě je podle
předchozího vzorce vážený průměr venkovních teplot z minulosti, ve kterém mají nedávné hodiny
největší váhu. Proto v domě teplota kolísá **méně** než venku (průměr vyhlazuje) a **se
zpožděním** (dům si pamatuje odpolední horko ještě večer). Necháme-li venkovní teplotu kolísat
mezi $`5`$ a $`25\,^\circ\mathrm{C}`$ s maximem ve 14 hodin a dům má $`k = 0\text{,}2`$ za hodinu, ustálí
se teplota v domě na kolísání $`\pm 6\text{,}07\,^\circ\mathrm{C}`$ kolem průměru $`15\,^\circ\mathrm{C}`$
a nejtepleji je v domě o $`3\text{,}51`$ hodiny později, kolem půl šesté večer. (Integrál, který to
přesně spočítá, obsahuje goniometrické funkce a vynecháme ho. Pro zvídavé: při denní
úhlové rychlosti $`\omega = 2\pi/24`$ je poměr kolísání $`1/\sqrt{1 + (\omega/k)^2}`$ a zpoždění
$`\mathrm{arctg}(\omega/k)/\omega`$. Program obojí ověřuje numerickým řešením rovnice.)

## Vyzkoušej v programu

V programu vyber lekci **4. Lineární rovnice a rovnováha**. Nahoře přepínáš mezi čtyřmi režimy.

**1. Ochlazování.** V režimu *Ochlazování* je nastaven čaj o $`90\,^\circ\mathrm{C}`$ v pokoji
o $`20\,^\circ\mathrm{C}`$, $`k = 0\text{,}1`$ za minutu, a cílová teplota $`60\,^\circ\mathrm{C}`$.

![Ochlazování čaje z 90 °C v pokoji o 20 °C](img/l04-ochlazovani.png)

Zelený bod ukazuje, kdy má čaj $`60\,^\circ\mathrm{C}`$: za $`5\text{,}60`$ minuty. V tabulce vpravo
najdeš $`T(10) = 45\text{,}75`$ a $`T(30) = 23\text{,}49`$ z oddílu 4.2. Zkus zmenšit $`k`$ (termoska): křivka
se natáhne, ale pořád míří k červené čáře. Nastav cílovou teplotu na $`15\,^\circ\mathrm{C}`$:
program napíše, že jí čaj nedosáhne nikdy.

**2. Stabilita.** Zaškrtni *ukázat i jiné počáteční teploty*.

![Ochlazování a ohřívání z různých počátečních teplot](img/l04-ochlazovani-stabilita.png)

Šedé křivky začínají v teplotách $`0, 10, \ldots, 100\,^\circ\mathrm{C}`$. Teplé nápoje chladnou,
studené se ohřívají, a všechny se slévají do teploty pokoje. To je stabilní rovnováha. Křivky
se nikde nekříží a žádná nepřekročí červenou čáru.

**3. Fázová přímka lineární rovnice.** Přepni na režim *Fázová přímka*. Je zvolena rovnice
$`dy/dt = a\,y + b`$ s $`a = -0\text{,}5`$ a $`b = 1`$.

![Fázová přímka rovnice dy/dt = −0,5 y + 1](img/l04-fazova-linearni.png)

Vlevo je graf pravé strany $`f(y) = -0\text{,}5\,y + 1`$. Protíná osu v $`y^* = 2`$, a šipky na ose
z obou stran míří k zelenému puntíku. Vpravo jsou řešení z různých počátečních hodnot: všechna
se blíží ke dvojce. Teď posuň $`a`$ na $`0\text{,}5`$ a $`b`$ na $`-1`$. Rovnováha zůstane ve dvojce, ale
přímka $`f`$ se obrátí, šipky začnou mířit od puntíku (který zčervená a zprázdní se) a řešení
se od dvojky rozbíhají. Tak vypadá účet s výběry z oddílu 4.3.

**4. Logistická rovnice.** V nabídce *Rovnice* vyber $`dy/dt = r\,y\,(1 - y/K) - h`$. Je nastaveno
$`r = 1`$, $`K = 1000`$ a odlov $`h = 0`$.

![Fázová přímka logistické rovnice](img/l04-fazova-logisticka.png)

Parabola má vrchol ve výšce $`250 = rK/4`$ nad bodem $`500`$. Nula je nestabilní (prázdný červený
kroužek), $`1000`$ stabilní. Řešení zespodu mají tvar písmene S, řešení shora klesají ke $`K`$.
V tabulce vpravo je $`f'(0) = 1`$ a $`f'(1000) = -1`$, přesně podle věty o linearizaci.

**5. Odlov.** Posuň odlov $`h`$ na $`160`$.

![Fázová přímka logistické rovnice s odlovem 160 ryb za rok](img/l04-fazova-odlov.png)

Parabola klesla o $`160`$ a protíná osu ve $`200`$ a $`800`$, jak jsme spočítali. Řešení, které začne
těsně nad dvoustovkou, dlouho váhá a pak se rozběhne k $`800`$. Řešení pod dvoustovkou spadnou
na nulu. (Program je nechá pokračovat i pod nulu, ale ryby samozřejmě skončí na nule.)
Pomalu zvyšuj $`h`$ k $`250`$ a sleduj, jak se rovnováhy sbíhají, až se slijí ve fialový čtvereček
(polostabilní rovnováha). Nad $`250`$ už žádná rovnováha není.

Vyzkoušej i rovnici $`dy/dt = y - y^3`$, budeš ji potřebovat v cvičení 6.

**6. Logistický růst v čase.** Přepni na režim *Logistický růst*. Je nastaveno $`N(0) = 50`$,
$`r = 1`$ za rok a $`K = 1000`$.

![Logistický růst ryb v rybníce a srovnání s exponenciálou](img/l04-logisticky-rust.png)

Modrá logistická křivka a oranžová exponenciála $`50\,e^t`$ jdou zpočátku skoro spolu, ale asi
od druhého roku se logistická křivka začne brzdit. Červený bod je polovina kapacity v čase
$`2\text{,}94`$: tady roste populace nejrychleji (křivka je nejstrmější) a mění se ze „zrychlování“ na
„zpomalování“. V tabulce porovnej $`N(5) = 886\text{,}5`$ s $`7421`$ rybami bez omezení.

**7. Proměnné okolí.** Přepni na režim *Proměnné okolí*. Dům má $`k = 0\text{,}2`$ za hodinu, na
začátku $`15\,^\circ\mathrm{C}`$, a venku teplota kolísá mezi $`5`$ a $`25\,^\circ\mathrm{C}`$.

![Teplota v domě při kolísání venkovní teploty](img/l04-dum.png)

Po prvním dni se teplota v domě ustálí na pravidelném kolísání $`\pm 6\text{,}07\,^\circ\mathrm{C}`$
a její maximum (modrá tečkovaná čára) je o $`3\text{,}51`$ hodiny za maximem venku (oranžová).
Zmenši $`k`$ na $`0\text{,}05`$ (dobře izolovaný dům): kolísání klesne na $`\pm 1\text{,}88\,^\circ\mathrm{C}`$
a zpoždění vzroste na $`5\text{,}28`$ hodiny. Zvětši $`k`$ na $`1`$ (stan): teplota uvnitř skoro kopíruje
venkovní.

## Kontrolní otázky

**1.** Které z rovnic jsou lineární?
a) $`dy/dt = 3y - 2`$, b) $`dy/dt = y^2`$, c) $`dy/dt = t^2\,y + \sin t`$, d) $`dy/dt = y\,(1 - y)`$.

<details><summary>Řešení</summary>

Lineární jsou a) a c). V obou se $`y`$ vyskytuje jen samotné, vynásobené číslem nebo funkcí času
($`3`$, resp. $`t^2`$), a k tomu se přičítá něco, co na $`y`$ nezávisí. Rovnice b) obsahuje $`y^2`$
a rovnice d) po roznásobení $`y - y^2`$, takže lineární nejsou.

</details>

**2.** Najdi rovnovážný stav rovnice $`dy/dt = -2y + 6`$. Je stabilní?

<details><summary>Řešení</summary>

$`-2y^* + 6 = 0`$, takže $`y^* = 3`$. Je $`a = -2 < 0`$, takže odchylka od rovnováhy mizí jako
$`e^{-2t}`$ a rovnováha je stabilní.

</details>

**3.** V pokoji o $`20\,^\circ\mathrm{C}`$ stojí čaj o $`90\,^\circ\mathrm{C}`$ a limonáda
o $`5\,^\circ\mathrm{C}`$, obojí s $`k = 0\text{,}1`$ za minutu. Co se na začátku mění rychleji
a jakou rychlostí?

<details><summary>Řešení</summary>

Čaj: $`dT/dt = -0\text{,}1 \cdot (90 - 20) = -7`$ stupňů za minutu. Limonáda:
$`dT/dt = -0\text{,}1 \cdot (5 - 20) = 1\text{,}5`$ stupně za minutu. Čaj se mění rychleji, protože je od
teploty pokoje dál. (Limonáda se ohřívá, proto kladné znaménko.)

</details>

**4.** Proč čaj podle Newtonova zákona nikdy nevychladne pod teplotu pokoje?

<details><summary>Řešení</summary>

Teplota pokoje $`T = T_o`$ je konstantní řešení rovnice a různá řešení se nekříží (lekce 1).
Ve vzorci: $`T - T_o = (T_0 - T_o)\,e^{-kt}`$ má pořád stejné znaménko jako na začátku, jen se
zmenšuje. Na teplotu pokoje se čaj dostane „až za nekonečně dlouho“; prakticky po pár
desítkách minut už rozdíl nepoznáš.

</details>

**5.** Nakresli fázovou přímku rovnice $`dy/dt = y\,(2 - y)`$. Které rovnováhy má a jaké jsou?

<details><summary>Řešení</summary>

$`f(y) = y\,(2 - y)`$ je nulová v $`0`$ a $`2`$. Mezi nimi je kladná (šipky doprava), pod nulou
i nad dvojkou záporná (šipky doleva). Nula je tedy nestabilní, dvojka stabilní. Linearizací:
$`f'(y) = 2 - 2y`$, $`f'(0) = 2 > 0`$, $`f'(2) = -2 < 0`$.

</details>

**6.** Při jaké velikosti populace roste logistická populace nejrychleji? Jak rychle?

<details><summary>Řešení</summary>

Při $`N = K/2`$, kde má parabola $`f(N) = r\,N\,(1 - N/K)`$ vrchol. Rychlost je
$`f(K/2) = r \cdot \frac{K}{2} \cdot \frac12 = rK/4`$.

</details>

**7.** Co udělá integrační faktor s levou stranou rovnice $`dy + p\,y\,dt = q\,dt`$?

<details><summary>Řešení</summary>

Po vynásobení $`\mu = e^{P(t)}`$ se levá strana stane diferenciálem součinu, $`d(\mu\,y)`$. Pak už
stačí sečíst obdélníčky $`\mu\,q\,dt`$ na pravé straně (integrál) a vydělit $`\mu`$.

</details>

**8.** Co by znamenalo velké a co malé $`k`$ v Newtonově zákoně pro skutečný hrnek?

<details><summary>Řešení</summary>

$`k = h/C`$. Velké $`k`$: teplo teče snadno (tenká stěna, žádné víčko) a hrnku stačí málo tepla na
změnu teploty (malý objem). Takový hrnek chladne rychle. Malé $`k`$: termoska (malé $`h`$) nebo
velký hrnec polévky (velké $`C`$) chladnou pomalu.

</details>

## Cvičení

**1. Detektivka.** Ve 23:00 našli v pokoji o $`20\,^\circ\mathrm{C}`$ tělo, které mělo teplotu
$`29\,^\circ\mathrm{C}`$. O hodinu později mělo $`27\,^\circ\mathrm{C}`$. Živý člověk má
$`37\,^\circ\mathrm{C}`$. Kdy zhruba zemřel?

<details><summary>Řešení</summary>

Podle Newtonova zákona je rozdíl od pokoje $`u = T - 20`$ exponenciálně klesající. Za hodinu
klesl z $`9`$ na $`7`$, takže $`e^{-k \cdot 1} = 7/9`$ a

$`\displaystyle k = \ln\frac{9}{7} \approx 0\text{,}2513\ \text{za hodinu}.`$

Od smrti klesl rozdíl ze $`17`$ na $`9`$. Hledáme $`t`$ s $`17\,e^{-kt} = 9`$:

$`\displaystyle t = \frac{\ln(17/9)}{k} = \frac{\ln(17/9)}{\ln(9/7)} \approx 2\text{,}53\ \text{hodiny}.`$

To jsou asi 2 hodiny a 32 minut před 23:00, takže smrt nastala kolem 20:28. (Skuteční soudní
lékaři používají složitější modely, protože tělo není hrnek a v prvních hodinách chladne
pomaleji. Myšlenka je ale stejná.)

</details>

**2. Renta.** Máš $`1\,000\,000`$ Kč na účtu se spojitým úročením $`4\,\%`$ ročně a chceš z něj
rovnoměrně vybírat $`s`$ korun ročně.

a) Napiš diferenciální rovnici a najdi rovnováhu.

b) Kolik nejvíc můžeš vybírat, aby peníze nikdy nedošly?

c) Za jak dlouho peníze dojdou, když vybíráš $`50\,000`$ Kč ročně?

<details><summary>Řešení</summary>

a) $`dy/dt = 0\text{,}04\,y - s`$. Rovnováha $`y^* = s / 0\text{,}04 = 25\,s`$. Protože $`a = 0\text{,}04 > 0`$,
je nestabilní.

b) Řešení je $`y = y^* + (1\,000\,000 - y^*)\,e^{0\text{,}04 t}`$. Když je $`1\,000\,000 \geq y^*`$,
druhý člen je nezáporný a $`y`$ nikdy neklesne pod $`y^*`$. Když je $`1\,000\,000 < y^*`$, druhý člen
je záporný, exponenciálně roste a dřív či později stáhne $`y`$ na nulu. Peníze tedy nedojdou,
právě když $`25\,s \leq 1\,000\,000`$, tedy $`s \leq 40\,000`$ Kč ročně. To jsou přesně úroky
z milionu: kdo vybírá jen úroky, jistinu nikdy nespotřebuje.

c) $`s = 50\,000`$: $`y^* = 1\,250\,000`$ a $`y = 1\,250\,000 - 250\,000\,e^{0\text{,}04 t}`$. Nula nastane
pro $`e^{0\text{,}04 t} = 5`$:

$`\displaystyle t = \frac{\ln 5}{0\text{,}04} \approx 40\text{,}24\ \text{let}.`$

</details>

**3.** Vyřeš integračním faktorem rovnici $`\dfrac{dy}{dt} + 2y = e^{-t}`$ s $`y(0) = 3`$. Ověř
výsledek dosazením.

<details><summary>Řešení</summary>

$`p = 2`$, $`\mu = e^{2t}`$. Rovnice se změní na

$`\displaystyle d\big(e^{2t}\,y\big) = e^{2t} \cdot e^{-t}\,dt = e^t\,dt.`$

Integrací od $`0`$ do $`t`$: $`e^{2t}\,y - 3 = e^t - 1`$, takže $`e^{2t}\,y = e^t + 2`$ a

$`\displaystyle y(t) = e^{-t} + 2\,e^{-2t}.`$

Kontrola: $`y(0) = 1 + 2 = 3`$. Derivace $`dy/dt = -e^{-t} - 4\,e^{-2t}`$ a
$`2y = 2\,e^{-t} + 4\,e^{-2t}`$. Součet $`dy/dt + 2y = e^{-t}`$. Sedí.

</details>

**4.** Rovnici $`\dfrac{dy}{dt} = 2t\,(1 - y)`$ s $`y(0) = 0`$ vyřeš dvěma způsoby: separací
proměnných a integračním faktorem. Kolik je $`y(1)`$?

<details><summary>Řešení</summary>

**Separace.** $`\dfrac{dy}{1 - y} = 2t\,dt`$. Primitivní funkce k $`1/(1 - y)`$ je $`-\ln|1 - y|`$
(ověř řetízkovým pravidlem), takže $`-\ln|1 - y| = t^2 + C`$. Z $`y(0) = 0`$ je $`C = 0`$, tedy
$`1 - y = e^{-t^2}`$ a $`y = 1 - e^{-t^2}`$.

**Integrační faktor.** Přepíšeme na $`\dfrac{dy}{dt} + 2t\,y = 2t`$, takže $`p = 2t`$, $`P = t^2`$
a $`\mu = e^{t^2}`$. Rovnice se změní na $`d\big(e^{t^2}\,y\big) = 2t\,e^{t^2}\,dt`$. Primitivní
funkce k $`2t\,e^{t^2}`$ je $`e^{t^2}`$ (derivace řetízkovým pravidlem). Takže
$`e^{t^2}\,y - 0 = e^{t^2} - 1`$ a $`y = 1 - e^{-t^2}`$. Stejný výsledek.

$`y(1) = 1 - e^{-1} \approx 0\text{,}632`$.

</details>

**5. Rybník s odlovem.** Rybník má $`K = 1000`$, $`r = 1`$ za rok a rybář chce lovit $`h = 210`$ ryb
ročně.

a) Najdi rovnováhy a urči jejich stabilitu.

b) Co se stane, když v rybníce na začátku je $`250`$ ryb? A co když $`350`$?

c) Ověř obojí v programu (režim *Fázová přímka*, logistická rovnice, $`h = 210`$).

<details><summary>Řešení</summary>

a) $`N - N^2/1000 = 210`$, tedy $`N^2 - 1000\,N + 210\,000 = 0`$ a

$`\displaystyle N^* = 500 \pm \sqrt{250\,000 - 210\,000} = 500 \pm 200.`$

Rovnováhy $`300`$ a $`700`$. Linearizace: $`f'(N) = 1 - N/500`$, $`f'(300) = 0\text{,}4 > 0`$ (nestabilní),
$`f'(700) = -0\text{,}4 < 0`$ (stabilní).

b) $`250`$ je pod nestabilní rovnováhou $`300`$. Šipky tam míří doleva, takže ryb ubývá čím dál
rychleji a vymřou. Z $`350`$ míří šipky doprava a populace se ustálí na $`700`$. Rozdíl stovky ryb
na začátku rozhoduje o přežití.

c) V programu jsou rovnováhy v tabulce ($`300`$ nestabilní, $`700`$ stabilní). Řešení, která
začínají pod $`300`$, padají pod nulu; řešení nad $`300`$ míří k $`700`$.

</details>

**6. Přepínač.** Rovnice $`\dfrac{dy}{dt} = y - y^3`$.

a) Najdi rovnovážné stavy a urči jejich stabilitu linearizací.

b) Nakresli fázovou přímku. Kam dojde řešení s $`y(0) = 0\text{,}01`$ a kam s $`y(0) = -0\text{,}01`$?

c) Ověř v programu (režim *Fázová přímka*, rovnice $`dy/dt = y - y^3`$).

<details><summary>Řešení</summary>

a) $`y - y^3 = y\,(1 - y)(1 + y) = 0`$ pro $`y \in \{-1, 0, 1\}`$. Derivace $`f'(y) = 1 - 3y^2`$:
$`f'(-1) = -2`$ (stabilní), $`f'(0) = 1`$ (nestabilní), $`f'(1) = -2`$ (stabilní).

b) Znaménko $`f`$: pro $`y < -1`$ kladné (doprava), mezi $`-1`$ a $`0`$ záporné (doleva), mezi $`0`$
a $`1`$ kladné (doprava), nad $`1`$ záporné (doleva). Šipky tedy míří k $`-1`$ a k $`1`$ a od nuly.
Řešení s $`y(0) = 0\text{,}01`$ dojde k $`1`$, řešení s $`y(0) = -0\text{,}01`$ k $`-1`$. Nepatrný rozdíl na
začátku rozhodne, ve kterém ze dvou stabilních stavů systém skončí. Takhle funguje vypínač
světla: má dvě stabilní polohy, a když ho necháš uprostřed, cvakne do jedné z nich.

c) V programu jsou dva zelené puntíky v $`\pm 1`$ a prázdný červený kroužek v nule. Řešení nad
nulou jdou k jedničce, pod nulou k minus jedničce.

</details>

## Shrnutí

- **Teplota** říká, jak je něco teplé; **teplo** je energie, která samovolně teče z teplejšího
  do studenějšího. **Tepelná kapacita** říká, kolik tepla je potřeba na ohřátí o jeden stupeň.
- **Newtonův zákon ochlazování:** $`\dfrac{dT}{dt} = -k\,(T - T_o)`$, řešení
  $`T(t) = T_o + (T_0 - T_o)\,e^{-kt}`$.
- Rovnice $`\dfrac{dy}{dt} = a\,y + b`$ má **rovnovážný stav** $`y^* = -b/a`$ a řešení
  $`y = y^* + (y_0 - y^*)\,e^{at}`$. Trik: sleduj odchylku od rovnováhy.
- Rovnováha je **stabilní**, když se k ní řešení vracejí, a **nestabilní**, když od ní utíkají.
- **Fázová přímka** autonomní rovnice $`dy/dt = f(y)`$: osa $`y`$ se šipkami podle znaménka $`f`$
  a puntíky v nulových bodech $`f`$.
- **Linearizace:** kolem rovnováhy je $`du/dt \approx f'(y^*)\,u`$. Je-li $`f'(y^*) < 0`$,
  rovnováha je stabilní, je-li $`f'(y^*) > 0`$, nestabilní.
- **Logistická rovnice** $`\dfrac{dN}{dt} = r\,N\,(1 - N/K)`$: nula nestabilní, kapacita $`K`$
  stabilní, nejrychlejší růst $`rK/4`$ při $`N = K/2`$, řešení
  $`N = \dfrac{K}{1 + \frac{K - N_0}{N_0}\,e^{-rt}}`$. Odlov nad $`rK/4`$ vede k vyhynutí.
- **Lineární rovnice** $`\dfrac{dy}{dt} + p(t)\,y = q(t)`$ se řeší **integračním faktorem**
  $`\mu = e^{\int p\,dt}`$: z rovnice se stane $`d(\mu\,y) = \mu\,q\,dt`$.
- Pro konstantní $`p = k`$: $`y(t) = y(0)\,e^{-kt} + \int_0^t e^{-k(t - s)}\,q(s)\,ds`$.
  Každý příspěvek exponenciálně slábne; systém si pamatuje hlavně nedávnou minulost.

---

Předchozí lekce: [3. Separace proměnných, exponenciála, logaritmus](03-separace-promennych.md) ·
Další lekce: [5. Soustavy rovnic](05-soustavy-rovnic.md)
