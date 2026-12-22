# Lekce 10: Náhoda

*Proč kasino vždycky vydělá, proč se chyby částečně ruší a odkud se všude bere zvonová
křivka.*

## Úvod

Všechno, co jsme dosud řešili, bylo **deterministické**: z počátečního stavu jednoznačně
vyplynula budoucnost. Čaj chladne vždy stejně, závaží na pružině kmitá vždy stejně. Cena akcie
se ale takhle nechová. (**Akcie** je malý podíl ve firmě. Kupuje se a prodává na **burze** a její
cena se mění podle toho, kolik jsou za ni lidé zrovna ochotní zaplatit. Víc o akciích v lekci 13.)
Zítřejší cenu nikdo nezná, a přesto se o akciích (a v lekcích 13 a 14 o opcích, smlouvách
navázaných na cenu akcie) dá mluvit přesně. Jen se musíme naučit počítat s náhodou.

Tahle lekce je celá o náhodě a o diferenciálních rovnicích v ní skoro nic nebude. Zavedeme
**pravděpodobnost**, **střední hodnotu**, **rozptyl** a **normální rozdělení**. Uvidíme jedno
pravidlo, na kterém pak bude stát všechno další: **když se sčítají nezávislé náhody, sčítají
se jejich rozptyly**, a proto součet $`n`$ náhod kolísá jen jako $`\sqrt{n}`$. Z toho v lekci 11
vyplyne, proč je náhodný pohyb za čas $`dt`$ řádu $`\sqrt{dt}`$, a v lekci 12, proč se tam zhroutí
naše pravidlo o zanedbávání.

Integrály se nám budou hodit i tady. Pravděpodobnost se totiž ukáže jako plocha pod křivkou.

## 10.1 Pravděpodobnost

**Pokus** je cokoli, co má nejistý výsledek: hod kostkou, hod mincí, zítřejší cena akcie.
**Jev** je tvrzení o výsledku, které buď nastane, nebo ne: „padne šestka“, „padne sudé číslo“.

**Pravděpodobnost** jevu je číslo mezi $`0`$ a $`1`$, které říká, jak často jev nastane, když
pokus opakuješ mnohokrát. Kostka má šest stran a žádná není zvýhodněná, takže každé číslo
padá zhruba v šestině hodů:

```math
P(\text{šestka}) = \frac16.
```

Jev, který nastane vždycky, má pravděpodobnost $`1`$, jev, který nenastane nikdy, $`0`$. Často se
pravděpodobnost píše v procentech: $`\tfrac16 \approx 16\text{,}7\,\%`$.

Dvě pravidla zvládnou skoro všechno:

> **Pravidlo sčítání.** Pravděpodobnost, že nastane **jeden z několika jevů, které nemohou
> nastat zároveň**, je součet jejich pravděpodobností.

Sudé číslo na kostce je dvojka, čtyřka nebo šestka. Navzájem se vylučují, takže
$`P(\text{sudé}) = \tfrac16 + \tfrac16 + \tfrac16 = \tfrac12`$. Odtud i pravidlo pro **opačný
jev**: $`P(\text{nepadne šestka}) = 1 - \tfrac16 = \tfrac56`$.

> **Pravidlo násobení.** Pokusy jsou **nezávislé**, když výsledek jednoho nijak neovlivňuje
> druhý. Pravděpodobnost, že u nezávislých pokusů nastanou **oba** jevy, je součin jejich
> pravděpodobností.

Dvě šestky na dvou kostkách: $`\tfrac16 \cdot \tfrac16 = \tfrac{1}{36}`$. Šest šestek na šesti
kostkách: $`(1/6)^6 = 1/46\,656`$. Kostka nemá paměť: ani po pěti šestkách v řadě není šestka
méně (ani více) pravděpodobná.

**Součet dvou kostek.** Červená a modrá kostka mají dohromady $`6 \cdot 6 = 36`$ stejně
pravděpodobných dvojic. Součet $`7`$ dává šest z nich: $`(1,6), (2,5), \ldots, (6,1)`$. Tedy
$`P(\text{součet } 7) = 6/36 = 1/6`$. Součet $`2`$ dá jen dvojice $`(1,1)`$, takže $`P = 1/36`$.
Sedmička padá šestkrát častěji než dvojka, i když jsou kostky úplně spravedlivé. Kdo hrál
Osadníky z Katanu, ví.

**Historická poznámka.** Počet pravděpodobnosti začal u hracího stolu. Francouzský spisovatel
a vášnivý hráč Antoine Gombaud, známý jako rytíř de Méré, se kolem roku 1654 divil: sázka, že
ve čtyřech hodech kostkou padne aspoň jedna šestka, mu dlouhodobě vynášela. Sázka, že ve
dvaceti čtyřech hodech dvěma kostkami padnou aspoň jednou dvě šestky, mu prodělávala. Podle
jeho úvahy měly být obě stejně dobré. Zeptal se Blaise Pascala, ten si o tom dopisoval
s Pierrem de Fermatem, a z jejich dopisů vznikla teorie pravděpodobnosti. Spočítáš to ve
cvičení 1.

## 10.2 Náhodná veličina a střední hodnota

**Náhodná veličina** je číslo, které závisí na výsledku pokusu: číslo, které padne na kostce,
součet dvou kostek, zisk ze sázky, cena akcie za rok. Značíme je velkými písmeny, třeba $`X`$.

Ptejme se: kolik v průměru padne na kostce? Při $`6000`$ hodech padne každé číslo zhruba
$`1000`$-krát, takže součet všech hodů je asi $`1000 \cdot (1 + 2 + \cdots + 6) = 21\,000`$
a průměr na hod $`21\,000/6000 = 3\text{,}5`$. Obecně:

> **Definice (střední hodnota).** Nabývá-li $`X`$ hodnot $`x_1, x_2, \ldots`$ s pravděpodobnostmi
> $`p_1, p_2, \ldots`$, je její střední hodnota
>
> ```math
> E[X] = x_1\,p_1 + x_2\,p_2 + \cdots = \sum_k x_k\,p_k.
> ```
>
> Je to průměr, ke kterému se blíží průměr mnoha opakování.

($`E`$ je z anglického *expected value*, „očekávaná hodnota“. Střední hodnotu značíme taky $`\mu`$,
řecké „mí“.) Pro kostku $`E[X] = 1 \cdot \tfrac16 + 2 \cdot \tfrac16 + \cdots + 6 \cdot \tfrac16 = 3\text{,}5`$. Všimni si, že $`3\text{,}5`$ na kostce padnout nemůže. Střední hodnota není „nejčastější
výsledek“, je to těžiště.

**Spravedlivá cena.** Hra: hodíš kostkou a dostaneš tolik korun, kolik padlo. Kolik je
rozumné za jednu hru zaplatit? Hraješ-li mnohokrát, dostaneš v průměru $`3\text{,}5`$ Kč na hru.
Kdo platí $`4`$ Kč, v dlouhém běhu prodělává $`50`$ haléřů na hru, a kdo nabízí hru za $`3`$ Kč,
prodělává on. **Spravedlivá cena** sázky je její střední hodnota. Kasino si vždy nastaví cenu
o kousek výš, a proto při milionech her vydělá jistě, i když jednotlivé hry prohrává. K této
myšlence se vrátíme u opcí.

> **Pravidlo (linearita střední hodnoty).** Pro libovolné náhodné veličiny $`X`$, $`Y`$ a čísla
> $`a`$, $`b`$:
>
> ```math
> E[X + Y] = E[X] + E[Y], \qquad E[a\,X + b] = a\,E[X] + b.
> ```

Je to jen přerovnání součtu, platí to vždy, i když $`X`$ a $`Y`$ spolu souvisí. Součet dvou kostek
má střední hodnotu $`3\text{,}5 + 3\text{,}5 = 7`$, součet deseti kostek $`35`$. Výhra „dvojnásobek hodu
mínus jedna koruna“ má střední hodnotu $`2 \cdot 3\text{,}5 - 1 = 6`$ Kč.

## 10.3 Rozptyl a směrodatná odchylka

Střední hodnota neříká všechno. Hra „dostaneš $`3\text{,}5`$ Kč“ a hra „dostaneš $`0`$ nebo $`7`$ Kč podle
mince“ mají stejnou střední hodnotu, ale ta druhá je mnohem **rizikovější**. Potřebujeme měřit,
jak moc výsledek kolísá kolem střední hodnoty $`\mu`$.

První nápad, průměrná odchylka $`E[X - \mu]`$, nefunguje: podle linearity je to $`\mu - \mu = 0`$.
Kladné a záporné odchylky se vyruší. Proto odchylky umocníme na druhou, aby byly všechny kladné:

> **Definice (rozptyl a směrodatná odchylka).**
>
> ```math
> \mathrm{Var}[X] = E\big[(X - \mu)^2\big],
> \qquad
> \sigma = \sqrt{\mathrm{Var}[X]}.
> ```
>
> Rozptyl je střední hodnota čtverce odchylky. Směrodatná odchylka $`\sigma`$ (řecké „sigma“) je
> jeho odmocnina a má stejné jednotky jako $`X`$.

**Kostka.** Odchylky od $`3\text{,}5`$ jsou $`-2\text{,}5;\ -1\text{,}5;\ -0\text{,}5;\ 0\text{,}5;\ 1\text{,}5;\ 2\text{,}5`$, jejich čtverce
$`6\text{,}25;\ 2\text{,}25;\ 0\text{,}25;\ 0\text{,}25;\ 2\text{,}25;\ 6\text{,}25`$. Součet je $`17\text{,}5`$, každý má pravděpodobnost
$`\tfrac16`$:

```math
\mathrm{Var}[X] = \frac{17\text{,}5}{6} = \frac{35}{12} \approx 2\text{,}917,
\qquad
\sigma \approx 1\text{,}708.
```

Kostka se tedy od $`3\text{,}5`$ odchyluje typicky asi o $`1\text{,}7`$.

**Zkratka.** Roznásob $`(X - \mu)^2 = X^2 - 2\mu X + \mu^2`$ a použij linearitu:
$`\mathrm{Var}[X] = E[X^2] - 2\mu\,E[X] + \mu^2 = E[X^2] - \mu^2`$. Pro kostku je
$`E[X^2] = (1 + 4 + 9 + 16 + 25 + 36)/6 = 91/6 \approx 15\text{,}17`$ a rozptyl $`91/6 - 12\text{,}25 = 35/12`$.
Sedí.

**Mince.** Veličina $`+1`$ (panna) nebo $`-1`$ (orel), každé s pravděpodobností $`\tfrac12`$, má
$`\mu = 0`$ a $`\mathrm{Var} = \tfrac12 \cdot 1 + \tfrac12 \cdot 1 = 1`$. Tuhle minci budeme
potkávat pořád.

**Změna měřítka.** Vynásobíš-li veličinu číslem $`a`$, vynásobí se odchylky $`a`$ a jejich čtverce
$`a^2`$. Přičtení konstanty kolísání nezmění:

```math
\mathrm{Var}[a\,X + b] = a^2\,\mathrm{Var}[X],
\qquad
\sigma_{aX + b} = |a|\,\sigma_X.
```

Teď to nejdůležitější. Hoď dvěma nezávislými kostkami. Jak kolísá součet?

> **Věta (rozptyl součtu).** Pro **nezávislé** náhodné veličiny $`X`$ a $`Y`$ je
>
> ```math
> \mathrm{Var}[X + Y] = \mathrm{Var}[X] + \mathrm{Var}[Y].
> ```

**Proč.** Označ odchylky $`A = X - \mu_X`$ a $`B = Y - \mu_Y`$. Odchylka součtu je $`A + B`$ a

```math
(A + B)^2 = A^2 + B^2 + 2AB.
```

Střední hodnota $`A^2`$ je $`\mathrm{Var}[X]`$, střední hodnota $`B^2`$ je $`\mathrm{Var}[Y]`$.
Zbývá $`E[AB]`$. U nezávislých veličin platí $`E[AB] = E[A]\,E[B]`$: pravděpodobnost každé dvojice
hodnot je podle pravidla násobení součin, a součet součinů se rozloží na součin součtů (ověř si
to na dvou mincích). A protože $`E[A] = E[B] = 0`$, smíšený člen zmizí.

Kladné odchylky jedné veličiny se tedy v průměru stejně často potkají s kladnými jako se
zápornými odchylkami druhé a částečně se vyruší. **Rozptyly** se sčítají, **směrodatné
odchylky ne**.

> **Pravidlo odmocniny.** Součet $`n`$ nezávislých veličin, z nichž každá má rozptyl $`\sigma^2`$,
> má rozptyl $`n\,\sigma^2`$ a směrodatnou odchylku
>
> ```math
> \sigma\,\sqrt{n}.
> ```

Sto hodů mincí $`\pm 1`$: součet má střední hodnotu $`0`$ a odchylku $`\sqrt{100} = 10`$, ne $`100`$.
Deset kostek: rozptyl $`10 \cdot 35/12 \approx 29\text{,}17`$, odchylka $`\approx 5\text{,}40`$. Celkový součet
roste jako $`n`$, ale jeho kolísání jen jako $`\sqrt{n}`$. Tohle pravidlo je klíč ke zbytku učebnice.

## 10.4 Zákon velkých čísel

Průměr $`n`$ hodů je součet vydělený $`n`$. Podle změny měřítka má střední hodnotu
$`\tfrac1n \cdot n\mu = \mu`$ a směrodatnou odchylku

```math
\frac{1}{n}\,\sigma\sqrt{n} = \frac{\sigma}{\sqrt{n}}.
```

Čím víc hodů, tím těsněji se průměr drží střední hodnoty. Pro kostku je po $`100`$ hodech
odchylka průměru $`1\text{,}708/10 \approx 0\text{,}17`$, po $`10\,000`$ hodech $`0\text{,}017`$.

> **Zákon velkých čísel.** Průměr mnoha nezávislých opakování se blíží ke střední hodnotě.
> Odchylka klesá jako $`\sigma/\sqrt{n}`$: stokrát víc pokusů dá desetkrát přesnější průměr.

Tohle je důvod, proč střední hodnota vůbec něco znamená, a proč kasino nemůže prodělat. Zákon
dokázal Jakob Bernoulli. Pracoval na něm dvacet let a jeho kniha *Ars Conjectandi* („Umění
odhadovat“) vyšla až v roce 1713, osm let po jeho smrti.

Pozor na častý omyl. Zákon velkých čísel **neříká**, že po řadě šestek „musí přijít“ méně
šestek, aby se to vyrovnalo. Kostka nemá paměť. Prvních pár šestek se jen „rozředí“ v tisících
dalších hodů.

## 10.5 Součet mnoha náhod: zvonová křivka

Podívejme se nejen na střední hodnotu a rozptyl součtu, ale na celé jeho **rozdělení**: jak
často padá který součet.

- **Jedna kostka:** všechna čísla stejně často. Graf je rovný.
- **Dvě kostky:** součty $`2`$ až $`12`$, nejčastěji $`7`$, k okrajům lineárně ubývají. Graf je
  trojúhelník.
- **Deset kostek:** součty $`10`$ až $`60`$, ale skoro všechny jsou mezi $`25`$ a $`45`$. Graf je
  hladká, souměrná **zvonová křivka**.

To samé uvidíš u stovky mincí i u součtu náhodných čísel. A nejen tam. Ať sčítáš skoro cokoli,
jen když je toho hodně, je to nezávislé a žádný sčítanec nepřevažuje, vyjde stejný tvar zvonu.
Liší se jen poloha středu ($`n\mu`$) a šířka ($`\sigma\sqrt{n}`$).

> **Centrální limitní věta.** Součet mnoha nezávislých náhodných veličin se stejným rozdělením,
> které má konečný rozptyl $`\sigma^2`$, má přibližně **normální rozdělení** se střední hodnotou $`n\mu`$ a rozptylem $`n\sigma^2`$.
> Čím víc sčítanců, tím je přiblížení lepší.

Podmínka konečného rozptylu není jen formalita. Existují rozdělení s tak častými obřími hodnotami, že
rozptyl mají nekonečný. V součtu pak jeden obr přehluší všechny ostatní a zvon nevyjde. U kostek,
mincí a všeho, co v učebnici potkáme, je rozptyl konečný.

Důkaz je nad rámec učebnice. V programu se ale můžeš přesvědčit, že to funguje.

Proto je zvonová křivka v přírodě všude. Chyba měření je součtem spousty drobných vlivů:
chvění, teploty, nepřesnosti oka. Výška člověka závisí na mnoha genech a vlivech prostředí.
A v lekci 12 uvidíme, že změna logaritmu ceny akcie za rok je součtem mnoha drobných denních
změn.

**Historická poznámka.** Zvonovou křivku jako přiblížení pro počet panen v mnoha hodech
mincí našel Abraham de Moivre v roce 1733. Obecně ji popsal Pierre-Simon Laplace kolem roku
1810. Pěkně ji předvádí **Galtonova deska**, kterou si v 70. letech 19. století postavil
Francis Galton. Kuličky padají přes řady kolíčků a na každém se náhodně odrazí doleva nebo
doprava, tedy hodí mincí. Na dně se nahromadí do tvaru zvonu.

## 10.6 Spojité veličiny a hustota

Kostka má šest možných výsledků. Co ale „náhodné číslo mezi $`0`$ a $`1`$“, kde každá hodnota je
stejně možná? Takové **spojité** veličiny mají nekonečně mnoho hodnot a pravděpodobnost každé
jednotlivé hodnoty je nula. Šance, že padne přesně $`0\text{,}5`$ (a ne třeba $`0\text{,}500\,000\,1`$), je
nulová. Smysl mají jen otázky na **intervaly**: s jakou pravděpodobností padne číslo mezi $`0\text{,}2`$
a $`0\text{,}5`$? Zjevně $`0\text{,}3`$, protože je to $`30\,\%`$ délky.

Tady přichází infinitezimální pohled. Rozložíme osu na nekonečně krátké úseky $`[x, x + dx]`$.
Pravděpodobnost, že veličina padne do takového úseku, je nekonečně malá a úměrná $`dx`$:

```math
P(x \le X \le x + dx) = f(x)\,dx.
```

Funkce $`f`$ je **hustota** rozdělení: říká, kolik pravděpodobnosti připadá na jednotku délky
v okolí $`x`$. Pravděpodobnost intervalu je pak součet obdélníčků $`f(x)\,dx`$, tedy integrál:

> **Pravidlo (pravděpodobnost jako plocha).**
>
> ```math
> P(a \le X \le b) = \int_a^b f(x)\,dx.
> ```
>
> Pravděpodobnost je **plocha pod hustotou**. Celková plocha je $`1`$.

Konečně má tvoje představa „integrál je plocha pod křivkou“ i přímé využití! A proto v programu
kreslíme histogram s výškou sloupců „podíl hodnot v přihrádce dělený šířkou přihrádky“:
plocha sloupce je pak podíl hodnot a dá se přímo srovnat s hustotou.

Střední hodnota a rozptyl se počítají stejně jako u kostky, jen součet nahradí integrál.
Hodnota $`x`$ s „pravděpodobností“ $`f(x)\,dx`$:

```math
E[X] = \int x\,f(x)\,dx,
\qquad
\mathrm{Var}[X] = \int (x - \mu)^2\,f(x)\,dx.
```

**Rovnoměrné rozdělení.** Náhodné číslo z intervalu $`[0, 1]`$ má hustotu $`f(x) = 1`$ na $`[0, 1]`$
(a nulu jinde; plocha je $`1 \cdot 1 = 1`$). Pak

```math
E[X] = \int_0^1 x\,dx = \Big[\tfrac12 x^2\Big]_0^1 = \frac12,
```

```math
\mathrm{Var}[X] = \int_0^1 \left(x - \tfrac12\right)^2 dx
= \left[\tfrac13\left(x - \tfrac12\right)^3\right]_0^1
= \frac{1}{24} + \frac{1}{24} = \frac{1}{12} \approx 0\text{,}0833.
```

(Primitivní funkci jsme uhodli a ověřili derivací, jako v lekci 2.) Směrodatná odchylka je
$`\sqrt{1/12} \approx 0\text{,}2887`$.

Součet dvanácti takových čísel má tedy střední hodnotu $`6`$ a rozptyl $`12 \cdot \tfrac{1}{12} = 1`$.
Podle centrální limitní věty je skoro normální. Dřív se tímhle trikem na počítačích vyráběla
normálně rozdělená čísla: sečíst dvanáct náhodných čísel a odečíst šest.

## 10.7 Normální rozdělení

Zvonová křivka z oddílu 10.5 má přesný vzorec:

> **Normální rozdělení** se střední hodnotou $`\mu`$ a směrodatnou odchylkou $`\sigma`$ má hustotu
>
> ```math
> f(x) = \frac{1}{\sigma\sqrt{2\pi}}\;e^{-\frac{(x - \mu)^2}{2\sigma^2}}.
> ```

Rozeber si ho. Exponent $`-(x - \mu)^2/(2\sigma^2)`$ je nejvyšší (nula) v $`x = \mu`$, takže tam je
vrchol. Na obě strany souměrně klesá, a protože je v něm čtverec, klesá $`f`$ velmi rychle:
ve vzdálenosti $`3\sigma`$ je hustota už jen $`e^{-4\text{,}5} \approx 1\,\%`$ vrcholu. Číslo $`\sigma`$
určuje šířku zvonu. Zlomek před exponenciálou zajistí, že plocha pod celou křivkou je přesně
$`1`$. (Proč tam je zrovna $`\sqrt{2\pi}`$, se ukazuje chytrým trikem s integrálem přes rovinu, který
vynecháme. Program plochu ověří numericky.)

**Standardní normální rozdělení** má $`\mu = 0`$ a $`\sigma = 1`$. Veličinu s ním budeme značit $`Z`$.
Každou normální veličinu z něj dostaneš posunutím a natažením: $`X = \mu + \sigma Z`$. Naopak
$`Z = (X - \mu)/\sigma`$ říká, o kolik směrodatných odchylek je $`X`$ od středu.

Pravděpodobnost, že $`Z`$ padne pod hodnotu $`z`$, je plocha pod křivkou nalevo od $`z`$. Značí se
$`\Phi(z)`$ (velké řecké „fí“). Pro tenhle integrál **neexistuje vzorec** z obyčejných funkcí.
Dřív se hodnoty hledaly v tabulkách, dnes je počítač spočítá jako součet tenkých proužků.
Nejdůležitější hodnoty si zapamatuj:

> **Pravidlo 68–95–99,7.** Normálně rozdělená veličina padne
> - do $`\mu \pm \sigma`$ s pravděpodobností asi $`68\text{,}3\,\%`$,
> - do $`\mu \pm 2\sigma`$ asi $`95\text{,}4\,\%`$,
> - do $`\mu \pm 3\sigma`$ asi $`99\text{,}7\,\%`$.

Odchylka o víc než tři sigmy je tedy vzácná: zhruba jednou za $`370`$ pokusů.

**Příklad: IQ.** Výsledky IQ testů se přepočítávají tak, aby měly normální rozdělení
s $`\mu = 100`$ a $`\sigma = 15`$. Kolik lidí má IQ nad $`130`$? Hodnota $`130`$ je o dvě sigmy nad
středem. Mezi $`\pm 2\sigma`$ leží $`95\text{,}4\,\%`$ a zbytek se dělí souměrně na dva chvosty, takže nad
$`130`$ je asi $`4\text{,}6/2 = 2\text{,}3\,\%`$ lidí (přesněji $`2\text{,}28\,\%`$). Nad $`145`$ (tři sigmy) jen
$`0\text{,}13\,\%`$.

Ještě jedna vlastnost, kterou budeme potřebovat: **součet nezávislých normálních veličin je zase
normální**, se sečtenými středními hodnotami a sečtenými rozptyly. Rozptyly se sčítají
vždycky (oddíl 10.3), ale že zůstane i tvar zvonu, je zvláštní vlastnost normálního rozdělení.

**Historická poznámka.** Normálnímu rozdělení se říká i **Gaussovo**. Carl Friedrich Gauss ho
v roce 1809 použil pro chyby astronomických měření, když počítal dráhy planetek. O pár let dřív
podle několika pozorování přesně předpověděl, kde se znovu objeví ztracená trpasličí planeta
Ceres. Gauss i jeho křivka byli až do zavedení eura na německé desetimarkové bankovce.

## 10.8 Jak počítač hází kostkou

Počítač je deterministický stroj: stejný program se stejnými vstupy dá vždy stejný výsledek.
Jak tedy může „házet kostkou“? Používá **generátor pseudonáhodných čísel**. Ten si pamatuje
**stav** (pár velkých čísel) a v každém kroku ho promíchá podle pevného pravidla. Z promíchaného
stavu vydá číslo. Výsledná čísla nejsou opravdu náhodná, ale vypadají tak a projdou statistickými
testy.

Počáteční stav určuje **semínko** (anglicky *seed*). Stejné semínko dá vždy stejnou posloupnost.
To je výhoda. Díky tomu jsou screenshoty v této učebnici opakovatelné a čísla v textu jdou
zkontrolovat. V programu můžeš semínko změnit a dostaneš jiné „náhody“.

Jeden z prvních generátorů navrhl kolem roku 1946 John von Neumann (ten ze stability v lekci 9).
Vezmi čtyřmístné číslo, umocni ho na druhou a vezmi prostřední čtyři číslice:
$`1234^2 = 01\,522\,756 \to 5227`$, $`5227^2 = 27\,321\,529 \to 3215`$, $`3215^2 = 10\,336\,225 \to 3362`$, …
Vypadá to náhodně, ale posloupnost brzy zapadne do krátkého cyklu nebo spadne na nulu. Von Neumann
to věděl a o všech, kdo vyrábějí náhodná čísla aritmetikou, prý žertem prohlásil, že žijí
v hříchu. Náš program používá moderní generátor **xoshiro256\*\*** (David Blackman a Sebastiano
Vigna, 2018), který promíchává čtyři 64bitová čísla.

Z generátoru dostaneme rovnoměrné číslo $`U`$ z $`[0, 1)`$. Hod kostkou je pak „vezmi šestinu,
do které $`U`$ padlo“. (Náš program to dělá ještě o chlup pečlivěji, aby žádná strana
nebyla zvýhodněná ani o poslední číslici.) A normálně rozdělené číslo? Nejjednodušší je **Box–Mullerova metoda**
(George Box a Mervin Muller, 1958). Ze dvou nezávislých rovnoměrných čísel $`U_1`$, $`U_2`$ udělá

```math
Z = \sqrt{-2\ln U_1}\;\cos(2\pi U_2),
```

což je přesně standardní normální veličina. Proč to platí, vynecháme. V programu si ale
můžeš v nabídce pokusů vybrat *normální číslo (Box–Muller)* a ověřit, že histogram sedí na
křivce.

## Vyzkoušej v programu

V programu vyber lekci **10. Náhoda**. Nahoře přepínáš mezi režimy *Součet náhod*, *Průměr
mnoha hodů* a *Normální rozdělení*.

**1. Jedna kostka.** V režimu *Součet náhod* je vybrána kostka, $`n = 1`$ sčítaný pokus a
$`10\,000`$ opakování.

![Histogram 10 000 hodů jednou kostkou](img/l10-kostka-1.png)

Modré sloupce jsou podíly jednotlivých čísel, tmavé body přesná pravděpodobnost $`\tfrac16`$.
Sloupce nejsou úplně stejně vysoké, protože $`10\,000`$ hodů není nekonečno. V tabulce vpravo
je střední hodnota simulace $`3\text{,}506`$ (teorie $`3\text{,}5`$) a rozptyl $`2\text{,}902`$ (teorie $`2\text{,}917`$).
Červená normální křivka sem zatím vůbec nepatří. Zkus kliknout na *Nové semínko*: sloupce se
trochu změní, teorie ne.

**2. Dvě kostky.** Nastav $`n = 2`$.

![Histogram součtu dvou kostek](img/l10-kostky-2.png)

Trojúhelník s vrcholem v sedmičce, jak jsme spočítali. Rozptyl je dvakrát větší ($`5\text{,}833`$),
směrodatná odchylka jen $`\sqrt2`$-krát ($`2\text{,}415`$). Červená křivka už tvar zhruba vystihuje.

**3. Deset kostek.** Nastav $`n = 10`$.

![Histogram součtu deseti kostek](img/l10-kostky-10.png)

Zvon. Body přesných pravděpodobností leží skoro přesně na normální křivce. Simulace dala
střední hodnotu $`35\text{,}04`$ a rozptyl $`29\text{,}59`$ (teorie $`35`$ a $`29\text{,}17`$). V pásu $`\pm 1\sigma`$
je $`68\text{,}5\,\%`$ simulovaných součtů, přesně $`68\text{,}7\,\%`$, téměř podle pravidla 68–95–99,7.

**4. Sto mincí.** Vyber pokus *mince* a $`n = 100`$.

![Histogram součtu sta hodů mincí](img/l10-mince-100.png)

Součty jsou jen sudá čísla od $`-100`$ do $`100`$ (sloupce mají šířku $`2`$), ale prakticky všechny
leží mezi $`-30`$ a $`30`$. Směrodatná odchylka je $`10`$ (simulace $`10\text{,}02`$), ne $`100`$: pravidlo
odmocniny. V pásu $`\pm 1\sigma`$ je ale $`72\text{,}9\,\%`$, ne $`68\text{,}3\,\%`$. To proto, že do pásu
počítáme i krajní součty $`-10`$ a $`10`$, a každý z nich nese asi $`5\,\%`$ pravděpodobnosti. Spojitá
křivka takové „schody“ nemá. Zkus $`n = 1`$, $`2`$, $`5`$, $`20`$ a sleduj, jak se ze dvou sloupců
stává zvon.

**5. Dvanáct náhodných čísel.** Vyber *náhodné číslo z [0, 1)* a $`n = 12`$.

![Histogram součtu dvanácti rovnoměrných čísel](img/l10-rovnomerne-12.png)

Střední hodnota $`6`$ a rozptyl $`1`$ (simulace $`5\text{,}99`$ a $`0\text{,}9915`$). Histogram sedí na normální
křivce, i když jednotlivé sčítance mají „plochou“ hustotu. Zkus $`n = 1`$ (plochý obdélník),
$`n = 2`$ (trojúhelník) a $`n = 3`$. Pak vyber *normální číslo (Box–Muller)*: tam je histogram
zvonový už pro $`n = 1`$.

**6. Průměr mnoha hodů.** Přepni na *Průměr mnoha hodů*.

![Běžící průměr pěti řad po 10 000 hodech](img/l10-prumer.png)

Pět barevných čar je pět řad hodů kostkou. Každá ukazuje průměr dosavadních hodů, vodorovná osa
je logaritmická (lekce 8). Zpočátku průměry divoce skáčou (po deseti hodech $`3\text{,}4`$ až $`4\text{,}3`$),
pak se sbíhají k $`3\text{,}5`$ (po $`10\,000`$ hodech $`3\text{,}459`$ až $`3\text{,}528`$). Červené čárkované čáry
jsou $`3\text{,}5 \pm 2\sigma/\sqrt{n}`$: pás, do kterého by měl průměr padnout asi v $`95\,\%`$ případů.
Zužuje se jako $`1/\sqrt{n}`$.

**7. Plocha pod normální křivkou.** Přepni na *Normální rozdělení*. Je nastaveno standardní
rozdělení a interval od $`-1`$ do $`1`$.

![Standardní normální rozdělení, plocha mezi −1 a 1](img/l10-normalni.png)

Vybarvená plocha je $`68\text{,}27\,\%`$. Klikni na $`\pm 2\sigma`$ ($`95\text{,}45\,\%`$) a $`\pm 3\sigma`$
($`99\text{,}73\,\%`$). Měň $`\mu`$ a $`\sigma`$: křivka se posouvá a roztahuje, ale plocha v pásu
$`\mu \pm \sigma`$ zůstává pořád stejná. Všimni si i výšky vrcholu $`0\text{,}3989 = 1/\sqrt{2\pi}`$.

**8. IQ.** Klikni na *IQ* a nastav $`a = 130`$ a $`b = +\infty`$.

![Normální rozdělení IQ, podíl nad 130](img/l10-iq.png)

Nad $`130`$ je $`2\text{,}28\,\%`$ plochy. Zkus $`a = 145`$ ($`0\text{,}13\,\%`$) a interval od $`85`$ do $`115`$.

## Kontrolní otázky

**1.** Jaká je pravděpodobnost, že na dvou kostkách padne součet $`4`$?

<details><summary>Řešení</summary>

Součet $`4`$ dají dvojice $`(1,3)`$, $`(2,2)`$ a $`(3,1)`$, tedy $`3`$ z $`36`$ stejně pravděpodobných
dvojic: $`P = 3/36 = 1/12 \approx 8\text{,}3\,\%`$.

</details>

**2.** Střední hodnota hodu kostkou je $`3\text{,}5`$, ale to nikdy nepadne. Co tedy znamená?

<details><summary>Řešení</summary>

Je to průměr, ke kterému se blíží průměr mnoha hodů (zákon velkých čísel), tedy „těžiště“
rozdělení. Nemusí to být možný výsledek ani nejčastější výsledek.

</details>

**3.** Proč rozptyl nedefinujeme jako střední hodnotu odchylky $`E[X - \mu]`$?

<details><summary>Řešení</summary>

Protože ta je vždycky nula: $`E[X - \mu] = E[X] - \mu = 0`$. Kladné a záporné odchylky se
vyruší. Čtverec odchylky je vždy nezáporný, takže se nic neruší.

</details>

**4.** Veličina $`X`$ má rozptyl $`4`$. Jaký rozptyl a směrodatnou odchylku má $`3X + 7`$?

<details><summary>Řešení</summary>

Rozptyl $`3^2 \cdot 4 = 36`$, směrodatná odchylka $`6`$. Přičtení sedmičky kolísání nezmění.

</details>

**5.** Součet $`100`$ hodů mincí $`\pm 1`$ kolísá typicky o $`10`$. O kolik kolísá součet $`10\,000`$
hodů? A o kolik jejich průměr?

<details><summary>Řešení</summary>

Součet: $`\sqrt{10\,000} = 100`$. Průměr: $`100/10\,000 = 0\text{,}01`$. Stokrát víc hodů dá
desetkrát větší kolísání součtu, ale desetkrát menší kolísání průměru.

</details>

**6.** Jaká je pravděpodobnost, že náhodné číslo z $`[0, 1]`$ bude přesně $`0\text{,}5`$? A že bude
mezi $`0\text{,}25`$ a $`0\text{,}5`$?

<details><summary>Řešení</summary>

Přesně $`0\text{,}5`$: nula. Mezi $`0\text{,}25`$ a $`0\text{,}5`$: plocha pod hustotou $`f = 1`$ na intervalu délky
$`0\text{,}25`$, tedy $`0\text{,}25`$.

</details>

**7.** Výsledky testu mají normální rozdělení s $`\mu = 50`$ a $`\sigma = 10`$. Jaká část
výsledků je mezi $`30`$ a $`70`$?

<details><summary>Řešení</summary>

$`30`$ a $`70`$ jsou $`\mu \pm 2\sigma`$, takže asi $`95\text{,}4\,\%`$.

</details>

**8.** K čemu je u generátoru náhodných čísel semínko?

<details><summary>Řešení</summary>

Určuje počáteční stav generátoru. Stejné semínko dá stejnou posloupnost čísel, takže jde
simulaci zopakovat (a zkontrolovat). Jiné semínko dá jiná čísla.

</details>

## Cvičení

**1. Sázky rytíře de Méré.** Spočítej pravděpodobnost, že a) ve čtyřech hodech kostkou padne
aspoň jedna šestka, b) ve $`24`$ hodech dvěma kostkami padne aspoň jednou dvojice šestek. Proč
první sázka vynášela a druhá prodělávala?

<details><summary>Řešení</summary>

Aspoň jedna šestka je opačný jev k „žádná šestka“. Ve čtyřech nezávislých hodech je
pravděpodobnost žádné šestky $`(5/6)^4`$ (pravidlo násobení), takže

$`\displaystyle P_a = 1 - \left(\frac56\right)^4 = 1 - \frac{625}{1296} \approx 0\text{,}5177.`$

Dvojice šestek má pravděpodobnost $`1/36`$, žádná dvojice ve $`24`$ hodech $`(35/36)^{24}`$:

$`\displaystyle P_b = 1 - \left(\frac{35}{36}\right)^{24} \approx 0\text{,}4914.`$

Rytíř sázel na jev a vyhrál, když jev nastal. První sázka vychází o kousek přes $`50\,\%`$,
druhá o kousek pod. De Méré uvažoval, že šance na šestku je $`1/6`$ a čtyři hody dají „$`4/6`$“,
šance na dvě šestky $`1/36`$ a $`24`$ hodů „$`24/36`$“, tedy taky $`4/6`$. Pravděpodobnosti jevů, které
mohou nastat zároveň, se ale nesčítají. Jestli de Méré rozdíl mezi $`51\text{,}8\,\%`$ a $`49\text{,}1\,\%`$
opravdu poznal u stolu, je sporné: na tak malý rozdíl by potřeboval tisíce her. Jisté je, že
Pascal s Fermatem ho spočítali přesně.

</details>

**2. Kostka na druhou.** Hra: hodíš kostkou a dostaneš druhou mocninu toho, co padlo, v korunách
(za šestku $`36`$ Kč). Jaká je spravedlivá cena hry? Porovnej s $`(E[X])^2`$.

<details><summary>Řešení</summary>

Spravedlivá cena je střední hodnota výhry:

$`\displaystyle E[X^2] = \frac{1 + 4 + 9 + 16 + 25 + 36}{6} = \frac{91}{6} \approx 15\text{,}17\ \text{Kč}.`$

Kdežto $`(E[X])^2 = 3\text{,}5^2 = 12\text{,}25`$ Kč. Rozdíl je přesně rozptyl:
$`E[X^2] - (E[X])^2 = 35/12 \approx 2\text{,}92`$ Kč. „Druhá mocnina průměru“ není „průměr druhých
mocnin“. Kolísání výhru zvyšuje, protože velké hody se umocněním zvětší víc, než se malé zmenší.
Tenhle rozdíl, způsobený rozptylem, bude hlavním hrdinou Itôova lemmatu v lekci 12.

</details>

**3. Kolik hodů?** Kolikrát musíš hodit kostkou, aby měl průměr hodů směrodatnou odchylku
nejvýš $`0\text{,}01`$?

<details><summary>Řešení</summary>

Odchylka průměru je $`\sigma/\sqrt{n}`$ s $`\sigma^2 = 35/12`$. Chceme $`\sigma/\sqrt{n} \le 0\text{,}01`$,
tedy $`\sigma^2/n \le 0\text{,}0001`$:

$`\displaystyle n \ge \frac{35/12}{0\text{,}0001} \approx 29\,167.`$

Na každé další desetinné místo přesnosti potřebuješ stokrát víc hodů. Proto jsou simulace
(metoda Monte Carlo, lekce 14) sice jednoduché, ale pomalé.

</details>

**4. Rovnoměrné číslo z [0, 2].** Jakou hustotu má náhodné číslo, které je stejně možné kdekoli
v intervalu $`[0, 2]`$? Spočítej integrály jeho střední hodnotu a rozptyl.

<details><summary>Řešení</summary>

Hustota je konstantní a plocha musí být $`1`$ na intervalu délky $`2`$, takže $`f(x) = \tfrac12`$.

$`\displaystyle E[X] = \int_0^2 x \cdot \tfrac12\,dx = \Big[\tfrac14 x^2\Big]_0^2 = 1,`$

$`\displaystyle \mathrm{Var}[X] = \int_0^2 (x - 1)^2 \cdot \tfrac12\,dx`$

$`\displaystyle = \Big[\tfrac16 (x - 1)^3\Big]_0^2 = \frac16 + \frac16 = \frac13.`$

Jinak: $`X = 2U`$, kde $`U`$ je rovnoměrné na $`[0, 1]`$, takže $`E[X] = 2 \cdot \tfrac12 = 1`$
a $`\mathrm{Var}[X] = 4 \cdot \tfrac{1}{12} = \tfrac13`$. Sedí.

</details>

**5. Kde se zvon láme.** Ukaž, že hustota standardního normálního rozdělení
$`\varphi(z) = \frac{1}{\sqrt{2\pi}}e^{-z^2/2}`$ mění v bodech $`z = \pm 1`$ vypouklost na prohnutost.
(Nápověda: spočítej druhou derivaci.)

<details><summary>Řešení</summary>

Řetízkovým pravidlem $`\varphi'(z) = -z\,\varphi(z)`$. Podle pravidla pro součin

$`\displaystyle \varphi''(z) = -\varphi(z) - z\,\varphi'(z) = -\varphi(z) + z^2\varphi(z) = (z^2 - 1)\,\varphi(z).`$

Protože $`\varphi > 0`$, je znaménko $`\varphi''`$ stejné jako znaménko $`z^2 - 1`$: záporné pro
$`|z| < 1`$ (kopec, vypouklý nahoru) a kladné pro $`|z| > 1`$ (chvosty prohnuté dolů). Zlom nastává
přesně v $`z = \pm 1`$, tedy ve vzdálenosti jedné sigmy od středu. Tak se dá $`\sigma`$ na grafu
přímo najít.

</details>

**6. Normální přiblížení jednoho součtu.** Sto hodů mincí $`\pm 1`$: přesná pravděpodobnost
součtu $`0`$ (padesát panen a padesát orlů) je asi $`7\text{,}96\,\%`$. Odhadni ji z normálního
rozdělení. (Nápověda: sousední možné součty jsou od sebe vzdálené $`2`$.)

<details><summary>Řešení</summary>

Součet má přibližně normální rozdělení s $`\mu = 0`$ a $`\sigma = 10`$. Pravděpodobnost součtu $`0`$
odpovídá ploše sloupce šířky $`2`$ (od $`-1`$ do $`1`$) pod hustotou, tedy zhruba výška hustoty
krát šířka:

$`\displaystyle P(\text{součet } 0) \approx 2 \cdot \frac{1}{10\sqrt{2\pi}} = \frac{2}{25\text{,}07} \approx 0\text{,}0798.`$

Normální přiblížení dá $`7\text{,}98\,\%`$ proti přesným $`7\text{,}96\,\%`$. Všimni si, že i nejpravděpodobnější
součet má jen asi osmiprocentní šanci. Že padne přesně padesát panen ze sta, je spíš
výjimka.

</details>

## Shrnutí

- **Pravděpodobnost** je číslo mezi $`0`$ a $`1`$, četnost při mnoha opakováních. Neslučitelné jevy:
  sčítání. Nezávislé pokusy: násobení.
- **Střední hodnota** $`E[X] = \sum x_k p_k`$ (spojitě $`\int x f(x)\,dx`$) je dlouhodobý průměr
  a spravedlivá cena sázky. Je **lineární**: $`E[X + Y] = E[X] + E[Y]`$.
- **Rozptyl** $`\mathrm{Var}[X] = E[(X - \mu)^2] = E[X^2] - \mu^2`$, **směrodatná odchylka**
  $`\sigma = \sqrt{\mathrm{Var}}`$. Platí $`\mathrm{Var}[aX + b] = a^2 \mathrm{Var}[X]`$.
- U **nezávislých** veličin se **rozptyly sčítají**. Součet $`n`$ veličin kolísá o $`\sigma\sqrt{n}`$,
  jejich průměr o $`\sigma/\sqrt{n}`$ (**zákon velkých čísel**).
- **Centrální limitní věta:** součet mnoha nezávislých náhod má přibližně **normální rozdělení**.
- Spojitá veličina má **hustotu** $`f`$: $`P(x \le X \le x + dx) = f(x)\,dx`$
  a $`P(a \le X \le b) = \int_a^b f(x)\,dx`$ je plocha pod křivkou.
- **Normální rozdělení:** $`f(x) = \frac{1}{\sigma\sqrt{2\pi}}e^{-(x - \mu)^2/(2\sigma^2)}`$.
  V $`\mu \pm \sigma`$, $`\mu \pm 2\sigma`$, $`\mu \pm 3\sigma`$ leží $`68\text{,}3`$, $`95\text{,}4`$ a $`99\text{,}7\,\%`$.
  $`X = \mu + \sigma Z`$.
- Počítač používá **pseudonáhodná čísla** se **semínkem**. Normální čísla dává Box–Mullerova
  metoda.

---

Předchozí lekce: [9. Parciální derivace a rovnice vedení tepla](09-vedeni-tepla.md) ·
Další lekce: [11. Náhodná procházka a Brownův pohyb](11-brownuv-pohyb.md)
