# Lekce 13: Opce

*Co je opce, proč na její ceně nezáleží, jestli akcie spíš poroste, a jak se banka, která
opci prodala, zbaví rizika.*

## Úvod

V lekci 12 jsme sestavili model ceny akcie, geometrický Brownův pohyb. Dnes se konečně dostaneme
k financím: k **opcím**. Opce je smlouva, jejíž výplata závisí na tom, jakou cenu bude mít akcie
v nějakém budoucím dni. Kolik má taková smlouva stát dnes, když budoucí cenu nikdo nezná?

Odpověď je překvapivá. Nejde o to odhadnout, jestli akcie spíš stoupne, nebo klesne. Opci jde
totiž **poskládat** z akcie a peněz v bance, a cena opce je prostě cena té skládačky. Pokud by
stála jinak, dal by se vydělat zaručený zisk bez jakéhokoli rizika, a to se na trhu dlouho
neudrží.

Začneme od nuly: co je akcie, úrok a opce. Pak vysvětlíme, co je **arbitráž**, a v nejjednodušším
možném modelu, kde akcie může jen vyskočit nahoru, nebo spadnout dolů, opci poskládáme. Z mnoha
takových kroků postavíme **binomický strom**, a nakonec si v programu vyzkoušíme, jak se banka,
která opci prodala, **zajišťuje**. Tím si připravíme půdu pro Black–Scholesův vzorec v lekci 14.

## 13.1 Akcie a úrok

**Akcie** je kousek firmy. Kdo vlastní akcii, vlastní malý podíl na firmě. Akcie velkých firem
se kupují a prodávají na **burze**, a jejich cena se mění podle toho, kolik jsou za ně lidé
ochotní zaplatit. Právě tuhle cenu modelujeme geometrickým Brownovým pohybem. (Firmy někdy
akcionářům vyplácejí část zisku, **dividendu**. Pro jednoduchost budeme počítat s akciemi bez
dividend.)

**Úrok** známe z lekce 3: kdo uloží peníze do banky, dostane za to úrok. Funguje to i obráceně:
kdo si peníze půjčí, úrok platí. V celé lekci budeme předpokládat, že ukládat i půjčovat se dá
za stejnou roční sazbu $`r`$ se spojitým úročením. Uložená koruna za dobu $`T`$ naroste na $`e^{rT}`$
a částka $`K`$, kterou chceme mít za dobu $`T`$, má dnes **současnou hodnotu** $`K\,e^{-rT}`$.

Takové sazbě se říká **bezriziková**: peníze v bance (nebo půjčené státu, který vždycky
zaplatí) se vrátí s jistotou. Akcie může vydělat víc, ale taky může prodělat. Za riziko chtějí
investoři odměnu, proto u akcií čekáme drift $`\mu`$ vyšší než $`r`$. Budeme počítat se sazbou
$`r = 4\,\%`$ a s akcií z lekce 12: dnešní cena $`S_0 = 100`$, drift $`\mu = 8\,\%`$, volatilita
$`\sigma = 20\,\%`$ ročně. Současná hodnota $`100`$ Kč splatných za rok je
$`100\,e^{-0\text{,}04} = 96\text{,}08`$ Kč.

## 13.2 Opce

> **Definice (opce).** **Kupní opce** je právo (ale ne povinnost) koupit v den **splatnosti** $`T`$
> jednu akcii za předem dohodnutou **realizační cenu** $`K`$. **Prodejní opce** je právo akcii
> v den splatnosti za cenu $`K`$ prodat.

Každodenní příklad: záloha na byt. Zaplatíš majiteli $`10\,000`$ Kč za to, že ti byt do konce roku
podrží za $`3`$ miliony. Když ceny bytů vyletí, byt za $`3`$ miliony koupíš a vyděláš. Když spadnou,
nekoupíš ho, a přijdeš jen o zálohu. Záloha je **prémie** (cena opce), $`3`$ miliony realizační
cena. Prodejní opce je zase jako pojištění: zaručuje, že akcii prodáš aspoň za $`K`$, i kdyby
její cena spadla.

**Výplata.** Jakou hodnotu má kupní opce v den splatnosti? Když akcie stojí $`S(T) > K`$, uplatníš právo:
koupíš za $`K`$ akcii, která má cenu $`S(T)`$, a máš $`S(T) - K`$. Když $`S(T) \le K`$, právo
neuplatníš a nemáš nic. Podobně pro prodejní opci:

```math
\text{kupní opce: } \max\big(S(T) - K,\ 0\big),
\qquad
\text{prodejní opce: } \max\big(K - S(T),\ 0\big).
```

Graf výplaty je lomená čára: vodorovná nula a pak přímka se sklonem $`1`$ (u prodejní opce $`-1`$)
začínající v realizační ceně. Zalomení v bodě $`K`$ je to, co dělá opce zajímavými, a jak uvidíme,
i obtížnými. Obchodníci říkají, že opce je **v penězích**, když by při dnešní ceně akcie něco
vyplatila (u kupní $`S > K`$), a **na penězích**, když $`S = K`$.

**Zisk** je výplata minus zaplacená prémie. Kupující kupní opce s $`K = 100`$, která stojí $`9\text{,}92`$
Kč (za chvíli uvidíme proč), vydělá, jen když akcie za rok překoná $`109\text{,}92`$. Ztratit může
nejvýš prémii. Prodávající má přesně opačný zisk: dostane prémii hned, ale když akcie vyletí,
musí doplácet, teoreticky neomezeně.

**Páka.** Proč opce kupovat? Porovnej: za $`100`$ Kč koupíš akcii, nebo za $`9\text{,}92`$ Kč kupní opci.
Když akcie za rok stoupne na $`120`$, akcie vydělala $`20\,\%`$, kdežto opce vyplatí $`20`$ Kč, tedy
$`+102\,\%`$ z vložených peněz. Když akcie klesne na $`95`$, akcie ztratila $`5\,\%`$ a opce $`100\,\%`$.
Opce tedy pohyby akcie **zesilují**. Někdo je kupuje jako sázku, někdo jako pojištění.

Opcím, které jde uplatnit jen v den splatnosti, se říká **evropské**. (**Americké** opce jde
uplatnit kdykoli do splatnosti. Pro nás budou všechny opce evropské.)

**Historická poznámka.** Podle Aristotela si filozof Thalés z Mílétu kdysi předpověděl bohatou
úrodu oliv a už v zimě si za malou zálohu zamluvil všechny lisy na olivy v okolí. Když přišla
sklizeň, pronajímal je za vysokou cenu. Zamluvení lisu bylo vlastně kupní opcí. V Nizozemsku se
ve 30. letech 17. století za tulipánové horečky obchodovalo s právy na koupi cibulek. Opce se pak
obchodovaly v Amsterdamu i v Londýně, ale každá byla vlastní smlouvou dvou stran. Obchod
se standardizovanými opcemi na burze začal až v dubnu 1973, kdy se otevřela Chicagská opční burza
(CBOE).
Ve stejném roce vyšel Black–Scholesův článek, a během pár let počítali obchodníci ceny opcí
na kapesních kalkulačkách přímo podle něj.

## 13.3 Arbitráž

> **Definice (arbitráž).** **Arbitráž** je obchod, který nic nestojí, v žádném případě neprodělá
> a v některém případě vydělá. Zaručený zisk bez rizika.

Každodenní příklad: jedna směnárna kupuje eura za $`25`$ Kč a jiná ve vedlejší ulici je prodává
za $`24`$ Kč. Koupíš ve druhé, prodáš v první, a na každém euru máš korunu bez jakéhokoli rizika.
Kdyby to šlo, všichni by to dělali, druhá směnárna by eura rychle vyprodala a ceny by se
srovnaly. Proto předpokládáme:

> **Pravidlo (žádná arbitráž).** Na trhu nejsou arbitráže. Důsledek: **dvě portfolia, která
> v každém možném případě vyplatí totéž, musí mít dnes stejnou cenu.** (Jinak bychom dražší
> prodali, levnější koupili a rozdíl shrábli.)

**Portfolio** je prostě to, co máme: několik akcií, opcí, peníze v bance (kladné, když jsme uložili,
záporné, když jsme si půjčili). Budeme potřebovat i **prodej nakrátko**: půjčíš si akcii od někoho,
kdo ji má, hned ji prodáš, a později ji koupíš zpátky a vrátíš. Máš tak „mínus jednu akcii“. Když
cena mezitím klesne, vyděláš.

**Parita kupní a prodejní opce.** Porovnej dvě portfolia se stejnými $`K`$ a $`T`$:

- portfolio A: jedna kupní opce a v bance $`K\,e^{-rT}`$ (za dobu $`T`$ naroste přesně na $`K`$),
- portfolio B: jedna prodejní opce a jedna akcie.

V den splatnosti má A hodnotu $`\max(S - K, 0) + K = \max(S, K)`$ a B hodnotu $`\max(K - S, 0) + S = \max(K, S)`$.
Ověř si obě rovnosti pro $`S > K`$ i pro $`S < K`$. Vyplácejí vždycky totéž, takže podle pravidla stojí
dnes stejně:

> **Věta (parita kupní a prodejní opce).** Pro evropské opce se stejnou realizační cenou
> a splatností platí
>
> ```math
> C - P = S_0 - K\,e^{-rT},
> ```
>
> kde $`C`$ je cena kupní a $`P`$ prodejní opce.

Pro naši akcii a $`K = 100`$ je pravá strana $`100 - 96\text{,}08 = 3\text{,}92`$. Stojí-li kupní opce $`9\text{,}92`$,
musí prodejní stát $`6\text{,}00`$. Nevíme zatím, kolik má stát kupní opce, ale už víme, že obě ceny
spolu pevně souvisí.

Podobně se dají odvodit **meze**: kupní opce nemůže stát víc než akcie (opce nikdy nevyplatí víc
než akcie sama) a nemůže stát méně než $`S_0 - K\,e^{-rT}`$ (z parity, protože $`P \ge 0`$). Pro nás tedy
$`3\text{,}92 \le C \le 100`$. Tohle rozpětí je ale obrovské. K přesné ceně potřebujeme model.

## 13.4 Jeden krok: poskládej si opci

Začneme nejjednodušším modelem, jaký si lze představit. Akcie dnes stojí $`100`$ a za rok bude stát
buď $`120`$, nebo $`90`$. Nic jiného se stát nemůže. Úrok budeme zatím brát nulový. Kolik stojí kupní
opce s $`K = 100`$?

V den splatnosti vyplatí $`20`$ (když akcie stoupne), nebo $`0`$ (když klesne). Zkusíme stejnou výplatu
poskládat z $`\Delta`$ akcií a $`B`$ korun v bance. Portfolio musí v obou případech vyplatit totéž co opce:

```math
120\,\Delta + B = 20,
\qquad
90\,\Delta + B = 0.
```

Odečtením rovnic $`30\,\Delta = 20`$, tedy $`\Delta = 2/3`$, a dosazením $`B = -60`$. Portfolio „$`\tfrac23`$ akcie
a půjčka $`60`$ Kč“ vyplatí v obou případech přesně to, co opce: $`\tfrac23 \cdot 120 - 60 = 20`$
a $`\tfrac23 \cdot 90 - 60 = 0`$. Takovému portfoliu se říká **replikující** (napodobuje opci). Dnes
stojí $`\tfrac23 \cdot 100 - 60 = 6\text{,}67`$ Kč. A protože opce a portfolio
vyplácejí vždycky totéž, musí podle pravidla o arbitráži i opce stát

```math
C = 6\text{,}67\ \text{Kč}.
```

Počet akcií je sklon mezi dvěma možnými výsledky, změna výplaty dělená změnou ceny akcie:

```math
\Delta = \frac{V_{\text{nahoru}} - V_{\text{dolů}}}{S_{\text{nahoru}} - S_{\text{dolů}}}.
```

Tomu se říká **delta** opce. Je to sklon sečny grafu „hodnota opce proti ceně akcie“, a v lekci 14
se z ní pod mikroskopem stane parciální derivace $`\partial V/\partial S`$.

**Kde je pravděpodobnost?** Vůbec jsme nepotřebovali vědět, jak pravděpodobný je růst! Řekněme,
že akcie stoupne s pravděpodobností $`60\,\%`$. Pak je střední hodnota výplaty $`0\text{,}6 \cdot 20 = 12`$ Kč,
skoro dvakrát víc než $`6\text{,}67`$. Kdyby se ale opce prodávala za $`12`$, prodal bys ji, za $`6\text{,}67`$
si poskládal portfolio, které přesně pokryje, co budeš kupci dlužit, a $`5\text{,}33`$ Kč ti zůstane, ať se
stane cokoli. Arbitráž. Cenu opce určuje cena skládačky, ne pravděpodobnost. Na odhadu budoucnosti se lidé neshodnou,
na ceně akcie a úroku ano.

**Rizikově neutrální pravděpodobnost.** Cenu jde přesto zapsat jako střední hodnotu, jen s jinou,
„umělou“ pravděpodobností růstu $`q`$. Hledáme takové $`q`$, se kterým by akcie vydělávala v průměru
přesně jako banka: $`q \cdot 120 + (1 - q) \cdot 90 = 100`$, tedy $`q = 1/3`$. A opravdu,
$`q \cdot 20 + (1 - q) \cdot 0 = 6\text{,}67`$. Obecně, s úrokem a s růstem $`S\,u`$ a poklesem $`S\,d`$ za
krok $`\Delta t`$:

> **Věta (cena v jednom kroku).**
>
> ```math
> q = \frac{e^{r\,\Delta t} - d}{u - d},
> \qquad
> V = e^{-r\,\Delta t}\,\big(q\,V_{\text{nahoru}} + (1 - q)\,V_{\text{dolů}}\big).
> ```
>
> Cena opce je diskontovaná střední hodnota výplaty, počítaná s **rizikově neutrální
> pravděpodobností** $`q`$, se kterou akcie roste v průměru jen bezrizikovou sazbou.

Je to „spravedlivá cena hry“ z lekce 10, jen hraná ve světě, kde nikdo nechce odměnu za riziko.
Není to tvrzení o skutečném světě: $`q`$ je jen pohodlný výpočetní trik, který dá stejnou cenu jako
skládačka. (Ověř si dosazením, že obě formulace dávají totéž; je to cvičení 5.)

## 13.5 Binomický strom

Jeden krok s dvěma možnými cenami je samozřejmě karikatura. Ale můžeme ho opakovat. Rozdělíme
dobu do splatnosti na $`n`$ kroků délky $`\Delta t = T/n`$ a v každém kroku necháme cenu vynásobit buď $`u`$,
nebo $`d`$. Po $`n`$ krocích je možných cen $`n + 1`$ a cesty mezi nimi tvoří **binomický strom**.
(Nahoru a pak dolů je totéž co dolů a pak nahoru, takže se větve zase spojují.)

Jak zvolit $`u`$ a $`d`$? Tady se vrací lekce 11. Logaritmus ceny se v každém kroku změní o $`\ln u`$,
nebo o $`\ln d`$. Když zvolíme

```math
u = e^{\sigma\sqrt{\Delta t}}, \qquad d = \frac{1}{u} = e^{-\sigma\sqrt{\Delta t}},
```

dělá logaritmus ceny náhodnou procházku s kroky $`\pm\sigma\sqrt{\Delta t}`$, přesně podle pravidla
$`\Delta x = \sigma\sqrt{\Delta t}`$ z oddílu 11.2. Se zjemňováním kroku z ní je Brownův pohyb, a cena
sama se blíží geometrickému Brownovu pohybu z lekce 12. Strom je tedy „zrnitá“ verze našeho
modelu akcie.

**Výpočet od konce.** V posledním sloupci stromu (v den splatnosti) známe hodnotu opce: je to
výplata. O krok dřív je každý uzel přesně situace z oddílu 13.4: dva možní následníci se známou
hodnotou. Hodnota uzlu je tedy diskontovaný průměr následníků s vahami $`q`$ a $`1 - q`$. Takhle se
postupuje sloupec po sloupci zpátky, až ke kořeni, kde je dnešní cena opce. V každém uzlu
zároveň známe deltu, tedy kolik akcií držet do dalšího kroku.

V našem modelu ($`r = 4\,\%`$, $`\sigma = 20\,\%`$, $`T = 1`$ rok) má strom s jedním krokem $`u = e^{0\text{,}2} = 1\text{,}2214`$
a $`d = 0\text{,}8187`$. Cena kupní opce s $`K = 100`$ z něj vyjde $`11\text{,}73`$. Se dvěma kroky $`9\text{,}02`$, se třemi $`10\text{,}54`$,
se čtyřmi $`9\text{,}447`$, se stovkou $`9\text{,}905`$ a s $`2048`$ kroky $`9\text{,}924`$. Ceny kmitají a s jemnějším stromem
se ustalují. Číslo, ke kterému se blíží, spočítáme v lekci 14 vzorcem.

**Historická poznámka.** Binomický strom publikovali v roce 1979 John Cox, Stephen Ross a Mark
Rubinstein, šest let po Black–Scholesově vzorci. Chtěli ukázat, že celou myšlenku oceňování
opcí jde vysvětlit jen pomocí středoškolské algebry, bez stochastického počtu. Strom se ujal
i v praxi: na rozdíl od vzorce zvládne i americké opce (v každém uzlu stačí porovnat hodnotu
s okamžitým uplatněním).

## 13.6 Zajištění

Teď se podívejme na opci očima **banky**, která ji prodala. Klient si koupil kupní opci za
$`9\text{,}92`$ Kč. Banka nechce sázet na to, kam akcie půjde. Kdyby akcie vyletěla na $`150`$, musela by
klientovi doplatit $`50`$ Kč. Co s tím?

Odpověď dává strom. Banka si za prémii poskládá replikující portfolio: koupí deltu akcií (dnes
$`0\text{,}618`$ akcie) a zbytek peněz si půjčí nebo uloží. Po každém kroku se delta změní, takže banka
**přenastaví** portfolio: dokoupí nebo prodá akcie a peníze vezme z banky nebo je tam uloží.
Nic nepřidává ani neodebírá, jen přeskupuje. Ve stromu má portfolio v každém uzlu přesně hodnotu
opce, takže na konci přesně pokryje výplatu, ať akcie šla kudykoli. Tomu se říká **zajištění**
(anglicky *hedging*), a protože se řídí deltou, **delta hedging**.

> **Pravidlo (zajištění).** Kdo prodal opci, drží v každém okamžiku $`\Delta`$ akcií, kde $`\Delta`$ je
> citlivost hodnoty opce na cenu akcie, a portfolio pravidelně přenastavuje. Zisk z akcií pak
> vyrovnává ztrátu z opce a naopak.

Skutečná cena se ale nepohybuje po stromu. Mění se pořád a banka nemůže přenastavovat v každém
okamžiku. Představme si, že přenastavuje $`N`$-krát za rok a deltu si v daném okamžiku přečte z jemného
stromu (s $`512`$ kroky). Mezi přenastaveními drží pevný počet akcií, a to je zdroj chyby. (O počtu akcií rozhoduje vždy
na začátku úseku, dřív, než se cena pohne. Je to přesně Itôovo „rozhodování před hodem mincí“
z oddílu 12.6.)

**Proč chyba vzniká.** Hodnota kupní opce je proti ceně akcie **prohnutá** jako dolík (výplata
je lomená čára a před splatností se zalomení zaoblí). Delta je sklon tečny. Portfolio s pevným
počtem akcií se mezi přenastaveními mění jako tečna, ale opce jako zakřivená křivka. Podle
Taylorova rozvoje z oddílu 12.1 se liší o

```math
\tfrac12\,\frac{\partial^2 V}{\partial S^2}\,(\Delta S)^2.
```

To je zase náš starý známý člen druhého řádu! Za krok $`\Delta t`$ je $`(\Delta S)^2`$ v průměru
$`\sigma^2 S^2\,\Delta t`$. Tuhle průměrnou část má cena opce v sobě započítanou (proto opce vůbec něco
stojí). Zbývá náhodná odchylka $`(\Delta S)^2 - \sigma^2 S^2\,\Delta t`$, přesně jako $`(\Delta W)^2 - \Delta t`$ v oddílu
12.3. Jedna taková chyba je velká řádově $`\Delta t = T/N`$, má průměr nula a $`N`$ takových chyb se sčítá
jako náhodná procházka: celkem $`\sqrt{N}\cdot T/N = T/\sqrt{N}`$.

> **Pravidlo (chyba zajištění).** Při $`N`$ přenastaveních je chyba zajištění úměrná $`1/\sqrt{N}`$.
> Čtyřikrát častější přenastavení ji zmenší na polovinu.

V limitě, kdy banka přenastavuje v každém okamžiku $`dt`$, je chyba nulová a zajištění dokonalé.
Z toho v lekci 14 vyrobíme Black–Scholesovu rovnici: portfolio „opce minus delta akcií“ je bez
rizika, takže musí vydělávat přesně bezrizikovou sazbu.

**Na driftu nezáleží.** Simulace v programu nechává akcii růst skutečným driftem $`\mu = 8\,\%`$, ale
cena opce ani delta $`\mu`$ vůbec nepoužívají. Kdyby banka nezajišťovala a prémii jen uložila, prodělala
by v průměru, protože akcie roste rychleji než úrok a kupní opce vyplácí víc, než se za ni zaplatilo.
Se zajištěním je výsledek v průměru nula, ať je drift jakýkoli: o riziko změny ceny akcie se
postarají akcie v portfoliu.

## Vyzkoušej v programu

V programu vyber lekci **13. Opce**. Nahoře přepínáš mezi režimy *Výplata*, *Binomický strom*
a *Zajištění*. Ve všech je dnešní cena akcie $`100`$, splatnost jeden rok, volatilita $`20\,\%`$ a sazba $`4\,\%`$.

**1. Kupní opce.** V režimu *Výplata* je vybrána koupená kupní opce s $`K = 100`$ a zaškrtnuto
*porovnat s akcií*.

![Výplata a zisk koupené kupní opce](img/l13-vyplata-kupni.png)

Červená lomená čára je výplata, oranžová čárkovaná zisk po odečtení prémie $`9\text{,}92`$. Modrá
čárkovaná přímka je zisk z akcie koupené za $`100`$. Vpravo od $`100`$ je oranžová čára rovnoběžná
s modrou, jen o prémii níž. Vlevo opce ztratí nejvýš prémii, kdežto akcie může ztratit všechno.
Zisk začíná od $`109\text{,}92`$. Přepni na *prodaná* a uvidíš zrcadlový obraz: prodávající má zisk nejvýš
$`9\text{,}92`$ a ztrátu neomezenou.

**2. Prodejní opce.** Vyber *prodejní opce*.

![Výplata a zisk koupené prodejní opce](img/l13-vyplata-prodejni.png)

Výplata roste, když cena akcie klesá. Prémie je $`6\text{,}00`$, přesně jak předpověděla parita:
$`9\text{,}92 - 6\text{,}00 = 3\text{,}92`$. Zisk začíná pod $`94`$. Posouvej realizační cenu a sleduj, jak se mění prémie.

**3. Strom s jedním krokem.** Přepni na *Binomický strom*. Je nastavena kupní opce a jeden krok.

![Binomický strom s jedním krokem](img/l13-strom-1.png)

Akcie za rok vyskočí na $`122\text{,}14`$, nebo spadne na $`81\text{,}87`$. Modře jsou ceny akcie, červeně hodnoty
opce: $`22\text{,}14`$ a $`0`$ na konci, $`11\text{,}73`$ dnes. V tabulce je replikace: $`0\text{,}5498`$ akcie a půjčka $`43\text{,}25`$ Kč
(ověř si: $`0\text{,}5498 \cdot 100 - 43\text{,}25 = 11\text{,}73`$). Rizikově neutrální pravděpodobnost je $`q = 0\text{,}5515`$.
Vpravo je cena opce podle počtu kroků stromu od $`1`$ do $`100`$ a černá čárkovaná limita.

**4. Strom se čtyřmi kroky.** Posuň počet kroků na $`4`$.

![Binomický strom se čtyřmi kroky](img/l13-strom-4.png)

V posledním sloupci jsou výplaty (kladné jen nad $`100`$), směrem doleva se počítají průměry.
Dnešní cena je $`9\text{,}447`$ a delta $`0\text{,}6111`$. Graf vpravo ukazuje, jak ceny se zjemňováním kmitají
kolem limity $`9\text{,}924`$, čím dál méně. Vyzkoušej prodejní opci a ověř paritu i pro malé stromy.

**5. Zajištění se čtyřmi přenastaveními.** Přepni na *Zajištění*. Banka prodala kupní opci
za $`9\text{,}92`$ a portfolio přenastavuje čtyřikrát za rok.

![Zajištění se 4 přenastaveními za rok](img/l13-zajisteni-4.png)

Nahoře vlevo je jedna cesta ceny akcie a černé body v okamžicích přenastavení. Uprostřed je
hodnota opce (červeně) a hodnota zajišťovacího portfolia (zeleně), dole delta, počet držených
akcií. Obě čáry kmitají spolu s akcií, ale ne stejně. Mezi přenastaveními se portfolio mění jen
podle pevné delty, jako tečna, kdežto opce podle své prohnuté křivky. Zelená čára se proto od
červené pomalu vzdaluje (třeba kolem času $`0\text{,}8`$) a odchylky se nasčítají.
Na téhle cestě (akcie skončila na $`92\text{,}03`$) zbylo bance $`-0\text{,}99`$ Kč. Vpravo je histogram
výsledku banky přes $`2000`$ cest. Modře se zajištěním: průměr $`-0\text{,}27`$, směrodatná odchylka $`3\text{,}31`$.
Šedě bez zajištění: průměr $`-3\text{,}31`$, odchylka $`17\text{,}40`$. Šedý sloupec u $`+10\text{,}33`$ (prémie s úrokem)
sahá mimo graf: asi v $`38\,\%`$ případů opce propadla a banka si nechala celou prémii, jinak často
tratila hodně.

**6. Zajištění s 256 přenastaveními.** Posuň počet přenastavení na $`256`$ (zhruba jednou za
obchodní den).

![Zajištění s 256 přenastaveními za rok](img/l13-zajisteni-256.png)

Zelená čára portfolia teď skoro přesně kopíruje červenou čáru opce a delta se mění v drobných
schůdcích. Výsledky banky se stáhly do úzké špičky kolem nuly: průměr $`-0\text{,}01`$, odchylka $`0\text{,}42`$.
(Cesta 1 měla smůlu, $`-0\text{,}50`$.) Tabulka vpravo dole ukazuje odchylku pro $`1`$, $`4`$, $`16`$, $`64`$ a $`256`$
přenastavení: $`6\text{,}25`$, $`3\text{,}31`$, $`1\text{,}63`$, $`0\text{,}81`$, $`0\text{,}42`$. Každé čtyřnásobení ji zhruba
polovičí, pravidlo $`1/\sqrt{N}`$.

## Kontrolní otázky

**1.** Čím se liší kupní opce od akcie?

<details><summary>Řešení</summary>

Akcie je podíl ve firmě a její majitel nese celý zisk i ztrátu z pohybu ceny. Kupní opce je
jen právo akcii v den splatnosti koupit za $`K`$. Majitel opce vydělá na růstu nad $`K`$, ale při
poklesu ztratí nejvýš zaplacenou prémii.

</details>

**2.** Realizační cena je $`K = 100`$ a v den splatnosti stojí akcie $`130`$. Kolik vyplatí kupní a kolik
prodejní opce? A při ceně $`80`$?

<details><summary>Řešení</summary>

Při $`130`$: kupní $`\max(130 - 100, 0) = 30`$, prodejní $`\max(100 - 130, 0) = 0`$.
Při $`80`$: kupní $`0`$, prodejní $`20`$.

</details>

**3.** Proč kupní opce nemůže stát víc než akcie?

<details><summary>Řešení</summary>

Výplata kupní opce $`\max(S - K, 0)`$ je vždycky menší nebo rovná $`S`$. Kdyby opce stála víc než akcie,
prodal bys opci, koupil akcii a rozdíl ti zůstal. V den splatnosti by akcie stačila na pokrytí
čehokoli, co budeš dlužit. To je arbitráž.

</details>

**4.** Co je arbitráž a proč předpokládáme, že na trhu není?

<details><summary>Řešení</summary>

Obchod, který nic nestojí, nikdy neprodělá a někdy vydělá: zaručený zisk bez rizika. Kdyby
existoval, obchodníci by ho hned využili ve velkém a tím by se ceny srovnaly.

</details>

**5.** V jednom kroku jsme cenu opce spočítali, aniž bychom znali pravděpodobnost růstu akcie. Proč
na ní nezáleží?

<details><summary>Řešení</summary>

Opci jde poskládat z akcií a peněz v bance tak, že portfolio vyplatí totéž co opce v **každém**
případě. Cena opce proto musí být cena portfolia, a ta závisí jen na dnešní ceně akcie a na úroku.
Pravděpodobnost by hrála roli, jen kdybychom na výsledek sázeli. Skládačka ale nesází.

</details>

**6.** Co je delta kupní opce a proč je mezi $`0`$ a $`1`$?

<details><summary>Řešení</summary>

Delta je počet akcií v replikujícím portfoliu, tedy o kolik se změní hodnota opce, když se cena
akcie změní o korunu: $`\Delta = (V_{\text{nahoru}} - V_{\text{dolů}})/(S_{\text{nahoru}} - S_{\text{dolů}})`$. Výplata kupní opce roste
s cenou akcie (proto $`\Delta \ge 0`$), ale nejvýš stejně rychle jako akcie (proto $`\Delta \le 1`$).
U prodejní opce je delta mezi $`-1`$ a $`0`$.

</details>

**7.** Proč musí banka zajišťovací portfolio průběžně přenastavovat?

<details><summary>Řešení</summary>

Delta se s cenou akcie a s časem mění. Kupní opce hluboko „v penězích“ (akcie vysoko nad $`K`$) se
chová skoro jako akcie, delta blízko $`1`$. Hluboko pod $`K`$ skoro nic nevyplatí, delta blízko $`0`$.
Portfolio s pevným počtem akcií by opci přestalo kopírovat.

</details>

**8.** Banka přenastavuje zajištění $`16`$-krát za rok a směrodatná odchylka jejího výsledku je
$`1\text{,}6`$ Kč. Kolikrát za rok musí přenastavovat, aby byla $`0\text{,}4`$ Kč?

<details><summary>Řešení</summary>

Odchylka je úměrná $`1/\sqrt{N}`$. Čtyřikrát menší odchylka znamená $`16`$-krát víc přenastavení:
$`16 \cdot 16 = 256`$-krát za rok.

</details>

## Cvičení

**1. Výplaty a zisky.** Kupní opce s $`K = 100`$ stojí $`9\text{,}92`$ Kč, prodejní se stejnou realizační cenou
$`6\text{,}00`$ Kč. Spočítej výplatu a zisk kupujícího u obou opcí, když akcie v den splatnosti stojí
$`80`$, $`100`$ a $`130`$. (Úrok z prémie zanedbej.)

<details><summary>Řešení</summary>

| $`S(T)`$ | výplata kupní | zisk kupní | výplata prodejní | zisk prodejní |
|---|---|---|---|---|
| $`80`$ | $`0`$ | $`-9\text{,}92`$ | $`20`$ | $`14\text{,}00`$ |
| $`100`$ | $`0`$ | $`-9\text{,}92`$ | $`0`$ | $`-6\text{,}00`$ |
| $`130`$ | $`30`$ | $`20\text{,}08`$ | $`0`$ | $`-6\text{,}00`$ |

Při $`S(T) = 100`$ prodělají oba kupující celou prémii. Opce se vyplatí, jen když se akcie pohne
dost daleko.

</details>

**2. Arbitráž s levnou opcí.** Kupní opce s $`K = 100`$ a splatností za rok se prodává za $`3`$ Kč, akcie
stojí $`100`$ a sazba je $`4\,\%`$. Podle oddílu 13.3 musí opce stát aspoň $`3\text{,}92`$. Najdi arbitráž.

<details><summary>Řešení</summary>

Opce je moc levná, tak ji koupíme. Riziko z ní vyrovnáme prodejem akcie nakrátko:

- koupíme opci za $`3`$ Kč,
- prodáme nakrátko jednu akcii za $`100`$ Kč,
- zbylých $`97`$ Kč uložíme do banky. Za rok jich bude $`97\,e^{0\text{,}04} = 100\text{,}96`$.

Dnes jsme nic nezaplatili. Za rok musíme vrátit půjčenou akcii:

- když $`S(T) > 100`$, uplatníme opci, koupíme akcii za $`100`$ a vrátíme ji. Zbude $`0\text{,}96`$ Kč.
- když $`S(T) \le 100`$, opci necháme propadnout a akcii koupíme na burze za $`S(T)`$. Zbude
  $`100\text{,}96 - S(T) \ge 0\text{,}96`$ Kč.

V každém případě máme aspoň $`0\text{,}96`$ Kč zisku bez rizika.

</details>

**3. Parita v programu.** Spočítej z parity cenu prodejní opce s $`K = 110`$, když kupní stojí tolik, kolik
ukáže program v režimu *Výplata* pro $`K = 110`$. Pak přepni na prodejní opci a porovnej.

<details><summary>Řešení</summary>

Program ukáže kupní opci s $`K = 110`$ za $`5\text{,}66`$. Z parity

$`\displaystyle P = C - S_0 + K\,e^{-rT} = 5\text{,}66 - 100 + 110\,e^{-0\text{,}04} = 5\text{,}66 - 100 + 105\text{,}69 = 11\text{,}35.`$

Program pro prodejní opci s $`K = 110`$ ukáže $`11\text{,}35`$. Parita platí přesně i ve stromu, protože je
to jen důsledek toho, že obě portfolia z oddílu 13.3 vyplácejí totéž.

</details>

**4. Prodejní opce v jednom kroku.** Akcie stojí $`50`$ a za krok bude stát $`60`$, nebo $`40`$. Úrok je nulový.
Najdi replikující portfolio a cenu prodejní opce s $`K = 50`$. Ověř výsledek rizikově neutrální
pravděpodobností.

<details><summary>Řešení</summary>

Výplata je $`0`$ (nahoru) nebo $`10`$ (dolů). Delta:

$`\displaystyle \Delta = \frac{0 - 10}{60 - 40} = -\frac12.`$

Portfolio tedy obsahuje **minus** půl akcie (prodej nakrátko). Peníze v bance z podmínky pro růst:
$`-\tfrac12 \cdot 60 + B = 0`$, takže $`B = 30`$. Kontrola pro pokles: $`-\tfrac12 \cdot 40 + 30 = 10`$. Cena:

$`\displaystyle P = -\tfrac12 \cdot 50 + 30 = 5.`$

Rizikově neutrální pravděpodobnost $`q = (50 - 40)/(60 - 40) = \tfrac12`$ a cena
$`\tfrac12 \cdot 0 + \tfrac12 \cdot 10 = 5`$. Sedí.

</details>

**5. Proč vzorec s q funguje.** Dokaž obecně, že cena replikujícího portfolia v jednom kroku je
$`e^{-r\,\Delta t}\big(q\,V_u + (1 - q)\,V_d\big)`$ s $`q = (e^{r\,\Delta t} - d)/(u - d)`$. Akcie stojí $`S`$, nahoru $`S\,u`$,
dolů $`S\,d`$, výplaty opce $`V_u`$ a $`V_d`$, peníze v bance se za krok vynásobí $`R = e^{r\,\Delta t}`$.

<details><summary>Řešení</summary>

Portfolio $`\Delta`$ akcií a $`B`$ v bance musí splnit

$`\displaystyle \Delta\,S\,u + B\,R = V_u, \qquad \Delta\,S\,d + B\,R = V_d.`$

Odečtením $`\Delta = \dfrac{V_u - V_d}{S\,(u - d)}`$ a z první rovnice $`B = \dfrac{V_u - \Delta\,S\,u}{R}`$. Cena portfolia:

$`\displaystyle \Delta\,S + B = \frac{V_u - V_d}{u - d} + \frac{1}{R}\left(V_u - \frac{(V_u - V_d)\,u}{u - d}\right)`$

$`\displaystyle = \frac{1}{R}\left(\frac{(V_u - V_d)\,R + V_u\,(u - d) - (V_u - V_d)\,u}{u - d}\right).`$

Čitatel uspořádej podle $`V_u`$ a $`V_d`$: $`V_u\,(R - d) + V_d\,(u - R)`$. Protože
$`\frac{R - d}{u - d} = q`$ a $`\frac{u - R}{u - d} = 1 - q`$, vyjde

$`\displaystyle \Delta\,S + B = \frac{1}{R}\big(q\,V_u + (1 - q)\,V_d\big).`$

Aby $`q`$ bylo opravdu pravděpodobnost (mezi $`0`$ a $`1`$), musí platit $`d < R < u`$. Kdyby třeba
$`R \ge u`$, akcie by vždycky vydělala méně než banka a prodej akcie nakrátko s uložením peněz by
byl arbitráž. Ve stromu s $`u = e^{\sigma\sqrt{\Delta t}}`$ se to stane při malé volatilitě a dlouhém kroku.
Zkus v programu jeden krok, volatilitu $`5\,\%`$ a sazbu $`10\,\%`$: vyjde $`q \approx 1\text{,}54`$ a program tě na
arbitráž upozorní. S pěti kroky už je všechno v pořádku.

</details>

**6. Dva kroky ručně.** Akcie stojí $`100`$ a v každém ze dvou kroků vzroste o $`10\,\%`$ nebo klesne
o $`10\,\%`$. Úrok je nulový. Spočítej cenu kupní opce s $`K = 100`$ a zajišťovací portfolio na začátku.
Ověř, že po růstu v prvním kroku má portfolio přesně hodnotu opce.

<details><summary>Řešení</summary>

Ceny po dvou krocích: $`121`$, $`99`$ (nahoru a dolů v jakémkoli pořadí) a $`81`$. Výplaty $`21`$, $`0`$, $`0`$.
Rizikově neutrální pravděpodobnost $`q = (1 - 0\text{,}9)/(1\text{,}1 - 0\text{,}9) = \tfrac12`$.

Po prvním kroku: v uzlu $`110`$ je hodnota $`\tfrac12 \cdot 21 + \tfrac12 \cdot 0 = 10\text{,}5`$, v uzlu $`90`$ je $`0`$.
Dnes: $`\tfrac12 \cdot 10\text{,}5 + \tfrac12 \cdot 0 = 5\text{,}25`$.

Delta dnes: $`(10\text{,}5 - 0)/(110 - 90) = 0\text{,}525`$ akcie, která stojí $`52\text{,}5`$. Zbytek je půjčka
$`52\text{,}5 - 5\text{,}25 = 47\text{,}25`$. Po růstu na $`110`$ má portfolio hodnotu $`0\text{,}525 \cdot 110 - 47\text{,}25 = 10\text{,}5`$, přesně
hodnotu opce. Tam se přenastaví na deltu $`(21 - 0)/(121 - 99) = 0\text{,}9545`$: dokoupí $`0\text{,}43`$ akcie za půjčené
peníze. Po poklesu na $`90`$ je portfolio $`0\text{,}525 \cdot 90 - 47\text{,}25 = 0`$, a tam už je delta nula: banka
prodá všechny akcie a splatí půjčku.

</details>

**7. Jak často přenastavovat.** Program ukázal, že při $`256`$ přenastaveních za rok je směrodatná
odchylka výsledku banky $`0\text{,}42`$ Kč. Kolikrát by banka musela přenastavovat, aby klesla na
$`0\text{,}1`$ Kč? Kolikrát je to za obchodní den (rok má asi $`250`$ obchodních dní)?

<details><summary>Řešení</summary>

Odchylka je úměrná $`1/\sqrt{N}`$, takže $`N`$ musí vzrůst $`(0\text{,}42/0\text{,}1)^2 \approx 17\text{,}6`$-krát:

$`\displaystyle N \approx 17\text{,}6 \cdot 256 \approx 4500\ \text{za rok}, \qquad \frac{4500}{250} = 18\ \text{za den}.`$

Přesnost zajištění se kupuje drahou častostí. Ve skutečnosti stojí každý nákup a prodej akcií
poplatky, takže banky hledají kompromis. V matematickém modelu ale můžeme přenastavovat
v každém okamžiku $`dt`$, a pak je chyba nulová. To bude výchozí bod lekce 14.

</details>

## Shrnutí

- **Akcie** je podíl ve firmě, **bezriziková sazba** $`r`$ je úrok z jistých peněz. Částka $`K`$ za dobu
  $`T`$ má dnes hodnotu $`K\,e^{-rT}`$.
- **Kupní opce** vyplatí $`\max(S(T) - K, 0)`$, **prodejní** $`\max(K - S(T), 0)`$. Cena opce je **prémie**.
- **Arbitráž** je zisk bez rizika a na trhu není. Co vyplácí vždy totéž, stojí totéž.
- **Parita:** $`C - P = S_0 - K\,e^{-rT}`$.
- **Replikace:** opci jde v jednom kroku poskládat z $`\Delta = (V_u - V_d)/(S_u - S_d)`$ akcií a peněz
  v bance. Cena nezávisí na skutečné pravděpodobnosti růstu.
- **Rizikově neutrální pravděpodobnost** $`q = (e^{r\,\Delta t} - d)/(u - d)`$: cena je
  $`e^{-r\,\Delta t}\big(q\,V_u + (1 - q)\,V_d\big)`$.
- **Binomický strom** s $`u = e^{\sigma\sqrt{\Delta t}}`$, $`d = 1/u`$ je zrnitý geometrický Brownův pohyb. Cena
  se počítá od konce, s jemnějším stromem se ustálí.
- **Zajištění (delta hedging):** prodávající drží $`\Delta`$ akcií a přenastavuje. Chyba je úměrná
  $`1/\sqrt{N}`$ a pochází z členu $`\tfrac12\,\partial^2 V/\partial S^2\,(\Delta S)^2`$. Na driftu akcie nezáleží.

---

Předchozí lekce: [12. Stochastické diferenciální rovnice a Itôovo lemma](12-itoovo-lemma.md) ·
Další lekce: [14. Black–Scholes](14-black-scholes.md)
