# Lekce 8: Jak přesné jsou numerické metody

*Proč Eulerova metoda zaostává, jak ji jednoduchým nápadem zlepšit a jak program celou dobu
kreslil „přesná“ řešení.*

## Úvod

V lekci 2 jsme se naučili Eulerovu metodu: z bodu uděláme krok ve směru, který předepisuje
rovnice, a tak dál. Viděli jsme, že s menším krokem je přesnější, ale také pomalejší. V lekci 5
jsme zjistili, že u kroužení dělá z kružnice spirálu. A celou dobu program kreslil „přesná“
řešení nějakou lepší metodou, kterou jsme slíbili vysvětlit.

Dnes ten slib splníme. Zjistíme, **proč** a **o kolik** se Euler mýlí, a podle toho postavíme
lepší metody: **Heunovu metodu** a **metodu Runge–Kutta 4. řádu** (RK4). Naučíme se kreslit
grafy v **logaritmickém měřítku**, ve kterých je přesnost metody vidět jako sklon přímky.
A nakonec uvidíme, že metoda může úplně selhat, i když řešení samo je nudné: **nestabilita**.
Tu budeme potřebovat hned v lekci 9.

Ve všech příkladech budeme řešit rovnici $`dy/dt = y`$ s $`y(0) = 1`$ do času $`t = 1`$. Přesná
hodnota je $`y(1) = e \approx 2\text{,}71828`$, takže chybu umíme spočítat přesně.

## 8.1 Proč se Euler mýlí

Podívej se na jeden krok délky $`h`$ z bodu $`(t, y)`$. Řešení se během kroku změní o
$`y(t + h) - y(t)`$. Z lekce 2 víme, že celková změna je součet nekonečně malých změn: integrál
sklonu přes celý krok,

```math
y(t + h) - y(t) = \int_t^{t + h} \frac{dy}{ds}\,ds.
```

Je to plocha pod grafem sklonu. Eulerova metoda ji nahradí obdélníkem: vezme sklon na začátku
kroku a vynásobí ho $`h`$. Kdyby byl sklon během kroku konstantní, bylo by to přesně. Jenže sklon
se mění. Pro malý krok se mění zhruba rovnoměrně (pod mikroskopem je graf sklonu přímka),
rychlostí, kterou označíme $`y''`$ (sklon sklonu, druhá derivace z lekce 7). Graf sklonu je
tedy nad krokem šikmá přímka, plocha pod ní je lichoběžník, a Euler z ní vezme jen obdélník.
Chybí mu trojúhelník se základnou $`h`$ a výškou $`y''\,h`$:

```math
\text{chyba jednoho kroku} \approx \tfrac12\,y''\,h^2.
```

Této chybě se říká **lokální chyba**. Je úměrná $`h^2`$: poloviční krok, čtvrtinová chyba.

Pod mikroskopem, s krokem $`dt`$, je lokální chyba $`\tfrac12 y''(dt)^2`$, infinitezimál druhého
řádu. Kroků je sice nekonečně mnoho ($`T/dt`$), ale jejich chyby dají dohromady jen zhruba
$`\frac{T}{dt} \cdot \tfrac12 y''(dt)^2 = \tfrac12 y''\,T\,dt`$, pořád infinitezimál (podrobněji v oddílu 8.2).
Proto je „Euler s nekonečně malým krokem“ přesný a směrové pole z lekce 1 opravdu určuje řešení.
Se skutečným krokem se ale chyby nezanedbatelně sčítají.

## 8.2 Celková chyba a řád metody

Do času $`T`$ potřebujeme $`N = T/h`$ kroků. Každý přidá chybu zhruba úměrnou $`h^2`$, takže celkem

```math
\text{celková chyba} \approx N \cdot C\,h^2 = \frac{T}{h} \cdot C\,h^2 = C\,T\,h.
```

**Celková chyba** (na konci výpočtu) je úměrná $`h`$. Desetkrát kratší krok, desetkrát menší
chyba, ale taky desetkrát víc práce. (Ve skutečnosti se chyby z jednotlivých kroků i dál
šíří, protože každý další krok startuje z trochu špatného bodu. Na úměrnosti $`h`$ to ale nic
nemění.)

> **Definice (řád metody).** Metoda je **řádu $`p`$**, když je její celková chyba zhruba úměrná
> $`h^p`$:
>
> ```math
> \text{chyba} \approx C\,h^p.
> ```

Eulerova metoda je řádu 1. Ověř to na číslech pro $`dy/dt = y`$:

| počet kroků | krok $`h`$ | chyba Eulera |
|---|---|---|
| 10 | 0,1 | 0,1245 |
| 100 | 0,01 | 0,01347 |
| 1000 | 0,001 | 0,001358 |

S desetkrát kratším krokem je chyba skoro přesně desetkrát menší.

## 8.3 Logaritmické měřítko

Jak porovnat chyby, které se liší o mnoho řádů (třeba $`0\text{,}1`$ a $`0\text{,}000\,000\,000\,1`$)? Na
obyčejné ose by byly všechny malé chyby nalepené na nule. Pomůže **logaritmické měřítko**: na
ose neneseme číslo, ale jeho logaritmus. Použijeme dekadický logaritmus $`\log_{10}`$: je to
exponent, na který musíme umocnit deset ($`\log_{10} 1000 = 3`$, $`\log_{10} 0\text{,}01 = -2`$). Na ose
jsou pak čísla $`\ldots, 10^{-2}, 10^{-1}, 10^0, 10^1, \ldots`$ ve stejných vzdálenostech: každý
dílek znamená **desetkrát víc**.

Proč je to užitečné? Zlogaritmuj vztah chyba $`= C\,h^p`$ (podle pravidel pro $`\ln`$ z lekce 3, která platí
pro $`\log_{10}`$ stejně: $`\log(ab) = \log a + \log b`$ a $`\log(h^p) = p\log h`$):

```math
\log_{10}(\text{chyba}) = \log_{10} C + p\,\log_{10} h.
```

To je rovnice **přímky** v proměnných $`\log_{10} h`$ a $`\log_{10}(\text{chyba})`$ se **sklonem $`p`$**.

> **Pravidlo.** V grafu chyby proti kroku, s oběma osami logaritmickými, je metoda řádu $`p`$
> přímka se sklonem $`p`$. Řád se dá z grafu přečíst jako sklon.

Ze dvou měření se sklon spočítá jako „o kolik řádů klesla chyba“ děleno „o kolik řádů klesl
krok“. U Eulera: z $`0\text{,}01347`$ na $`0\text{,}001358`$ je pokles o $`\log_{10}(0\text{,}01347/0\text{,}001358) \approx 0\text{,}996`$ řádu, krok klesl o jeden řád, sklon je asi $`1`$.

## 8.4 Heunova metoda

Z oddílu 8.1 je vidět, jak Eulera vylepšit: místo obdélníku spočítat **lichoběžník**, tedy vzít
průměr sklonu na začátku a na konci kroku. Háček: sklon na konci kroku je $`f(t + h, y(t + h))`$
a $`y(t + h)`$ ještě neznáme. Neznáme ho přesně, ale umíme ho odhadnout Eulerem!

> **Heunova metoda (jeden krok).**
> 1. Sklon na začátku: $`k_1 = f(t, y)`$.
> 2. Eulerův odhad konce kroku: $`\tilde y = y + h\,k_1`$.
> 3. Sklon na konci podle odhadu: $`k_2 = f(t + h, \tilde y)`$.
> 4. Skutečný krok s průměrným sklonem: $`y_{\text{nový}} = y + h \cdot \dfrac{k_1 + k_2}{2}`$.

Prvnímu odhadu se říká **prediktor** (předpověď), druhému **korektor** (oprava). Metodu popsal
německý matematik Karl Heun v roce 1900.

Lichoběžník se od skutečné plochy pod (mírně zakřiveným) grafem sklonu liší mnohem méně než
obdélník a Heunova metoda je **řádu 2**: desetkrát kratší krok, stokrát menší chyba. Pro
$`dy/dt = y`$ s deseti kroky je chyba $`0\text{,}0042`$, se stem kroků $`0\text{,}000\,045`$. Za to platí
dvojnásobnou cenou: v každém kroku spočítá pravou stranu $`f`$ dvakrát.

## 8.5 Runge–Kutta 4. řádu

Když lichoběžník tolik pomohl, co zkusit ještě přesnější způsob, jak spočítat plochu pod grafem
sklonu? Takový způsob existuje a jmenuje se Simpsonovo pravidlo: vezme hodnoty na začátku,
uprostřed a na konci a zprůměruje je s vahami $`1 : 4 : 1`$. Metoda RK4 dělá něco podobného:
spočítá čtyři sklony, na začátku, dvakrát uprostřed (pokaždé s jiným odhadem $`y`$) a na konci,
a zprůměruje je s vahami $`1 : 2 : 2 : 1`$ (prostředek tedy dohromady dostane váhu $`4`$, jako
u Simpsona):

> **Metoda Runge–Kutta 4. řádu (jeden krok).**
>
> ```math
> \begin{aligned}
> k_1 &= f(t, y), \\
> k_2 &= f\!\left(t + \tfrac{h}{2},\ y + \tfrac{h}{2}\,k_1\right), \\
> k_3 &= f\!\left(t + \tfrac{h}{2},\ y + \tfrac{h}{2}\,k_2\right), \\
> k_4 &= f(t + h,\ y + h\,k_3), \\
> y_{\text{nový}} &= y + h \cdot \frac{k_1 + 2k_2 + 2k_3 + k_4}{6}.
> \end{aligned}
> ```

Každý sklon se počítá z odhadu, který dal ten předchozí: $`k_2`$ jde Eulerem do poloviny kroku
se sklonem $`k_1`$, $`k_3`$ znovu do poloviny, ale už s lepším sklonem $`k_2`$, a $`k_4`$ až na konec
se sklonem $`k_3`$. Metoda je **řádu 4**: desetkrát kratší krok, **desettisíckrát** menší chyba.
Pro $`dy/dt = y`$ s deseti kroky je chyba jen $`0\text{,}000\,002`$.

Metodu vymysleli němečtí matematici Carl Runge (1895) a Martin Wilhelm Kutta (1901) a dodnes
je to nejpoužívanější „obyčejná“ metoda na řešení diferenciálních rovnic. Právě ji program
používal od lekce 1 pro „přesná“ řešení, která nešla spočítat vzorcem, se stovkami až tisíci
kroků. Chyba je tak malá, že by v grafu nebyla vidět.

## 8.6 Přesnost za stejnou cenu

Vyšší řád je dražší na jeden krok: Euler počítá $`f`$ jednou, Heun dvakrát, RK4 čtyřikrát.
Vyplatí se to? Srovnáme chyby pro $`dy/dt = y`$ v čase $`1`$:

| kroků | Euler | Heun | RK4 |
|---|---|---|---|
| 4 | 0,2769 | 0,02343 | 0,0000719 |
| 10 | 0,1245 | 0,004201 | 0,000002084 |
| 100 | 0,01347 | 0,00004497 | 0,0000000002246 |

A teď férově, se stejnou cenou **40 výpočtů $`f`$**: Euler s 40 kroky má chybu $`0\text{,}0332`$,
Heun s 20 kroky $`0\text{,}00109`$, RK4 s 10 kroky $`0\text{,}000\,002\,08`$. Za stejnou práci je RK4
šestnáct tisíckrát přesnější než Euler. Vyšší řád se vyplácí ohromně.

**Kde to přestane fungovat.** Počítač si čísla pamatuje jen s přesností asi 16 platných
číslic. Každý krok proto přidá nepatrnou **zaokrouhlovací chybu** kolem $`10^{-16}`$. Když je
chyba metody menší než součet zaokrouhlovacích chyb, další zkracování kroku nepomáhá, spíš
škodí (víc kroků, víc zaokrouhlování). U RK4 se to stane už při chybě kolem $`10^{-14}`$,
v grafu v programu to uvidíš jako „podlahu“.

## 8.7 Stabilita: když metoda vybuchne

Zkus rovnici $`dy/dt = -20\,y`$ s $`y(0) = 1`$. Řešení $`e^{-20t}`$ je nuda: rychle spadne k nule
a tam zůstane (v čase $`1`$ je $`2 \cdot 10^{-9}`$). Eulerův krok s délkou $`h`$ je

```math
y_{n+1} = y_n + h\,(-20\,y_n) = (1 - 20h)\,y_n.
```

Každý krok tedy hodnotu vynásobí číslem $`1 - 20h`$. Pro $`h = 0\text{,}125`$ je to $`-1\text{,}5`$: hodnota
v každém kroku změní znaménko a zvětší se o polovinu. Po osmi krocích (v čase $`1`$) je
$`y = (-1\text{,}5)^8 \approx 25\text{,}63`$ místo $`0\text{,}000\,000\,002`$. Metoda **vybuchla**.

> **Pravidlo (stabilita Eulerovy metody).** Pro rovnici $`dy/dt = -k\,y`$ s $`k > 0`$ dává Eulerova
> metoda rozumný výsledek jen pro $`|1 - k h| < 1`$, tedy pro krok
>
> ```math
> h < \frac{2}{k}.
> ```
>
> Pro delší krok se chyba v každém kroku zvětšuje a výpočet je **nestabilní**.

Pro $`k = 20`$ je hranice $`h = 0\text{,}1`$. Heunova metoda má pro tuhle rovnici stejnou hranici
($`h = 0\text{,}125`$ dá dokonce $`48\text{,}62`$), RK4 o něco širší (asi $`h < 0\text{,}139`$; s $`h = 0\text{,}125`$
vyjde $`0\text{,}0313`$, nepřesné, ale aspoň malé).

Zrádné je, že nestabilita nemá nic společného s tím, jak zajímavé je řešení. Rovnice s velkým
$`k`$ (rychle odumírající složkou) nutí k malým krokům po celou dobu výpočtu, i když se s řešením
dávno nic neděje. Takovým rovnicím se říká **tuhé** a existují na ně speciální metody. Přesně
tohle se nám stane v lekci 9 u rovnice vedení tepla: příliš dlouhý krok a teplota v tyči začne
nesmyslně skákat nahoru a dolů.

## Vyzkoušej v programu

V programu vyber lekci **8. Přesnost numerických metod**. Nahoře přepínáš mezi režimy
*Porovnání metod* a *Chyba a délka kroku*.

**1. Porovnání metod.** Je zvolena rovnice $`dy/dt = y`$ s krokem $`0\text{,}25`$ (4 kroky).

![Euler, Heun a RK4 s krokem 0,25](img/l08-porovnani.png)

Černá křivka je přesné řešení $`e^t`$. Červená Eulerova lomená čára zaostává (chyba $`0\text{,}277`$),
oranžová Heunova je skoro na křivce (chyba $`0\text{,}0234`$) a modrá RK4 je od přesného řešení
k nerozeznání (chyba $`7\text{,}19 \cdot 10^{-5}`$). V tabulce je i počet výpočtů pravé strany:
4, 8 a 16. Zkus zmenšovat krok a sleduj, jak rychle se chyby zmenšují.

**2. Chyba a délka kroku.** Přepni na režim *Chyba a délka kroku*.

![Chyba v závislosti na kroku, logaritmické osy](img/l08-chyba-log.png)

Obě osy jsou logaritmické. Každá metoda je přímka: Euler se sklonem $`1`$, Heun $`2`$, RK4 $`4`$.
V tabulce vpravo je sklon spočítaný z 10 a 100 kroků: $`0\text{,}97`$, $`1\text{,}97`$ a $`3\text{,}97`$. RK4 při
krocích pod $`10^{-3}`$ narazí na podlahu kolem $`10^{-14}`$: tam už chybu neurčuje metoda, ale
zaokrouhlování. Zkus stejný graf pro rovnici $`dy/dt = t - y`$: sklony vyjdou stejně.

**3. Nestabilita.** Přepni zpět na *Porovnání metod*, vyber rovnici $`dy/dt = -20\,y`$ a krok
$`0\text{,}125`$.

![Eulerova metoda na dy/dt = −20y s krokem 0,125](img/l08-nestabilita.png)

Euler skáče nahoru a dolů čím dál víc (v čase 1 je na $`25\text{,}63`$), Heun uletí nahoru ($`48\text{,}62`$)
a jen RK4 zůstane rozumně u nuly. Posuň krok pod $`0\text{,}1`$: Euler se uklidní. Při kroku přesně
$`0\text{,}1`$ je faktor $`1 - 20h = -1`$ a hodnota jen přeskakuje mezi $`1`$ a $`-1`$.

## Kontrolní otázky

**1.** Proč je lokální chyba Eulerovy metody úměrná $`h^2`$, ale celková jen $`h`$?

<details><summary>Řešení</summary>

Jeden krok vynechá trojúhelník s plochou zhruba $`\tfrac12 y'' h^2`$. Kroků je ale $`T/h`$, takže se
sečte $`T/h`$ takových chyb: $`\frac{T}{h} \cdot C h^2 = C\,T\,h`$.

</details>

**2.** Metoda má řád 2. Kolikrát se zmenší chyba, když krok zkrátíš na polovinu?

<details><summary>Řešení</summary>

Chyba je úměrná $`h^2`$, takže se zmenší $`2^2 = 4`$-krát.

</details>

**3.** Co znamená jeden dílek na logaritmické ose?

<details><summary>Řešení</summary>

Násobek deseti: sousední značky jsou třeba $`10^{-3}`$ a $`10^{-2}`$. Stejná vzdálenost na ose
znamená stejný *poměr*, ne stejný rozdíl.

</details>

**4.** Proč je chyba v log–log grafu přímka a co je její sklon?

<details><summary>Řešení</summary>

Ze vztahu chyba $`= C h^p`$ zlogaritmováním $`\log(\text{chyba}) = \log C + p \log h`$, což je
rovnice přímky v proměnných $`\log h`$ a $`\log(\text{chyba})`$. Sklon je řád $`p`$.

</details>

**5.** Proč Heunova metoda potřebuje Eulerův odhad?

<details><summary>Řešení</summary>

Chce použít sklon na konci kroku, $`f(t + h, y(t + h))`$, ale $`y(t + h)`$ ještě nezná. Proto ho
napřed odhadne Eulerem a sklon spočítá v odhadnutém bodě.

</details>

**6.** Kolikrát za krok spočítá pravou stranu Euler, Heun a RK4?

<details><summary>Řešení</summary>

Euler jednou, Heun dvakrát, RK4 čtyřikrát.

</details>

**7.** Proč nemá smysl zkracovat krok RK4 donekonečna?

<details><summary>Řešení</summary>

Počítač počítá s přesností asi 16 platných číslic. Když chyba metody klesne pod nasčítané
zaokrouhlovací chyby (u RK4 kolem $`10^{-14}`$), kratší krok už nepomáhá; víc kroků znamená
naopak víc zaokrouhlování.

</details>

**8.** Pro jaké kroky je Eulerova metoda stabilní na rovnici $`dy/dt = -5\,y`$?

<details><summary>Řešení</summary>

Pro $`h < 2/5 = 0\text{,}4`$.

</details>

## Cvičení

**1.** Spočítej ručně jeden krok Heunovy metody pro $`dy/dt = y`$ z bodu $`y(0) = 1`$ s krokem
$`h = 0\text{,}5`$. Porovnej s Eulerem a s přesnou hodnotou $`e^{0\text{,}5}`$.

<details><summary>Řešení</summary>

$`k_1 = f(0, 1) = 1`$. Prediktor $`\tilde y = 1 + 0\text{,}5 \cdot 1 = 1\text{,}5`$. Sklon na konci
$`k_2 = f(0\text{,}5;\ 1\text{,}5) = 1\text{,}5`$. Krok:

$`\displaystyle y = 1 + 0\text{,}5 \cdot \frac{1 + 1\text{,}5}{2} = 1\text{,}625.`$

Euler dá $`1\text{,}5`$, přesně je $`e^{0\text{,}5} \approx 1\text{,}6487`$. Chyba Heuna je $`0\text{,}024`$, Eulera
$`0\text{,}149`$, šestkrát větší, i s jediným krokem.

</details>

**2.** Neznámá metoda dala s krokem $`0\text{,}2`$ chybu $`0\text{,}08`$ a s krokem $`0\text{,}1`$ chybu $`0\text{,}005`$.
Jakého je řádu?

<details><summary>Řešení</summary>

Poloviční krok zmenšil chybu $`0\text{,}08/0\text{,}005 = 16`$-krát. Z $`2^p = 16`$ je $`p = 4`$. Je to metoda
4. řádu, nejspíš RK4.

</details>

**3.** Pro $`dy/dt = y`$ do času $`1`$ chceš chybu nejvýš $`10^{-6}`$. Odhadni z tabulky v oddílu 8.6,
kolik kroků potřebuje Euler a kolik RK4.

<details><summary>Řešení</summary>

**Euler:** chyba $`\approx C/N`$, ze 1000 kroků $`C \approx 1000 \cdot 0\text{,}001358 = 1\text{,}358`$.
Pro chybu $`10^{-6}`$ je potřeba $`N \approx 1\text{,}358 / 10^{-6} \approx 1\text{,}36`$ milionu kroků.

**RK4:** chyba $`\approx C/N^4`$, z 10 kroků $`C \approx 2\text{,}084 \cdot 10^{-6} \cdot 10^4 = 0\text{,}02084`$. Z $`C/N^4 = 10^{-6}`$ je $`N^4 \approx 20\,840`$, $`N \approx 12`$. (Přesně: s 12 kroky
vyjde $`1\text{,}02 \cdot 10^{-6}`$, takže stačí 13.)

Skoro milion a půl výpočtů $`f`$ proti zhruba padesáti. Proto nikdo nepočítá Eulerem.

</details>

**4. Tuhá rovnice.** Rovnice $`dy/dt = -1000\,y`$ s $`y(0) = 1`$. Za jak dlouho klesne řešení pod
$`10^{-4}`$? Jaký nejdelší krok smí mít Euler a kolik kroků potřebuje do času $`1`$?

<details><summary>Řešení</summary>

$`e^{-1000 t} < 10^{-4}`$ pro $`t > \ln(10^4)/1000 \approx 0\text{,}0092`$. Za necelou setinu sekundy je
po všem. Euler ale potřebuje $`h < 2/1000 = 0\text{,}002`$ po celou dobu, takže do času $`1`$ musí udělat
víc než 500 kroků, z nichž skoro všechny počítají nulu. To je podstata tuhosti.

</details>

**5.** V programu zvol režim *Chyba a délka kroku* a rovnici $`dy/dt = t - y`$. Přečti sklony
a porovnej je s rovnicí $`dy/dt = y`$. Pak zvol $`dy/dt = -20\,y`$. Co se stane s Eulerem pro
dlouhé kroky (vpravo v grafu)?

<details><summary>Řešení</summary>

Pro $`dy/dt = t - y`$ jsou sklony zase zhruba $`1`$, $`2`$ a $`4`$: řád je vlastnost metody, ne rovnice.
Pro $`dy/dt = -20\,y`$ jsou přímky vlevo (krátké kroky) stejně skloněné, ale vpravo, pro kroky
nad $`0\text{,}1`$, chyba Eulera i Heuna prudce vyletí nahoru. O kousek dál, nad $`0\text{,}14`$,
vyletí i RK4 (oddíl 8.7). Tam je metoda nestabilní a řád nic
neznamená: vztah chyba $`\approx C h^p`$ platí jen pro dost krátké kroky.

</details>

**6. Heun a kroužení.** V lekci 5 jsme ukázali, že Euler na kroužení $`x' = -y`$, $`y' = x`$ zvětší
druhou mocninu vzdálenosti od středu každým krokem $`(1 + h^2)`$-krát. Spočítej jeden Heunův krok
z bodu $`(x, y)`$ a ukaž, že ji zvětší jen $`(1 + h^4/4)`$-krát.

<details><summary>Řešení</summary>

$`k_1 = (-y,\ x)`$. Prediktor $`(x - h y,\ y + h x)`$. Sklon v prediktoru
$`k_2 = (-(y + h x),\ x - h y)`$. Krok s průměrem:

$`\displaystyle x_{\text{nový}} = x + \frac{h}{2}\big(-y - y - h x\big) = x\left(1 - \frac{h^2}{2}\right) - h\,y,`$

$`\displaystyle y_{\text{nový}} = y + \frac{h}{2}\big(x + x - h y\big) = y\left(1 - \frac{h^2}{2}\right) + h\,x.`$

Druhá mocnina vzdálenosti (smíšené členy $`\mp 2h\,xy\,(1 - h^2/2)`$ se vyruší):

$`\displaystyle x_{\text{nový}}^2 + y_{\text{nový}}^2 = (x^2 + y^2)\left[\left(1 - \frac{h^2}{2}\right)^2 + h^2\right]`$

$`\displaystyle = (x^2 + y^2)\left(1 + \frac{h^4}{4}\right).`$

S krokem $`0\text{,}1`$ je to $`1\text{,}000\,025`$ za krok a za celou otáčku (63 kroků) vzroste vzdálenost
jen asi $`1\text{,}0008`$-krát, proti $`1\text{,}368`$-krát u Eulera.

</details>

## Shrnutí

- **Lokální chyba** Eulera je trojúhelník, který obdélník vynechá: asi $`\tfrac12 y'' h^2`$.
  **Celková chyba** je úměrná $`h`$.
- Metoda je **řádu $`p`$**, když je chyba $`\approx C\,h^p`$. Euler 1, Heun 2, RK4 4.
- V **log–log grafu** je chyba metody přímka se sklonem rovným řádu.
- **Heun:** sklon na začátku, Eulerem odhad konce, sklon tam, krok s průměrem (lichoběžník).
- **RK4:** čtyři sklony s vahami $`1 : 2 : 2 : 1`$ (jako Simpsonovo pravidlo). Program ji používá
  pro „přesná“ řešení.
- Za stejnou cenu (počet výpočtů $`f`$) jsou metody vyššího řádu nesrovnatelně přesnější.
  Zdola přesnost omezuje **zaokrouhlování** (asi 16 platných číslic).
- **Stabilita:** Euler na $`dy/dt = -k\,y`$ funguje jen pro $`h < 2/k`$. Delší krok vede
  k výbuchu, i když je řešení nudné (**tuhé** rovnice).

---

Předchozí lekce: [7. Rovnice 2. řádu: kmitání](07-kmitani.md) ·
Další lekce: [9. Parciální derivace a rovnice vedení tepla](09-vedeni-tepla.md)
