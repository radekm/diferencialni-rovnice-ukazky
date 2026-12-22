# Lekce 11: Náhodná procházka a Brownův pohyb

*Jak daleko dojde opilec, proč se náhoda za krátký čas $`dt`$ pohne o $`\sqrt{dt}`$ a co má
pyl ve vodě společného s teplem v tyči a s cenami na burze.*

## Úvod

V lekci 10 jsme se naučili počítat s náhodou: střední hodnota, rozptyl, normální rozdělení.
Hlavní poučení bylo **pravidlo odmocniny**: součet $`n`$ nezávislých náhod kolísá jen o
$`\sigma\sqrt{n}`$, ne o $`n\sigma`$.

Dnes náhodu rozpohybujeme v čase. Začneme **náhodnou procházkou**: každou sekundu hodíš mincí
a uděláš krok doprava nebo doleva. Pak budeme kroky zkracovat a zrychlovat, až dostaneme
**Brownův pohyb**, spojitý náhodný pohyb, kterým se v lekci 12 začnou hýbat ceny akcií.
Uvidíme, proč musí být krok úměrný **odmocnině** z času, a co to znamená pod kalkulovým
mikroskopem: Brownův pohyb je první funkce v učebnici, která se pod mikroskopem **nenarovná**.

A na konci nás čeká překvapení. Hustota náhodně se procházejících částic se řídí rovnicí vedení
tepla z lekce 9.

## 11.1 Náhodná procházka

Postav se na čáru doprostřed chodníku. Každou sekundu hodíš mincí: panna znamená krok doprava,
orel krok doleva. Kde budeš po $`n`$ krocích?

Poloha po $`n`$ krocích je součet $`n`$ nezávislých hodů mincí $`\pm 1`$. To přesně umíme z lekce 10:

- střední hodnota polohy je $`0`$ (doprava i doleva stejně často),
- rozptyl je $`n \cdot 1 = n`$,
- směrodatná odchylka je $`\sqrt{n}`$,
- pro velké $`n`$ je rozdělení polohy přibližně normální.

> **Pravidlo (náhodná procházka).** Po $`n`$ krocích délky $`1`$ je poloha náhodného chodce
> v průměru v nule, ale typicky ve vzdálenosti $`\sqrt{n}`$ od ní. Po stu krocích asi $`10`$, po
> deseti tisících asi $`100`$.

Chodec tedy nikam „nesměřuje“, a přesto se vzdaluje. Ne ale úměrně času jako auto, nýbrž jako
odmocnina z času. Desetkrát delší procházka, jen asi třikrát ($`\sqrt{10} \approx 3\text{,}16`$-krát)
větší vzdálenost.

Pustíš-li najednou tisíce chodců, rozlézají se z jednoho bodu do tvaru zvonu, který je čím dál
širší a nižší. Okraje „davu“ se vzdalují jako $`\pm\sqrt{n}`$, takže hranice davu v grafu poloha
proti času tvoří ležatou parabolu.

Často se tomu říká „procházka opilce“. Jak daleko dojde opilý námořník, který na každém rohu
zapomene, odkud šel? Mimochodem, šance, že se po sto krocích ocitne přesně tam, kde začal, je
$`7\text{,}96\,\%`$. Je to stejné číslo jako u součtu sta mincí v lekci 10, protože je to tentýž
součet.

## 11.2 Zjemňování kroku

Náhodná procházka je hrubá: krok za sekundu, vždy délky $`1`$. Skutečné náhodné pohyby (částice
ve vodě, cena akcie) se mění pořád, v každém okamžiku trochu. Zkusme procházku zjemnit:
kroky budou trvat jen $`\Delta t`$ a měřit $`\Delta x`$, a budeme obojí zmenšovat. Jak spolu mají
$`\Delta x`$ a $`\Delta t`$ souviset, aby z toho vyšlo něco rozumného?

Sleduj chodce do času $`t`$. Udělá $`n = t/\Delta t`$ kroků, každý s rozptylem $`(\Delta x)^2`$, takže
rozptyl jeho polohy je

```math
n\,(\Delta x)^2 = t\,\frac{(\Delta x)^2}{\Delta t}.
```

Zkusme tři volby:

- **$`\Delta x = \Delta t`$**, jako u obyčejného pohybu stálou rychlostí (dvakrát kratší čas,
  dvakrát kratší dráha). Rozptyl je $`t\,\Delta t`$ a s jemnějším krokem **mizí**. Kroky se
  navzájem vyruší a chodec zůstane stát v nule. Z náhody nic nezbude.
- **$`\Delta x = \sqrt[4]{\Delta t}`$**, kroky větší. Rozptyl je $`t/\sqrt{\Delta t}`$ a s jemnějším
  krokem **roste nade všechny meze**. Chodec se rozletí do nekonečna.
- **$`\Delta x = \sqrt{\Delta t}`$.** Rozptyl je $`t\,\frac{\Delta t}{\Delta t} = t`$, **ať je krok
  jakkoli jemný**. Tohle je jediná volba, která dá smysluplnou mez.

> **Pravidlo ($`\sqrt{\Delta t}`$).** Má-li zjemňovaná náhodná procházka v čase $`t`$ rozumný
> (konečný a nenulový) rozptyl, musí být délka kroku úměrná **odmocnině** z jeho trvání:
>
> ```math
> \Delta x = \sigma\sqrt{\Delta t}.
> ```
>
> Pak je rozptyl polohy v čase $`t`$ roven $`\sigma^2 t`$.

To je ta nejdůležitější a nejpodivnější věc celé lekce. U všech pohybů, které jsme dosud
potkali, byla změna polohy za krátký čas úměrná času: $`dx = v\,dt`$. U náhodného pohybu je
úměrná **odmocnině** z času. Pro krátké časy je odmocnina **mnohem větší** než čas sám:
$`\sqrt{0\text{,}0001} = 0\text{,}01`$, stokrát víc.

## 11.3 Brownův pohyb

Když se zjemňuje krok podle pravidla $`\Delta x = \sqrt{\Delta t}`$ donekonečna, dostaneme mez,
které se říká **Brownův pohyb** nebo **Wienerův proces** a značí se $`W(t)`$. Podle centrální
limitní věty má poloha v každém čase normální rozdělení (je to součet nesmírně mnoha drobných
kroků). Celou ho popisují tři vlastnosti:

> **Definice (Brownův pohyb).** $`W(t)`$ je náhodná funkce času, pro kterou platí:
> 1. $`W(0) = 0`$.
> 2. Přírůstek za dobu $`s`$, tedy $`W(t + s) - W(t)`$, má normální rozdělení se střední hodnotou
>    $`0`$ a rozptylem $`s`$.
> 3. Přírůstky za nepřekrývající se doby jsou nezávislé. (Brownův pohyb nemá paměť: co udělal
>    včera, nic neříká o tom, co udělá dnes.)
>
> Navíc je $`W`$ spojitá funkce: graf je jedna nepřetržitá čára.

Vlastnost 2 zahrnuje i pravidlo odmocniny: za dobu $`s`$ se $`W`$ změní typicky o $`\sqrt{s}`$.

**Historická poznámka.** Jméno má po skotském botanikovi Robertu Brownovi. Ten v roce 1827
mikroskopem pozoroval ve vodě drobné částečky z pylových zrn a viděl, že se bez ustání chvějí
a cestují sem a tam. Napřed myslel, že jsou živé, pak ale totéž viděl u prachu a rozemletého
skla. Vysvětlení přišlo až v roce 1905 od Alberta Einsteina: částečku ze všech stran bombardují
molekuly vody a náhodou ji jednou víc postrčí sem, jednou tam. Einstein spočítal, že průměrný
čtverec vzdálenosti, kterou částečka urazí, roste úměrně času, a navrhl, jak z toho změřit
velikost molekul. Jean Perrin to kolem roku 1908 změřil, a tím definitivně přesvědčil i poslední
pochybovače, že atomy a molekuly opravdu existují (Nobelova cena 1926).

Ještě o pět let dřív, v roce 1900, ale Brownův pohyb matematicky popsal francouzský student
Louis Bachelier ve své disertaci *Teorie spekulace*, vedené Henrim Poincarém. A nepopsal
pyl, ale **ceny na pařížské burze**! Jeho práce upadla na půl století v zapomnění, až ji
v padesátých letech znovu objevili ekonomové. Bachelier je tak praotcem matematických financí.
Matematicky přesně Brownův pohyb sestrojil v roce 1923 Norbert Wiener, odtud „Wienerův
proces“.

## 11.4 Brownův pohyb pod mikroskopem

Podívejme se na Brownův pohyb kalkulovým mikroskopem. Za nekonečně krátký okamžik $`dt`$ se změní
o

```math
dW = W(t + dt) - W(t),
```

náhodné číslo s normálním rozdělením, střední hodnotou $`0`$ a rozptylem $`dt`$. Typická velikost
$`dW`$ je tedy $`\sqrt{dt}`$.

Jak velké je $`\sqrt{dt}`$? Je to infinitezimál: menší než jakékoli kladné reálné číslo (protože
jeho druhá mocnina $`dt`$ je taková). Ale ve srovnání s $`dt`$ je nekonečně velké:

```math
\frac{\sqrt{dt}}{dt} = \frac{1}{\sqrt{dt}} \quad\text{je nekonečně velké číslo.}
```

Má to dva dramatické důsledky.

**Brownův pohyb nemá derivaci.** Sklon $`dW/dt`$ by byl náhodné číslo velikosti řádu
$`1/\sqrt{dt}`$, tedy nekonečně velký. Pod kalkulovým mikroskopem z lekce 0, který zvětšuje
obě osy stejně, se graf **nenarovná v přímku**. Místo toho čím dál divočeji skáče nahoru
a dolů a utíká z okna. Brownův pohyb je spojitý, ale nemá tečnu v žádném bodě. (Že je to
opravdu tak, dokázali Raymond Paley, Norbert Wiener a Antoni Zygmund v roce 1933.)

**Brownův pohyb je soběpodobný.** Když zvětšíš čas $`k`$-krát, ale svislou osu jen
$`\sqrt{k}`$-krát, vypadá zvětšený kousek cesty **stejně** jako celá cesta: stejně rozeklaně,
se stejně velkými výkyvy. Kde je hladká funkce pod mikroskopem nudná přímka, tam má Brownův pohyb
v každém měřítku stejně mnoho detailů. Takovým útvarům se říká **fraktály**.

A ještě jedna věc, která bude za chvíli hlavní. Čtverec přírůstku $`(dW)^2`$ má střední hodnotu
$`\mathrm{Var}[dW] = dt`$. Je tedy **prvního řádu**, stejně velký jako $`dt`$! V lekci 0 jsme
se naučili, že čtverec infinitezimálu (například $`(dx)^2`$) je druhého řádu a zahazuje se. Pro
$`dW`$ to neplatí, protože $`dW`$ sám je řádu $`\sqrt{dt}`$. Navíc se náhodnost $`(dW)^2`$ při sčítání
přes mnoho okamžiků vyruší: součet čtverců přírůstků Brownova pohybu přes interval délky $`t`$ je
skoro přesně $`t`$, ne náhodné číslo. Program to ukazuje v režimu *Mikroskop*. Z téhle
nenápadné rovnosti $`(dW)^2 = dt`$ vyroste v lekci 12 Itôovo lemma.

## 11.5 Drift a šum

Brownův pohyb sám o sobě nikam nesměřuje. Ceny akcií ale dlouhodobě (v průměru) rostou. Přidejme
tedy k náhodě pohyb stálou rychlostí:

```math
X(t) = \mu\,t + \sigma\,W(t).
```

Číslo $`\mu`$ je **drift** (průměrná rychlost) a $`\sigma`$ je **volatilita** (síla náhody). Pod
mikroskopem:

```math
dX = \mu\,dt + \sigma\,dW.
```

Tohle je naše první **stochastická diferenciální rovnice**: změna za okamžik je součet předvídatelné
části $`\mu\,dt`$ a náhodné části $`\sigma\,dW`$. Teď ji umíme vyřešit hned, je to zápis funkce $`X`$
výše. V lekci 12 přijdou zajímavější.

Za dobu $`T`$ je střední hodnota $`X`$ rovna $`\mu T`$ a směrodatná odchylka $`\sigma\sqrt{T}`$. Drift
roste jako $`T`$, šum jako $`\sqrt{T}`$. Pro krátkou dobu je proto **šum vždycky mnohem větší než
drift** a pro dlouhou naopak. Vyrovnají se, když $`\mu T = \sigma\sqrt{T}`$, tedy v čase

```math
T^* = \left(\frac{\sigma}{\mu}\right)^2.
```

**Příklad: akcie.** Představ si akcii, jejíž cena roste v průměru o $`\mu = 8\,\%`$ ročně
a kolísá s volatilitou $`\sigma = 20\,\%`$ ročně (zhruba jako široký akciový index, tedy průměr
cen mnoha velkých firem). Změnu ceny
v procentech budeme pro jednoduchost brát jako $`X(t)`$. (Je to přiblížení; přesnější model
přijde v lekci 12.) Burza je otevřená asi $`250`$ dní v roce, takže jeden obchodní den je
$`T = 1/250`$ roku.

- **Za den:** drift $`8/250 = 0\text{,}032\,\%`$, šum $`20/\sqrt{250} \approx 1\text{,}26\,\%`$. Šum je
  čtyřicetkrát větší. Pravděpodobnost, že akcie za den klesne, je $`49\text{,}0\,\%`$: skoro hod
  mincí.
- **Za rok:** drift $`8\,\%`$, šum $`20\,\%`$, pravděpodobnost ztráty $`34\text{,}5\,\%`$.
- **Za 25 let:** drift $`200\,\%`$, šum $`100\,\%`$, pravděpodobnost ztráty $`2\text{,}3\,\%`$.

Drift se vyrovná šumu za $`(20/8)^2 = 6\text{,}25`$ roku. Proto má smysl sledovat akcie po letech,
a ne po dnech. Denní pohyby jsou skoro čistý šum. (Pravděpodobnosti jsme spočítali z normálního
rozdělení: ztráta je $`X(T) < 0`$, tedy $`Z < -\mu T/(\sigma\sqrt{T})`$, a to je plocha
$`\Phi(-\mu\sqrt{T}/\sigma)`$ z lekce 10.)

## 11.6 Brownův pohyb a rovnice vedení tepla

Vrať se k náhodné procházce s kroky $`\pm\Delta x`$ po čase $`\Delta t`$ a pusť z jednoho místa obrovský
dav chodců. Označ $`p(x, t)`$ podíl chodců, kteří jsou v čase $`t`$ v místě $`x`$. Kdo bude v místě $`x`$
v čase $`t + \Delta t`$? Polovina z těch, kdo stáli o krok vlevo (hodili pannu), a polovina z těch,
kdo stáli o krok vpravo (hodili orla):

```math
p(x,\ t + \Delta t) = \tfrac12\,p(x - \Delta x,\ t) + \tfrac12\,p(x + \Delta x,\ t).
```

Tuhle rovnici už známe! Je to **explicitní schéma z lekce 9 s $`r = \tfrac12`$**: nová hodnota je
průměr sousedů (cvičení 5 lekce 9). Rozepišme to. Odečti $`p(x, t)`$ od obou stran:

```math
p(x,\ t + \Delta t) - p(x, t) = \tfrac12\,\big[p(x + \Delta x, t) - 2p(x, t) + p(x - \Delta x, t)\big]
\approx \tfrac12\,\frac{\partial^2 p}{\partial x^2}\,(\Delta x)^2
```

podle pravidla o druhé derivaci a sousedech z oddílu 9.3. Pro Brownův pohyb je $`(\Delta x)^2 = \Delta t`$.
Vydělíme $`\Delta t`$ a necháme krok jít k nule:

> **Věta (hustota Brownova pohybu).** Hustota $`p(x, t)`$ polohy Brownova pohybu splňuje rovnici
> vedení tepla
>
> ```math
> \frac{\partial p}{\partial t} = \frac12\,\frac{\partial^2 p}{\partial x^2},
> ```
>
> tedy s teplotní vodivostí $`D = \tfrac12`$. Pro $`\sigma\,W`$ je $`D = \tfrac12\sigma^2`$. Řešení,
> které začíná v jednom bodě, je hustota normálního rozdělení s rozptylem $`t`$:
>
> ```math
> p(x, t) = \frac{1}{\sqrt{2\pi t}}\;e^{-\frac{x^2}{2t}}.
> ```

(Že tahle funkce rovnici splňuje, ověříš ve cvičení 4.)

Tohle je Einsteinův objev z roku 1905 z druhé strany: **teplo je náhodný pohyb molekul**. Rovnice
vedení tepla popisuje, jak se rozlézá dav náhodně se strkajících částic, ať jsou to kapky inkoustu
ve vodě, cukr v neumíchaném čaji, nebo „kousky tepla“ v kovové tyči. Proto se horký střed tyče
v lekci 9 rozléval do tvaru zvonu. Šířka zvonu (směrodatná odchylka) roste jako $`\sqrt{2Dt}`$:
v dlouhé tyči ze stejného materiálu jako v lekci 9 ($`D = 1\ \mathrm{cm^2/s}`$) je to po jedné sekundě asi
$`1\text{,}4`$ cm a po sto sekundách $`14`$ cm. (Desetcentimetrová tyč z lekce 9 je na to už krátká:
teplo dávno dorazí ke koncům a zvon se o ně zarazí.)

A pro nás nejdůležitější: rovnice pro cenu opce, ke které se dopracujeme v lekci 14, se dá
převést právě na rovnici vedení tepla. Náhoda, teplo a peníze se potkají v jedné rovnici.

## Vyzkoušej v programu

V programu vyber lekci **11. Brownův pohyb**. Nahoře přepínáš mezi režimy *Náhodné procházky*,
*Zjemňování kroku*, *Mikroskop* a *Drift a šum*.

**1. Náhodné procházky.** Je nastaveno $`2000`$ chodců po $`100`$ krocích.

![2000 náhodných procházek po 100 krocích](img/l11-prochazky.png)

Barevné lomené čáry jsou cesty prvních třiceti chodců. Červené čárkované čáry jsou $`\pm\sqrt{n}`$,
tečkované $`\pm 2\sqrt{n}`$: ležaté paraboly, mezi kterými je většina chodců. Vpravo je otočený
histogram poloh po stém kroku a normální hustota s rozptylem $`100`$. Simulace dala průměrnou
polohu $`-0\text{,}054`$, rozptyl $`103\text{,}1`$ a $`7\text{,}20\,\%`$ chodců skončilo přesně v nule (teorie $`0`$,
$`100`$ a $`7\text{,}96\,\%`$). Zkus $`1000`$ kroků: dav se roztáhne na asi $`\pm 32`$, jen třikrát víc.

**2. Zjemňování kroku.** Přepni na *Zjemňování kroku*. Je zvoleno $`\Delta x = \sqrt{\Delta t}`$
a $`1000`$ kroků do času $`1`$.

![1000 kroků s Δx = √Δt](img/l11-zjemnovani.png)

Cesty už nevypadají jako lomené čáry, ale jako roztřesené křivky. Rozptyl v čase $`1`$ je
$`n\,(\Delta x)^2 = 1`$, simulace s tisícem chodců dala $`0\text{,}9872`$. Vpravo je graf rozptylu
v čase $`1`$ proti počtu kroků (obě osy logaritmicky). Modrá přímka pro $`\Delta x = \sqrt{\Delta t}`$
je vodorovná. Posouvej počet kroků od $`1`$ do $`4096`$: cesty jsou čím dál jemněji rozeklané,
ale rozsah zůstává stejný.

**3. Krok úměrný času.** Vyber $`\Delta x = \Delta t`$.

![1000 kroků s Δx = Δt](img/l11-zjemnovani-dt.png)

Všechny cesty jsou nalepené na nule. Rozptyl je $`1/n = 0\text{,}001`$ (simulace $`0\text{,}0009872`$)
a s jemnějším krokem dál klesá: oranžová přímka vpravo má sklon $`-1`$.

**4. Příliš velký krok.** Vyber $`\Delta x = \sqrt[4]{\Delta t}`$.

![1000 kroků s Δx = ⁴√Δt](img/l11-zjemnovani-ctvrta.png)

Teď cesty uletí do $`\pm 10`$ a dál. Rozptyl je $`\sqrt{1000} \approx 31\text{,}62`$ (simulace $`31\text{,}22`$)
a s jemnějším krokem roste. Všimni si, že ve všech třech obrázcích mají cesty **stejný tvar**:
program používá stejné hody mincí, jen je pokaždé násobí jinou délkou kroku.

**5. Mikroskop.** Přepni na *Mikroskop*. Vlevo je jedna cesta Brownova pohybu na intervalu
$`[0, 1]`$ (spočítaná s $`262\,144`$ kroky), vpravo hladká funkce.

![Cesta Brownova pohybu a hladká funkce bez zvětšení](img/l11-mikroskop-1.png)

V tabulce je součet čtverců přírůstků přes celou cestu: po zaokrouhlení $`1`$, tedy délka intervalu.

**6. Zvětšení s odmocninou.** Posuň zvětšení na $`256\times`$. Zaškrtnuté je *svisle zvětšit jen
√-krát*, takže svisle je zvětšení $`16\times`$.

![Zvětšení 256× v čase a 16× svisle](img/l11-mikroskop-256.png)

Brownův pohyb vypadá pořád stejně rozeklaně, i když je okno $`256`$-krát užší. Rozpětí cesty
v okně je $`0\text{,}0888`$, tedy řádově $`\sqrt{0\text{,}0039} = 0\text{,}0625`$. Hladká funkce se mezitím
narovnala do skoro vodorovné čáry. Součet $`(\Delta W)^2`$ v okně je $`0\text{,}00347`$, zhruba šířka okna
$`0\text{,}0039`$.

**7. Kalkulový mikroskop.** Zruš zaškrtnutí, takže obě osy se zvětšují stejně ($`256\times`$), jako
v lekci 0.

![Zvětšení 256× v obou osách](img/l11-mikroskop-256-rovne.png)

Hladká funkce je pod tímhle mikroskopem přímka se sklonem, přesně podle lekce 0. Brownův pohyb ale
divoce kmitá přes celé okno a utíká z něj. Kalkulový mikroskop z něj přímku neudělá: nemá
derivaci.

**8. Drift a šum za den.** Přepni na *Drift a šum*. Je nastaven drift $`8\,\%`$ a volatilita
$`20\,\%`$ ročně. Posuň dobu $`T`$ na nejkratší hodnotu, jeden obchodní den.

![Drift 8 % a volatilita 20 % během jednoho dne](img/l11-drift-den.png)

Černá čára driftu je skoro vodorovná ($`0\text{,}032\,\%`$), cesty se rozlézají o $`\pm 1\text{,}26\,\%`$
a nahoru i dolů jich jde zhruba stejně. Pravděpodobnost ztráty $`49\text{,}0\,\%`$.

**9. Drift a šum za 25 let.** Posuň dobu na $`25`$ let.

![Drift 8 % a volatilita 20 % během 25 let](img/l11-drift-25.png)

Teď jasně vede drift: černá čára stoupá na $`200\,\%`$, pás $`\pm 2\sigma\sqrt{t}`$ se rozevírá jen jako
odmocnina a skoro všechny cesty skončily v plusu. Pravděpodobnost ztráty $`2\text{,}3\,\%`$. Zkus
volatilitu $`40\,\%`$: drift se vyrovná šumu až za $`25`$ let.

## Kontrolní otázky

**1.** Jak daleko od začátku bývá typicky náhodný chodec po $`400`$ krocích délky $`1`$?

<details><summary>Řešení</summary>

Asi $`\sqrt{400} = 20`$ kroků (to je směrodatná odchylka polohy). Kdyby šel pořád stejným
směrem, byl by $`400`$ kroků daleko.

</details>

**2.** Průměrná poloha chodců je pořád nula. Jak to, že se dav přesto rozlézá?

<details><summary>Řešení</summary>

Střední hodnota polohy je nula, protože chodců vlevo je stejně jako vpravo. Rozptyl (průměrný
čtverec vzdálenosti od nuly) ale roste jako $`n`$. Dav se rozšiřuje souměrně na obě strany, takže
se těžiště nehýbe.

</details>

**3.** Co se stane se zjemňovanou náhodnou procházkou, když zvolíš $`\Delta x = \Delta t`$?

<details><summary>Řešení</summary>

Rozptyl polohy v čase $`t`$ je $`n(\Delta x)^2 = t\,\Delta t`$ a s jemnějším krokem jde k nule.
Kladné a záporné kroky se vyruší a chodec zůstane v nule. Z náhody nic nezbude.

</details>

**4.** Proč Brownův pohyb nemá derivaci?

<details><summary>Řešení</summary>

Za okamžik $`dt`$ se změní o $`dW`$ typické velikosti $`\sqrt{dt}`$. Podíl $`dW/dt`$ je pak řádu
$`1/\sqrt{dt}`$, tedy nekonečně velký. Graf se pod kalkulovým mikroskopem nenarovná v přímku.

</details>

**5.** Jakou střední hodnotu má $`(dW)^2`$? Je to infinitezimál prvního, nebo druhého řádu?

<details><summary>Řešení</summary>

$`E[(dW)^2] = \mathrm{Var}[dW] = dt`$. Je to infinitezimál **prvního** řádu, stejného jako
$`dt`$. Proto ho nesmíme zahodit, i když je to čtverec.

</details>

**6.** Akcie má drift $`8\,\%`$ a volatilitu $`20\,\%`$ ročně. Převládá za jeden týden drift,
nebo šum?

<details><summary>Řešení</summary>

Šum. Drift a šum se vyrovnají až za $`(20/8)^2 = 6\text{,}25`$ roku. Za týden ($`1/52`$ roku) je drift
asi $`0\text{,}15\,\%`$ a šum $`20/\sqrt{52} \approx 2\text{,}8\,\%`$.

</details>

**7.** Jakou rovnicí se řídí hustota polohy Brownova pohybu? Jakou má teplotní vodivost?

<details><summary>Řešení</summary>

Rovnicí vedení tepla $`\partial p/\partial t = \tfrac12\,\partial^2 p/\partial x^2`$, tedy $`D = \tfrac12`$.
Pro $`\sigma W`$ je $`D = \tfrac12\sigma^2`$.

</details>

**8.** Zvětšíš-li cestu Brownova pohybu stokrát v čase, kolikrát ji musíš zvětšit svisle, aby
vypadala stejně?

<details><summary>Řešení</summary>

$`\sqrt{100} = 10`$-krát. Za stokrát kratší dobu se Brownův pohyb změní typicky desetkrát méně.

</details>

## Cvičení

**1. Čtyři kroky.** Náhodný chodec udělá čtyři kroky $`\pm 1`$. Vypiš všechny možné konečné polohy
a jejich pravděpodobnosti. Spočítej z nich střední hodnotu a rozptyl polohy a porovnej s pravidlem
z oddílu 11.1.

<details><summary>Řešení</summary>

Je $`2^4 = 16`$ stejně pravděpodobných posloupností hodů. Poloha je (počet panen) minus (počet
orlů). Počet posloupností s $`k`$ pannami je $`1, 4, 6, 4, 1`$ pro $`k = 0, \ldots, 4`$:

| poloha | $`-4`$ | $`-2`$ | $`0`$ | $`2`$ | $`4`$ |
|---|---|---|---|---|---|
| pravděpodobnost | $`\tfrac{1}{16}`$ | $`\tfrac{4}{16}`$ | $`\tfrac{6}{16}`$ | $`\tfrac{4}{16}`$ | $`\tfrac{1}{16}`$ |

Střední hodnota je $`0`$ (tabulka je souměrná). Rozptyl:

$`\displaystyle \frac{16 \cdot 1 + 4 \cdot 4 + 0 \cdot 6 + 4 \cdot 4 + 16 \cdot 1}{16} = \frac{64}{16} = 4.`$

Přesně $`n = 4`$, jak říká pravidlo. Návrat do nuly má pravděpodobnost $`6/16 = 37\text{,}5\,\%`$.

</details>

**2. Proč odmocnina.** Předpokládej, že délka kroku je $`\Delta x = c\,(\Delta t)^a`$ pro nějaká
kladná čísla $`c`$ a $`a`$. Pro jaké $`a`$ má poloha v čase $`t`$ při $`\Delta t \to 0`$ konečný a nenulový
rozptyl?

<details><summary>Řešení</summary>

Rozptyl v čase $`t`$ je

$`\displaystyle \frac{t}{\Delta t}\,c^2 (\Delta t)^{2a} = c^2\,t\,(\Delta t)^{2a - 1}.`$

Pro $`2a - 1 > 0`$ jde k nule, pro $`2a - 1 < 0`$ do nekonečna. Konečný a nenulový je jen pro
$`2a - 1 = 0`$, tedy $`a = \tfrac12`$. Pak je rozptyl $`c^2 t`$, takže $`c`$ hraje roli $`\sigma`$.

</details>

**3. Jak velké je √dt.** Měř čas v letech. Kolikrát je $`\sqrt{\Delta t}`$ větší než $`\Delta t`$ pro
jeden obchodní den ($`\Delta t = 1/250`$)? A pro jednu minutu obchodování (obchodní den má asi
$`390`$ minut)?

<details><summary>Řešení</summary>

Podíl je $`\sqrt{\Delta t}/\Delta t = 1/\sqrt{\Delta t}`$.

Den: $`\sqrt{250} \approx 15\text{,}8`$.

Minuta: $`\Delta t = 1/(250 \cdot 390) = 1/97\,500`$, podíl $`\sqrt{97\,500} \approx 312`$.

Čím kratší čas, tím víc náhoda převládá nad čímkoli, co je úměrné času. Pro nekonečně krátké
$`dt`$ je převaha nekonečná.

</details>

**4. Hustota řeší rovnici vedení tepla.** Ověř derivováním, že
$`p(x, t) = (2\pi t)^{-1/2}\,e^{-x^2/(2t)}`$ splňuje $`\dfrac{\partial p}{\partial t} = \dfrac12\,\dfrac{\partial^2 p}{\partial x^2}`$.

<details><summary>Řešení</summary>

Derivace podle $`x`$ ($`t`$ je konstanta). Řetízkovým pravidlem

$`\displaystyle \frac{\partial p}{\partial x} = -\frac{x}{t}\,p,`$

$`\displaystyle \frac{\partial^2 p}{\partial x^2} = -\frac{1}{t}\,p - \frac{x}{t}\cdot\left(-\frac{x}{t}\,p\right)`$

$`\displaystyle = \left(\frac{x^2}{t^2} - \frac{1}{t}\right) p.`$

Derivace podle $`t`$ ($`x`$ je konstanta). Součin $`(2\pi)^{-1/2}\,t^{-1/2}`$ a $`e^{-x^2/(2t)}`$:

$`\displaystyle \frac{\partial p}{\partial t} = -\frac{1}{2t}\,p + \frac{x^2}{2t^2}\,p`$

$`\displaystyle = \frac12\left(\frac{x^2}{t^2} - \frac{1}{t}\right) p.`$

(Derivace exponentu $`-x^2/(2t)`$ podle $`t`$ je $`x^2/(2t^2)`$.) Porovnej: $`\partial p/\partial t`$ je
přesně polovina $`\partial^2 p/\partial x^2`$.

</details>

**5. Cukr v čaji.** Molekuly cukru se ve vodě pohybují náhodně s $`D \approx 5\text{,}2 \cdot 10^{-6}\ \mathrm{cm^2/s}`$. Typická vzdálenost, kam se dostanou za čas $`t`$, je $`\sqrt{2Dt}`$. Jak dlouho
trvá, než se cukr bez míchání rozšíří o $`1`$ cm?

<details><summary>Řešení</summary>

Z $`\sqrt{2Dt} = 1`$ cm je

$`\displaystyle t = \frac{1}{2D} = \frac{1}{2 \cdot 5\text{,}2 \cdot 10^{-6}} \approx 96\,000\ \text{s} \approx 27\ \text{hodin}.`$

Na $`2`$ cm by to bylo čtyřikrát déle, asi čtyři a půl dne. Náhodný pohyb je na velké vzdálenosti
beznadějně pomalý, protože vzdálenost roste jen jako $`\sqrt{t}`$. Proto čaj mícháme. (Ve
skutečnosti cukr roznáší i proudění, které v hrnku vzniká samo, když se voda u stěn ochlazuje.
Neumíchaný čaj se proto osladí rychleji než za den, ale pořád pomalu.)

</details>

**6. Jak dlouho držet akcie.** Akcie má drift $`\mu = 8\,\%`$ a volatilitu $`\sigma = 20\,\%`$
ročně a změnu ceny bereme jako $`X(T) = \mu T + \sigma W(T)`$. Jak dlouho ji musíš držet, aby
pravděpodobnost ztráty klesla pod $`5\,\%`$? (Z tabulek: $`\Phi(-1\text{,}645) = 0\text{,}05`$.)

<details><summary>Řešení</summary>

Ztráta je $`X(T) < 0`$, tedy $`Z < -\mu\sqrt{T}/\sigma`$. Pravděpodobnost je $`\Phi(-\mu\sqrt{T}/\sigma)`$
a ta je pod $`5\,\%`$, když $`\mu\sqrt{T}/\sigma \ge 1\text{,}645`$:

$`\displaystyle \sqrt{T} \ge \frac{1\text{,}645 \cdot 20}{8} = 4\text{,}11,`$

$`\displaystyle T \ge 16\text{,}9\ \text{roku}.`$

V programu nastav dobu $`16\text{,}9`$ roku a ověř, že pravděpodobnost ztráty je $`5\text{,}0\,\%`$. (Ve
skutečném světě je to složitější: volatilita se mění, drift nikdo nezná přesně a vliv má
i inflace. Řád velikosti ale sedí.)

</details>

## Shrnutí

- **Náhodná procházka** s kroky $`\pm 1`$: po $`n`$ krocích střední hodnota $`0`$, rozptyl $`n`$,
  typická vzdálenost $`\sqrt{n}`$, rozdělení přibližně normální.
- Při zjemňování musí být **$`\Delta x = \sigma\sqrt{\Delta t}`$**. S kratšími kroky náhoda zmizí,
  s delšími uletí.
- **Brownův pohyb** $`W(t)`$: $`W(0) = 0`$, nezávislé přírůstky, $`W(t + s) - W(t)`$ normální se
  střední hodnotou $`0`$ a rozptylem $`s`$.
- Pod mikroskopem: **$`dW \sim \sqrt{dt}`$**, nekonečně větší než $`dt`$. Brownův pohyb nemá
  derivaci a je **soběpodobný** (čas $`k`$-krát, výška $`\sqrt{k}`$-krát).
- **$`(dW)^2`$ má střední hodnotu $`dt`$**: je prvního řádu a nesmí se zahodit. Součet $`(\Delta W)^2`$
  přes interval délky $`t`$ je skoro přesně $`t`$.
- **Drift a šum:** $`dX = \mu\,dt + \sigma\,dW`$. Drift roste jako $`T`$, šum jako $`\sqrt{T}`$,
  vyrovnají se v čase $`(\sigma/\mu)^2`$.
- Hustota Brownova pohybu splňuje **rovnici vedení tepla** $`\partial p/\partial t = \tfrac12\,\partial^2 p/\partial x^2`$. Teplo je náhodný pohyb molekul (Einstein 1905).

---

Předchozí lekce: [10. Náhoda](10-nahoda.md) ·
Další lekce: [12. Stochastické diferenciální rovnice a Itôovo lemma](12-itoovo-lemma.md)
