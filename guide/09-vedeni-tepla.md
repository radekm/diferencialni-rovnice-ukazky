# Lekce 9: Parciální derivace a rovnice vedení tepla

*Jak se teplo rozlévá kovovou tyčí, proč horký střed vychladne dřív než zbytek a proč výpočet
s příliš dlouhým krokem vyrobí teplotu tisíce stupňů.*

## Úvod

Všechny rovnice, které jsme zatím řešili, měly jednu neznámou funkci času: teplotu čaje,
počet ryb, polohu závaží. Čaj v hrnku jsme brali jako jednu věc s jednou teplotou. To je
rozumné, protože se čaj promíchává. Kovová tyč, kterou strčíš jedním koncem do ohně, se ale
nepromíchává. Konec v ohni je rozžhavený, konec v ruce zatím studený, a teplota se po tyči
postupně šíří. Teplota tu nezávisí jen na čase, ale i na **místě**.

Funkce dvou proměnných potřebují nový nástroj: **parciální derivace**. S nimi sestavíme
**rovnici vedení tepla**, první **parciální diferenciální rovnici** v učebnici. Odvodíme ji
starým trikem: tyč rozložíme na nekonečně tenké plátky a pro každý z nich se zeptáme, kolik
tepla do něj přiteče a kolik odteče.

Pak ji budeme řešit dvěma způsoby. Způsobem francouzského matematika Josepha Fouriera, který
ji objevil, a numericky na počítači, rozdělením tyče na kousky. A tady splníme slib z oddílu 8.7:
uvidíme, jak teplota v tyči při příliš dlouhém kroku „vybuchne“.

Rovnice vedení tepla je pro nás víc než fyzikální zajímavost. V lekci 11 ji potkáme u náhodného
pohybu a v lekci 14 se na ni převede i rovnice Black–Scholes pro cenu opce.

## 9.1 Funkce dvou proměnných

Vezmi tenkou kovovou tyč délky $`10`$ cm. Polohu na tyči označíme $`x`$: vzdálenost od levého
konce v centimetrech, takže $`0 \le x \le 10`$. Teplotu v místě $`x`$ v čase $`t`$ (v sekundách)
označíme

```math
u(x, t).
```

Je to **funkce dvou proměnných**: dosadíš dvě čísla (místo a čas) a dostaneš jedno číslo
(teplotu). Třeba $`u(2\text{,}5;\ 5) = 54\text{,}5`$ znamená, že $`2\text{,}5`$ cm od levého konce je v páté
sekundě teplota $`54\text{,}5\,^\circ\mathrm{C}`$. (Dvě čísla v závorce oddělujeme středníkem, aby se
nepletla s desetinnou čárkou.)

Jak si takovou funkci představit? Pomohou dva pohledy:

- **Fotka.** Zastav čas v okamžiku $`t_0`$ a nakresli teplotu podél celé tyče: graf funkce
  $`x \mapsto u(x, t_0)`$. Je to obyčejná funkce jedné proměnné. Říkejme jí **profil** teploty.
- **Teploměr.** Přilož teploměr na jedno místo $`x_0`$ a zapisuj, co ukazuje: graf funkce
  $`t \mapsto u(x_0, t)`$. Zase obyčejná funkce jedné proměnné, tentokrát času.

Celou funkci $`u(x, t)`$ si můžeš představit jako film: každé políčko je jedna fotka (profil
v jednom čase), a když políčka pustíš za sebou, vidíš, jak se teplo po tyči rozlévá. Nebo jako
mapu: vodorovně poloha, svisle čas, a barva v bodě $`(x, t)`$ říká teplotu. Vodorovný řez mapou
je fotka, svislý řez je záznam teploměru. Přesně takovou mapu ukazuje program.

## 9.2 Parciální derivace

U funkce jedné proměnné jsme se ptali, jak rychle se mění, když posuneme proměnnou o $`dx`$.
U funkce dvou proměnných se můžeme ptát dvakrát: co se stane, když se posuneme **po tyči**,
a co se stane, když **počkáme**.

**Posun po tyči.** Drž čas pevný (díváš se na jednu fotku) a posuň se o nekonečně malý kousek
$`dx`$. Teplota se změní o $`u(x + dx, t) - u(x, t)`$. Poměr

```math
\frac{\partial u}{\partial x} = \frac{u(x + dx,\ t) - u(x,\ t)}{dx}
```

(až na infinitezimál, jako vždycky) je **parciální derivace podle $`x`$**. Pod kalkulovým
mikroskopem je to sklon fotky v místě $`x`$: o kolik stupňů na centimetr teplota stoupá, když jdeš
po tyči doprava.

**Čekání.** Drž místo pevné (teploměr se nehýbe) a počkej okamžik $`dt`$:

```math
\frac{\partial u}{\partial t} = \frac{u(x,\ t + dt) - u(x,\ t)}{dt}
```

je **parciální derivace podle $`t`$**: sklon záznamu teploměru, tedy jak rychle se v místě $`x`$
mění teplota (ve stupních za sekundu).

> **Pravidlo (parciální derivace).** Parciální derivaci podle jedné proměnné spočítáš jako
> obyčejnou derivaci, ve které **všechny ostatní proměnné držíš pevné**, jako by to byly
> konstanty.

Kulaté $`\partial`$ (čti „parciální dé“, „dé kulaté“ nebo „del“) místo rovného $`d`$ připomíná, že
se měnila jen jedna proměnná a ostatní stály. Znak použil už Adrien-Marie Legendre v roce 1786,
ale ujal se až o půl století později díky Carlu Jacobimu.

**Příklad.** Pro $`u(x, t) = x^2\,e^{-t}`$:

```math
\frac{\partial u}{\partial x} = 2x\,e^{-t}
\qquad (e^{-t}\ \text{je při derivování podle}\ x\ \text{konstanta}),
```

```math
\frac{\partial u}{\partial t} = -x^2\,e^{-t}
\qquad (x^2\ \text{je při derivování podle}\ t\ \text{konstanta}).
```

**Příklad z tyče.** Za chvíli uvidíme, že funkce

```math
u(x, t) = 20 + 80\,e^{-0\text{,}0987\,t}\,\sin\!\left(\frac{\pi x}{10}\right)
```

popisuje tyč, která měla na začátku uprostřed $`100\,^\circ\mathrm{C}`$ a na koncích
$`20\,^\circ\mathrm{C}`$. Parciální derivace (ověř si je řetízkovým pravidlem):

```math
\frac{\partial u}{\partial x} = 80\,e^{-0\text{,}0987\,t}\cdot\frac{\pi}{10}\cos\!\left(\frac{\pi x}{10}\right),
\qquad
\frac{\partial u}{\partial t} = -0\text{,}0987\cdot 80\,e^{-0\text{,}0987\,t}\sin\!\left(\frac{\pi x}{10}\right).
```

V místě $`x = 2\text{,}5`$ cm v čase $`t = 5`$ s je $`e^{-0\text{,}0987 \cdot 5} \approx 0\text{,}6105`$ a
$`\sin(\pi/4) = \cos(\pi/4) \approx 0\text{,}7071`$, takže

```math
u \approx 54\text{,}53\,^\circ\mathrm{C},
\qquad
\frac{\partial u}{\partial x} \approx 10\text{,}85\ \frac{^\circ\mathrm{C}}{\text{cm}},
\qquad
\frac{\partial u}{\partial t} \approx -3\text{,}408\ \frac{^\circ\mathrm{C}}{\text{s}}.
```

Čteno lidsky: o centimetr blíž ke středu je teplota asi o $`11`$ stupňů vyšší a teploměr
v tom místě klesá o $`3\text{,}4`$ stupně za sekundu.

**Když se mění obojí.** Co když se posuneš o $`dx`$ **a zároveň** počkáš $`dt`$? Rozdělíme to na dva
kroky: napřed čekání, pak posun.

```math
u(x + dx,\ t + dt) - u(x, t) =
\underbrace{\big[u(x + dx,\ t + dt) - u(x,\ t + dt)\big]}_{\text{posun v čase } t + dt}
+ \underbrace{\big[u(x,\ t + dt) - u(x,\ t)\big]}_{\text{čekání v místě } x}.
```

Druhá závorka je $`\frac{\partial u}{\partial t}\,dt`$. První je $`\frac{\partial u}{\partial x}\,dx`$,
jenže se sklonem v čase $`t + dt`$ místo $`t`$. Ten se od sklonu v čase $`t`$ liší jen o infinitezimál,
a vynásobený $`dx`$ dá infinitezimál druhého řádu, který zahodíme. Výsledek:

> **Věta (úplný diferenciál).**
>
> ```math
> du = \frac{\partial u}{\partial x}\,dx + \frac{\partial u}{\partial t}\,dt.
> ```
>
> Celková změna je součet změn způsobených každou proměnnou zvlášť.

Pod mikroskopem tedy funkce dvou proměnných vypadá jako rovina se dvěma sklony. Tenhle vzorec
si dobře zapamatuj. V lekci 12 ho budeme potřebovat, a uvidíme, že když je jedna z proměnných
náhodná, zahodit druhý řád nesmíme.

## 9.3 Druhá derivace podle x: prohnutí profilu

Parciální derivace jde derivovat znova. Nejdůležitější pro nás bude

```math
\frac{\partial^2 u}{\partial x^2} = \frac{\partial}{\partial x}\left(\frac{\partial u}{\partial x}\right),
```

druhá derivace podle $`x`$ při pevném čase: jak rychle se mění sklon fotky, když jdeš po tyči.
(Stejně jako v lekci 7 to není skutečný podíl, jen zkratka pro „derivuj dvakrát“.)

Co znamená geometricky? Kde je $`\partial^2 u/\partial x^2 < 0`$, sklon směrem doprava klesá:
profil je **vypouklý nahoru** jako kopec. Kde je $`\partial^2 u/\partial x^2 > 0`$, je profil
**prohnutý dolů** jako dolík. Kde je nulová, je profil (pod mikroskopem i trochu dál) rovný.

Pro rovnici vedení tepla je nejdůležitější jiný pohled: **druhá derivace porovnává teplotu
s průměrem sousedů**. Vezmi tři body fotky vzdálené $`\Delta x`$ od sebe: $`x - \Delta x`$, $`x`$
a $`x + \Delta x`$. Teplota mezi prostředním a pravým bodem vzroste zhruba o sklon uprostřed
pravého úseku krát $`\Delta x`$, mezi levým a prostředním zhruba o sklon uprostřed levého úseku
krát $`\Delta x`$. Rozdíl těch dvou přírůstků:

```math
\big[u(x + \Delta x) - u(x)\big] - \big[u(x) - u(x - \Delta x)\big]
\approx \Big[\text{sklon vpravo} - \text{sklon vlevo}\Big]\,\Delta x
\approx \frac{\partial^2 u}{\partial x^2}\,\Delta x \cdot \Delta x,
```

protože sklon se mezi středy obou úseků (vzdálenými o $`\Delta x`$) změní zhruba o
$`\frac{\partial^2 u}{\partial x^2}\,\Delta x`$. Levá strana je $`u(x + \Delta x) + u(x - \Delta x) - 2u(x)`$, takže

> **Pravidlo (druhá derivace a sousedé).**
>
> ```math
> \frac{\partial^2 u}{\partial x^2} \approx \frac{u(x + \Delta x) - 2u(x) + u(x - \Delta x)}{(\Delta x)^2}
> = \frac{2}{(\Delta x)^2}\left[\frac{u(x + \Delta x) + u(x - \Delta x)}{2} - u(x)\right].
> ```
>
> Je kladná, když je bod **chladnější než průměr sousedů** (dolík), a záporná, když je
> **teplejší** (kopec).

Ověř si to na $`u = x^2`$: pro libovolné $`\Delta x`$ je $`(x + \Delta x)^2 - 2x^2 + (x - \Delta x)^2 = 2(\Delta x)^2`$, takže vzorec dá přesně $`2`$, což je opravdu druhá derivace $`x^2`$.

**Pod silnějším mikroskopem.** Proč jsme tu počítali s obyčejným $`\Delta x`$, a ne s nekonečně
malým $`dx`$? S $`dx`$ se v součtu $`u(x + dx) - 2u(x) + u(x - dx)`$ všechny členy prvního řádu
odečtou a zbude jen veličina **druhého** řádu. Kdybychom pravidlo „druhý řád zahazujeme“
použili mechanicky, zbyla by nula. Pravidlo ale ve skutečnosti zní: **zahazujeme řády vyšší
než ten nejnižší, který ve výrazu zůstal.** Obvykle je to první řád, tady druhý. Musíme se
tedy dívat silnějším mikroskopem, který ukáže $`(dx)^2`$ a zahodí až $`(dx)^3`$. Pak platí

```math
u(x + dx) - 2u(x) + u(x - dx) = \frac{\partial^2 u}{\partial x^2}\,(dx)^2.
```

Odtud pochází i zápis druhé derivace. Čitatel je rozdíl dvou sousedních přírůstků,
$`\big[u(x + dx) - u(x)\big] - \big[u(x) - u(x - dx)\big]`$, tedy „diferenciál diferenciálu“
$`d(du)`$, zkráceně $`d^2u`$. Jmenovatel je $`(dx)^2`$, zkráceně $`dx^2`$. (Ověř si to na $`u = x^3`$:
roznásob $`(x + dx)^3 - 2x^3 + (x - dx)^3`$ a dostaneš přesně $`6x\,(dx)^2`$, kde $`6x`$ je druhá
derivace $`x^3`$.) Na tohle zpřesnění pravidla si vzpomeň v lekci 12. Tam se nám jeden člen,
který vypadá jako člen druhého řádu, zahodit nepodaří.

V příkladu z tyče je $`\frac{\partial^2 u}{\partial x^2} = -\left(\frac{\pi}{10}\right)^2 \cdot 80\,e^{-0\text{,}0987\,t}\sin\!\left(\frac{\pi x}{10}\right)`$, v bodě $`(2\text{,}5;\ 5)`$ asi
$`-3\text{,}408\ ^\circ\mathrm{C}/\mathrm{cm}^2`$. Záporná, protože profil je kopec. A všimni si, že vyšla
stejně jako $`\partial u/\partial t`$. To není náhoda.

## 9.4 Teplo v tyči a jeho tok

Z lekce 4 víme tři věci. **Teplota** říká, jak je něco teplé. **Teplo** je energie, která sama
od sebe teče z teplejšího do studenějšího. A **tepelná kapacita** říká, kolik tepla je potřeba
na ohřátí o jeden stupeň: věc, která přijme teplo $`dQ`$, se ohřeje o $`dQ/C`$.

Tyč si představ zabalenou do dobré izolace, takže teplo nemůže unikat bokem do vzduchu. Může
jen téct **podél tyče**. Kolik ho teče, popíše **tepelný tok** $`q(x, t)`$: množství tepla, které
v čase $`t`$ projde za sekundu průřezem tyče v místě $`x`$, počítané **zleva doprava**. Když teplo
teče doleva, je tok záporný.

Na čem tok závisí? Představ si dva sousední plátky tyče ve vzdálenosti $`\Delta x`$, s teplotami
lišícími se o $`\Delta u`$. Podle lekce 4 teče mezi nimi teplo tím rychleji, čím větší je rozdíl
teplot. A čím blíž jsou, tím snáz teplo přejde: tenkou stěnou hrnku cítíš horký čaj hned,
tlustou stěnou skoro vůbec. Tok je tedy úměrný $`\Delta u/\Delta x`$, a pro plátky nekonečně
blízko $`\partial u/\partial x`$:

> **Fourierův zákon.** Tepelný tok v tyči je
>
> ```math
> q = -K\,\frac{\partial u}{\partial x}.
> ```
>
> Teplo teče z kopce teploty dolů, tím rychleji, čím je kopec strmější.

Konstanta $`K`$ říká, jak dobře tyč vede teplo (měděná výborně, dřevěná špatně, a tlustá tyč
víc než tenká). Minus je tam proto, že teplo teče **proti** stoupání teploty: když teplota
doprava stoupá ($`\partial u/\partial x > 0`$), teče teplo doleva ($`q < 0`$). Na rovném profilu
($`\partial u/\partial x = 0`$) neteče nic, i kdyby byla tyč rozpálená. Teplo nezajímá teplota
sama, jen její **rozdíly**.

Zbývá tepelná kapacita. Dvakrát delší kousek tyče potřebuje na ohřátí dvakrát víc tepla, takže
kousek délky $`dx`$ má kapacitu $`c\,dx`$, kde $`c`$ je kapacita jednoho centimetru tyče.

## 9.5 Rovnice vedení tepla

Teď rozložíme tyč na nekonečně tenké plátky a jeden z nich, mezi $`x`$ a $`x + dx`$, budeme
pozorovat po dobu $`dt`$. Do plátku zleva přiteče teplo $`q(x, t)\,dt`$ a vpravo z něj odteče
$`q(x + dx, t)\,dt`$. Bokem nic (izolace). Teplo plátku se tedy změní o

```math
dQ = \big[q(x, t) - q(x + dx, t)\big]\,dt = -\frac{\partial q}{\partial x}\,dx\,dt,
```

protože rozdíl toku na pravém a levém okraji plátku je při pevném čase
$`\frac{\partial q}{\partial x}\,dx`$. Plátek má kapacitu $`c\,dx`$, takže se jeho teplota změní o

```math
du = \frac{dQ}{c\,dx} = -\frac{1}{c}\,\frac{\partial q}{\partial x}\,dt.
```

Šířka plátku $`dx`$ se vykrátila, takže nevadí, že je plátek nekonečně tenký. A protože jsme
celou dobu stáli na jednom místě, je $`du/dt`$ parciální derivace podle času. Nakonec dosadíme
Fourierův zákon: $`\frac{\partial q}{\partial x} = -K\,\frac{\partial^2 u}{\partial x^2}`$.

> **Rovnice vedení tepla.**
>
> ```math
> \frac{\partial u}{\partial t} = D\,\frac{\partial^2 u}{\partial x^2},
> \qquad D = \frac{K}{c}.
> ```
>
> Teplota v místě roste, je-li tam profil prohnutý dolů (místo je chladnější než průměr
> sousedů), a klesá, je-li vypouklý nahoru (teplejší než průměr sousedů).

Rovnice tedy říká něco velice jednoduchého: **každé místo se snaží dorovnat průměr svých
sousedů**, a tím rychleji, čím víc se od něj liší. Kopce teploty se proto snižují, dolíky
zaplňují a profil se vyhlazuje. Je to Newtonův zákon ochlazování z lekce 4, jen místo „okolí“
má každý plátek dva sousedy, a ti se mění taky.

Konstanta $`D`$ se jmenuje **teplotní vodivost** a měří se v $`\mathrm{cm^2/s}`$. Říká, jak rychle se
v látce rozlévá teplota. Měď má asi $`1\text{,}1\ \mathrm{cm^2/s}`$, hliník $`0\text{,}97`$, ocel asi $`0\text{,}12`$,
sklo $`0\text{,}0034`$ a voda (bez míchání) $`0\text{,}0014`$. V příkladech budeme brát $`D = 1\ \mathrm{cm^2/s}`$,
tedy skoro hliníkovou tyč.

Zkontroluj na příkladu z oddílu 9.2: $`\partial u/\partial t \approx -3\text{,}408`$ a
$`\partial^2 u/\partial x^2 \approx -3\text{,}408`$, s $`D = 1`$ rovnice sedí.

**Parciální rovnice.** Rovnice, ve které vystupují parciální derivace podle několika proměnných,
je **parciální diferenciální rovnice**. Ty, které jsme řešili dosud, jsou **obyčejné**. Kolik
potřebuje podmínek? Nestačí znát teplotu v jednom bodě. Potřebujeme:

- **počáteční podmínku**: celý profil $`u(x, 0)`$ na začátku,
- **okrajové podmínky**: co se děje na obou koncích. Buď konce **drží stálou teplotu** (třeba
  jsou ponořené do velkých nádob s vodou), nebo jsou **izolované**: teplo jimi neteče,
  tedy $`q = 0`$ a podle Fourierova zákona $`\partial u/\partial x = 0`$ na koncích.

**Ustálený stav.** Když se teplota přestane měnit, je $`\partial u/\partial t = 0`$, tedy
$`\partial^2 u/\partial x^2 = 0`$: sklon je všude stejný a profil je **přímka**. Drží-li levý konec
$`100\,^\circ\mathrm{C}`$ a pravý $`20\,^\circ\mathrm{C}`$, ustálí se tyč délky $`10`$ cm na
$`u = 100 - 8x`$. Teplo pak protéká tyčí stále stejně rychle z horkého konce do studeného,
ale žádný plátek se už neohřívá ani neochlazuje: kolik do něj přiteče, tolik odteče.
U izolovaných konců teplo nemá kam utéct, takže se tyč ustálí na **konstantní teplotě rovné
průměrné teplotě na začátku**.

**Historická poznámka.** Rovnici odvodil Joseph Fourier (1768–1830). Byl to pozoruhodný muž:
syn krejčího z Auxerre, za revoluce krátce vězněný, s Napoleonem na výpravě v Egyptě, pak
prefekt v Grenoblu. Tam, vedle úředních povinností, zkoumal šíření tepla. Svou práci přečetl
pařížské akademii 21. prosince 1807. Komise, ve které seděli Lagrange a Laplace, ji ale
nepřijala, hlavně kvůli Fourierově metodě řešení, kterou si ukážeme v dalším oddílu. V roce
1811 Fourier poslal rozšířenou práci do soutěže akademie a v lednu 1812 cenu vyhrál, posudek byl
ale pořád chladný. Uznání se
dočkal až s knihou *Analytická teorie tepla* z roku 1822.

## 9.6 Fourierův nápad: rozložit na vlnky

Zkusme uhodnout řešení ve tvaru „tvar krát něco, co slábne v čase“:

```math
u(x, t) = e^{-\lambda t}\,\sin\!\left(\frac{k\pi x}{L}\right),
```

kde $`L`$ je délka tyče a $`k = 1, 2, 3, \ldots`$ Tahle vlnka je na koncích ($`x = 0`$ a $`x = L`$)
nulová, protože $`\sin 0 = \sin(k\pi) = 0`$. Konce tedy drží teplotu $`0`$. Dosaďme do rovnice:

```math
\frac{\partial u}{\partial t} = -\lambda\,u,
\qquad
\frac{\partial^2 u}{\partial x^2} = -\left(\frac{k\pi}{L}\right)^2 u.
```

Rovnice $`\partial u/\partial t = D\,\partial^2 u/\partial x^2`$ platí, právě když

> **Věta (slábnoucí vlnky).** Vlnka $`\sin(k\pi x/L)`$ s konci drženými na nule se nemění tvarem,
> jen slábne:
>
> ```math
> u(x, t) = e^{-\lambda_k t}\,\sin\!\left(\frac{k\pi x}{L}\right),
> \qquad
> \lambda_k = D\left(\frac{k\pi}{L}\right)^2.
> ```

Každá vlnka je tedy jako radioaktivní látka z lekce 3, se svým poločasem $`\ln 2/\lambda_k`$.
Pro naši tyč ($`L = 10`$ cm, $`D = 1`$) je $`\lambda_1 = \pi^2/100 \approx 0\text{,}0987`$ za sekundu
(odtud číslo z oddílu 9.2) a poločas asi $`7\text{,}02`$ sekundy. Vlnka s $`k = 5`$ má pět půlvln,
$`\lambda_5 = 25\,\lambda_1`$, a poločas jen $`0\text{,}281`$ sekundy. **Jemné vlnky mizí mnohem
rychleji**, s druhou mocninou počtu půlvln. Dává to smysl: jemná vlnka má strmé kopce těsně vedle
dolíků, teplo přetéká jen kousek, a tedy rychle.

**Skládání.** Rovnice vedení tepla je **lineární**: $`u`$ a jeho derivace v ní jsou jen
v první mocnině. Proto je součet dvou řešení zase řešení (ověř si to dosazením), stejně jako
součet řešení vynásobených čísly. A k řešení můžeš přičíst i konstantu, protože konstanta má
obě derivace nulové. Tak třeba profil

```math
u(x, 0) = 20 + 60\sin\!\left(\frac{\pi x}{10}\right) + 20\sin\!\left(\frac{5\pi x}{10}\right)
```

s konci na $`20\,^\circ\mathrm{C}`$ (velký kopec s pěti malými vlnkami navrch) se vyvíjí jako

```math
u(x, t) = 20 + 60\,e^{-0\text{,}0987\,t}\sin\!\left(\frac{\pi x}{10}\right)
+ 20\,e^{-2\text{,}467\,t}\sin\!\left(\frac{5\pi x}{10}\right).
```

Po jedné sekundě má velká vlna amplitudu $`60\,e^{-0\text{,}0987} \approx 54\text{,}4\,^\circ\mathrm{C}`$,
skoro stejnou jako na začátku, kdežto malá jen $`20\,e^{-2\text{,}467} \approx 1\text{,}70\,^\circ\mathrm{C}`$.
Vlnky jsou za sekundu skoro pryč a zbyl hladký kopec.

**Fourierovo tvrzení.** Fourier šel mnohem dál. Tvrdil, že **každý** počáteční profil (i se
skoky, jako u tyče, které jsi rozpálil jen střed) jde zapsat jako součet takových vlnek, třeba
nekonečně mnoha. Pak je řešení jednoduché: každá vlnka slábne svým tempem a stačí je sečíst.
Právě tohle Lagrange a Laplace nechtěli přijmout. Jak by součet hladkých vlnek mohl dát profil
se skokem? Fourier měl pravdu (pečlivě to dokázali až matematici po něm), a jeho nápad dnes
najdeš všude: v rozkladu zvuku na tóny, v kompresi hudby i fotek, v analýze otřesů budov.
Takovému součtu vlnek se dnes říká **Fourierova řada**.

Hlavní poučení pro nás: **rovnice vedení tepla vyhlazuje**. Ostré skoky a jemné zoubky zmizí
skoro okamžitě, hrubé kopce pomalu, a nakonec zbude ustálený stav.

## 9.7 Numerické řešení na mřížce

Fourierovy vlnky fungují krásně pro rovnou tyč s jednoduchými konci. Pro složitější úlohy
(nakreslený profil, proměnná vodivost, tvar talíře) se rovnice řeší na počítači. Myšlenka je
stejná jako u odvození, jen plátky nejsou nekonečně tenké.

Rozdělíme tyč na $`N`$ stejných kousků délky $`\Delta x = L/N`$. Teplotu budeme znát jen v **uzlech**
$`x_i = i\,\Delta x`$, $`i = 0, 1, \ldots, N`$. Teplotu v $`i`$-tém uzlu označíme $`u_i(t)`$. Druhou
derivaci nahradíme podle pravidla z oddílu 9.3 sousedy:

```math
\frac{du_i}{dt} = D\,\frac{u_{i+1} - 2u_i + u_{i-1}}{(\Delta x)^2}
= \frac{D}{(\Delta x)^2}\Big[(u_{i+1} - u_i) + (u_{i-1} - u_i)\Big].
```

Druhý zápis je hezky vidět: každý uzel se chová jako hrnek z lekce 4, který se ohřívá nebo
ochlazuje podle rozdílu teplot od **dvou sousedů**. Tak nějak uvažoval i Fourier. A dostali jsme
**soustavu obyčejných diferenciálních rovnic**, jednu pro každý vnitřní uzel, provázaných přes
sousedy. Soustavy umíme z lekce 5 a řešit je umíme po krocích. Nejjednodušší je Eulerova metoda
s krokem $`\Delta t`$:

> **Explicitní schéma pro rovnici vedení tepla.**
>
> ```math
> u_i^{\text{nový}} = u_i + r\,\big(u_{i+1} - 2u_i + u_{i-1}\big),
> \qquad
> r = \frac{D\,\Delta t}{(\Delta x)^2}.
> ```
>
> Krajní uzly drží teplotu konců. (U izolovaných konců si za koncem představíme zrcadlový uzel
> se stejnou teplotou, jako má soused, takže koncem nic neteče.)

„Explicitní“ znamená, že novou teplotu spočítáš přímo ze starých, bez řešení dalších rovnic.
Celý výpočet na mřížce je pak jen opakované „podívej se na sousedy a trochu se k nim přibliž“.

**Příklad.** Tyč $`10`$ cm, $`D = 1\ \mathrm{cm^2/s}`$, $`20`$ kousků po $`\Delta x = 0\text{,}5`$ cm,
krok $`\Delta t = 0\text{,}1`$ s. Pak $`r = 1 \cdot 0\text{,}1/0\text{,}25 = 0\text{,}4`$. Pro profil s jednou vlnou
(oddíl 9.2) dá mřížka po $`10`$ sekundách (100 krocích) uprostřed $`49\text{,}73\,^\circ\mathrm{C}`$,
přesně je to $`20 + 80\,e^{-0\text{,}987} \approx 49\text{,}8\,^\circ\mathrm{C}`$. Shoda na desetinu stupně.

Proč tak dobře? Vlnka $`\sin(\pi x/L)`$ je pro mřížku „přirozený tvar“: schéma ji v každém kroku
jen zmenší, a to $`0\text{,}99015`$-krát. Přesné řešení ji za $`0\text{,}1`$ s zmenší $`e^{-0\text{,}00987} \approx 0\text{,}99018`$-krát. Rozdíl je v páté číslici.

## 9.8 Stabilita: proč teplota vybuchne

Teď zkus prodloužit krok. Nejlépe je to vidět na profilu, kterému budeme říkat **pila**: teploty
v uzlech střídavě nad a pod nějakou hodnotou, $`+A, -A, +A, -A, \ldots`$ (kolem $`20\,^\circ\mathrm{C}`$,
na tom nezáleží). Každý uzel má oba sousedy na opačné straně, takže

```math
u_{i+1} - 2u_i + u_{i-1} = (-A) - 2A + (-A) = -4A
```

pro uzel s hodnotou $`+A`$ (a $`+4A`$ pro uzel s $`-A`$). Nová hodnota je

```math
A + r\cdot(-4A) = (1 - 4r)\,A.
```

Pila se tedy každým krokem násobí číslem $`1 - 4r`$. To známe z lekce 8! Pro $`r \le 1/2`$ je
$`|1 - 4r| \le 1`$ a pila neroste. Pro $`r > 1/2`$ je $`1 - 4r < -1`$: pila v každém kroku obrátí
znaménko a zvětší se. **Vybuchne.**

> **Pravidlo (stabilita explicitního schématu).** Explicitní schéma pro rovnici vedení tepla je
> stabilní, jen když
>
> ```math
> r = \frac{D\,\Delta t}{(\Delta x)^2} \le \frac12,
> \qquad\text{tedy}\qquad
> \Delta t \le \frac{(\Delta x)^2}{2D}.
> ```

Je to přesně pravidlo z oddílu 8.7 v převleku. Pila je nejjemnější vlnka, jakou mřížka unese,
a podle oddílu 9.6 slábne nejrychleji: na mřížce se chová jako rovnice $`dy/dt = -k\,y`$
s $`k = 4D/(\Delta x)^2`$. Eulerova metoda na ni potřebuje krok $`\Delta t < 2/k = (\Delta x)^2/(2D)`$.
Rovnice vedení tepla na mřížce je **tuhá**: nejjemnější vlnky odumírají tak rychle, že nutí
k malému kroku, i když na nich vůbec nezáleží a dávno zmizely.

Pro naši mřížku ($`\Delta x = 0\text{,}5`$ cm, $`D = 1`$) je hranice $`\Delta t = 0\text{,}25/2 = 0\text{,}125`$ s.
S krokem
$`\Delta t = 0\text{,}15`$ s je $`r = 0\text{,}6`$ a čistá pila se každým krokem násobí $`1 - 2\text{,}4 = -1\text{,}4`$.
Nejjemnější vlnka, která se na mřížku vejde, dopadne skoro stejně, násobí se asi $`-1\text{,}385`$.
Za 100 kroků (15 sekund) je to zvětšení asi $`10^{14}`$-krát.

**Odkud se pila vezme?** Profil „horký střed“ má skoky a podle Fouriera obsahuje vlnky všech
jemností, včetně pily. Ta pak roste: po $`1\text{,}5`$ s (10 krocích) je v tyči místy $`76\text{,}7`$ a místy
$`15\text{,}4\,^\circ\mathrm{C}`$ v nesmyslném cik-cak vzoru, po $`3`$ s už $`343\,^\circ\mathrm{C}`$, po $`6`$ s přes sto
tisíc stupňů. A to v tyči, která měla na začátku nejvýš $`100\,^\circ\mathrm{C}`$ a nemá odkud teplo
brát. Ani hladká vlna se nezachrání: zaokrouhlovací chyby z oddílu 8.6 obsahují nepatrnou
příměs pily, ta roste $`1\text{,}385`$-krát za krok, a po dvaceti sekundách klidného chladnutí je výsledek
v tisících stupňů. Nestabilita je zrádná právě tím, že chvíli vypadá všechno v pořádku.

**Cena za jemnost.** Z pravidla plyne nepříjemná věc. Chceš-li dvakrát jemnější mřížku
($`\Delta x`$ poloviční), musíš zkrátit krok **čtyřikrát**. Uzlů je dvakrát víc a kroků čtyřikrát
víc, takže práce je **osmkrát** větší. Proto se pro rovnici vedení tepla často používají
**implicitní** metody, které novou teplotu počítají ze sousedů v **novém** čase. V každém kroku
musí vyřešit soustavu rovnic, ale jsou stabilní pro libovolný krok. Nejznámější je metoda
Johna Cranka a Phyllis Nicolsonové z roku 1947. Rozbor stability po vlnkách, jaký jsme právě
udělali, se jmenuje **von Neumannova analýza** podle Johna von Neumanna, který ji ve čtyřicátých
letech rozvinul.

## Vyzkoušej v programu

V programu vyber lekci **9. Vedení tepla**. Nahoře přepínáš mezi režimy *Tyč v čase*
a *Funkce dvou proměnných*. V obou volíš počáteční teplotu, teploty konců (nebo izolované
konce), teplotní vodivost $`D`$, počet kousků mřížky a krok $`\Delta t`$.

**1. Funkce dvou proměnných.** Přepni na *Funkce dvou proměnných*. Je zvolen profil *jedna vlna*
z oddílu 9.2.

![Mapa teploty u(x, t), fotka a teploměr s parciálními derivacemi](img/l09-mapa.png)

Vlevo je mapa: vodorovně poloha na tyči, svisle čas, barva je teplota (modrá studená, červená
horká). Dole je horký střed, nahoře je už celá tyč na $`20\,^\circ\mathrm{C}`$. Plná vodorovná čára
je fotka v čase $`t_0 = 5`$ s, čárkovaná svislá je teploměr v místě $`x_0 = 2\text{,}5`$ cm. Uprostřed vidíš
oba řezy jako grafy a červeně jejich sklony: $`\partial u/\partial x`$ a $`\partial u/\partial t`$.
V tabulce vpravo jsou hodnoty spočítané z mřížky ($`10\text{,}79`$ a $`-3\text{,}414`$) a ze vzorce
($`10\text{,}85`$ a $`-3\text{,}408`$). Poslední dva řádky, $`\partial u/\partial t`$ a $`D\,\partial^2 u/\partial x^2`$,
se skoro shodují: to je rovnice vedení tepla. Klikni jinam do mapy a ověř, že se shodují všude.

**2. Jedna vlna v čase.** Přepni na *Tyč v čase*. Nad grafem je tyč obarvená podle teploty.
Spusť animaci, nebo posuň čas na $`10`$ s.

![Jedna vlna po 10 sekundách: mřížka a přesné řešení](img/l09-vlna.png)

Šedá čárkovaná je počáteční vlna, modrá je mřížka po $`10`$ sekundách a černá čárkovaná pod ní
přesné řešení. Vrchol je na $`49\text{,}73\,^\circ\mathrm{C}`$, největší odchylka od přesného řešení
$`0\text{,}085\,^\circ\mathrm{C}`$. Tvar se nemění, jen se celý kopec stlačuje k zelené čáře
(ustálený stav $`20\,^\circ\mathrm{C}`$).

**3. Velká a malá vlna.** Zvol *velká a malá vlna* a čas $`1`$ s.

![Velká a malá vlna po jedné sekundě](img/l09-dve-vlny.png)

Malé vlnky (šedá čárkovaná) za jedinou sekundu skoro zmizely, velký kopec se skoro nezměnil.
Vrchol je na $`75\text{,}73\,^\circ\mathrm{C}`$, přesně $`76\text{,}06`$. Tady je mřížka o kousek horší, protože
na pět malých vlnek má jen dvacet kousků. Zkus $`50`$ kousků a krok $`0\text{,}01`$ s.

**4. Horký střed.** Zvol *horký střed*: tyč má $`20\,^\circ\mathrm{C}`$ a prostřední pětina
$`100\,^\circ\mathrm{C}`$. Posuň čas na $`2`$ s.

![Horký střed po dvou sekundách](img/l09-horky-stred.png)

Ostré hrany zmizely okamžitě a teplo se rozlévá do stran ve tvaru zvonu. Uprostřed je
$`50\text{,}21\,^\circ\mathrm{C}`$. Pusť animaci: zvon se rozšiřuje a snižuje, až se teplo konci
vytratí do nádob s vodou o $`20\,^\circ\mathrm{C}`$. Průměrná teplota v tabulce přitom klesá.

**5. Konec ve vroucí vodě.** Zvol *konec ve vroucí vodě*: celá tyč má $`20\,^\circ\mathrm{C}`$ a levý
konec ponoříme do vroucí vody, takže drží $`100\,^\circ\mathrm{C}`$. Posuň čas na $`10`$ s.

![Levý konec ve vroucí vodě po deseti sekundách](img/l09-vrouci-voda.png)

Teplo postupuje do tyče zleva. Uprostřed je po deseti sekundách $`41\text{,}11\,^\circ\mathrm{C}`$
a profil se blíží k zelené přímce $`100 - 8x`$ (uprostřed $`60\,^\circ\mathrm{C}`$). Pohraj si
s teplotami konců: ustálený stav je vždycky přímka mezi nimi.

**6. Izolované konce.** Zvol znovu *horký střed*, zaškrtni *izolované konce* a posuň čas na $`5`$ s.

![Horký střed v izolované tyči po pěti sekundách](img/l09-izolovana.png)

Teď teplo nemá kam utéct. Konce se ohřívají (na konci je už $`31\text{,}98\,^\circ\mathrm{C}`$), střed
chladne ($`40\text{,}04\,^\circ\mathrm{C}`$) a celá tyč se blíží k zelené čáře $`36\,^\circ\mathrm{C}`$.
Průměrná teplota v tabulce je pořád přesně $`36\,^\circ\mathrm{C}`$. Proč zrovna $`36`$, spočítáš
ve cvičení 3. Všimni si i, že profil u izolovaného konce přichází k okraji vodorovně:
$`\partial u/\partial x = 0`$.

**7. Výbuch.** Zruš *izolované konce* a nastav krok $`\Delta t = 0\text{,}15`$ s, čas $`1\text{,}5`$ s.

![Krok 0,15 s je delší než hranice 0,125 s](img/l09-vybuch.png)

Program hlásí $`r = 0\text{,}6 > 1/2`$. Místo hladkého zvonu je tu cik-cak: nejvýš $`76\text{,}7`$, nejníž
$`15\text{,}36\,^\circ\mathrm{C}`$, tedy méně než teplota, kterou tyč kdy měla. Barvy tyče nahoře
skáčou od kousku ke kousku. Pusť animaci a sleduj, jak pila roste, až uletí z grafu. Pak zkus
$`\Delta t = 0\text{,}125`$ (přesně na hranici) a $`0\text{,}12`$.

**8. Nakresli si vlastní teplotu.** Vrať čas na nulu a táhni myší v grafu. Nakreslený profil se
stane počáteční teplotou (v nabídce se objeví *vlastní*). Nakresli třeba dva hrby, zub nebo
schody a pusť animaci. Ať nakreslíš cokoli, zoubky zmizí první.

## Kontrolní otázky

**1.** Co znamená $`\partial u/\partial t`$ v místě $`x = 3`$ cm pro člověka s teploměrem?

<details><summary>Řešení</summary>

Je to rychlost, jakou se mění údaj teploměru přiloženého v místě $`x = 3`$ cm (ve stupních za
sekundu). Kladná znamená, že se tam tyč ohřívá, záporná, že chladne.

</details>

**2.** Spočítej $`\partial u/\partial x`$ a $`\partial u/\partial t`$ pro $`u(x, t) = 5x + 3t^2 + xt`$.

<details><summary>Řešení</summary>

Podle $`x`$ (čas je konstanta): $`\partial u/\partial x = 5 + t`$. Podle $`t`$ ($`x`$ je konstanta):
$`\partial u/\partial t = 6t + x`$.

</details>

**3.** Na vrcholu kopce teploty je $`\partial^2 u/\partial x^2 < 0`$. Co se tam podle rovnice
vedení tepla děje s teplotou?

<details><summary>Řešení</summary>

$`\partial u/\partial t = D\,\partial^2 u/\partial x^2 < 0`$: teplota tam klesá. Vrchol je teplejší než
průměr sousedů, teplo z něj odtéká do stran a kopec se snižuje.

</details>

**4.** Proč je ve Fourierově zákoně $`q = -K\,\partial u/\partial x`$ znaménko minus?

<details><summary>Řešení</summary>

Teplo teče z teplejšího do studenějšího, tedy proti směru, kterým teplota stoupá. Když teplota
doprava stoupá ($`\partial u/\partial x > 0`$), teče teplo doleva, a tok počítaný zleva doprava je
záporný.

</details>

**5.** Proč je ustálený stav tyče s konci drženými na stálých teplotách přímka?

<details><summary>Řešení</summary>

V ustáleném stavu je $`\partial u/\partial t = 0`$, takže $`\partial^2 u/\partial x^2 = 0`$. Sklon profilu
se tedy podél tyče nemění a funkce se stálým sklonem je přímka. Prochází teplotami obou konců.

</details>

**6.** Kolikrát rychleji slábne vlnka $`\sin(3\pi x/L)`$ než $`\sin(\pi x/L)`$?

<details><summary>Řešení</summary>

$`\lambda_k = D\,(k\pi/L)^2`$ roste s druhou mocninou $`k`$, takže $`\lambda_3/\lambda_1 = 9`$. Vlnka se
třemi půlvlnami slábne devětkrát rychleji (má devětkrát kratší poločas).

</details>

**7.** Mřížka má $`\Delta x = 0\text{,}2`$ cm a $`D = 1\ \mathrm{cm^2/s}`$. Jaký nejdelší krok smí mít
explicitní schéma?

<details><summary>Řešení</summary>

$`\Delta t \le (\Delta x)^2/(2D) = 0\text{,}04/2 = 0\text{,}02`$ s.

</details>

**8.** Proč je rovnice vedení tepla na mřížce tuhá?

<details><summary>Řešení</summary>

Nejjemnější vlnka mřížky (pila) slábne velmi rychle, rychlostí asi $`4D/(\Delta x)^2`$. Eulerova metoda
proto potřebuje krok kratší než $`(\Delta x)^2/(2D)`$ po celou dobu výpočtu, i když pila dávno zmizela
a zbyly jen pomalé hladké kopce. Přesně to je tuhost z lekce 8.

</details>

## Cvičení

**1. Úplný diferenciál.** Pro $`u(x, t) = x^2 t + 3t`$ spočítej $`\partial u/\partial x`$,
$`\partial u/\partial t`$ a $`\partial^2 u/\partial x^2`$. Pak spočítej přímo
$`u(1 + dx,\ 2 + dt) - u(1, 2)`$ a ověř, že po zahození infinitezimálů druhého řádu dostaneš
$`du = \frac{\partial u}{\partial x}\,dx + \frac{\partial u}{\partial t}\,dt`$.

<details><summary>Řešení</summary>

$`\partial u/\partial x = 2xt`$, $`\partial u/\partial t = x^2 + 3`$, $`\partial^2 u/\partial x^2 = 2t`$.
V bodě $`(1;\ 2)`$: $`\partial u/\partial x = 4`$, $`\partial u/\partial t = 4`$.

Přímo: $`u(1, 2) = 1 \cdot 2 + 6 = 8`$ a

$`\displaystyle u(1 + dx,\ 2 + dt) = (1 + dx)^2(2 + dt) + 3(2 + dt)`$

$`\displaystyle = (1 + 2\,dx + dx^2)(2 + dt) + 6 + 3\,dt.`$

Roznásobíme: $`2 + dt + 4\,dx + 2\,dx\,dt + 2\,dx^2 + dx^2\,dt + 6 + 3\,dt`$. Zahodíme členy
druhého a vyššího řádu ($`dx\,dt`$, $`dx^2`$, $`dx^2\,dt`$):

$`\displaystyle u(1 + dx,\ 2 + dt) - 8 = 4\,dx + 4\,dt,`$

což je přesně $`\frac{\partial u}{\partial x}\,dx + \frac{\partial u}{\partial t}\,dt = 4\,dx + 4\,dt`$.

</details>

**2. Které funkce jsou řešení?** Rozhodni dosazením, které funkce splňují rovnici vedení tepla
$`\partial u/\partial t = \partial^2 u/\partial x^2`$ (tedy s $`D = 1`$):

a) $`u = x^2 + 2t`$, b) $`u = e^{-t}\sin x`$, c) $`u = e^{-4t}\cos(2x)`$, d) $`u = x\,t`$, e) $`u = 3x + 7`$.

<details><summary>Řešení</summary>

a) $`\partial u/\partial t = 2`$, $`\partial^2 u/\partial x^2 = 2`$. **Ano.**

b) $`\partial u/\partial t = -e^{-t}\sin x`$, $`\partial^2 u/\partial x^2 = -e^{-t}\sin x`$. **Ano.**

c) $`\partial u/\partial t = -4e^{-4t}\cos(2x)`$, $`\partial u/\partial x = -2e^{-4t}\sin(2x)`$,
$`\partial^2 u/\partial x^2 = -4e^{-4t}\cos(2x)`$. **Ano.** (Kosinové vlnky fungují stejně jako
sinové, jen nejsou na koncích nulové; hodí se pro izolované konce.)

d) $`\partial u/\partial t = x`$, $`\partial^2 u/\partial x^2 = 0`$. **Ne** (kromě $`x = 0`$).

e) $`\partial u/\partial t = 0`$, $`\partial^2 u/\partial x^2 = 0`$. **Ano**, je to ustálený stav:
přímka.

</details>

**3. Izolovaná tyč.** Tyč délky $`10`$ cm má $`20\,^\circ\mathrm{C}`$, jen úsek od $`4`$ do $`6`$ cm
má $`100\,^\circ\mathrm{C}`$. Konce jsou izolované. Na jakou teplotu se tyč ustálí? Proč se
u tyče s konci drženými na $`20\,^\circ\mathrm{C}`$ průměrná teplota mění, a jakým směrem?

<details><summary>Řešení</summary>

Izolací ani konci teplo neuniká, takže celkové teplo v tyči se nemění. Každý centimetr tyče má
stejnou kapacitu $`c`$, takže teplo je úměrné součtu (integrálu) teploty přes tyč, a nemění se
tedy ani **průměrná teplota**. Na začátku je:

$`\displaystyle \frac{8 \cdot 20 + 2 \cdot 100}{10} = \frac{160 + 200}{10} = 36\,^\circ\mathrm{C}.`$

Ustálený stav u izolovaných konců je konstantní, takže to musí být $`36\,^\circ\mathrm{C}`$.

Pomocí rovnice: celkové teplo je $`\int_0^{10} c\,u\,dx`$. Jeho změna za $`dt`$ je součet změn plátků,
tedy to, co přiteče levým koncem, minus to, co odteče pravým: $`\big[q(0) - q(10)\big]\,dt`$. Toky
uvnitř tyče se vyruší, protože co jeden plátek ztratí, soused získá. U izolovaných konců jsou oba
toky nulové.

U konců na $`20\,^\circ\mathrm{C}`$ je tyč uvnitř teplejší než konce, profil u levého konce stoupá
($`q(0) < 0`$, teplo teče levým koncem ven) a u pravého klesá ($`q(10) > 0`$, teplo teče ven i tam).
Teplo tyč opouští, průměrná teplota klesá až k $`20\,^\circ\mathrm{C}`$. Program to ukazuje
v tabulce.

</details>

**4. Lžička a tyče.** Vlna z oddílu 9.6 má v hliníkové tyči ($`D = 1\ \mathrm{cm^2/s}`$) délky
$`10`$ cm poločas $`7\text{,}02`$ s. Jaký poločas by měla a) v tyči dvakrát delší, b) v ocelové tyči
($`D = 0\text{,}12\ \mathrm{cm^2/s}`$) délky $`10`$ cm? Proč se kovová lžička v horkém čaji ohřeje až
k ruce rychle, ale ocelový pohrabáč dlouhý metr skoro vůbec?

<details><summary>Řešení</summary>

Poločas je $`\ln 2/\lambda_1 = \ln 2 \cdot L^2/(D\pi^2)`$, tedy úměrný $`L^2/D`$.

a) Dvakrát delší tyč: $`4 \cdot 7\text{,}02 \approx 28\text{,}1`$ s.

b) Ocel: $`7\text{,}02/0\text{,}12 \approx 58\text{,}5`$ s (přesněji $`\ln 2 \cdot 100/(0\text{,}12\,\pi^2)`$).

Doba vyrovnávání roste s **druhou mocninou** délky. Metrový pohrabáč je desetkrát delší než
desetcentimetrová lžička, takže potřebuje stokrát víc času. U oceli to vychází na poločas asi $`5\,900`$ s,
přes hodinu a půl, a mezitím teplo stihne utéct bokem do vzduchu (naše tyč byla izolovaná, pohrabáč ne).

</details>

**5. Přesně na hranici.** Ukaž, že pro $`r = 1/2`$ je nová teplota v uzlu přesně **průměrem
teplot sousedů**. Spočítej jeden krok pro teploty $`20, 30, 70, 40, 20`$ (krajní uzly drží
$`20\,^\circ\mathrm{C}`$). Co je na výsledku podezřelého?

<details><summary>Řešení</summary>

S $`r = \tfrac12`$:

$`\displaystyle u_i^{\text{nový}} = u_i + \tfrac12\,(u_{i+1} - 2u_i + u_{i-1}) = \frac{u_{i+1} + u_{i-1}}{2}.`$

Stará teplota uzlu úplně vypadla. Pro naše hodnoty: druhý uzel $`(20 + 70)/2 = 45`$, třetí
$`(30 + 40)/2 = 35`$, čtvrtý $`(70 + 20)/2 = 45`$. Nové teploty jsou $`20, 45, 35, 45, 20`$.

Podezřelé: nejteplejší uzel ($`70`$) je po jediném kroku **chladnější** než jeho sousedé. Teplo
„přeteklo přes cíl“. Hladké řešení se tak nechová: místo, které je teplejší než sousedé, se k nim
blíží, ale nepřeskočí je. Pila s $`r = 1/2`$ se násobí $`1 - 4r = -1`$: nezvětšuje se, ale ani
nemizí, jen pořád přeskakuje (jako Euler s krokem $`0\text{,}1`$ na $`dy/dt = -20\,y`$ v lekci 8).
Proto se v praxi volí raději $`r`$ znatelně menší než $`\tfrac12`$.

</details>

**6. Jemnější mřížka v programu.** V programu zvol *horký střed*, $`D = 1`$ a $`40`$ kousků mřížky.
Jak dlouhý krok si můžeš dovolit? Co se stane s krokem $`0\text{,}1`$ s? Kolikrát víc práce (uzlů krát
kroků) stojí výpočet do $`60`$ s proti $`20`$ kouskům s krokem $`0\text{,}1`$ s?

<details><summary>Řešení</summary>

$`\Delta x = 10/40 = 0\text{,}25`$ cm, hranice $`\Delta t \le 0\text{,}0625/2 = 0\text{,}03125`$ s. V programu jde
krok nastavovat po $`0\text{,}005`$, takže nejvýš $`0\text{,}03`$ s.

S krokem $`0\text{,}1`$ s je $`r = 0\text{,}1/0\text{,}0625 = 1\text{,}6`$, pila se násobí $`1 - 6\text{,}4 = -5\text{,}4`$ za krok
a výpočet vybuchne téměř okamžitě.

Práce: $`20`$ kousků je $`21`$ uzlů a $`600`$ kroků, tedy $`12\,600`$ výpočtů. $`40`$ kousků je $`41`$ uzlů
a s krokem $`0\text{,}03`$ s $`2000`$ kroků, tedy $`82\,000`$ výpočtů, asi $`6\text{,}5`$-krát víc. Kdyby obě
mřížky jely přesně na hranici stability ($`0\text{,}125`$ s a $`0\text{,}031\,25`$ s), bylo by to dvakrát víc
uzlů a čtyřikrát víc kroků, tedy zhruba osmkrát víc práce.

</details>

## Shrnutí

- **Funkce dvou proměnných** $`u(x, t)`$: teplota v místě $`x`$ v čase $`t`$. **Fotka** (pevný čas)
  a **teploměr** (pevné místo) jsou obyčejné funkce jedné proměnné.
- **Parciální derivace** $`\partial u/\partial x`$, $`\partial u/\partial t`$: derivuješ podle jedné
  proměnné, ostatní držíš pevné. **Úplný diferenciál**:
  $`du = \frac{\partial u}{\partial x}\,dx + \frac{\partial u}{\partial t}\,dt`$.
- **Druhá derivace** $`\partial^2 u/\partial x^2`$ měří prohnutí profilu a porovnává teplotu
  s průměrem sousedů: $`\approx (u_{i+1} - 2u_i + u_{i-1})/(\Delta x)^2`$.
- **Fourierův zákon**: tepelný tok $`q = -K\,\partial u/\partial x`$, teplo teče z kopce teploty dolů.
- **Rovnice vedení tepla** $`\partial u/\partial t = D\,\partial^2 u/\partial x^2`$ plyne z bilance
  tepla v nekonečně tenkém plátku. Potřebuje počáteční profil a okrajové podmínky.
  **Ustálený stav** je přímka (pevné konce), nebo průměrná teplota (izolované konce).
- **Fourierovy vlnky**: $`e^{-\lambda_k t}\sin(k\pi x/L)`$ s $`\lambda_k = D(k\pi/L)^2`$. Jemné vlnky
  mizí rychle, rovnice **vyhlazuje**. Doba vyrovnání roste jako $`L^2/D`$.
- **Explicitní schéma**: $`u_i^{\text{nový}} = u_i + r\,(u_{i+1} - 2u_i + u_{i-1})`$,
  $`r = D\,\Delta t/(\Delta x)^2`$. Je to Eulerova metoda pro soustavu „hrnků“ na mřížce.
- **Stabilita**: jen pro $`r \le \tfrac12`$, tedy $`\Delta t \le (\Delta x)^2/(2D)`$. Jinak pila roste
  $`|1 - 4r|`$-krát za krok a teplota „vybuchne“. Poloviční $`\Delta x`$ znamená osminásobnou práci.

---

Předchozí lekce: [8. Jak přesné jsou numerické metody](08-presnost-numerickych-metod.md) ·
Další lekce: [10. Náhoda](10-nahoda.md)
