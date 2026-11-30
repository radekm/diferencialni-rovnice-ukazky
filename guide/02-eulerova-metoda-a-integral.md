# Lekce 2: Eulerova metoda a integrál

*Jak se po směrovém poli projít po malých krocích, a proč je součet nekonečně mnoha
nekonečně malých kroků integrál.*

## Úvod

V lekci 1 jsme viděli, že se řešení nechává unášet směrovým polem: z bodu $`(t, y)`$ se za
okamžik $`dt`$ posune do bodu $`(t + dt,\; y + f(t, y)\,dt)`$. Počítač ani člověk s tužkou ale
nekonečně malé kroky dělat neumí. Co kdybychom místo $`dt`$ vzali malý, ale obyčejný krok
$`\Delta t`$? Dostaneme **Eulerovu metodu**, nejjednodušší způsob, jak diferenciální rovnici
vyřešit numericky.

Když se pak podíváme na rovnice, jejichž pravá strana nezávisí na $`y`$, zjistíme, že Eulerova
metoda sčítá plochy obdélníčků. Odtud je jen krůček k **integrálu**: integrál je přesně ten
součet, jen s nekonečně tenkými obdélníčky. A dozvíme se, jak takový nekonečný součet spočítat
jediným odečtením.

## 2.1 Eulerova metoda

Stojíme v bodě $`(t_0, y_0)`$, kde $`y_0`$ je počáteční podmínka. Rovnice nám řekne sklon
$`f(t_0, y_0)`$. Uděláme krok délky $`\Delta t`$ ve směru tohoto sklonu, jako bychom šli po tečně:

```math
t_1 = t_0 + \Delta t, \qquad y_1 = y_0 + f(t_0, y_0)\,\Delta t.
```

V novém bodě se znovu zeptáme rovnice na sklon a uděláme další krok. Obecně:

> **Eulerova metoda.**
>
> ```math
> t_{n+1} = t_n + \Delta t, \qquad y_{n+1} = y_n + f(t_n, y_n)\,\Delta t.
> ```
>
> Nová hodnota = stará hodnota + sklon × délka kroku.

Je to přesně vzorec $`f(x + dx) = f(x) + f'(x)\,dx`$ z lekce 0, jen s konečným krokem místo
nekonečně malého. Proto je výsledek jen přibližný: během kroku se sklon mění, ale Eulerova metoda
počítá celý krok se sklonem ze začátku.

**Příklad.** Rovnice $`dy/dt = y`$, počáteční podmínka $`y(0) = 1`$, krok $`\Delta t = 0\text{,}5`$. Kolik
je $`y(1)`$?

| $`n`$ | $`t_n`$ | $`y_n`$ | sklon $`f(t_n, y_n) = y_n`$ | další hodnota $`y_n + y_n \cdot 0\text{,}5`$ |
|---|---|---|---|---|
| $`0`$ | $`0`$ | $`1`$ | $`1`$ | $`1\text{,}5`$ |
| $`1`$ | $`0\text{,}5`$ | $`1\text{,}5`$ | $`1\text{,}5`$ | $`2\text{,}25`$ |
| $`2`$ | $`1`$ | $`2\text{,}25`$ | | |

Eulerova metoda dává $`y(1) \approx 2\text{,}25`$. Přesné řešení je $`y = e^t`$ (lekce 1), takže
$`y(1) = e \approx 2\text{,}718`$. Chyba je asi $`0\text{,}47`$, což je hodně.

Proč Euler výsledek podcenil? Řešení $`e^t`$ je čím dál strmější. Na začátku každého kroku je
sklon nejmenší, a Euler s ním počítá celý krok. Každý krok proto trochu zaostane a chyby se
sčítají.

## 2.2 Menší kroky

Zmenšeme krok. Pro rovnici $`dy/dt = y`$ s $`y(0) = 1`$ násobí každý Eulerův krok hodnotu číslem
$`1 + \Delta t`$ (protože $`y_{n+1} = y_n + y_n\,\Delta t = (1 + \Delta t)\,y_n`$). Do času $`1`$ vede
$`1/\Delta t`$ kroků, takže

```math
y(1) \approx (1 + \Delta t)^{1/\Delta t}.
```

| krok $`\Delta t`$ | počet kroků | Euler $`y(1)`$ | chyba $`e - y(1)`$ |
|---|---|---|---|
| $`1`$ | $`1`$ | $`2`$ | $`0\text{,}718`$ |
| $`0\text{,}5`$ | $`2`$ | $`2\text{,}25`$ | $`0\text{,}468`$ |
| $`0\text{,}25`$ | $`4`$ | $`2\text{,}441`$ | $`0\text{,}277`$ |
| $`0\text{,}1`$ | $`10`$ | $`2\text{,}594`$ | $`0\text{,}125`$ |
| $`0\text{,}01`$ | $`100`$ | $`2\text{,}705`$ | $`0\text{,}013`$ |

Poznáváš tabulku? Je to $`(1 + 1/n)^n`$ z lekce 0. Všimni si taky, že když krok zmenšíš
desetkrát, chyba se zmenší zhruba desetkrát. Chyba Eulerovy metody je úměrná délce kroku.
(Tomu se říká, že je to metoda **prvního řádu**. V lekci 8 potkáme metody, jejichž chyba klesá
mnohem rychleji.)

A teď myšlenkový skok. Co když krok zmenšíme na nekonečně malé $`dt`$? Pak je Eulerův krok

```math
y(t + dt) = y(t) + f(t, y)\,dt,
```

a to už není přibližná metoda, ale sama diferenciální rovnice (lekce 0: pod mikroskopem je
křivka přímka, takže krok po tečně je přesný). Pro $`dy/dt = y`$ to dává
$`y(1) = (1 + dt)^{1/dt} = e`$, přesně jak jsme odvodili v lekci 0.

> **Řešení jako nekonečně mnoho kroků.** Přesné řešení diferenciální rovnice je to, co by
> dala Eulerova metoda s nekonečně malým krokem $`dt`$, tedy nekonečně mnoho nekonečně malých
> kroků po směrovém poli.

## 2.3 Když pravá strana nezávisí na y

Teď se podívejme na rovnice ve tvaru

```math
\frac{dy}{dt} = f(t),
```

kde sklon závisí jen na čase, ne na tom, kde řešení zrovna je. (Příklad: v lekci 1 to byla
rovnice $`dy/dt = t`$.) Eulerova metoda z času $`a`$ do času $`b`$ v $`N`$ krocích dá

```math
y_N = y_0 + f(t_0)\,\Delta t + f(t_1)\,\Delta t + \dots + f(t_{N-1})\,\Delta t.
```

Každý člen $`f(t_n)\,\Delta t`$ je výška krát šířka, tedy **plocha obdélníčku** se šířkou
$`\Delta t`$ a výškou $`f(t_n)`$. Celková změna $`y_N - y_0`$ je součet ploch obdélníčků pod grafem
funkce $`f`$. S menšími kroky přiléhají obdélníčky ke grafu čím dál lépe a součet se blíží ploše
pod grafem.

S nekonečně malými kroky $`dt`$ máme nekonečně mnoho nekonečně tenkých obdélníčků. Pod
mikroskopem je graf funkce na intervalu délky $`dt`$ rovný, takže obdélníček vyplní plochu
pod ním přesně (chyba je malý trojúhelníček o ploše řádu $`(dt)^2`$, a ten zahodíme).

Nevadí, že takových zanedbaných trojúhelníčků je nekonečně mnoho? Nevadí. Mezi $`a`$ a $`b`$ se jich
vejde $`(b - a)/dt`$, takže všechny dohromady mají plochu řádu $`\frac{b - a}{dt} \cdot (dt)^2 = (b - a)\,dt`$.
To je pořád infinitezimál, pouhé oko ho nevidí.

## 2.4 Integrál

Pro takový nekonečný součet zavedl Leibniz zvláštní značku:

```math
\int_a^b f(t)\,dt
```

čti „integrál od $`a`$ do $`b`$ z $`f(t)\,dt`$“. Znak $`\int`$ je protažené písmeno S jako *summa*,
součet. Výraz $`f(t)\,dt`$ za ním je jeden typický sčítanec: nekonečně tenký obdélníček na místě
$`t`$. Meze $`a`$ a $`b`$ říkají, od kterého $`t`$ do kterého sčítáme.

> **Definice (integrál).** $`\displaystyle\int_a^b f(t)\,dt`$ je součet všech výrazů $`f(t)\,dt`$
> pro $`t`$ od $`a`$ do $`b`$, kde $`dt`$ je nekonečně malé.

**Plocha pod grafem.** Pokud je $`f`$ kladná, je integrál plocha mezi grafem a osou $`t`$. Kde je
$`f`$ záporná, je i obdélníček $`f(t)\,dt`$ záporný. Plochy pod osou se tedy **odečítají**.

**Nejen plocha.** Integrál sčítá cokoli, co jde rozložit na nekonečně malé kousky. Když auto
jede rychlostí $`v(t)`$ kilometrů za hodinu, ujede za okamžik $`dt`$ (hodin) dráhu $`v(t)\,dt`$
(kilometrů). Během okamžiku se rychlost nestihne změnit, je *lokálně konstantní*. Celá dráha
od času $`a`$ do času $`b`$ je součet:

```math
\text{dráha} = \int_a^b v(t)\,dt.
```

Celý postup integrálního počtu je vždycky stejný: **rozlož** celek na nekonečně malé kousky,
na kterých je všechno konstantní a snadno spočitatelné, a pak je zase **slož** dohromady
integrálem.

**Příklad.** $`\int_0^2 t\,dt`$ je plocha pod přímkou $`f(t) = t`$ od $`0`$ do $`2`$. To je
pravoúhlý trojúhelník s odvěsnami $`2`$ a $`2`$, takže integrál je $`\frac{2 \cdot 2}{2} = 2`$.

U trojúhelníku jsme měli štěstí. Jak ale spočítat třeba $`\int_0^1 t^2\,dt`$, plochu pod
parabolou?

## 2.5 Hlavní věta: jak spočítat nekonečný součet

Představ si, že znáš funkci $`F`$, jejíž derivace je $`f`$, tedy $`F'(t) = f(t)`$. Pak
$`dF = F'(t)\,dt = f(t)\,dt`$. Každý nekonečně tenký obdélníček v integrálu je tedy nekonečně
malá změna funkce $`F`$:

```math
\int_a^b f(t)\,dt = \int_a^b dF.
```

A co je součet všech nekonečně malých změn funkce $`F`$ od $`a`$ do $`b`$? Celková změna! Rozepiš si
součet změn po krocích: $`\big(F(t_1) - F(a)\big) + \big(F(t_2) - F(t_1)\big) + \dots + \big(F(b) - F(t_{N-1})\big)`$. Všechno se navzájem vyruší a zbude jen $`F(b) - F(a)`$. Je to jako
s výletem do hor: když sečteš všechna stoupání a klesání cestou (klesání záporně), dostaneš
rozdíl nadmořských výšek cíle a startu.

> **Hlavní věta integrálního počtu.** Je-li $`F'(t) = f(t)`$, pak
>
> ```math
> \int_a^b f(t)\,dt = F(b) - F(a).
> ```

Funkci $`F`$ s derivací $`F' = f`$ se říká **primitivní funkce** k $`f`$. Najít ji znamená derivovat
pozpátku.

**Příklad.** $`\int_0^1 t^2\,dt`$. Primitivní funkce k $`t^2`$ je $`t^3/3`$ (ověř derivováním). Takže

```math
\int_0^1 t^2\,dt = \frac{1^3}{3} - \frac{0^3}{3} = \frac13.
```

Pro srovnání součty obdélníčků (s výškou na levém kraji, jako u Eulera): s 10 obdélníčky vyjde
$`0\text{,}285`$, se 100 obdélníčky $`0\text{,}32835`$. Pomalu se blíží k $`1/3 = 0\text{,}333\ldots`$, kdežto
hlavní věta dala přesný výsledek jediným odečtením.

Pro výpočty se zapisuje $`F(b) - F(a)`$ zkráceně jako $`\big[F(t)\big]_a^b`$. Tabulka primitivních
funkcí je jen tabulka derivací čtená pozpátku:

| $`f(t)`$ | primitivní funkce $`F(t)`$ |
|---|---|
| $`t^n`$ (pro $`n \neq -1`$) | $`\dfrac{t^{n+1}}{n+1}`$ |
| $`1/t`$ (pro $`t > 0`$) | $`\ln t`$ |
| $`e^t`$ | $`e^t`$ |
| $`e^{kt}`$ | $`\dfrac{1}{k}\,e^{kt}`$ |
| $`\cos t`$ | $`\sin t`$ |
| $`\sin t`$ | $`-\cos t`$ |

K primitivní funkci můžeš vždy přičíst libovolnou konstantu $`C`$. Derivace se tím nezmění
a v rozdílu $`F(b) - F(a)`$ se konstanta odečte.

## 2.6 Rovnice dy/dt = f(t) se řeší integrálem

Rovnice $`dy/dt = f(t)`$ říká, že $`y`$ je primitivní funkce k $`f`$. Podle hlavní věty
(s $`y`$ v roli $`F`$) je

```math
y(t) - y(0) = \int_0^t f(s)\,ds,
\qquad\text{tedy}\qquad
y(t) = y(0) + \int_0^t f(s)\,ds.
```

(Proměnnou uvnitř integrálu jsme přejmenovali na $`s`$, aby se nepletla s horní mezí $`t`$.)
Slovy: hodnota v čase $`t`$ = počáteční hodnota + součet všech přírůstků do času $`t`$.

**Jsou to všechna řešení?** V lekci 1 (cvičení 5) jsme slíbili, že rovnice $`dy/dt = t`$ nemá
jiná řešení než $`y = t^2/2 + C`$. Teď to vidíme: libovolné řešení splňuje
$`y(t) = y(0) + \int_0^t s\,ds = y(0) + t^2/2`$. Jinak řečeno: dvě funkce se stejnou derivací se
liší jen o konstantu, protože jejich rozdíl má derivaci nulovou, a funkce, která se v žádném
okamžiku nemění, je konstantní. (Auto, jehož rychloměr ukazuje pořád nulu, stojí na místě.)

## Vyzkoušej v programu

V programu vyber lekci **2. Eulerova metoda a integrál**. Nahoře přepínáš mezi dvěma režimy.

**1. Eulerova metoda.** V režimu *Eulerova metoda* je zvolená rovnice $`dy/dt = y`$,
$`y(0) = 1`$, čas do $`1`$ a krok $`0\text{,}5`$. Červeně jsou Eulerovy kroky, modře přesné řešení.
V tabulce vpravo jsou jednotlivé kroky.

![Eulerova metoda s krokem 0,5](img/l02-euler-krok-05.png)

Tabulka je stejná jako v oddílu 2.1. Vidíš, jak červená lomená čára za modrou křivkou zaostává.

**2. Menší krok.** Posuň krok na $`0\text{,}1`$.

![Eulerova metoda s krokem 0,1](img/l02-euler-krok-01.png)

Lomená čára se k přesnému řešení přiblížila a chyba klesla na $`0\text{,}125`$. Zkus krok $`0\text{,}01`$:
chyba je asi desetkrát menší. Pak zvětši čas do $`5`$: chyby se během delší cesty nasčítají
a jsou mnohem větší.

**3. Integrál.** Přepni na režim *Integrál jako součet*. Funkce je $`f(t) = t^2`$ od $`0`$ do $`1`$
s deseti obdélníčky.

![Integrál jako součet deseti obdélníčků](img/l02-integral-10.png)

Součet obdélníčků je $`0\text{,}285`$, přesná hodnota $`1/3`$. Obdélníčky jsou pod křivkou, protože
funkce roste a výška se bere z levého kraje.

**4. Sto obdélníčků.** Posuň počet obdélníčků na $`100`$.

![Integrál jako součet sta obdélníčků](img/l02-integral-100.png)

Obdélníčky skoro dokonale vyplňují plochu pod grafem a součet $`0\text{,}32835`$ je od $`1/3`$ vzdálený
jen asi o $`0\text{,}005`$. Zkus i funkci $`\cos t`$ na intervalu, kde je část grafu pod osou: obdélníčky
pod osou se odečítají.

## Kontrolní otázky

**1.** Popiš slovy jeden krok Eulerovy metody.

<details><summary>Řešení</summary>

Z aktuálního bodu $`(t_n, y_n)`$ zjistím z rovnice sklon $`f(t_n, y_n)`$ a posunu se o krok
$`\Delta t`$ ve směru tohoto sklonu: nové $`y`$ je staré $`y`$ plus sklon krát $`\Delta t`$, nové $`t`$ je
$`t_n + \Delta t`$.

</details>

**2.** Proč Eulerova metoda pro rovnici $`dy/dt = y`$ s $`y(0) = 1`$ výsledek podceňuje?

<details><summary>Řešení</summary>

Řešení $`e^t`$ je čím dál strmější. Eulerova metoda počítá každý krok se sklonem ze začátku
kroku, a ten je v celém kroku nejmenší. Každý krok proto vyjde o kousek nižší a chyby se
sčítají.

</details>

**3.** Eulerova metoda dala chybu $`0\text{,}1`$. Jak zhruba zmenšit krok, aby byla chyba $`0\text{,}01`$?
Kolikrát déle bude výpočet trvat?

<details><summary>Řešení</summary>

Chyba je zhruba úměrná kroku, takže krok musíme zmenšit desetkrát. Kroků bude desetkrát víc,
takže výpočet bude trvat asi desetkrát déle.

</details>

**4.** Co znamená výraz $`f(t)\,dt`$ uvnitř integrálu?

<details><summary>Řešení</summary>

Plochu jednoho nekonečně tenkého obdélníčku na místě $`t`$: výška $`f(t)`$ krát šířka $`dt`$.
Integrál je součet všech takových obdélníčků.

</details>

**5.** Kolik je $`\int_0^3 5\,dt`$?

<details><summary>Řešení</summary>

Plocha obdélníku s výškou $`5`$ a šířkou $`3`$, tedy $`15`$. Hlavní větou: primitivní funkce k $`5`$
je $`5t`$, takže $`5 \cdot 3 - 5 \cdot 0 = 15`$.

</details>

**6.** Funkce $`v(t)`$ je rychlost auta v km/h a $`t`$ čas v hodinách. Co znamená
$`\int_1^3 v(t)\,dt`$ a v jakých je to jednotkách?

<details><summary>Řešení</summary>

Dráhu, kterou auto ujede mezi první a třetí hodinou. Každý kousek $`v(t)\,dt`$ je v km/h krát h,
tedy v kilometrech, a jejich součet taky.

</details>

**7.** Proč je $`\int_a^b dF = F(b) - F(a)`$?

<details><summary>Řešení</summary>

Integrál sčítá všechny nekonečně malé změny funkce $`F`$ od $`a`$ do $`b`$. Součet všech změn je
celková změna, tedy $`F(b) - F(a)`$. Mezilehlé hodnoty se v součtu navzájem vyruší.

</details>

**8.** Je-li $`F`$ primitivní funkce k $`f`$, je i $`F + 7`$ primitivní funkce k $`f`$?

<details><summary>Řešení</summary>

Ano, protože derivace konstanty je nula, takže $`(F + 7)' = F' = f`$. Proto se k primitivní
funkci připisuje „$`+\,C`$“.

</details>

## Cvičení

**1.** Rovnice $`dy/dt = t - y`$, $`y(0) = 2`$. Spočítej ručně Eulerovou metodou s krokem
$`\Delta t = 0\text{,}5`$ hodnotu $`y(1)`$. Porovnej s přesným řešením $`y = t - 1 + 3e^{-t}`$
(lekce 1, cvičení 2) a pak v programu zjisti chybu pro krok $`0\text{,}1`$.

<details><summary>Řešení</summary>

| $`n`$ | $`t_n`$ | $`y_n`$ | sklon $`t_n - y_n`$ | $`y_{n+1} = y_n + \text{sklon} \cdot 0\text{,}5`$ |
|---|---|---|---|---|
| $`0`$ | $`0`$ | $`2`$ | $`-2`$ | $`2 - 1 = 1`$ |
| $`1`$ | $`0\text{,}5`$ | $`1`$ | $`-0\text{,}5`$ | $`1 - 0\text{,}25 = 0\text{,}75`$ |
| $`2`$ | $`1`$ | $`0\text{,}75`$ | | |

Euler dává $`y(1) \approx 0\text{,}75`$. Přesně je $`y(1) = 0 + 3e^{-1} \approx 1\text{,}1036`$, takže chyba
je asi $`0\text{,}354`$.

![Eulerova metoda pro dy/dt = t − y](img/l02-euler-t-minus-y.png)

I tady Euler výsledek podcenil, a vlastně ze stejného důvodu jako v oddílu 2.1, i když to
vypadá jinak. Řešení na začátku prudce klesá, ale klesání se postupně zmírňuje, takže sklon
během kroku roste. Euler přitom celý krok počítá se sklonem ze začátku: v prvním kroku klesá
se sklonem $`-2`$ a dostane se příliš nízko. S krokem $`0\text{,}1`$ dá
program $`y(1) \approx 1\text{,}0460`$ a chyba klesne na $`0\text{,}058`$, zhruba šestkrát míň při pětkrát
menším kroku.

</details>

**2.** Ukaž, že Eulerova metoda pro $`dy/dt = y`$, $`y(0) = 1`$ s $`n`$ kroky do času $`1`$ dá přesně
$`(1 + 1/n)^n`$. Co z toho plyne pro nekonečně malý krok?

<details><summary>Řešení</summary>

Krok je $`\Delta t = 1/n`$ a každý krok udělá $`y_{k+1} = y_k + y_k \cdot \frac1n = \left(1 + \frac1n\right) y_k`$. Po $`n`$ krocích z $`y_0 = 1`$ je
$`y_n = \left(1 + \frac1n\right)^n`$.

S nekonečně malým krokem $`dt = 1/n`$ (tedy $`n = 1/dt`$ nekonečně velké) dostaneme
$`(1 + dt)^{1/dt} = e`$, což je přesná hodnota $`y(1) = e^1`$. Eulerova metoda s nekonečně malým
krokem dává přesné řešení.

</details>

**3.** Spočítej $`\int_0^3 t^2\,dt`$ hlavní větou. Pak spočítej součet tří obdélníčků šířky $`1`$
s výškou na levém kraji. Proč je součet menší?

<details><summary>Řešení</summary>

$`\displaystyle \int_0^3 t^2\,dt = \left[\frac{t^3}{3}\right]_0^3 = \frac{27}{3} - 0 = 9.`$

Obdélníčky začínají v $`t = 0, 1, 2`$ a mají výšky $`0^2, 1^2, 2^2`$, tedy součet
$`0 + 1 + 4 = 5`$. Je menší, protože $`t^2`$ na intervalu roste a výška každého obdélníčku je
nejmenší hodnota funkce na jeho šířce, takže obdélníčky jsou celé pod grafem. Ověř si v
programu (od $`0`$ do $`3`$, $`n = 3`$).

</details>

**4.** Cyklista se rozjíždí a jeho rychlost v čase $`t`$ (v hodinách) je $`v(t) = 10 + 4t`$ km/h.
Kolik ujede za první dvě hodiny? Jaká je jeho průměrná rychlost?

<details><summary>Řešení</summary>

Primitivní funkce k $`10 + 4t`$ je $`10t + 2t^2`$, takže

$`\displaystyle \int_0^2 (10 + 4t)\,dt = \left[10t + 2t^2\right]_0^2 = 20 + 8 = 28\ \text{km}.`$

Průměrná rychlost je $`28 / 2 = 14`$ km/h. (Protože rychlost roste rovnoměrně, je to přesně
průměr počáteční rychlosti $`10`$ a konečné $`18`$.)

</details>

**5.** Spočítej $`\int_{-2}^{2} t\,dt`$ a vysvětli výsledek pomocí ploch. V programu nastav
$`f(t) = t`$ od $`-2`$ do $`2`$ a zapiš součty obdélníčků pro $`n = 4`$ a $`n = 100`$.

<details><summary>Řešení</summary>

$`\displaystyle \int_{-2}^{2} t\,dt = \left[\frac{t^2}{2}\right]_{-2}^{2} = 2 - 2 = 0.`$

Plocha nad osou (trojúhelník mezi $`0`$ a $`2`$) je $`2`$, plocha pod osou (mezi $`-2`$ a $`0`$) je taky
$`2`$, ale počítá se záporně. Dohromady $`0`$.

Program ukáže $`-2`$ pro $`n = 4`$ a $`-0\text{,}08`$ pro $`n = 100`$. Součty jsou záporné, protože
obdélníčky berou výšku z levého kraje, kde je rostoucí funkce menší. S rostoucím $`n`$ se
blíží k nule.

</details>

**6.** Vyřeš rovnice:

a) $`dy/dt = \cos t`$, $`y(0) = 1`$,

b) $`dy/dt = e^{t}`$, $`y(0) = 0`$.

<details><summary>Řešení</summary>

a) $`y(t) = y(0) + \int_0^t \cos s\,ds = 1 + \big[\sin s\big]_0^t = 1 + \sin t`$.

b) $`y(t) = 0 + \int_0^t e^s\,ds = \big[e^s\big]_0^t = e^t - 1`$.

Ověř dosazením: $`\frac{d}{dt}(1 + \sin t) = \cos t`$ a $`1 + \sin 0 = 1`$. Podobně
$`\frac{d}{dt}(e^t - 1) = e^t`$ a $`e^0 - 1 = 0`$.

</details>

## Shrnutí

- **Eulerova metoda:** $`y_{n+1} = y_n + f(t_n, y_n)\,\Delta t`$. Je to krok po tečně s konečným
  krokem.
- Chyba Eulerovy metody je zhruba úměrná kroku $`\Delta t`$ (metoda prvního řádu).
- S nekonečně malým krokem $`dt`$ je Eulerův krok přesný: řešení je nekonečně mnoho nekonečně
  malých kroků po směrovém poli.
- **Integrál** $`\displaystyle\int_a^b f(t)\,dt`$ je součet nekonečně mnoha nekonečně tenkých
  obdélníčků $`f(t)\,dt`$. Je to plocha pod grafem (pod osou záporně), ale i dráha z rychlosti
  nebo jakýkoli celkový přírůstek z rychlosti růstu.
- **Hlavní věta:** je-li $`F' = f`$, pak $`\displaystyle\int_a^b f(t)\,dt = \int_a^b dF = F(b) - F(a)`$.
  Součet všech nekonečně malých změn je celková změna.
- **Primitivní funkce** je funkce se zadanou derivací; je určená až na konstantu $`C`$.
- Rovnice $`\dfrac{dy}{dt} = f(t)`$ má řešení $`y(t) = y(0) + \displaystyle\int_0^t f(s)\,ds`$.

---

Předchozí lekce: [1. Co je diferenciální rovnice](01-co-je-diferencialni-rovnice.md) ·
Další lekce: [3. Separace proměnných, exponenciála, logaritmus](03-separace-promennych.md)
