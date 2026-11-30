# Lekce 0: Kalkulový mikroskop

*Opakování infinitezimálů, než se pustíme do diferenciálních rovnic.*

## Úvod

Diferenciální rovnice mluví jazykem nekonečně malých změn. Rovnice jako

```math
\frac{dy}{dt} = 0\text{,}05\,y
```

neříká, *kolik* je $`y`$, ale jak rychle se $`y`$ v každém okamžiku mění. Abychom takovým větám
rozuměli, musíme plynně ovládat $`dx`$, $`dy`$ a $`dt`$. Derivace už znáš, takže tahle lekce je
hlavně opakování. Zároveň si v ní nachystáme tři nástroje, bez kterých se v dalších lekcích
neobejdeme:

1. **zahazování infinitezimálů vyšších řádů**,
2. **vzorec $`f(x + dx) = f(x) + f'(x)\,dx`$**, tedy myšlenku, že pod mikroskopem je každá
   hladká křivka přímka,
3. **číslo $`e`$** a jeho vztah k výrazu $`(1 + dx)^{1/dx}`$.

Na konci lekce uvidíš, že ten druhý bod je motorem celé učebnice.

## 0.1 Nekonečně malá čísla

**Infinitezimál** je číslo, které je větší než nula, ale menší než jakékoli kladné reálné číslo.
Menší než $`0\text{,}1`$, menší než $`0\text{,}000\,001`$, menší než $`10^{-1000}`$. Takové číslo mezi reálnými
čísly není, ale nic nám nebrání ho do počtů přibrat. Stejně jako kdysi matematici přibrali
záporná čísla nebo odmocninu z $`-1`$.

Infinitezimály budeme značit $`dx`$, $`dy`$, $`dt`$… Písmeno $`d`$ čti jako „nekonečně malý kousek“:
$`dx`$ je nekonečně malý kousek $`x`$, $`dt`$ nekonečně malý kousek času.

Na čísla se můžeme dívat dvěma způsoby:

- **Pouhým okem** vidíme jen reálná čísla. Čísla $`3`$ a $`3 + dx`$ jsou pro pouhé oko úplně
  stejná.
- **Pod mikroskopem** vidíme, že se $`3`$ a $`3 + dx`$ liší, a to o nekonečně malý kousek $`dx`$.

Čísla, která se liší jen o infinitezimál, nazýváme **nekonečně blízká**. Každé „konečné“ číslo
jako $`3 + dx`$ nebo $`3 - 7\,dx`$ je nekonečně blízko právě jednomu reálnému číslu (tady $`3`$).
To reálné číslo je to, co z něj uvidí pouhé oko.

> **Poznámka k programu.** Počítač s infinitezimály počítat neumí. Program proto místo $`dx`$
> používá malé, ale obyčejné reálné číslo, které budeme značit $`\Delta x`$ (čti „delta x“).
> Řecké $`\Delta`$ je velké D, „konečný rozdíl“. Malé $`d`$ si necháme pro nekonečně malé změny.
> Čím menší $`\Delta x`$ zvolíš, tím víc se program chová jako mikroskop.

## 0.2 Diferenciál: o kolik se změní funkce

Když vstup funkce $`f`$ posuneme z $`x`$ na $`x + dx`$, změní se výstup o

```math
d\big(f(x)\big) = f(x + dx) - f(x).
```

Tomuhle rozdílu se říká **diferenciál** funkce. Když píšeme $`y = f(x)`$, značíme ho prostě $`dy`$.

**Příklad.** Pro $`y = x^2`$ je

```math
dy = (x + dx)^2 - x^2 = x^2 + 2x\,dx + (dx)^2 - x^2 = 2x\,dx + (dx)^2.
```

Ve výsledku jsou dva členy různého druhu. O tom je další oddíl.

## 0.3 Řády infinitezimálů

Člen $`2x\,dx`$ je infinitezimál **prvního řádu**: nějaké obyčejné číslo krát $`dx`$. Člen $`(dx)^2`$
je infinitezimál **druhého řádu**, nekonečně malý kousek nekonečně malého kousku.

Jak moc se liší? Vyděl jeden druhým:

```math
\frac{dx}{(dx)^2} = \frac{1}{dx}.
```

A $`1/dx`$ je *nekonečně velké* číslo (větší než jakékoli reálné číslo; ověř si, proč).
Takže $`(dx)^2`$ je vedle $`dx`$ nekonečněkrát menší.

Představ si **kalkulový mikroskop**: přístroj, který zvětší přesně tolik, aby se z $`dx`$ stala
viditelná délka, třeba centimetr. Pak je $`(dx)^2`$ pořád nekonečněkrát menší než centimetr, takže
ho neuvidíme. A tím spíš ne $`(dx)^3`$. Pro náš mikroskop infinitezimály vyšších řádů prostě
neexistují.

> **Pravidlo (zahazování vyšších řádů).** Když se ve výpočtu sejdou infinitezimály prvního řádu
> s infinitezimály vyšších řádů ($`(dx)^2`$, $`dx\,dy`$, $`(dx)^3`$, …), ty vyšší zahodíme, jako by
> to byly nuly.

Pro $`y = x^2`$ tedy píšeme jednoduše

```math
dy = 2x\,dx.
```

Pravidlo má i „reálnou“ podobu, kterou uvidíš v programu. Vezmi $`x = 1`$ a místo $`dx`$ malá
reálná čísla:

| $`\Delta x`$ | $`2x\,\Delta x`$ | $`(\Delta x)^2`$ | $`\Delta y = 2x\,\Delta x + (\Delta x)^2`$ |
|---|---|---|---|
| $`1`$ | $`2`$ | $`1`$ | $`3`$ |
| $`0\text{,}1`$ | $`0\text{,}2`$ | $`0\text{,}01`$ | $`0\text{,}21`$ |
| $`0\text{,}01`$ | $`0\text{,}02`$ | $`0\text{,}0001`$ | $`0\text{,}0201`$ |

Při každém zmenšení $`\Delta x`$ desetkrát se první člen zmenší desetkrát, ale druhý **stokrát**.
Druhý člen proto v součtu hraje čím dál menší roli. Infinitezimály jsou tenhle trend dotažený
do konce: druhý člen je vedle prvního nekonečněkrát menší.

> **Upozornění do budoucna.** Tohle pravidlo budeme používat v celé učebnici. V lekci 12
> ale potkáme náhodné procesy, u kterých se změna za okamžik $`dt`$ chová jako $`\sqrt{dt}`$.
> Její druhá mocnina je pak $`dt`$, tedy infinitezimál *prvního* řádu, a ten zahodit nesmíme.
> Na tomhle drobném rozdílu stojí celý model Black–Scholes. Zatím si jen zapamatuj, že
> „druhá mocnina malé změny je zanedbatelná“ platí pro hladké funkce, ne obecně.

## 0.4 Derivace a tečna

**Derivace** je poměr dvou infinitezimálních změn:

```math
\frac{dy}{dx} = \frac{f(x + dx) - f(x)}{dx}.
```

Pro $`y = x^2`$ máme $`dy = 2x\,dx`$, takže

```math
\frac{dy}{dx} = \frac{2x\,dx}{dx} = 2x.
```

Derivaci budeme značit Leibnizovým zápisem $`dy/dx`$, nebo zkráceně $`f'(x)`$ či $`y'`$.
Leibnizův zápis má velkou výhodu: chová se jako opravdový zlomek (protože to opravdový zlomek
je), takže s ním můžeme normálně počítat. Například vynásobením $`dx`$ dostaneme

```math
dy = f'(x)\,dx.
```

A protože $`dy = f(x + dx) - f(x)`$, plyne z toho vzorec, který je pro nás nejdůležitější v celé
lekci:

> **Věta (pod mikroskopem je křivka přímka).**
>
> ```math
> f(x + dx) = f(x) + f'(x)\,dx.
> ```
>
> Když se z bodu $`x`$ posuneme o nekonečně malý krok $`dx`$, funkce se změní přesně tak, jako by
> to byla přímka se sklonem $`f'(x)`$. Ta přímka je **tečna**.

Proč je to motor celé učebnice? Představ si, že $`x`$ je čas a $`f`$ popisuje třeba množství peněz
na účtu. Věta říká: *když víš, kolik máš teď ($`f(x)`$) a jak rychle to roste ($`f'(x)`$), víš,
kolik budeš mít o okamžik později.* Diferenciální rovnice nám dá právě tu rychlost růstu. Když
pak větu použijeme znovu o okamžik později, pak zase a zase, poskládáme celé řešení. Tomu se bude říkat
Eulerova metoda (lekce 2).

### Derivace jako rychlost

Když nezávislá proměnná znamená **čas** $`t`$, derivace je **rychlost změny**. Pokud $`s(t)`$ je
vzdálenost auta od domova v kilometrech a $`t`$ čas v hodinách, pak

```math
\frac{ds}{dt}
```

je rychlost auta v kilometrech za hodinu. Za okamžik $`dt`$ ujede auto $`ds = \frac{ds}{dt}\,dt`$
kilometrů. Leibnizův zápis hlídá i jednotky: km lomeno h.

## 0.5 Pravidla v kostce

Všechna pravidla už znáš, takže jen připomenutí. U každého si všimni, jak v odvození zahazujeme
vyšší řády.

**Součet a násobek.** $`d(u + v) = du + dv`$ a $`d(c\,u) = c\,du`$ pro konstantu $`c`$.

**Součin.** Když se $`u`$ změní na $`u + du`$ a $`v`$ na $`v + dv`$:

```math
d(uv) = (u + du)(v + dv) - uv = u\,dv + v\,du + du\,dv = u\,dv + v\,du.
```

Člen $`du\,dv`$ je druhého řádu, takže zmizel.

**Řetízkové pravidlo.** Když $`y`$ závisí na $`u`$ a $`u`$ na $`x`$, pak

```math
\frac{dy}{dx} = \frac{dy}{du} \cdot \frac{du}{dx},
```

což je v Leibnizově zápisu obyčejné krácení zlomků.

**Tabulka derivací**, kterou budeme potřebovat:

| funkce | derivace |
|---|---|
| $`x^n`$ | $`n x^{n-1}`$ |
| $`e^x`$ | $`e^x`$ |
| $`\ln x`$ | $`1/x`$ |
| $`\sin x`$ | $`\cos x`$ |
| $`\cos x`$ | $`-\sin x`$ |

## 0.6 Číslo e

Exponenciála se v diferenciálních rovnicích objevuje pořád, takže si připomeneme, odkud se
bere číslo $`e`$.

Vezmi funkci $`y = b^x`$ pro nějaký základ $`b > 0`$. Její diferenciál je

```math
dy = b^{x + dx} - b^x = b^x \left(b^{dx} - 1\right),
\qquad\text{takže}\qquad
\frac{dy}{dx} = b^x \cdot \frac{b^{dx} - 1}{dx}.
```

Zlomek vpravo nezávisí na $`x`$. Derivace exponenciály je tedy *ta samá exponenciála* krát
nějaká konstanta. Ta konstanta je sklon grafu v bodě $`x = 0`$ (dosaď $`x = 0`$ a ověř si to).

Číslo **$`e`$** je ten jediný základ, pro který je tahle konstanta rovna $`1`$, neboli pro který
má graf $`y = e^x`$ v nule sklon přesně $`1`$. Pak

```math
\frac{d\left(e^x\right)}{dx} = e^x.
```

Exponenciála $`e^x`$ je svou vlastní derivací. Funkce, která roste přesně tak rychle, jak je
velká: přesně to bude řešení nejjednodušší diferenciální rovnice v lekci 1.

Ze sklonu $`1`$ v nule plyne $`\frac{e^{dx} - 1}{dx} = 1`$, tedy

```math
e^{dx} = 1 + dx.
```

Umocníme obě strany na $`1/dx`$ (nekonečně velké číslo):

```math
e = (1 + dx)^{1/dx}.
```

Pouhým okem to znamená: pro velké $`n`$ je $`(1 + 1/n)^n \approx e`$. Ověř si na kalkulačce:

| $`n`$ | $`(1 + 1/n)^n`$ |
|---|---|
| $`1`$ | $`2`$ |
| $`10`$ | $`2\text{,}5937`$… |
| $`100`$ | $`2\text{,}7048`$… |
| $`1000`$ | $`2\text{,}7169`$… |
| $`1\,000\,000`$ | $`2\text{,}718280`$… |
| $`e`$ | $`2\text{,}718281`$… |

Stejným postupem (zkus si to v cvičení 4) vyjde i obecnější vzorec

```math
\left(1 + \frac{x}{n}\right)^n \approx e^x \quad\text{pro velké } n.
```

V lekci 3 z něj vyroste spojité úročení.

**Logaritmus.** Přirozený logaritmus $`\ln`$ je k $`e^x`$ inverzní: $`y = \ln x`$ znamená $`x = e^y`$.
Jeho derivaci odvodíme Leibnizovým zápisem. Z $`x = e^y`$ plyne $`dx = e^y\,dy = x\,dy`$, takže

```math
\frac{dy}{dx} = \frac{1}{x}.
```

## 0.7 Druhá derivace

Derivace derivace se jmenuje **druhá derivace** a značí se $`f''(x)`$, $`y''`$ nebo

```math
\frac{d^2 y}{dx^2}.
```

Pozor, tenhle zápis **není** skutečný zlomek. Je to jen zkratka za „$`d`$ (podle $`x`$) z $`dy/dx`$“.
Pro $`y = x^3`$ je $`y' = 3x^2`$ a $`y'' = 6x`$.

Druhá derivace měří, jak se mění sklon, tedy jak moc je graf zakřivený. V programu ji potkáš
nepřímo. Když se díváš mikroskopem se skutečným (ne nekonečně malým) krokem $`\Delta x`$,
odchylka křivky od tečny je zhruba

```math
\tfrac12 f''(x)\,(\Delta x)^2.
```

Proto se při zmenšení kroku desetkrát odchylka zmenší asi stokrát. Odkud se tam bere ta
$`\tfrac12`$, pochopíme v lekci 12. Teď si jen všimni, že odchylka je úměrná $`(\Delta x)^2`$,
tedy „druhého řádu“.

## Vyzkoušej v programu

Spusť program a v levém panelu vyber **0. Kalkulový mikroskop**.

**1. Bez zvětšení.** Funkce je $`y = x^2`$, bod $`x_0 = 1`$, zvětšení $`1\times`$, takže krok je
$`\Delta x = 1`$. Bod $`P`$ leží na grafu v $`x_0`$, bod $`Q`$ o krok dál. Zelené úsečky jsou $`\Delta x`$
a $`\Delta y`$, přerušovaná čára je tečna v bodě $`P`$. Červená úsečka ukazuje, o kolik se křivka
od tečny odchýlila.

![Mikroskop bez zvětšení](img/l00-mikroskop-1.png)

Křivka se od tečny viditelně odchyluje. Tečna předpovídá změnu $`2`$, skutečná změna je $`3`$
a odchylka je $`1`$.

**2. Zvětšení 10×.** Posuň posuvník *zvětšení* na $`10\times`$. Krok je teď $`\Delta x = 0\text{,}1`$.

![Mikroskop se zvětšením 10×](img/l00-mikroskop-10.png)

Mezi křivkou a tečnou je pořád malá mezera, ale sklon sečny $`\Delta y / \Delta x = 2\text{,}1`$ je
už blízko sklonu tečny $`2`$.

**3. Zvětšení 100×.** Krok $`\Delta x = 0\text{,}01`$.

![Mikroskop se zvětšením 100×](img/l00-mikroskop-100.png)

Křivka a tečna splývají v jednu čáru. Odchylka je jen $`0\text{,}0001`$. Shrnuto:

| zvětšení | $`\Delta x`$ | $`\Delta y`$ | $`\Delta y/\Delta x`$ | odchylka od tečny |
|---|---|---|---|---|
| $`1\times`$ | $`1`$ | $`3`$ | $`3`$ | $`1`$ |
| $`10\times`$ | $`0\text{,}1`$ | $`0\text{,}21`$ | $`2\text{,}1`$ | $`0\text{,}01`$ |
| $`100\times`$ | $`0\text{,}01`$ | $`0\text{,}0201`$ | $`2\text{,}01`$ | $`0\text{,}0001`$ |

Krok se pokaždé zmenší $`10\times`$, odchylka $`100\times`$. Poslední řádek tabulky v programu
(„odchylka / $`(\Delta x)^2`$“) je pořád $`1`$, což je přesně $`\tfrac12 f''(1) = \tfrac12 \cdot 2`$.

**4. Exponenciála.** Přepni funkci na $`y = e^x`$, nastav $`x_0 = 0`$ a zvětšení $`100\times`$.

![Exponenciála v nule pod mikroskopem](img/l00-exponenciala.png)

Sklon tečny je přesně $`1`$: to je definice čísla $`e`$. Sklon sečny je $`1\text{,}005`$ a s rostoucím
zvětšením se k $`1`$ blíží dál.

**5. Experimentuj.** Zkus $`y = x^2`$ v bodě $`x_0 = 0`$: tečna je vodorovná a pod mikroskopem
se z paraboly stane vodorovná přímka. Zkus $`y = \sin x`$ v různých bodech. Ať zvolíš cokoli,
při dostatečném zvětšení se křivka vždycky narovná.

## Kontrolní otázky

**1.** Je $`5 + dx`$ reálné číslo? Jaké reálné číslo z něj uvidí pouhé oko?

<details><summary>Řešení</summary>

Není: je větší než $`5`$, ale menší než $`5 + r`$ pro každé kladné reálné $`r`$, a takové reálné
číslo neexistuje. Je nekonečně blízko číslu $`5`$, takže pouhé oko uvidí $`5`$.

</details>

**2.** Které číslo je větší, $`dx`$, nebo $`(dx)^2`$? Kolikrát?

<details><summary>Řešení</summary>

Větší je $`dx`$, protože $`\frac{dx}{(dx)^2} = \frac{1}{dx}`$. Je tedy $`1/dx`$ krát větší, což je
nekonečně mnohokrát.

</details>

**3.** Ve výrazu $`d(x^2) = 2x\,dx + (dx)^2`$ zahazujeme $`(dx)^2`$. Proč nemůžeme zahodit
i $`2x\,dx`$ (pro $`x \neq 0`$)?

<details><summary>Řešení</summary>

Protože $`2x\,dx`$ je infinitezimál prvního řádu, tedy ten, který mikroskop ukazuje a o který
nám jde. Zahazovat smíme jen to, co je vedle zbytku nekonečněkrát menší. $`(dx)^2`$ je
nekonečněkrát menší než $`2x\,dx`$, ale $`2x\,dx`$ vedle ničeho většího nestojí. Kdybychom ho
zahodili, dostali bychom $`dy = 0`$ a derivace by byla vždycky nula.

</details>

**4.** Co říká vzorec $`f(x + dx) = f(x) + f'(x)\,dx`$ geometricky?

<details><summary>Řešení</summary>

Že na nekonečně malém úseku od $`x`$ do $`x + dx`$ se graf funkce shoduje se svou tečnou, tedy
s přímkou se sklonem $`f'(x)`$ procházející bodem $`(x, f(x))`$. Pod kalkulovým mikroskopem je
hladká křivka přímka.

</details>

**5.** V programu změníš zvětšení z $`10\times`$ na $`1000\times`$. Kolikrát se zmenší krok
$`\Delta x`$? Kolikrát zhruba odchylka křivky od tečny?

<details><summary>Řešení</summary>

Krok se zmenší $`100\times`$ (z $`0\text{,}1`$ na $`0\text{,}001`$). Odchylka je úměrná $`(\Delta x)^2`$,
takže se zmenší zhruba $`100^2 = 10\,000\times`$.

</details>

**6.** Proč $`\dfrac{d^2y}{dx^2}`$ není opravdový zlomek, když $`\dfrac{dy}{dx}`$ je?

<details><summary>Řešení</summary>

$`dy/dx`$ je podíl dvou skutečných infinitezimálů $`dy`$ a $`dx`$. Zápis $`d^2y/dx^2`$ je jen zkratka
za „derivace funkce $`dy/dx`$ podle $`x`$“. Nic jako $`d^2 y`$ ani $`dx^2`$ tu nedělíme.

</details>

**7.** Jaký sklon má graf funkce $`y = e^x`$ v bodě $`x = 0`$? Proč na tom tolik záleží?

<details><summary>Řešení</summary>

Sklon je $`1`$. Právě tím je číslo $`e`$ definované, a díky tomu vychází $`\frac{d}{dx} e^x = e^x`$,
tedy exponenciála je svou vlastní derivací.

</details>

**8.** Kolik je $`(3 + dx)^2`$?

<details><summary>Řešení</summary>

$`(3 + dx)^2 = 9 + 6\,dx + (dx)^2 = 9 + 6\,dx`$ (člen $`(dx)^2`$ je druhého řádu, takže ho
zahodíme).

</details>

## Cvičení

**1.** Spočítej z definice $`d(x^3)`$ a odvoď z něj derivaci funkce $`x^3`$.

<details><summary>Řešení</summary>

Roznásob $`(x + dx)^3`$ (třeba jako $`(x + dx)^2 (x + dx)`$):

$`\displaystyle (x + dx)^3 = x^3 + 3x^2\,dx + 3x\,(dx)^2 + (dx)^3.`$

Pak

$`\displaystyle d(x^3) = (x + dx)^3 - x^3 = 3x^2\,dx + 3x\,(dx)^2 + (dx)^3 = 3x^2\,dx,`$

protože $`3x\,(dx)^2`$ je druhého řádu a $`(dx)^3`$ třetího. Derivace je

$`\displaystyle \frac{d(x^3)}{dx} = \frac{3x^2\,dx}{dx} = 3x^2.`$

</details>

**2.** Odvoď derivaci funkce $`y = 1/x`$ (pro $`x \neq 0`$).

<details><summary>Řešení</summary>

$`\displaystyle dy = \frac{1}{x + dx} - \frac{1}{x} = \frac{x - (x + dx)}{x(x + dx)} = \frac{-dx}{x^2 + x\,dx}.`$

Ve jmenovateli je $`x^2 + x\,dx`$. To je obyčejné číslo $`x^2`$ plus infinitezimál, a dělit
číslem nekonečně blízkým $`x^2`$ je pro mikroskop totéž jako dělit $`x^2`$. (Rozdíl, který tím
vznikne, je druhého řádu; zkus si to rozmyslet.) Takže

$`\displaystyle dy = -\frac{dx}{x^2},`$

$`\displaystyle \frac{dy}{dx} = -\frac{1}{x^2}.`$

To sedí s pravidlem $`\frac{d}{dx} x^n = n x^{n-1}`$ pro $`n = -1`$.

</details>

**3.** Pomocí pravidla pro součin spočítej derivaci $`y = x^2 e^x`$.

<details><summary>Řešení</summary>

S $`u = x^2`$ a $`v = e^x`$ je $`du = 2x\,dx`$ a $`dv = e^x\,dx`$, takže

$`\displaystyle dy = u\,dv + v\,du = x^2 e^x\,dx + e^x \cdot 2x\,dx = (x^2 + 2x)\,e^x\,dx,`$

$`\displaystyle \frac{dy}{dx} = (x^2 + 2x)\,e^x.`$

</details>

**4.** Ukaž, že pro velké $`n`$ platí $`\left(1 + \frac{x}{n}\right)^n \approx e^x`$. Pak
spočítej na kalkulačce $`\left(1 + \frac{0\text{,}05}{12}\right)^{12}`$ a porovnej s $`e^{0\text{,}05}`$.

*Nápověda:* napiš $`\frac{x}{n} = \frac{1}{m}`$ (tedy $`n = m x`$) a použij $`(1 + 1/m)^m \approx e`$.

<details><summary>Řešení</summary>

Pro $`x > 0`$: když je $`n`$ velké, je velké i $`m = n/x`$. Pak

$`\displaystyle \left(1 + \frac{x}{n}\right)^n = \left(1 + \frac{1}{m}\right)^{m x}`$

$`\displaystyle = \left[\left(1 + \frac{1}{m}\right)^{m}\right]^x \approx e^x.`$

(Pro $`x < 0`$ funguje stejný postup, jen je $`m`$ velké záporné číslo. I pro takové $`m`$ platí
$`(1 + 1/m)^m \approx e`$, i když to tu nedokazujeme. Pro $`x = 0`$ jsou obě strany rovny $`1`$.)

Numericky:

$`\displaystyle \left(1 + \frac{0\text{,}05}{12}\right)^{12} \approx 1\text{,}051\,162,`$

$`\displaystyle e^{0\text{,}05} \approx 1\text{,}051\,271.`$

Liší se až na čtvrtém desetinném místě, přitom $`n = 12`$ není nijak velké číslo. V lekci 3 uvidíš,
že tohle jsou přesně úroky při úrokové sazbě 5 % ročně: připisované měsíčně a připisované
„v každém okamžiku“.

</details>

**5.** *(Experiment s programem.)* Nastav funkci $`y = x^3`$, bod $`x_0 = 1`$ a postupně zvětšení
$`1\times`$, $`10\times`$, $`100\times`$. Zapiš si $`\Delta y`$, odchylku od tečny a hodnotu
„odchylka / $`(\Delta x)^2`$“. Ukaž výpočtem, že poslední hodnota je přesně $`3 + \Delta x`$,
a vysvětli, k čemu se blíží.

<details><summary>Řešení</summary>

Program ukáže:

| zvětšení | $`\Delta x`$ | $`\Delta y`$ | odchylka | odchylka / $`(\Delta x)^2`$ |
|---|---|---|---|---|
| $`1\times`$ | $`1`$ | $`7`$ | $`4`$ | $`4`$ |
| $`10\times`$ | $`0\text{,}1`$ | $`0\text{,}331`$ | $`0\text{,}031`$ | $`3\text{,}1`$ |
| $`100\times`$ | $`0\text{,}01`$ | $`0\text{,}030301`$ | $`0\text{,}000301`$ | $`3\text{,}01`$ |

Výpočet: podle cvičení 1 (teď s reálným $`\Delta x`$, takže nic nezahazujeme) je

$`\displaystyle \Delta y = (1 + \Delta x)^3 - 1 = 3\,\Delta x + 3\,(\Delta x)^2 + (\Delta x)^3.`$

Tečna v bodě $`1`$ má sklon $`3`$, takže předpovídá změnu $`3\,\Delta x`$. Odchylka je

$`\displaystyle \Delta y - 3\,\Delta x = 3\,(\Delta x)^2 + (\Delta x)^3,`$

$`\displaystyle \frac{\text{odchylka}}{(\Delta x)^2} = 3 + \Delta x.`$

Pro malé $`\Delta x`$ se to blíží $`3`$. To je $`\tfrac12 f''(1)`$, protože $`f''(x) = 6x`$ a
$`\tfrac12 \cdot 6 = 3`$, jak slibuje oddíl 0.7.

</details>

**6.** Najdi rovnici tečny ke grafu $`y = e^x`$ v bodě $`x = 1`$. Čím je ta tečna zajímavá?

<details><summary>Řešení</summary>

V bodě $`x = 1`$ je hodnota $`e`$ a sklon také $`e`$ (derivace $`e^x`$ je $`e^x`$). Tečna je přímka
procházející bodem $`(1, e)`$ se sklonem $`e`$:

$`\displaystyle y = e + e\,(x - 1) = e\,x.`$

Zajímavé je, že prochází počátkem $`(0, 0)`$. Tečna k exponenciále v bodě $`1`$ míří přesně do
počátku souřadnic. (Ověř si to v programu: $`y = e^x`$, $`x_0 = 1`$, zvětšení $`1\times`$.)

</details>

## Shrnutí

- **Infinitezimál** $`dx`$ je větší než nula a menší než každé kladné reálné číslo. Pouhým okem
  ho nevidíme, kalkulovým mikroskopem ano.
- **Diferenciál:** $`d\big(f(x)\big) = f(x + dx) - f(x)`$.
- **Vyšší řády zahazujeme:** $`(dx)^2`$, $`du\,dv`$ apod. jsou vedle infinitezimálů prvního řádu
  nekonečně malé, počítáme s nimi jako s nulou. (Výjimku potkáme v lekci 12.)
- **Derivace** je podíl $`\dfrac{dy}{dx}`$. Když je proměnnou čas, je to rychlost změny.
- **Pod mikroskopem je křivka přímka:** $`f(x + dx) = f(x) + f'(x)\,dx`$.
- **Číslo $`e`$:** graf $`e^x`$ má v nule sklon $`1`$, proto $`\dfrac{d}{dx}e^x = e^x`$,
  $`e^{dx} = 1 + dx`$ a $`e = (1 + dx)^{1/dx}`$. Pro velké $`n`$ je
  $`\left(1 + \frac{x}{n}\right)^n \approx e^x`$.
- **Logaritmus:** $`\dfrac{d}{dx} \ln x = \dfrac{1}{x}`$.
- S reálným krokem $`\Delta x`$ se křivka od tečny odchýlí zhruba o $`\tfrac12 f''(x)\,(\Delta x)^2`$.

---

Další lekce: [1. Co je diferenciální rovnice](01-co-je-diferencialni-rovnice.md)
