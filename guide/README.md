# Diferenciální rovnice: učebnice s programem

Tahle učebnice tě provede základy diferenciálních rovnic, od úplného začátku až k modelu
Black–Scholes pro oceňování opcí. Předpokládá jen, že víš, co je derivace. Všechno ostatní
(integrály, fyziku, pravděpodobnost, finance) si vysvětlíme cestou.

Ke každé lekci patří vizualizace v programu `diffeq-lab`. Učebnice ti vždy řekne, co si v něm
máš vyzkoušet.

## Obsah

| # | Lekce |
|---|-------|
| 0 | [Kalkulový mikroskop (opakování infinitezimálů)](00-kalkulovy-mikroskop.md) |
| 1 | [Co je diferenciální rovnice](01-co-je-diferencialni-rovnice.md) |
| 2 | [Eulerova metoda a integrál](02-eulerova-metoda-a-integral.md) |
| 3 | [Separace proměnných, exponenciála, logaritmus](03-separace-promennych.md) |
| 4 | [Lineární rovnice 1. řádu a rovnováha](04-linearni-rovnice-a-rovnovaha.md) |
| 5 | [Soustavy rovnic](05-soustavy-rovnic.md) |
| 6 | [Šíření nemoci (model SIR)](06-sireni-nemoci.md) |
| 7 | [Rovnice 2. řádu: kmitání](07-kmitani.md) |
| 8 | [Jak přesné jsou numerické metody](08-presnost-numerickych-metod.md) |
| 9 | [Parciální derivace a rovnice vedení tepla](09-vedeni-tepla.md) |
| 10 | [Náhoda](10-nahoda.md) |
| 11 | [Náhodná procházka a Brownův pohyb](11-brownuv-pohyb.md) |
| 12 | [Stochastické diferenciální rovnice a Itôovo lemma](12-itoovo-lemma.md) |
| 13 | [Opce](13-opce.md) |
| 14 | [Black–Scholes](14-black-scholes.md) |


## Jak číst

Každá lekce má stejnou stavbu:

1. **Výklad**: čti pomalu, s tužkou a papírem. Když text řekne „ověř si“, opravdu si to
   dopočítej.
2. **Vyzkoušej v programu**: otevři v programu danou lekci a udělej, co text popisuje.
3. **Kontrolní otázky**: krátké otázky na porozumění. Řešení je schované pod „Řešení“,
   rozklikni ho až po tom, co si odpovíš sám.
4. **Cvičení**: delší úlohy, taky s plným řešením.
5. **Shrnutí**: to nejdůležitější na jednom místě.

## Program

Po spuštění programu si v levém panelu vybereš lekci a v hlavní části okna je její
vizualizace. Lekce v programu mají stejná čísla jako kapitoly učebnice, jen názvy jsou
někdy zkrácené (například lekce 3 se v programu jmenuje „Růst, rozpad a úročení“).

## Slovníček

Doplňuje se postupně s každou lekcí.

| Pojem | Význam |
|-------|--------|
| infinitezimál | nekonečně malé číslo: větší než nula, ale menší než jakékoli kladné reálné číslo (lekce 0) |
| nekonečně blízká čísla | čísla, která se liší jen o infinitezimál; pouhé oko je nerozliší (lekce 0) |
| kalkulový mikroskop | představa přístroje, pod kterým jsou vidět infinitezimály prvního řádu, ale ne vyšších; hladká křivka je pod ním přímka (lekce 0) |
| řád infinitezimálu | $`dx`$ je prvního řádu, $`(dx)^2`$ nebo $`du\,dv`$ druhého; vyšší řády vedle prvního zahazujeme (lekce 0) |
| diferenciál | nekonečně malá změna funkce: $`d(f(x)) = f(x+dx) - f(x)`$ (lekce 0) |
| derivace | poměr $`dy/dx`$; když je proměnnou čas, rychlost změny (lekce 0) |
| tečna | přímka, se kterou graf pod kalkulovým mikroskopem splývá; má sklon $`f'(x)`$ (lekce 0) |
| sečna | přímka procházející dvěma body grafu; její sklon je $`\Delta y/\Delta x`$ (lekce 0) |
| $`\Delta x`$ (delta x) | malá, ale obyčejná (reálná) změna; program ji používá místo $`dx`$ (lekce 0) |
| druhá derivace | derivace derivace, $`d^2y/dx^2`$ nebo $`y''`$; měří zakřivení grafu; není to skutečný podíl (lekce 0, 7) |
| číslo $`e`$ | základ exponenciály, jejíž graf má v nule sklon 1; $`e = (1 + dx)^{1/dx} \approx 2\text{,}718`$ (lekce 0) |
| přirozený logaritmus | $`\ln x`$, funkce inverzní k $`e^x`$; $`d(\ln x)/dx = 1/x`$ (lekce 0, 3) |
| diferenciální rovnice (DR) | rovnice pro neznámou funkci, ve které vystupuje její derivace (lekce 1) |
| obyčejná DR | neznámá funkce závisí jen na jedné proměnné, např. na čase (lekce 1) |
| řád rovnice | řád nejvyšší derivace, která se v rovnici objeví (lekce 1) |
| řešení | funkce, která po dosazení splní rovnici v každém okamžiku (lekce 1) |
| počáteční podmínka | předepsaná hodnota řešení v jednom čase, např. $`y(0) = 1000`$; vybere jedno řešení (lekce 1) |
| směrové pole | krátké úsečky se sklonem $`f(t, y)`$ v mnoha bodech roviny; řešení se jich dotýkají (lekce 1) |
| rovnovážný stav (rovnováha) | konstantní řešení rovnice; u $`dy/dt = f(y)`$ nulový bod $`f`$ (lekce 1, podrobně lekce 4) |
| autonomní rovnice | rovnice, jejíž pravá strana nezávisí na čase, např. $`dy/dt = y(1-y)`$ (lekce 1) |
| Eulerova metoda | numerické řešení po krocích: $`y_{n+1} = y_n + f(t_n, y_n)\,\Delta t`$ (lekce 2) |
| krok | délka $`\Delta t`$ jednoho kroku numerické metody (lekce 2) |
| integrál | $`\int_a^b f(t)\,dt`$, součet nekonečně mnoha obdélníčků $`f(t)\,dt`$ (lekce 2) |
| primitivní funkce | funkce $`F`$ se zadanou derivací $`F' = f`$; určená až na konstantu (lekce 2) |
| hlavní věta | $`\int_a^b f(t)\,dt = F(b) - F(a)`$, je-li $`F' = f`$ (lekce 2) |
| separace proměnných | metoda pro $`dy/dt = g(t)\,h(y)`$: $`dy/h(y) = g(t)\,dt`$ a integrace obou stran (lekce 3) |
| doba zdvojení, poločas | doba, za kterou se exponenciálně rostoucí hodnota zdvojí, resp. klesající sníží na polovinu: $`\ln 2 / \lvert k \rvert`$ (lekce 3) |
| pravidlo 70 | co roste o $`p`$ % ročně, zdvojí se zhruba za $`70/p`$ let (lekce 3) |
| úroková sazba | roční odměna za půjčené peníze v procentech vkladu, např. 5 % ročně (lekce 3) |
| složené úročení | úrok se připisuje k vkladu a dál se z něj počítá úrok (lekce 3) |
| spojité úročení | úrok připisovaný v každém okamžiku: $`dy/dt = r\,y`$, zůstatek $`P\,e^{rt}`$ (lekce 3) |
| současná hodnota, diskontování | kolik je dnes potřeba uložit, abychom za $`t`$ let měli $`K`$: $`K\,e^{-rt}`$ (lekce 3) |
| teplota | jak je něco teplé nebo studené; měří se teploměrem, např. ve °C (lekce 4) |
| teplo | energie, která samovolně teče z teplejší věci do studenější (lekce 4) |
| tepelná kapacita | kolik tepla je potřeba na ohřátí věci o jeden stupeň (lekce 4) |
| Newtonův zákon ochlazování | $`dT/dt = -k\,(T - T_o)`$: teplota se mění rychlostí úměrnou rozdílu od okolí (lekce 4) |
| lineární rovnice 1. řádu | $`dy/dt + p(t)\,y = q(t)`$; $`y`$ a $`dy/dt`$ jen v první mocnině (lekce 4) |
| stabilní rovnováha | řešení začínající blízko se k ní vracejí (lekce 4) |
| nestabilní rovnováha | řešení začínající libovolně blízko od ní utíkají (lekce 4) |
| polostabilní rovnováha | z jedné strany se řešení vracejí, z druhé utíkají (lekce 4) |
| fázová přímka | osa hodnot $`y`$ se šipkami podle znaménka $`f(y)`$ a s rovnovážnými stavy (lekce 4) |
| linearizace | náhrada $`f`$ kolem rovnováhy přímkou: $`du/dt \approx f'(y^*)\,u`$; stabilní pro $`f'(y^*) < 0`$ (lekce 4) |
| logistická rovnice | $`dN/dt = r\,N\,(1 - N/K)`$, růst brzděný kapacitou prostředí; řešení je logistická křivka (lekce 4) |
| kapacita prostředí | největší populace $`K`$, kterou prostředí dlouhodobě uživí (lekce 4) |
| největší udržitelný odlov | $`rK/4`$; při větším odlovu logistická populace vymře (lekce 4) |
| integrační faktor | funkce $`\mu = e^{\int p\,dt}`$, po jejímž přinásobení je z lineární rovnice $`d(\mu y) = \mu q\,dt`$ (lekce 4) |
| soustava diferenciálních rovnic | několik rovnic pro několik neznámých funkcí, jejichž rychlosti změny závisí na sobě navzájem (lekce 5) |
| stav | hodnoty všech veličin soustavy v jednom okamžiku, např. bod $`(x, y)`$ (lekce 5) |
| fázová rovina | rovina stavů $`(x, y)`$ soustavy dvou rovnic (lekce 5) |
| trajektorie | křivka, kterou stav kreslí ve fázové rovině, jak běží čas (lekce 5) |
| časový průběh | grafy jednotlivých veličin v závislosti na čase, např. $`x(t)`$ a $`y(t)`$ (lekce 5) |
| pole rychlostí | šipky ve fázové rovině ve směru $`(f(x, y), g(x, y))`$; trajektorie se jich dotýkají (lekce 5) |
| fázový portrét | fázová rovina s polem rychlostí, rovnováhami a několika trajektoriemi (lekce 5) |
| sedlo | rovnováha v rovině, ke které trajektorie z jednoho směru přicházejí a do jiného odcházejí; nestabilní (lekce 5) |
| spirála | rovnováha v rovině, kolem které trajektorie krouží a přitom se k ní stahují (stabilní) nebo od ní vzdalují (lekce 5) |
| neměnná veličina | výraz ze stavu soustavy, který má podél každé trajektorie stálou hodnotu, např. $`V`$ u dravce a kořisti nebo energie pružiny (lekce 5) |
| periodický pohyb, perioda | pohyb, který se po čase $`T`$ (perioda) přesně opakuje (lekce 5) |
| model dravec–kořist (Lotka–Volterra) | $`dx/dt = a\,x - b\,x\,y`$, $`dy/dt = c\,x\,y - d\,y`$ (lekce 5) |
| Volterrův princip | lov úměrný oběma populacím zvýší průměr kořisti a sníží průměr dravců (lekce 5) |
| model SIR | $`ds/dt = -\beta s i`$, $`di/dt = \beta s i - \gamma i`$, $`dr/dt = \gamma i`$: vnímaví, infekční, odstranění (lekce 6) |
| vnímaví, infekční, odstranění (S, I, R) | kdo se může nakazit; kdo je nemocný a nakazí; kdo je imunní (uzdravený, očkovaný) (lekce 6) |
| základní reprodukční číslo $`R_0`$ | $`\beta/\gamma`$: kolik lidí nakazí jeden nemocný v plně vnímavé populaci (lekce 6) |
| práh epidemie | nemocných přibývá, právě když $`R_0\,s > 1`$ (lekce 6) |
| vrchol epidemie | okamžik, kdy je infekčních nejvíc; nastane při $`s = 1/R_0`$ (lekce 6) |
| kolektivní imunita | imunní podíl populace nad $`1 - 1/R_0`$, při kterém se nemoc nešíří (lekce 6) |
| zploštění křivky | snížení $`\beta`$ omezením kontaktů: nižší a pozdější vrchol (lekce 6) |
| poloha, rychlost, zrychlení | $`x(t)`$; $`v = dx/dt`$ (m/s); $`a = dv/dt = d^2x/dt^2`$ (m/s²) (lekce 7) |
| síla | tlak nebo tah; měří se v newtonech (N), 1 N ≈ tíha 100 g (lekce 7) |
| hmotnost | jak těžké je těleso rozpohybovat; měří se v kilogramech (lekce 7) |
| Newtonův zákon | $`F = m\,a`$: síla mění rychlost (lekce 7) |
| Hookův zákon, tuhost | pružina natažená o $`x`$ působí silou $`-k\,x`$; $`k`$ je tuhost v N/m (lekce 7) |
| rovnice druhého řádu | rovnice s druhou derivací; potřebuje dvě počáteční podmínky (polohu a rychlost) (lekce 7) |
| harmonický oscilátor | $`m\,x'' = -k\,x`$; kmitá s úhlovou frekvencí $`\omega = \sqrt{k/m}`$ (lekce 7) |
| úhlová frekvence, perioda | $`\omega`$ v rovnici $`\cos(\omega t)`$; perioda $`T = 2\pi/\omega`$ je doba jednoho kmitu (lekce 7) |
| energie | pohybová $`\tfrac12 m v^2`$ a v pružině $`\tfrac12 k x^2`$; měří se v joulech (J) (lekce 7) |
| tlumení | brzdná síla $`-c\,v`$; tlumený oscilátor $`m x'' + c x' + k x = 0`$ (lekce 7) |
| charakteristická rovnice | $`m\lambda^2 + c\lambda + k = 0`$, vznikne dosazením $`x = e^{\lambda t}`$ (lekce 7) |
| kritické tlumení | $`c = 2\sqrt{km}`$: nejslabší tlumení, při kterém závaží nepřekmitne (lekce 7) |
| lokální chyba | chyba jednoho kroku numerické metody; u Eulera asi $`\tfrac12 y'' h^2`$ (lekce 8) |
| celková chyba | chyba na konci výpočtu, nasčítaná ze všech kroků (lekce 8) |
| řád metody | číslo $`p`$, pro které je celková chyba $`\approx C\,h^p`$ (lekce 8) |
| dekadický logaritmus | $`\log_{10} x`$, exponent, na který je třeba umocnit deset: $`\log_{10} 1000 = 3`$ (lekce 8) |
| logaritmické měřítko | osa, na které je každý dílek desetinásobek; mocnina $`C h^p`$ je v něm přímka se sklonem $`p`$ (lekce 8) |
| Heunova metoda | metoda 2. řádu: Eulerův odhad konce kroku a krok s průměrem sklonů (lekce 8) |
| metoda Runge–Kutta 4. řádu (RK4) | metoda 4. řádu se čtyřmi sklony s vahami 1 : 2 : 2 : 1 (lekce 8) |
| zaokrouhlovací chyba | chyba z toho, že počítač si pamatuje jen asi 16 platných číslic (lekce 8) |
| stabilita metody | metoda je stabilní, když se chyby z kroku na krok nezvětšují; Euler na $`dy/dt = -ky`$ pro $`h < 2/k`$ (lekce 8) |
| tuhá rovnice | rovnice s rychle odumírající složkou, která nutí k velmi krátkému kroku (lekce 8) |
| funkce dvou proměnných | funkce, do které se dosazují dvě čísla, např. teplota $`u(x, t)`$ v místě $`x`$ a čase $`t`$ (lekce 9) |
| parciální derivace | derivace podle jedné proměnné při pevných ostatních: $`\partial u/\partial x`$, $`\partial u/\partial t`$ (lekce 9) |
| úplný diferenciál | $`du = \frac{\partial u}{\partial x}\,dx + \frac{\partial u}{\partial t}\,dt`$: změna, když se mění obě proměnné (lekce 9) |
| profil | graf teploty podél tyče v jednom čase („fotka“) (lekce 9) |
| tepelný tok | kolik tepla projde za sekundu průřezem tyče, počítáno zleva doprava (lekce 9) |
| Fourierův zákon | $`q = -K\,\partial u/\partial x`$: teplo teče z teplejšího do studenějšího, úměrně sklonu teploty (lekce 9) |
| rovnice vedení tepla | $`\partial u/\partial t = D\,\partial^2 u/\partial x^2`$: každé místo se přibližuje průměru sousedů (lekce 9) |
| teplotní vodivost | konstanta $`D`$ v rovnici vedení tepla, v cm²/s; měď asi 1,1, ocel 0,12 (lekce 9) |
| parciální DR | diferenciální rovnice pro funkci více proměnných s parciálními derivacemi (lekce 9) |
| okrajová podmínka | co se děje na krajích, např. konec drží stálou teplotu nebo je izolovaný (lekce 9) |
| ustálený stav | řešení, které se s časem nemění; u tyče s pevnými konci přímka (lekce 9) |
| Fourierova řada | zápis profilu jako součtu vlnek $`\sin(k\pi x/L)`$; každá vlnka slábne svým tempem (lekce 9) |
| mřížka, uzel | rozdělení tyče na kousky délky $`\Delta x`$; teplotu počítáme jen v uzlech $`x_i = i\,\Delta x`$ (lekce 9) |
| explicitní schéma | $`u_i^{\text{nový}} = u_i + r\,(u_{i+1} - 2u_i + u_{i-1})`$, $`r = D\,\Delta t/(\Delta x)^2`$; stabilní pro $`r \le 1/2`$ (lekce 9) |
| implicitní metoda | metoda, která novou teplotu počítá ze sousedů v novém čase; v každém kroku řeší soustavu rovnic, zato je stabilní pro libovolný krok (lekce 9) |
| akcie, burza | akcie je podíl ve firmě; obchoduje se s ní na burze (lekce 10, podrobně lekce 13) |
| pokus, jev | pokus má nejistý výsledek; jev je tvrzení o výsledku, které nastane, nebo ne (lekce 10) |
| pravděpodobnost | číslo mezi 0 a 1: jak často jev nastane při mnoha opakováních (lekce 10) |
| nezávislé pokusy | výsledek jednoho neovlivňuje druhý; pravděpodobnosti se násobí (lekce 10) |
| náhodná veličina | číslo, které závisí na výsledku pokusu, např. číslo na kostce (lekce 10) |
| střední hodnota | $`E[X] = \sum x_k p_k`$, dlouhodobý průměr; spravedlivá cena sázky (lekce 10) |
| rozptyl | $`\mathrm{Var}[X] = E[(X - \mu)^2]`$; u nezávislých veličin se rozptyly sčítají (lekce 10) |
| směrodatná odchylka | $`\sigma = \sqrt{\mathrm{Var}[X]}`$, typická velikost odchylky od střední hodnoty (lekce 10) |
| pravidlo odmocniny | součet $`n`$ nezávislých veličin kolísá o $`\sigma\sqrt{n}`$, jejich průměr o $`\sigma/\sqrt{n}`$ (lekce 10) |
| zákon velkých čísel | průměr mnoha nezávislých opakování se blíží ke střední hodnotě (lekce 10) |
| centrální limitní věta | součet mnoha nezávislých náhod má přibližně normální rozdělení (lekce 10) |
| rozdělení | jak často náhodná veličina nabývá kterých hodnot; graf pravděpodobností nebo hustoty (lekce 10) |
| hustota | funkce $`f`$ s $`P(x \le X \le x + dx) = f(x)\,dx`$; pravděpodobnost je plocha pod ní (lekce 10) |
| normální (Gaussovo) rozdělení | hustota $`\frac{1}{\sigma\sqrt{2\pi}}e^{-(x-\mu)^2/(2\sigma^2)}`$, zvonová křivka; pravidlo 68–95–99,7 (lekce 10) |
| distribuční funkce $`\Phi`$ | $`\Phi(z) = P(Z \le z)`$ pro standardní normální $`Z`$; plocha nalevo od $`z`$ (lekce 10) |
| pseudonáhodná čísla, semínko | čísla z deterministického generátoru, která vypadají náhodně; semínko určuje posloupnost (lekce 10) |
| Box–Mullerova metoda | výroba standardně normálního čísla ze dvou rovnoměrných: $`Z = \sqrt{-2\ln U_1}\,\cos(2\pi U_2)`$ (lekce 10) |
| náhodná procházka | pohyb po krocích $`\pm\Delta x`$ podle hodu mincí; po $`n`$ krocích typicky $`\sqrt{n}`$ kroků od začátku (lekce 11) |
| Brownův (Wienerův) pohyb | $`W(t)`$: $`W(0) = 0`$, nezávislé přírůstky, $`W(t+s) - W(t)`$ normální s rozptylem $`s`$ (lekce 11) |
| $`dW \sim \sqrt{dt}`$ | přírůstek Brownova pohybu za okamžik $`dt`$ má rozptyl $`dt`$, je tedy řádu $`\sqrt{dt}`$; $`(dW)^2`$ má střední hodnotu $`dt`$ (lekce 11) |
| soběpodobnost | zvětšený kousek vypadá jako celek; u Brownova pohybu čas $`k`$-krát, výška $`\sqrt{k}`$-krát (lekce 11) |
| fraktál | útvar, který má v každém zvětšení stejně mnoho detailů, např. cesta Brownova pohybu (lekce 11) |
| drift, volatilita, šum | v $`dX = \mu\,dt + \sigma\,dW`$ je $`\mu`$ průměrná rychlost (drift) a $`\sigma`$ síla náhody (volatilita); náhodné části $`\sigma\,dW`$ se říká šum (lekce 11) |
| stochastická DR | diferenciální rovnice s náhodným členem $`dW`$, např. $`dX = \mu\,dt + \sigma\,dW`$ (lekce 11) |
| Taylorův rozvoj do 2. řádu | $`f(x + dx) = f(x) + f'(x)\,dx + \tfrac12 f''(x)\,(dx)^2`$ pod silnějším mikroskopem (lekce 12) |
| Itôova násobilka | $`(dt)^2 = 0`$, $`dt\,dW = 0`$, $`(dW)^2 = dt`$ (lekce 12) |
| kvadratická variace | součet $`(\Delta W)^2`$ přes interval; u Brownova pohybu se blíží délce intervalu (lekce 12) |
| Itôovo lemma | $`df(X) = f'(X)\,dX + \tfrac12 f''(X)\,(dX)^2`$; oproti řetízkovému pravidlu člen $`\tfrac12 b^2 f''\,dt`$ navíc (lekce 12) |
| výnos | relativní změna ceny, $`dS/S`$ (lekce 12) |
| geometrický Brownův pohyb | $`dS = \mu S\,dt + \sigma S\,dW`$, řešení $`S_0\,e^{(\mu - \sigma^2/2)t + \sigma W}`$; model ceny akcie (lekce 12) |
| ztráta kolísáním | člen $`-\sigma^2/2`$: pohyb o $`+r`$ a pak $`-r`$ dá $`1 - r^2`$ (lekce 12) |
| medián | hodnota, pod kterou skončí polovina výsledků (lekce 12) |
| logaritmicko-normální rozdělení | rozdělení veličiny, jejíž logaritmus je normální; má ho cena v geometrickém Brownově pohybu (lekce 12) |
| Eulerova–Maruyamova metoda | $`X_{k+1} = X_k + a\,\Delta t + b\,\Delta W_k`$, $`\Delta W_k = \sqrt{\Delta t}\,Z_k`$; řád $`\tfrac12`$ (lekce 12) |
| dividenda | část zisku firmy vyplácená akcionářům; v učebnici počítáme s akciemi bez dividend (lekce 13) |
| bezriziková sazba | úrok $`r`$ z peněz, které se vrátí s jistotou; $`K`$ za dobu $`T`$ má dnes hodnotu $`K\,e^{-rT}`$ (lekce 13) |
| kupní opce | právo koupit akcii v den splatnosti za realizační cenu $`K`$; výplata $`\max(S(T) - K, 0)`$ (lekce 13) |
| prodejní opce | právo prodat akcii v den splatnosti za $`K`$; výplata $`\max(K - S(T), 0)`$ (lekce 13) |
| realizační cena, splatnost | cena $`K`$, za kterou opce dovoluje koupit nebo prodat, a den $`T`$, kdy se uplatňuje (lekce 13) |
| prémie | cena opce, kterou kupující platí předem (lekce 13) |
| výplata, zisk | co opce v den splatnosti vyplatí; zisk je výplata minus prémie (lekce 13) |
| v penězích, na penězích | opce v penězích by při dnešní ceně akcie něco vyplatila (kupní: $`S > K`$); na penězích je, když $`S = K`$ (lekce 13) |
| páka | opce zesiluje pohyby akcie: malá prémie, velká procentní změna (lekce 13) |
| evropská, americká opce | evropskou jde uplatnit jen v den splatnosti, americkou kdykoli do něj (lekce 13) |
| portfolio | všechno, co investor drží: akcie, opce, peníze v bance (i záporné = půjčka) (lekce 13) |
| prodej nakrátko | prodej půjčené akcie, kterou později koupíš zpět a vrátíš (lekce 13) |
| arbitráž | obchod, který nic nestojí, nikdy neprodělá a někdy vydělá; na trhu není (lekce 13) |
| parita kupní a prodejní opce | $`C - P = S_0 - K\,e^{-rT}`$ (lekce 13) |
| replikace, replikující portfolio | poskládání výplaty opce z akcií a peněz v bance; cena opce je cena této skládačky (lekce 13) |
| delta | počet akcií v replikujícím portfoliu, citlivost hodnoty opce na cenu akcie: $`\Delta V/\Delta S`$ (lekce 13) |
| rizikově neutrální pravděpodobnost | $`q = (e^{r\,\Delta t} - d)/(u - d)`$; s ní je cena opce diskontovaná střední hodnota výplaty (lekce 13) |
| binomický strom | model, kde cena za krok vzroste $`u = e^{\sigma\sqrt{\Delta t}}`$-krát nebo klesne $`d = 1/u`$-krát; oceňuje se od konce (lekce 13) |
| zajištění (hedging), delta hedging | prodávající opce drží $`\Delta`$ akcií a portfolio přenastavuje; chyba klesá jako $`1/\sqrt{N}`$ (lekce 13) |
| Black–Scholesova rovnice | $`\frac{\partial V}{\partial t} + rS\,\frac{\partial V}{\partial S} + \frac12\sigma^2 S^2\,\frac{\partial^2 V}{\partial S^2} = rV`$ s koncovou podmínkou výplaty (lekce 14) |
| koncová podmínka | předepsaná hodnota řešení v posledním čase, např. výplata opce v den splatnosti; rovnice se pak řeší pozpátku (lekce 14) |
| doba do splatnosti | $`\tau = T - t`$; Black–Scholesova rovnice se řeší pozpátku v čase (lekce 14) |
| delta, gama, théta | $`\partial V/\partial S`$, $`\partial^2 V/\partial S^2`$, $`\partial V/\partial t`$: citlivosti ceny opce (lekce 14) |
| Black–Scholesův vzorec | $`C = S\,\Phi(d_1) - K\,e^{-r\tau}\,\Phi(d_2)`$, $`d_{1,2} = \frac{\ln(S/K) + (r \pm \frac12\sigma^2)\tau}{\sigma\sqrt\tau}`$ (lekce 14) |
| rizikově neutrální svět | svět, ve kterém akcie roste bezrizikovou sazbou $`r`$; cena opce je v něm diskontovaná střední hodnota výplaty (lekce 14) |
| metoda Monte Carlo | odhad střední hodnoty průměrem mnoha simulací; chyba klesá jako $`1/\sqrt{n}`$ (lekce 14) |
| směrodatná chyba | směrodatná odchylka odhadu průměrem: $`\sigma/\sqrt{n}`$ (lekce 14) |

## Licence

© 2026 Radek Micek. Učebnice (texty i obrázky) je dostupná pod licencí
[Creative Commons Uveďte původ 4.0 Mezinárodní (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/deed.cs).
Můžeš ji volně sdílet a upravovat, i komerčně, když uvedeš autora, odkaz na licenci a případné
změny. Plné znění je v souboru [LICENSE](LICENSE).
