//! Opce (lekce 13): výplaty, replikace v jednom kroku binomického modelu, binomický strom
//! (Cox–Ross–Rubinstein) a simulace zajištění (delta hedging) s deltou ze stromu.

use super::brownian;
use super::rng::Rng;
use super::sde::{self, Gbm};

/// Druh (evropské) opce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKind {
    /// Kupní opce: právo koupit akcii za realizační cenu K.
    Call,
    /// Prodejní opce: právo prodat akcii za realizační cenu K.
    Put,
}

impl OptionKind {
    pub const ALL: [Self; 2] = [Self::Call, Self::Put];

    pub fn label(self) -> &'static str {
        match self {
            Self::Call => "kupní opce",
            Self::Put => "prodejní opce",
        }
    }

    /// Název ve čtvrtém pádě („banka prodala kupní opci“).
    pub fn accusative_label(self) -> &'static str {
        match self {
            Self::Call => "kupní opci",
            Self::Put => "prodejní opci",
        }
    }

    /// Výplata v den splatnosti při ceně akcie `s` a realizační ceně `k`.
    pub fn payoff(self, s: f64, k: f64) -> f64 {
        match self {
            Self::Call => (s - k).max(0.0),
            Self::Put => (k - s).max(0.0),
        }
    }
}

/// Replikace v jednom kroku: akcie z ceny `s0` vyskočí na `s_up`, nebo spadne na `s_down`,
/// peníze v bance se mezitím vynásobí `growth`. Opce pak vyplatí `v_up`, resp. `v_down`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OneStep {
    /// Počet akcií v replikujícím portfoliu (delta).
    pub delta: f64,
    /// Peníze v bance dnes (záporné = půjčka).
    pub bond: f64,
    /// Cena portfolia dnes = cena opce.
    pub price: f64,
    /// Rizikově neutrální pravděpodobnost růstu.
    pub q: f64,
}

pub fn one_step(s0: f64, s_up: f64, s_down: f64, growth: f64, v_up: f64, v_down: f64) -> OneStep {
    let delta = (v_up - v_down) / (s_up - s_down);
    // V obou stavech musí platit delta·S + bond·growth = V.
    let bond = (v_up - delta * s_up) / growth;
    let price = delta * s0 + bond;
    let q = (growth * s0 - s_down) / (s_up - s_down);
    OneStep {
        delta,
        bond,
        price,
        q,
    }
}

/// Parametry trhu a opce.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contract {
    pub kind: OptionKind,
    /// Dnešní cena akcie.
    pub s0: f64,
    /// Realizační cena.
    pub strike: f64,
    /// Bezriziková úroková sazba (spojité úročení, za rok).
    pub rate: f64,
    /// Volatilita akcie (za rok).
    pub sigma: f64,
    /// Doba do splatnosti (roky).
    pub maturity: f64,
}

/// Binomický strom Coxe, Rosse a Rubinsteina: v každém kroku Δt cena vzroste u-krát,
/// nebo klesne d-krát, kde u = e^(σ√Δt) a d = 1/u. Pamatuje si hodnoty opce ve všech uzlech.
#[derive(Clone, Debug)]
pub struct BinomialTree {
    pub contract: Contract,
    pub steps: usize,
    pub dt: f64,
    pub up: f64,
    pub down: f64,
    /// Hodnoty opce: `values[i][j]` je hodnota po i krocích, z toho j růstů.
    values: Vec<Vec<f64>>,
}

impl BinomialTree {
    pub fn new(contract: Contract, steps: usize) -> Self {
        let dt = contract.maturity / steps as f64;
        let up = (contract.sigma * dt.sqrt()).exp();
        let down = 1.0 / up;
        let growth = (contract.rate * dt).exp();
        let q = (growth - down) / (up - down);
        let discount = 1.0 / growth;
        let mut values = Vec::with_capacity(steps + 1);
        // Poslední úroveň: výplata.
        let last: Vec<f64> = (0..=steps)
            .map(|j| {
                let s = contract.s0 * up.powi(2 * j as i32 - steps as i32);
                contract.kind.payoff(s, contract.strike)
            })
            .collect();
        values.push(last);
        // Zpětný chod: hodnota = diskontovaný průměr s pravděpodobnostmi q a 1 − q.
        for i in (0..steps).rev() {
            // Poslední úroveň (výplata) už ve `values` je, takže chyba nastat nemůže.
            let next = values.last().expect("at least one level is computed");
            let level: Vec<f64> = (0..=i)
                .map(|j| discount * (q * next[j + 1] + (1.0 - q) * next[j]))
                .collect();
            values.push(level);
        }
        values.reverse();
        Self {
            contract,
            steps,
            dt,
            up,
            down,
            values,
        }
    }

    /// Cena opce dnes.
    pub fn price(&self) -> f64 {
        self.values[0][0]
    }

    /// Cena akcie v uzlu (i, j).
    pub fn stock(&self, i: usize, j: usize) -> f64 {
        self.contract.s0 * self.up.powi(2 * j as i32 - i as i32)
    }

    /// Hodnota opce v uzlu (i, j).
    pub fn value(&self, i: usize, j: usize) -> f64 {
        self.values[i][j]
    }

    /// Delta v uzlu (i, j) pro i < steps: kolik akcií držet do dalšího kroku.
    pub fn delta(&self, i: usize, j: usize) -> f64 {
        let next = &self.values[i + 1];
        (next[j + 1] - next[j]) / (self.stock(i + 1, j + 1) - self.stock(i + 1, j))
    }

    /// Lineární interpolace veličiny `f(j)` na úrovni i pro cenu akcie s (mimo strom krajní hodnota).
    fn interpolate(&self, i: usize, s: f64, f: impl Fn(usize) -> f64) -> f64 {
        let position = ((s / self.contract.s0).ln() / self.up.ln() + i as f64) / 2.0;
        if position <= 0.0 {
            return f(0);
        }
        if position >= i as f64 {
            return f(i);
        }
        let j = position.floor() as usize;
        let w = position - j as f64;
        (1.0 - w) * f(j) + w * f(j + 1)
    }

    /// Hodnota opce na úrovni i (čas i·Δt) při ceně akcie s.
    pub fn value_at(&self, i: usize, s: f64) -> f64 {
        self.interpolate(i, s, |j| self.values[i][j])
    }

    /// Delta na úrovni i < steps při ceně akcie s.
    pub fn delta_at(&self, i: usize, s: f64) -> f64 {
        self.interpolate(i, s, |j| self.delta(i, j))
    }
}

/// Platí ve stromu s daným počtem kroků podmínka d < e^(rΔt) < u, tedy leží rizikově neutrální
/// pravděpodobnost mezi 0 a 1? Jinak je v modelu arbitráž a ceny z něj nedávají smysl. Stává
/// se to při malé volatilitě, vysoké sazbě a dlouhém kroku.
pub fn tree_is_arbitrage_free(contract: &Contract, steps: usize) -> bool {
    let dt = contract.maturity / steps as f64;
    // Porovnáváme logaritmy: ln d = −σ√Δt, ln e^(rΔt) = r·Δt, ln u = σ√Δt.
    (contract.rate * dt).abs() < contract.sigma * dt.sqrt() * (1.0 - 1e-12)
}

/// Cena opce z binomického stromu s daným počtem kroků (bez ukládání celého stromu).
pub fn binomial_price(contract: Contract, steps: usize) -> f64 {
    let dt = contract.maturity / steps as f64;
    let up = (contract.sigma * dt.sqrt()).exp();
    let down = 1.0 / up;
    let growth = (contract.rate * dt).exp();
    let q = (growth - down) / (up - down);
    let mut v: Vec<f64> = (0..=steps)
        .map(|j| {
            let s = contract.s0 * up.powi(2 * j as i32 - steps as i32);
            contract.kind.payoff(s, contract.strike)
        })
        .collect();
    for i in (0..steps).rev() {
        for j in 0..=i {
            v[j] = (q * v[j + 1] + (1.0 - q) * v[j]) / growth;
        }
    }
    v[0]
}

/// Průběh zajištění po jedné cestě ceny akcie.
#[derive(Clone, Debug)]
pub struct HedgeTrace {
    /// Časy přenastavení 0, T/N, …, T.
    pub times: Vec<f64>,
    pub stock: Vec<f64>,
    /// Počet akcií držených od daného okamžiku do dalšího přenastavení.
    pub delta: Vec<f64>,
    /// Hodnota zajišťovacího portfolia (akcie + peníze v bance).
    pub portfolio: Vec<f64>,
    /// Hodnota opce podle stromu (na konci výplata).
    pub option: Vec<f64>,
}

impl HedgeTrace {
    /// Výsledek banky na konci: portfolio minus vyplacená opce.
    pub fn result(&self) -> f64 {
        self.portfolio.last().copied().unwrap_or(0.0) - self.option.last().copied().unwrap_or(0.0)
    }

    /// Hodnota portfolia podél jemné cesty `fine_stock` (stejný začátek i konec jako hrubá cesta,
    /// počet kroků je násobkem počtu přenastavení). Mezi přenastaveními banka drží pevný počet
    /// akcií a peníze se úročí sazbou `rate`, takže portfolio se hýbe s akcií jen podle pevné
    /// delty (jako tečna), i když cena akcie mezitím kmitá.
    pub fn portfolio_along(&self, rate: f64, fine_stock: &[f64]) -> Vec<f64> {
        let n = self.times.len() - 1;
        let fine = fine_stock.len() - 1;
        let stride = fine / n;
        let maturity = self.times[n];
        fine_stock
            .iter()
            .enumerate()
            .map(|(i, &s)| {
                // Úsek k začíná přenastavením v čase t_k; poslední bod patří ke konci úseku n − 1.
                let k = (i / stride).min(n - 1);
                let cash = self.portfolio[k] - self.delta[k] * self.stock[k];
                let elapsed = maturity * i as f64 / fine as f64 - self.times[k];
                self.delta[k] * s + cash * (rate * elapsed).exp()
            })
            .collect()
    }
}

/// Zajištění prodané opce: banka dostane cenu opce, nakoupí deltu akcií (zbytek uloží nebo si
/// půjčí) a portfolio přenastaví v `stock.len() − 1` stejně vzdálených okamžicích. Počet kroků
/// stromu musí být násobkem počtu přenastavení.
pub fn hedge(tree: &BinomialTree, stock: &[f64]) -> HedgeTrace {
    let n = stock.len() - 1;
    let stride = tree.steps / n;
    let dt = tree.contract.maturity / n as f64;
    let growth = (tree.contract.rate * dt).exp();
    let mut times = Vec::with_capacity(n + 1);
    let mut deltas = Vec::with_capacity(n + 1);
    let mut portfolio = Vec::with_capacity(n + 1);
    let mut option = Vec::with_capacity(n + 1);
    let mut delta = tree.delta(0, 0);
    let mut cash = tree.price() - delta * stock[0];
    for (k, &s) in stock.iter().enumerate() {
        if k > 0 {
            cash *= growth;
        }
        let level = k * stride;
        times.push(k as f64 * dt);
        portfolio.push(delta * s + cash);
        // Na konci přesná výplata, jinak hodnota ze stromu.
        option.push(if k == n {
            tree.contract.kind.payoff(s, tree.contract.strike)
        } else {
            tree.value_at(level, s)
        });
        if k < n {
            // Přenastavení: dokoupit nebo prodat akcie, peníze z banky nebo do banky.
            let new_delta = if k == 0 {
                delta
            } else {
                tree.delta_at(level, s)
            };
            cash -= (new_delta - delta) * s;
            delta = new_delta;
        }
        deltas.push(delta);
    }
    HedgeTrace {
        times,
        stock: stock.to_vec(),
        delta: deltas,
        portfolio,
        option,
    }
}

/// Cesty ceny akcie (geometrický Brownův pohyb s driftem `mu`) s `steps` kroky do splatnosti.
pub fn stock_paths(
    contract: &Contract,
    mu: f64,
    paths: usize,
    steps: usize,
    seed: u64,
) -> Vec<Vec<f64>> {
    let gbm = Gbm {
        s0: contract.s0,
        mu,
        sigma: contract.sigma,
    };
    let mut rng = Rng::new(seed);
    let dt = contract.maturity / steps as f64;
    (0..paths)
        .map(|_| {
            brownian::brownian_path(steps, contract.maturity, &mut rng)
                .into_iter()
                .enumerate()
                .map(|(i, w)| gbm.exact(dt * i as f64, w))
                .collect()
        })
        .collect()
}

/// Výsledky banky pro všechny cesty: se zajištěním přenastavovaným `rebalances`-krát
/// a bez zajištění (cena opce uložená v bance minus výplata).
pub fn hedge_results(
    tree: &BinomialTree,
    paths: &[Vec<f64>],
    rebalances: usize,
) -> (Vec<f64>, Vec<f64>) {
    let fine = paths[0].len() - 1;
    let growth = (tree.contract.rate * tree.contract.maturity).exp();
    let mut hedged = Vec::with_capacity(paths.len());
    let mut naked = Vec::with_capacity(paths.len());
    for path in paths {
        let coarse = sde::coarsen(path, fine / rebalances);
        hedged.push(hedge(tree, &coarse).result());
        let payoff = tree.contract.kind.payoff(path[fine], tree.contract.strike);
        naked.push(tree.price() * growth - payoff);
    }
    (hedged, naked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::stats;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    /// Black–Scholesův vzorec z lekce 14 (cena a delta) jako limita stromu.
    fn black_scholes(c: &Contract) -> (f64, f64) {
        (
            crate::math::black_scholes::price(c),
            crate::math::black_scholes::delta(c),
        )
    }

    const CALL: Contract = Contract {
        kind: OptionKind::Call,
        s0: 100.0,
        strike: 100.0,
        rate: 0.04,
        sigma: 0.2,
        maturity: 1.0,
    };

    #[test]
    fn one_step_replicates() {
        let r = one_step(100.0, 120.0, 90.0, 1.0, 20.0, 0.0);
        assert!(close(r.delta, 2.0 / 3.0, 1e-12));
        assert!(close(r.bond, -60.0, 1e-12));
        assert!(close(r.price, 20.0 / 3.0, 1e-12));
        assert!(close(r.q, 1.0 / 3.0, 1e-12));
        // Cena je diskontovaný průměr s pravděpodobností q.
        assert!(close(r.price, r.q * 20.0, 1e-12));
    }

    #[test]
    fn tree_converges_to_black_scholes() {
        for kind in OptionKind::ALL {
            let c = Contract { kind, ..CALL };
            let (bs, bs_delta) = black_scholes(&c);
            let tree = BinomialTree::new(c, 1024);
            assert!(close(tree.price(), bs, 5e-3), "{kind:?}");
            assert!(close(binomial_price(c, 1024), tree.price(), 1e-10));
            assert!(close(tree.delta(0, 0), bs_delta, 5e-3));
        }
    }

    #[test]
    fn put_call_parity_holds_in_tree() {
        let call = binomial_price(CALL, 200);
        let put = binomial_price(
            Contract {
                kind: OptionKind::Put,
                ..CALL
            },
            200,
        );
        assert!(close(call - put, 100.0 - 100.0 * (-0.04f64).exp(), 1e-10));
    }

    // Ve stromu je zajištění dokonalé: po každé cestě stromem portfolio přesně vyplatí opci.
    #[test]
    fn hedge_is_exact_on_tree_paths() {
        let tree = BinomialTree::new(CALL, 8);
        let mut rng = Rng::new(4);
        for _ in 0..50 {
            let mut j = 0;
            let mut path = vec![tree.stock(0, 0)];
            for i in 1..=8 {
                if rng.coin() > 0 {
                    j += 1;
                }
                path.push(tree.stock(i, j));
            }
            let trace = hedge(&tree, &path);
            assert!(close(trace.result(), 0.0, 1e-9));
            for (p, v) in trace.portfolio.iter().zip(&trace.option) {
                assert!(close(*p, *v, 1e-9));
            }
        }
    }

    // Portfolio podél jemné cesty v okamžicích přenastavení souhlasí s hrubým výpočtem.
    #[test]
    fn portfolio_along_fine_path_matches_rebalancing_points() {
        let tree = BinomialTree::new(CALL, 512);
        let paths = stock_paths(&CALL, 0.08, 1, 512, 1);
        let coarse = sde::coarsen(&paths[0], 512 / 4);
        let trace = hedge(&tree, &coarse);
        let along = trace.portfolio_along(CALL.rate, &paths[0]);
        for (k, p) in trace.portfolio.iter().enumerate() {
            assert!(close(along[k * 128], *p, 1e-9), "{k}");
        }
        // Mezi přenastaveními se portfolio mění jen s cenou akcie a úrokem.
        let i = 200;
        let cash = trace.portfolio[1] - trace.delta[1] * trace.stock[1];
        let t = i as f64 / 512.0 - trace.times[1];
        let expected = trace.delta[1] * paths[0][i] + cash * (CALL.rate * t).exp();
        assert!(close(along[i], expected, 1e-12));
    }

    // Čím častěji se přenastavuje, tím menší je chyba zajištění (zhruba jako 1/√N).
    #[test]
    fn hedging_error_shrinks() {
        let tree = BinomialTree::new(CALL, 512);
        let paths = stock_paths(&CALL, 0.08, 1000, 512, 2);
        let sd = |n| stats::variance(&hedge_results(&tree, &paths, n).0).sqrt();
        let (s4, s64) = (sd(4), sd(64));
        assert!(close(s4 / s64, 4.0, 0.8), "{s4} {s64}");
        let naked = stats::variance(&hedge_results(&tree, &paths, 4).1).sqrt();
        assert!(naked > 5.0 * s4);
    }
    // Čísla z textu lekce 13.
    #[test]
    fn guide_numbers() {
        let put = Contract {
            kind: OptionKind::Put,
            ..CALL
        };
        // Prémie (strom s 512 kroky) a limita (2048 kroků, Black–Scholes).
        assert!(close(binomial_price(CALL, 512), 9.92, 5e-3));
        assert!(close(binomial_price(put, 512), 6.00, 5e-3));
        assert!(close(binomial_price(CALL, 2048), 9.924, 5e-4));
        assert!(close(black_scholes(&CALL).0, 9.925, 5e-4));
        assert!(close(black_scholes(&put).0, 6.004, 5e-4));
        // Parita: C − P = S − K·e^(−rT) = 3,92; K·e^(−rT) = 96,08.
        assert!(close(100.0 * (-0.04f64).exp(), 96.08, 5e-3));
        assert!(close(100.0 - 100.0 * (-0.04f64).exp(), 3.92, 5e-3));
        // Páka: akcie +20 % a −5 %, opce +102 % a −100 %.
        assert!(close(20.0 / 9.92 - 1.0, 1.016, 5e-4));
        // Strom s jedním a se čtyřmi kroky.
        let one = BinomialTree::new(CALL, 1);
        assert!(close(one.up, 1.2214, 5e-5) && close(one.down, 0.8187, 5e-5));
        assert!(close(one.price(), 11.73, 5e-3));
        let root = one_step(
            100.0,
            one.stock(1, 1),
            one.stock(1, 0),
            0.04f64.exp(),
            one.value(1, 1),
            0.0,
        );
        assert!(close(root.q, 0.5515, 5e-5));
        assert!(close(root.delta, 0.5498, 5e-5) && close(root.bond, -43.25, 5e-3));
        let four = BinomialTree::new(CALL, 4);
        assert!(close(four.price(), 9.447, 5e-4));
        assert!(close(four.delta(0, 0), 0.6111, 5e-5));
        assert!(close(binomial_price(CALL, 2), 9.02, 5e-3));
        assert!(close(binomial_price(CALL, 3), 10.54, 5e-3));
        assert!(close(binomial_price(CALL, 100), 9.905, 5e-4));
        // Zajištění: 2000 cest se semínkem 1, drift 8 %.
        let tree = BinomialTree::new(CALL, 512);
        assert!(close(tree.delta(0, 0), 0.618, 5e-4));
        let paths = stock_paths(&CALL, 0.08, 2000, 512, 1);
        let sd = |n| stats::variance(&hedge_results(&tree, &paths, n).0).sqrt();
        for (n, expected) in [(1, 6.25), (4, 3.31), (16, 1.63), (64, 0.81), (256, 0.42)] {
            assert!(close(sd(n), expected, 5e-3), "{n}");
        }
        let (hedged, naked) = hedge_results(&tree, &paths, 4);
        assert!(close(stats::mean(&hedged), -0.27, 5e-3));
        assert!(close(stats::mean(&naked), -3.31, 5e-3));
        assert!(close(stats::variance(&naked).sqrt(), 17.40, 5e-3));
        let worthless = naked.iter().filter(|&&x| x > 10.0).count() as f64 / 2000.0;
        assert!(close(worthless, 0.3835, 1e-9));
        assert!(close(tree.price() * 0.04f64.exp(), 10.33, 5e-3));
        let (hedged, _) = hedge_results(&tree, &paths, 256);
        assert!(close(stats::mean(&hedged), -0.01, 5e-3));
        let path1 = |n: usize| hedge(&tree, &sde::coarsen(&paths[0], 512 / n)).result();
        assert!(close(path1(4), -0.99, 5e-3) && close(path1(256), -0.50, 5e-3));
        assert!(close(paths[0][512], 92.03, 5e-3));
    }

    // Kontrolní otázky a cvičení lekce 13.
    #[test]
    fn exercises_match_guide() {
        // Jeden krok bez úroku: akcie 100 → 120 nebo 90, kupní opce s K = 100.
        let r = one_step(100.0, 120.0, 90.0, 1.0, 20.0, 0.0);
        assert!(close(r.price, 6.67, 5e-3));
        assert!(close(0.6 * 20.0, 12.0, 1e-12));
        // Prodejní opce: 50 → 60 nebo 40, K = 50.
        let p = one_step(50.0, 60.0, 40.0, 1.0, 0.0, 10.0);
        assert!(close(p.delta, -0.5, 1e-12) && close(p.bond, 30.0, 1e-12));
        assert!(close(p.price, 5.0, 1e-12) && close(p.q, 0.5, 1e-12));
        // Dva kroky: u = 1,1, d = 0,9, r = 0.
        let up = one_step(110.0, 121.0, 99.0, 1.0, 21.0, 0.0);
        assert!(close(up.price, 10.5, 1e-12) && close(up.delta, 21.0 / 22.0, 1e-12));
        let root = one_step(100.0, 110.0, 90.0, 1.0, 10.5, 0.0);
        assert!(close(root.price, 5.25, 1e-12) && close(root.delta, 0.525, 1e-12));
        assert!(close(root.bond, -47.25, 1e-12));
        assert!(close(0.525 * 110.0 - 47.25, 10.5, 1e-12));
        // Arbitráž s opcí za 3 Kč: 97·e^0,04 = 100,96.
        assert!(close(97.0 * 0.04f64.exp(), 100.96, 5e-3));
        // Parita pro K = 110: 5,66 − 100 + 105,69 = 11,35.
        let call110 = Contract {
            strike: 110.0,
            ..CALL
        };
        let put110 = Contract {
            kind: OptionKind::Put,
            ..call110
        };
        let (c, p) = (binomial_price(call110, 512), binomial_price(put110, 512));
        assert!(close(c, 5.66, 5e-3) && close(p, 11.35, 5e-3));
        assert!(close(110.0 * (-0.04f64).exp(), 105.69, 5e-3));
        assert!(close(5.66 - 100.0 + 105.69, 11.35, 1e-9));
        // Výplaty a zisky: 20 − 6,00 = 14; 30 − 9,92 = 20,08.
        assert!(close(30.0 - 9.92, 20.08, 1e-9));
        // Kolikrát přenastavovat pro odchylku 0,1 Kč: (0,42/0,1)²·256 ≈ 4500, tedy 18× za den.
        let needed = (0.42f64 / 0.1).powi(2) * 256.0;
        assert!(close(needed, 4516.0, 1.0) && close(needed / 250.0, 18.0, 0.1));
    }

    // Podmínka d < e^(rΔt) < u ze cvičení 5 lekce 13.
    #[test]
    fn detects_arbitrage_in_tree() {
        let contract = |sigma, rate| Contract {
            kind: OptionKind::Call,
            s0: 100.0,
            strike: 100.0,
            rate,
            sigma,
            maturity: 1.0,
        };
        assert!(tree_is_arbitrage_free(&contract(0.2, 0.04), 1));
        // S volatilitou 5 % a sazbou 10 % je q mezi 0 a 1 až od pěti kroků.
        for (steps, expected) in [(1, false), (2, false), (4, false), (5, true)] {
            assert_eq!(
                tree_is_arbitrage_free(&contract(0.05, 0.1), steps),
                expected
            );
        }
    }
}
