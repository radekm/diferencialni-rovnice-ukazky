# Lekce 7: Rovnice 2. řádu: kmitání

*Závaží na pružině, Newtonův zákon od úplného začátku a proč tlumič v autě nedovolí kolu
poskakovat.*

## Úvod

Kmitá spousta věcí: houpačka, struna kytary, most ve větru, kolo auta na nerovné silnici,
ručička vah, než se ustálí. Všechny tyhle pohyby popisuje v jednoduchém přiblížení stejná
rovnice. Je to první **rovnice druhého řádu**, kterou potkáme: nevystupuje v ní jen rychlost
změny, ale i **rychlost změny rychlosti**.

Abychom tu rovnici sestavili, potřebujeme trochu fyziky. Vezmeme ji od úplného začátku:
poloha, rychlost, zrychlení, síla, hmotnost a Newtonův zákon. Pak uvidíme, že rovnice druhého
řádu je ve skutečnosti soustava dvou rovnic prvního řádu, kterou umíme z lekce 5. A kmitání
bez tlumení je naše staré známé kroužení.

## 7.1 Poloha, rychlost, zrychlení

Představ si závaží, které se pohybuje po přímce (třeba po stole doleva a doprava). Jeho
**polohu** popíšeme jedním číslem $`x`$: vzdáleností od nějakého pevného bodu v metrech, kladně
doprava, záporně doleva. Poloha se mění s časem, takže je to funkce $`x(t)`$, čas měříme
v sekundách.

**Rychlost** říká, jak rychle se poloha mění:

```math
v = \frac{dx}{dt}.
```

Za okamžik $`dt`$ urazí závaží $`dx = v\,dt`$. Jednotkou rychlosti je metr za sekundu (m/s). Rychlost
má znaménko: kladná znamená pohyb doprava, záporná doleva. (Rychloměr v autě ukazuje jen
velikost rychlosti, směr nezná.)

**Zrychlení** říká, jak rychle se mění rychlost:

```math
a = \frac{dv}{dt} = \frac{d}{dt}\left(\frac{dx}{dt}\right) = \frac{d^2x}{dt^2}.
```

Jednotkou je metr za sekundu za sekundu, $`\mathrm{m/s^2}`$. Auto, které se z klidu rozjede na
$`10`$ m/s (36 km/h) za 5 sekund, má zrychlení $`2\ \mathrm{m/s^2}`$: každou sekundu přidá 2 m/s.
Brzdění je záporné zrychlení (když jedeš doprava).

**Pozor na zápis.** Symbol $`\dfrac{d^2x}{dt^2}`$ je **druhá derivace** a není to skutečný podíl
dvou čísel. Je to zkratka pro „derivace derivace“: napřed spočítáš $`v = dx/dt`$ a pak $`dv/dt`$.
Pod mikroskopem to vypadá takhle: za okamžik $`dt`$ se poloha změní o $`dx = v\,dt`$ a rychlost
o $`dv = a\,dt`$. Dvojka nahoře a dole jen připomíná, že se derivuje dvakrát. Zkráceně píšeme
$`x''`$ (dvě čárky).

## 7.2 Síla, hmotnost a Newtonův zákon

**Síla** je to, čím do něčeho tlačíš nebo za něco táhneš. Má směr (doprava nebo doleva, u nás
znaménko) a velikost, která se měří v **newtonech** (N). Pro představu: stogramová tabulka
čokolády tlačí do dlaně silou asi 1 newton.

**Hmotnost** říká, jak těžké je těleso rozpohybovat nebo zastavit. Prázdný nákupní vozík
roztlačíš lehce, plný naložený vozík stejným strčením rozjedeš mnohem pomaleji. Měří se
v kilogramech (kg). (V běžné řeči se hmotnost plete s váhou. Na Měsíci bys vážil šestkrát
méně, ale plný vozík bys rozjížděl stejně ztěžka. Hmotnost je ta druhá vlastnost.)

Jak spolu souvisí síla a pohyb? Odpověď dal Isaac Newton v knize *Principia* z roku 1687:

> **Newtonův zákon.** Síla $`F`$ působící na těleso o hmotnosti $`m`$ mu dává zrychlení
>
> ```math
> F = m\,a = m\,\frac{d^2x}{dt^2}.
> ```

(Newton to sám napsal slovy a trochu jinak. V dnešním tvaru $`F = m\,a`$ zákon zapsal až
Leonhard Euler kolem roku 1750.)

Dvojnásobná síla dává dvojnásobné zrychlení; dvojnásobná hmotnost poloviční. Jednotka newton
je právě taková síla, která kilogramu dá zrychlení $`1\ \mathrm{m/s^2}`$.

Všimni si, co ten zákon **neříká**: neříká, že síla je potřeba k pohybu. Síla mění *rychlost*,
ne polohu. Bez síly se těleso pohybuje dál stejnou rychlostí. Tohle bylo kdysi revoluční:
Aristotelés učil, že všechno, co se pohybuje, musí něco tlačit, a že bez síly se věci zastaví.
V každodenním životě to tak vypadá, protože skoro všude působí tření. Na ledě nebo ve vesmíru
je vidět, že Newton měl pravdu.

## 7.3 Pružina

Upevni pružinu jedním koncem ke stěně a na druhý konec připevni závaží, které může klouzat po
stole bez tření. Když pružina není natažená ani stlačená, závaží stojí v **rovnovážné poloze**.
Tam položíme $`x = 0`$.

Vytáhni závaží doprava o $`x`$. Pružina ho táhne zpátky doleva. Zkušenost (a pečlivá měření)
říká, že pro ne moc velká natažení je síla pružiny úměrná natažení:

> **Hookův zákon.** Pružina natažená o $`x`$ působí silou
>
> ```math
> F = -k\,x.
> ```
>
> Konstanta $`k`$ je **tuhost** pružiny (v N/m), minus říká, že síla míří zpět k rovnováze.

Tvrdá pružina v autě má velkou tuhost, gumička malou. Když závaží odtlačíš doleva ($`x < 0`$), je
síla kladná a tlačí ho doprava, zase zpět k rovnováze.

**Historická poznámka.** Robert Hooke svůj zákon v roce 1676 nejdřív zveřejnil jako přesmyčku
„ceiiinosssttuv“, aby si zajistil prvenství, a nikdo mu přitom nemohl myšlenku ukrást. Až o dva
roky později prozradil řešení: latinsky *ut tensio, sic vis*, „jaké natažení, taková síla“.

Newtonův zákon a Hookův zákon dohromady:

```math
m\,\frac{d^2x}{dt^2} = -k\,x.
```

To je **rovnice druhého řádu**: vystupuje v ní druhá derivace. Kolik potřebuje počátečních
podmínek? Představ si závaží vytažené o $`20`$ cm. Jak se bude pohybovat? To záleží i na tom,
jestli ho pustíš z klidu, nebo do něj při puštění ještě strčíš. Rovnice druhého řádu potřebuje
**dvě** počáteční podmínky: polohu $`x(0)`$ i rychlost $`v(0)`$.

## 7.4 Harmonické kmitání

Hledáme funkci, jejíž druhá derivace je $`-\frac{k}{m}`$ krát ona sama. Takové funkce známe:
kosinus a sinus. Pro $`x = \cos(\omega t)`$ je podle řetízkového pravidla

```math
\frac{dx}{dt} = -\omega\sin(\omega t),
\qquad
\frac{d^2x}{dt^2} = -\omega^2\cos(\omega t) = -\omega^2\,x.
```

To je naše rovnice, když $`\omega^2 = k/m`$. Stejně to funguje pro $`\sin(\omega t)`$ (ověř si to)
a pro jejich součet s libovolnými koeficienty.

> **Věta (harmonický oscilátor).** Řešení rovnice $`m\,x'' = -k\,x`$ s počátečními podmínkami
> $`x(0) = x_0`$, $`v(0) = v_0`$ je
>
> ```math
> x(t) = x_0\cos(\omega t) + \frac{v_0}{\omega}\sin(\omega t),
> \qquad
> \omega = \sqrt{\frac{k}{m}}.
> ```

(Ověř počáteční podmínky: v $`t = 0`$ je $`\cos 0 = 1`$, $`\sin 0 = 0`$, takže $`x(0) = x_0`$; derivace
je $`-x_0\,\omega\sin(\omega t) + v_0\cos(\omega t)`$, tedy $`v(0) = v_0`$.)

Kosinus se opakuje, když $`\omega t`$ vzroste o $`2\pi`$. Závaží se tedy vrací do stejného stavu
s **periodou**

```math
T = \frac{2\pi}{\omega} = 2\pi\sqrt{\frac{m}{k}}.
```

Číslu $`\omega`$ se říká **úhlová frekvence** (jednotka 1/s). Z periody je vidět:

- **Těžší závaží kmitá pomaleji**, ale jen s odmocninou: čtyřnásobná hmotnost, dvojnásobná
  perioda.
- **Tužší pružina kmitá rychleji.**
- **Perioda nezávisí na rozkmitu.** Závaží vytažené o 20 cm i o 2 cm se vrátí za stejnou dobu.
  Větší rozkmit znamená delší cestu, ale taky větší sílu a vyšší rychlost, a obojí se přesně
  vyrovná.

**Příklad.** Závaží $`m = 1`$ kg na pružině s tuhostí $`k = 4`$ N/m. Pak $`\omega = 2`$ a perioda
$`T = \pi \approx 3\text{,}14`$ s. Když závaží vytáhneme o $`0\text{,}2`$ m a pustíme z klidu, je
$`x(t) = 0\text{,}2\cos(2t)`$. Po půl periodě je v $`-0\text{,}2`$ m (na druhé straně), po celé zpátky.

**Historická poznámka.** Podle legendy si devatenáctiletý Galileo Galilei v roce 1583 v katedrále
v Pise všiml, že lustr houpající se ve větru se kýve pořád stejně dlouho, ať je rozkmit velký
nebo malý. Měřil to vlastním tepem. Kyvadlo se pro malé výchylky chová přesně jako závaží na
pružině (cvičení 6), a právě tahle nezávislost periody na rozkmitu z něj později udělala
srdce přesných hodin.

## 7.5 Převod na soustavu a energie

Rovnici druhého řádu převedeme na soustavu dvou rovnic prvního řádu jednoduchým trikem:
rychlost prohlásíme za samostatnou neznámou.

```math
\frac{dx}{dt} = v,
\qquad
\frac{dv}{dt} = -\frac{k}{m}\,x.
```

První rovnice je definice rychlosti, druhá Newtonův zákon. Stav závaží je bod $`(x, v)`$ ve fázové
rovině z lekce 5. Pro $`k/m = 1`$ je to přesně kroužení $`x' = v`$, $`v' = -x`$ (jen s opačným
směrem otáčení). Trajektorie jsou kružnice, a pro jiné $`k/m`$ elipsy.

> **Pravidlo.** Každou rovnici druhého řádu $`x'' = f(t, x, x')`$ jde převést na soustavu dvou
> rovnic prvního řádu zavedením $`v = x'`$. Proto stačí umět numericky řešit soustavy prvního
> řádu. Přesně tak to dělá i program.

**Energie.** Co se při kmitání zachovává? Fyzika na to má slovo **energie**: schopnost něco
vykonat, třeba něco roztlačit nebo zvednout. Natažená pružina v sobě má energii uloženou
(když ji pustíš, rozpohybuje závaží). Pohybující se závaží má energii taky (když narazí, něco
posune). Měří se v joulech (J). Pro náš oscilátor:

```math
E = \underbrace{\tfrac12\,m\,v^2}_{\text{pohybová}} + \underbrace{\tfrac12\,k\,x^2}_{\text{v pružině}}.
```

Ověříme pod mikroskopem, že se nemění. Diferenciál (podle $`d(u^2) = 2u\,du`$):

```math
dE = m\,v\,dv + k\,x\,dx = m\,v\left(-\frac{k}{m}\,x\,dt\right) + k\,x\,(v\,dt) = 0.
```

Energie jen přelévá z pružiny do pohybu a zpět. V krajní poloze stojí závaží na místě a všechna
energie je v pružině; v rovnovážné poloze je pružina volná a všechna energie je v pohybu. Je to
neměnná veličina, jakou jsme v lekci 5 hledali u dravce a kořisti, a její vrstevnice jsou ty
elipsy.

**Příklad.** Závaží z předchozího příkladu vytažené o $`0\text{,}2`$ m má energii
$`\tfrac12 \cdot 4 \cdot 0\text{,}2^2 = 0\text{,}08`$ J. Při průchodu rovnováhou je to všechno pohybová
energie: $`\tfrac12 \cdot 1 \cdot v^2 = 0\text{,}08`$, takže $`v = 0\text{,}4`$ m/s. To je největší rychlost,
kterou závaží má, a souhlasí se vzorcem: $`x_0\,\omega = 0\text{,}2 \cdot 2 = 0\text{,}4`$.

## 7.6 Tlumení

Skutečné kmity časem ustanou. Závaží brzdí vzduch, tření, a v tlumiči auta píst, který se
musí prodírat olejem. Nejjednodušší model brzdné síly: je úměrná rychlosti a míří proti pohybu,
$`F = -c\,v`$. Konstanta $`c`$ (v kg/s) je **tlumení**. Newtonův zákon teď zahrne obě síly:

> **Tlumený oscilátor.**
>
> ```math
> m\,x'' + c\,x' + k\,x = 0.
> ```

Energie se už nezachovává. Stejný výpočet jako výše dá

```math
\frac{dE}{dt} = -c\,v^2 \leq 0,
```

(ověř si to: do $`dv`$ teď přibude člen $`-\frac{c}{m}\,v\,dt`$). Tlumení energii odebírá (mění ji
v teplo) tím rychleji, čím rychleji se závaží pohybuje.

**Hledání řešení.** U rovnic tohoto typu se osvědčuje hádat exponenciálu $`x = e^{\lambda t}`$.
Pak $`x' = \lambda e^{\lambda t}`$, $`x'' = \lambda^2 e^{\lambda t}`$ a po dosazení a vydělení
$`e^{\lambda t}`$ (které není nikdy nula):

```math
m\,\lambda^2 + c\,\lambda + k = 0.
```

Z diferenciální rovnice se stala obyčejná kvadratická rovnice, **charakteristická rovnice**.
Její diskriminant je $`c^2 - 4mk`$ a o všem rozhodne srovnání $`c`$ s **kritickým tlumením**
$`c_{\text{krit}} = 2\sqrt{k\,m}`$. Pro naše závaží ($`m = 1`$, $`k = 4`$) je $`c_{\text{krit}} = 4`$ kg/s.

**Silné tlumení** ($`c > c_{\text{krit}}`$). Charakteristická rovnice má dva záporné kořeny
$`\lambda_1, \lambda_2`$ a řešení je $`x = C_1 e^{\lambda_1 t} + C_2 e^{\lambda_2 t}`$: součet dvou
rozpadů z lekce 3. Závaží nekmitá, plíží se k rovnováze. Pro $`c = 10`$ jsou kořeny
$`\lambda = -5 \pm \sqrt{21}`$, tedy $`-0\text{,}417`$ a $`-9\text{,}583`$. Rychlý člen brzy zmizí a zbude
pomalý, $`e^{-0\text{,}417 t}`$: závaží se do rovnováhy vrací dlouho, jako by se brodilo medem.

**Kritické tlumení** ($`c = c_{\text{krit}}`$). Kvadratická rovnice má jediný (dvojnásobný) kořen
$`\lambda = -c/(2m)`$. Druhé řešení je pak $`t\,e^{\lambda t}`$ (ověříš v cvičení 3). Pro
$`c = 4`$ a závaží vytažené o $`0\text{,}2`$ m z klidu vyjde $`x = (0\text{,}2 + 0\text{,}4\,t)\,e^{-2t}`$.

**Slabé tlumení** ($`c < c_{\text{krit}}`$). Diskriminant je záporný a charakteristická rovnice
nemá žádné reálné řešení. (Kdo zná komplexní čísla, ví, že tu jsou komplexní kořeny; my je
nepotřebujeme.) Závaží kmitá, ale rozkmit se zmenšuje. Řešení je

```math
x(t) = e^{-\alpha t}\big(A\cos(\omega_d t) + B\sin(\omega_d t)\big),
\qquad
\alpha = \frac{c}{2m},
\qquad
\omega_d = \sqrt{\frac{k}{m} - \alpha^2}.
```

(ověříš v cvičení 4). Je to harmonické kmitání vynásobené rozpadem $`e^{-\alpha t}`$ z lekce 3.
Ve fázové rovině je to spirála z lekce 5. Pro $`c = 0\text{,}4`$: $`\alpha = 0\text{,}2`$,
$`\omega_d = \sqrt{4 - 0\text{,}04} \approx 1\text{,}99`$, perioda $`2\pi/\omega_d \approx 3\text{,}157`$ s (o kousek
delší než bez tlumení). Za každou periodu klesne rozkmit na $`e^{-0\text{,}2 \cdot 3\text{,}157} \approx 0\text{,}532`$, skoro na polovinu, a po deseti sekundách je obálka kmitů $`0\text{,}2\,e^{-2} \approx 0\text{,}027`$ m.

**K čemu je to dobré.** Kolo auta je závaží na pružině. Bez tlumičů by auto po každém výmolu
dlouho poskakovalo. Se silným tlumením by kolo po přejetí hrbolu nestihlo včas sjet zpátky na
silnici. Tlumiče osobních aut mívají tlumení zhruba na čtvrtině až polovině kritického: kolo
po výmolu jednou či dvakrát malinko zakmitá, ale rychle se uklidní. Kritické tlumení je **nejslabší tlumení, při kterém závaží nepřekmitne**. Stejně se
ladí zavírače dveří nebo ručičky měřicích přístrojů a vah. Jemnost, která se hodí znát:
o trochu slabší tlumení vrátí závaží do těsné blízkosti rovnováhy ještě o chlup dřív, za cenu
nepatrného překmitnutí (cvičení 5).

## Vyzkoušej v programu

V programu vyber lekci **7. Kmitání**. Nahoře je animace (stěna, pružina, závaží), dole vlevo
graf polohy v čase a vpravo fázová rovina (poloha, rychlost). Tlačítkem *Spustit* se animace
rozběhne; posuvníkem *čas t* můžeš čas posouvat ručně.

**1. Kmitání bez tlumení.** Je nastaveno $`m = 1`$ kg, $`k = 4`$ N/m, bez tlumení, $`x(0) = 0\text{,}2`$ m,
$`v(0) = 0`$ a čas $`0\text{,}6`$ s.

![Závaží na pružině bez tlumení](img/l07-pruzina.png)

Závaží je v poloze $`0\text{,}0725`$ m a pohybuje se doleva. Červená šipka je síla pružiny: míří
k rovnováze (čárkovaná čára). Graf polohy je kosinusovka s periodou $`3\text{,}142`$ s, ve fázové
rovině obíhá bod po elipse. Energie je pořád $`0\text{,}08`$ J. V tabulce si všimni, že poloha spočítaná
numericky a vzorcem z oddílu 7.4 se shoduje.

Spusť animaci. Pak zvětši hmotnost na $`4`$ kg: perioda vzroste na dvojnásobek ($`6\text{,}283`$ s).
Zkus i jiný počáteční rozkmit: perioda se nezmění.

**2. Slabé tlumení.** Nastav tlumení na $`0\text{,}4`$ kg/s (a vrať hmotnost na $`1`$ kg).

![Tlumené kmity s c = 0,4 kg/s](img/l07-tlumeni.png)

Kmity se zmenšují a vejdou se do oranžové obálky $`\pm A\,e^{-\alpha t}`$. Ve fázové rovině je
spirála. Perioda tlumených kmitů je $`3\text{,}157`$ s. Na 1 % počátečního rozkmitu (2 mm) se kmity
zmenší až za $`22\text{,}40`$ s. V čase $`2`$ s má závaží jen polovinu původní energie.

**3. Kritické tlumení.** Klikni na tlačítko *kritické* (nastaví $`c = 4`$ kg/s).

![Kritické tlumení](img/l07-kriticke.png)

Závaží se vrací do rovnováhy bez jediného kmitu, na 1 % za $`3\text{,}32`$ s. Trajektorie ve fázové
rovině vede rovnou do počátku.

**4. Silné tlumení.** Nastav tlumení na $`10`$ kg/s.

![Silné tlumení](img/l07-silne.png)

Závaží se zase vrací bez kmitů, ale pomalu: na 1 % až za $`11\text{,}14`$ s. Silnější tlumič není
lepší tlumič.

## Kontrolní otázky

**1.** Auto zpomalí z $`20`$ m/s na $`0`$ za $`4`$ sekundy. Jaké má zrychlení?

<details><summary>Řešení</summary>

Rychlost se změní o $`-20`$ m/s za $`4`$ s, tedy $`a = -20/4 = -5\ \mathrm{m/s^2}`$. Záporné znaménko
znamená brzdění (při jízdě v kladném směru).

</details>

**2.** Proč potřebuje rovnice $`m\,x'' = -k\,x`$ dvě počáteční podmínky?

<details><summary>Řešení</summary>

Rovnice určuje zrychlení, ne rychlost. Ze samotné polohy nevíme, jak rychle a kterým směrem se
závaží zrovna pohybuje. Potřebujeme znát polohu i rychlost. Ve fázové rovině: stav je bod
$`(x, v)`$, a ten má dvě souřadnice.

</details>

**3.** Kolikrát se změní perioda, když závaží vyměníš za čtyřikrát těžší? A když vezmeš
čtyřikrát tužší pružinu?

<details><summary>Řešení</summary>

$`T = 2\pi\sqrt{m/k}`$. Čtyřikrát těžší závaží: perioda $`\sqrt4 = 2`$-krát delší. Čtyřikrát tužší
pružina: perioda dvakrát kratší.

</details>

**4.** Závaží vytáhneš dvakrát dál než předtím. Jak se změní perioda a jak energie?

<details><summary>Řešení</summary>

Perioda se nezmění, nezávisí na rozkmitu. Energie $`\tfrac12 k x_0^2`$ vzroste čtyřikrát (je
úměrná druhé mocnině výchylky).

</details>

**5.** Kde je při kmitání bez tlumení závaží nejrychlejší a kde stojí?

<details><summary>Řešení</summary>

Nejrychlejší je při průchodu rovnovážnou polohou ($`x = 0`$): pružina tam nemá žádnou energii,
takže všechna energie je pohybová. Stojí (na okamžik) v krajních polohách, kde je všechna
energie v pružině.

</details>

**6.** Převeď rovnici $`x'' = -9\,x`$ na soustavu prvního řádu.

<details><summary>Řešení</summary>

S $`v = x'`$: $`\dfrac{dx}{dt} = v`$, $`\dfrac{dv}{dt} = -9\,x`$.

</details>

**7.** Co se děje s energií tlumeného oscilátoru? Kdy ubývá nejrychleji?

<details><summary>Řešení</summary>

Ubývá rychlostí $`c\,v^2`$ (mění se v teplo). Nejrychleji ve chvílích, kdy je rychlost
největší, tedy při průchodu rovnováhou. V krajních polohách ($`v = 0`$) na okamžik neubývá vůbec.

</details>

**8.** Závaží $`m = 2`$ kg, pružina $`k = 8`$ N/m, tlumení $`c = 6`$ kg/s. Bude kmitat?

<details><summary>Řešení</summary>

Kritické tlumení je $`2\sqrt{8 \cdot 2} = 8`$ kg/s. Je $`c = 6 < 8`$, takže tlumení je slabé
a závaží bude kmitat s ubývajícím rozkmitem.

</details>

## Cvičení

**1.** Vyřeš $`x'' = -9\,x`$ s $`x(0) = 0`$, $`v(0) = 0\text{,}6`$. Jaký je rozkmit a perioda?

<details><summary>Řešení</summary>

$`\omega = \sqrt9 = 3`$. Podle věty z oddílu 7.4:

$`\displaystyle x(t) = 0 \cdot \cos(3t) + \frac{0\text{,}6}{3}\sin(3t) = 0\text{,}2\sin(3t).`$

Rozkmit je $`0\text{,}2`$, perioda $`2\pi/3 \approx 2\text{,}09`$. Závaží startuje z rovnováhy a strčení
ho vynese do vzdálenosti $`0\text{,}2`$. (Kontrola energií: $`\tfrac12 v_0^2 = 0\text{,}18`$ a
$`\tfrac12 \cdot 9 \cdot 0\text{,}2^2 = 0\text{,}18`$, s $`m = 1`$, $`k = 9`$.)

</details>

**2. Kolo auta.** Na jedno kolo připadá čtvrtina auta, $`m = 250`$ kg, a pružina má tuhost
$`k = 25\,000`$ N/m. Jaká je perioda kmitů bez tlumiče? Jaké tlumení by bylo kritické?

<details><summary>Řešení</summary>

$`\omega = \sqrt{25\,000/250} = \sqrt{100} = 10`$ za sekundu, perioda $`T = 2\pi/10 \approx 0\text{,}628`$ s.
Auto bez tlumičů by po výmolu poskakovalo asi třikrát za dvě sekundy. Kritické tlumení:
$`2\sqrt{25\,000 \cdot 250} = 2\sqrt{6\,250\,000} = 2 \cdot 2500 = 5000`$ kg/s.

</details>

**3.** Ověř, že při kritickém tlumení ($`m = 1`$, $`k = 4`$, $`c = 4`$) je $`x = t\,e^{-2t}`$ řešením
rovnice $`x'' + 4x' + 4x = 0`$. Jaké má počáteční podmínky?

<details><summary>Řešení</summary>

Pravidlem pro součin:

$`\displaystyle x' = e^{-2t} - 2t\,e^{-2t} = (1 - 2t)\,e^{-2t},`$

$`\displaystyle x'' = -2\,e^{-2t} - 2(1 - 2t)\,e^{-2t} = (4t - 4)\,e^{-2t}.`$

Dosazení:

$`\displaystyle x'' + 4x' + 4x = \big[(4t - 4) + 4(1 - 2t) + 4t\big]\,e^{-2t} = 0.`$

Počáteční podmínky: $`x(0) = 0`$, $`x'(0) = 1`$. Závaží startuje z rovnováhy rychlostí $`1`$ m/s,
vyjede kousek doprava (nejdál v $`t = 0\text{,}5`$, kde $`x' = 0`$) a vrátí se bez překmitnutí.

</details>

**4.** Ověř, že $`x = e^{-\alpha t}\cos(\omega_d t)`$ řeší tlumenou rovnici, když
$`\alpha = c/(2m)`$ a $`\omega_d^2 = k/m - \alpha^2`$. (Nápověda: vyděl rovnici $`m`$, takže má tvar
$`x'' + 2\alpha\,x' + \omega_0^2\,x = 0`$ s $`\omega_0^2 = k/m`$.)

<details><summary>Řešení</summary>

Označ $`E = e^{-\alpha t}`$, $`C = \cos(\omega_d t)`$, $`S = \sin(\omega_d t)`$. Pravidlem pro součin:

$`\displaystyle x' = -\alpha E C - \omega_d E S,`$

$`\displaystyle x'' = \alpha^2 E C + \alpha\omega_d E S + \alpha\omega_d E S - \omega_d^2 E C`$

$`\displaystyle = (\alpha^2 - \omega_d^2)\,E C + 2\alpha\omega_d\,E S.`$

Dosadíme do $`x'' + 2\alpha x' + \omega_0^2 x`$ a sečteme zvlášť členy s $`EC`$ a s $`ES`$:

- u $`EC`$: $`\alpha^2 - \omega_d^2 - 2\alpha^2 + \omega_0^2 = \omega_0^2 - \alpha^2 - \omega_d^2 = 0`$,
- u $`ES`$: $`2\alpha\omega_d - 2\alpha\omega_d = 0`$.

Všechno se vyruší, takže je to řešení. Se sinem místo kosinu to funguje stejně.

</details>

**5. Ladění tlumiče.** V programu nech $`m = 1`$, $`k = 4`$, $`x(0) = 0\text{,}2`$, $`v(0) = 0`$ a zkoušej
tlumení $`2`$; $`3\text{,}4`$; $`4`$ a $`10`$ kg/s. Zapiš si dobu ustálení na 1 % z tabulky. Které tlumení
vyhraje? Proč pak říkáme, že kritické tlumení je „nejslabší bez překmitnutí“, a ne
„nejrychlejší“?

<details><summary>Řešení</summary>

Doby ustálení: $`c = 2`$: $`4\text{,}39`$ s; $`c = 3\text{,}4`$: $`2\text{,}23`$ s; $`c = 4`$: $`3\text{,}32`$ s; $`c = 10`$:
$`11\text{,}14`$ s. Vyhraje $`c = 3\text{,}4`$, o něco slabší než kritické. Závaží při něm jednou nepatrně
překmitne (asi o $`1\text{,}26`$ mm, to je pod hranicí 1 % = 2 mm), ale k rovnováze dorazí dřív.
Kritické tlumení je hranice, pod kterou se objeví kmity (byť malé); nad ní se závaží vrací čím
dál pomaleji. Co je „nejlepší“, záleží na tom, kolik překmitnutí jsi ochoten snést.

</details>

**6. Kyvadlo.** Kyvadlo délky $`L`$ se pro malé výchylky chová jako závaží na pružině s
$`k/m = g/L`$, kde $`g \approx 9\text{,}81\ \mathrm{m/s^2}`$ je zrychlení, se kterým padají předměty
k zemi (odvození vynecháme). Jak dlouhé musí být kyvadlo, aby jeden kmit tam a zpátky trval
přesně 2 sekundy (každý kyv na jednu stranu 1 sekundu)?

<details><summary>Řešení</summary>

$`T = 2\pi\sqrt{L/g} = 2`$, takže $`\sqrt{L/g} = 1/\pi`$ a

$`\displaystyle L = \frac{g}{\pi^2} \approx \frac{9\text{,}81}{9\text{,}87} \approx 0\text{,}994\ \text{m}.`$

Takovému kyvadlu se říká **sekundové** a je skoro přesně metr dlouhé. Kyvadlové hodiny
sestrojil v roce 1656 Christiaan Huygens a byly to první opravdu přesné hodiny: chybovaly
zhruba o čtvrt minuty za den, starší hodiny o čtvrt hodiny.

</details>

## Shrnutí

- **Rychlost** $`v = dx/dt`$, **zrychlení** $`a = dv/dt = d^2x/dt^2`$ (druhá derivace, ne skutečný
  podíl).
- **Newtonův zákon:** $`F = m\,a`$. Síla mění rychlost, ne polohu.
- **Hookův zákon:** pružina působí silou $`-k\,x`$.
- **Harmonický oscilátor** $`m\,x'' = -k\,x`$: řešení $`x = x_0\cos(\omega t) + \frac{v_0}{\omega} \sin(\omega t)`$, $`\omega = \sqrt{k/m}`$, perioda $`T = 2\pi\sqrt{m/k}`$ nezávisí na rozkmitu.
- Rovnice druhého řádu potřebuje **dvě počáteční podmínky** a převede se na **soustavu**
  $`x' = v`$, $`v' = \ldots`$
- **Energie** $`\tfrac12 m v^2 + \tfrac12 k x^2`$ se bez tlumení zachovává; trajektorie ve fázové
  rovině jsou elipsy.
- **Tlumený oscilátor** $`m\,x'' + c\,x' + k\,x = 0`$: charakteristická rovnice
  $`m\lambda^2 + c\lambda + k = 0`$, kritické tlumení $`c_{\text{krit}} = 2\sqrt{km}`$.
  Slabé tlumení: tlumené kmity s obálkou $`e^{-\alpha t}`$, $`\alpha = c/(2m)`$. Kritické: nejslabší
  tlumení bez překmitnutí. Silné: pomalý návrat bez kmitů.
- Energie tlumeného oscilátoru ubývá rychlostí $`c\,v^2`$.

---

Předchozí lekce: [6. Šíření nemoci (model SIR)](06-sireni-nemoci.md) ·
Další lekce: [8. Jak přesné jsou numerické metody](08-presnost-numerickych-metod.md)
