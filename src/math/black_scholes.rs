//! Black–Scholesův model (lekce 14): vzorec pro cenu evropské opce, delta a gama, Monte Carlo
//! a numerické řešení Black–Scholesovy rovnice převedené na rovnici vedení tepla.

use super::finance::{Contract, OptionKind};
use super::pde::{self, Boundary};
use super::rng::Rng;
use super::stats;

/// Čísla d₁ a d₂ ze vzorce (pro dobu do splatnosti `maturity` > 0).
pub fn d1_d2(c: &Contract) -> (f64, f64) {
    let spread = c.sigma * c.maturity.sqrt();
    let d1 = ((c.s0 / c.strike).ln() + (c.rate + 0.5 * c.sigma * c.sigma) * c.maturity) / spread;
    (d1, d1 - spread)
}

/// Cena evropské opce podle Black–Scholesova vzorce. `c.s0` je cena akcie a `c.maturity`
/// zbývající doba do splatnosti; pro nulovou dobu je to výplata.
pub fn price(c: &Contract) -> f64 {
    if c.maturity <= 0.0 || c.sigma <= 0.0 {
        let forward = c.s0 - c.strike * (-c.rate * c.maturity).exp();
        return match c.kind {
            OptionKind::Call => forward.max(0.0),
            OptionKind::Put => (-forward).max(0.0),
        };
    }
    let (d1, d2) = d1_d2(c);
    let discount = (-c.rate * c.maturity).exp();
    let n = stats::standard_normal_cdf;
    match c.kind {
        OptionKind::Call => c.s0 * n(d1) - c.strike * discount * n(d2),
        OptionKind::Put => c.strike * discount * n(-d2) - c.s0 * n(-d1),
    }
}

/// Delta ∂V/∂S: Φ(d₁) pro kupní, Φ(d₁) − 1 pro prodejní opci.
pub fn delta(c: &Contract) -> f64 {
    let call = if c.maturity <= 0.0 || c.sigma <= 0.0 {
        if c.s0 > c.strike { 1.0 } else { 0.0 }
    } else {
        stats::standard_normal_cdf(d1_d2(c).0)
    };
    match c.kind {
        OptionKind::Call => call,
        OptionKind::Put => call - 1.0,
    }
}

/// Gama ∂²V/∂S² (stejná pro kupní i prodejní opci).
pub fn gamma(c: &Contract) -> f64 {
    if c.maturity <= 0.0 || c.sigma <= 0.0 {
        return 0.0;
    }
    let (d1, _) = d1_d2(c);
    stats::normal_pdf(d1, 0.0, 1.0) / (c.s0 * c.sigma * c.maturity.sqrt())
}

/// Ceny akcie v den splatnosti pro `n` simulovaných cest, když akcie roste s driftem `drift`
/// (geometrický Brownův pohyb, jen koncová hodnota).
pub fn simulate_prices(c: &Contract, drift: f64, n: usize, seed: u64) -> Vec<f64> {
    let mut rng = Rng::new(seed);
    let m = (drift - 0.5 * c.sigma * c.sigma) * c.maturity;
    let s = c.sigma * c.maturity.sqrt();
    (0..n)
        .map(|_| c.s0 * (m + s * rng.standard_normal()).exp())
        .collect()
}

/// Diskontované výplaty pro simulované ceny: jejich průměr je odhad ceny metodou Monte Carlo
/// (správně s driftem rovným sazbě r).
pub fn discounted_payoffs(c: &Contract, prices: &[f64]) -> Vec<f64> {
    let discount = (-c.rate * c.maturity).exp();
    prices
        .iter()
        .map(|&st| discount * c.kind.payoff(st, c.strike))
        .collect()
}

/// Hodnota u daleko od zalomení výplaty, kde je skoro jisté, jestli se opce uplatní:
/// ±(e^(x + σ²τ/2) − K) na straně, kde opce vyplácí, a nula na druhé.
fn far_value(c: &Contract, x: f64, tau: f64) -> f64 {
    let forward = (x + 0.5 * c.sigma * c.sigma * tau).exp() - c.strike;
    match c.kind {
        OptionKind::Call => forward.max(0.0),
        OptionKind::Put => (-forward).max(0.0),
    }
}

/// Numerické řešení Black–Scholesovy rovnice po převodu na rovnici vedení tepla
/// ∂u/∂τ = ½σ²·∂²u/∂x² v proměnných x = ln S + (r − σ²/2)τ, τ = T − t, V = e^(−rτ)·u.
#[derive(Clone, Debug)]
pub struct HeatSolution {
    pub contract: Contract,
    /// Uzly mřížky v proměnné x.
    pub x: Vec<f64>,
    /// Řešení u v čase τ = T.
    pub u: Vec<f64>,
    /// Krok v čase τ.
    pub dtau: f64,
    /// Počet kroků v čase.
    pub steps: usize,
    /// Poměr r = D·Δτ/Δx² z lekce 9.
    pub ratio: f64,
    /// Řešení u v časech τ = 0, T/4, T/2, 3T/4, T (pro obrázek „tepla“).
    pub snapshots: Vec<(f64, Vec<f64>)>,
}

impl HeatSolution {
    /// Mřížka s `pieces` kousky na intervalu ln K ± 5σ√T, krok v čase volený tak, aby r = `ratio`.
    pub fn solve(c: Contract, pieces: usize, ratio: f64) -> Self {
        let tau_end = c.maturity;
        let half = 5.0 * c.sigma * tau_end.sqrt();
        let (lo, hi) = (c.strike.ln() - half, c.strike.ln() + half);
        let dx = (hi - lo) / pieces as f64;
        let x: Vec<f64> = (0..=pieces).map(|i| lo + dx * i as f64).collect();
        let diffusion = 0.5 * c.sigma * c.sigma;
        let steps = ((diffusion * tau_end / (ratio * dx * dx)).ceil() as usize).max(1);
        let dtau = tau_end / steps as f64;
        let r = diffusion * dtau / (dx * dx);
        let mut u: Vec<f64> = x
            .iter()
            .map(|&x| c.kind.payoff(x.exp(), c.strike))
            .collect();
        let mut snapshots = vec![(0.0, u.clone())];
        let mut next_snapshot = 1;
        for k in 1..=steps {
            let tau = dtau * k as f64;
            // Okraje: hluboko pod a nad realizační cenou známe hodnotu opce skoro přesně.
            let boundary = Boundary::Fixed {
                left: far_value(&c, lo, tau),
                right: far_value(&c, hi, tau),
            };
            pde::explicit_step(&mut u, r, boundary);
            // Snímek, jakmile čas dosáhne další čtvrtiny doby.
            while next_snapshot <= 4 && tau >= tau_end * next_snapshot as f64 / 4.0 - 1e-12 {
                snapshots.push((tau, u.clone()));
                next_snapshot += 1;
            }
        }
        Self {
            contract: c,
            x,
            u,
            dtau,
            steps,
            ratio: r,
            snapshots,
        }
    }

    /// Cena opce dnes při ceně akcie s: na mřížce lineární interpolace, mimo ni (tam se „teplo“
    /// ze zalomení nedostalo) stejná hodnota jako v okrajové podmínce.
    pub fn value(&self, s: f64) -> f64 {
        let c = &self.contract;
        let x = s.ln() + (c.rate - 0.5 * c.sigma * c.sigma) * c.maturity;
        let (lo, dx) = (self.x[0], self.x[1] - self.x[0]);
        let discount = (-c.rate * c.maturity).exp();
        let position = (x - lo) / dx;
        if !(0.0..=(self.x.len() - 1) as f64).contains(&position) {
            return discount * far_value(c, x, c.maturity);
        }
        let i = (position.floor() as usize).min(self.x.len() - 2);
        let w = position - i as f64;
        let u = (1.0 - w) * self.u[i] + w * self.u[i + 1];
        discount * u
    }

    /// Rozsah cen akcie, který mřížka pokrývá.
    pub fn stock_range(&self) -> (f64, f64) {
        let c = &self.contract;
        let shift = (c.rate - 0.5 * c.sigma * c.sigma) * c.maturity;
        (
            (self.x[0] - shift).exp(),
            (self.x[self.x.len() - 1] - shift).exp(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::finance;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    const CALL: Contract = Contract {
        kind: OptionKind::Call,
        s0: 100.0,
        strike: 100.0,
        rate: 0.04,
        sigma: 0.2,
        maturity: 1.0,
    };

    fn with(s: f64, tau: f64, kind: OptionKind) -> Contract {
        Contract {
            kind,
            s0: s,
            maturity: tau,
            ..CALL
        }
    }

    // Vzorec splňuje Black–Scholesovu rovnici ∂V/∂t + rS·∂V/∂S + ½σ²S²·∂²V/∂S² = rV.
    #[test]
    fn formula_solves_the_equation() {
        for kind in OptionKind::ALL {
            let (s, tau, h, k) = (93.0, 0.7, 0.05, 1e-4);
            let v = |s: f64, tau: f64| price(&with(s, tau, kind));
            let v_t = -(v(s, tau + k) - v(s, tau - k)) / (2.0 * k);
            let v_s = (v(s + h, tau) - v(s - h, tau)) / (2.0 * h);
            let v_ss = (v(s + h, tau) - 2.0 * v(s, tau) + v(s - h, tau)) / (h * h);
            let lhs = v_t + 0.04 * s * v_s + 0.5 * 0.04 * s * s * v_ss;
            assert!(close(lhs, 0.04 * v(s, tau), 1e-4), "{kind:?}");
            // Delta a gama jsou derivace ceny.
            assert!(close(delta(&with(s, tau, kind)), v_s, 1e-6));
            assert!(close(gamma(&with(s, tau, kind)), v_ss, 1e-4));
        }
    }

    // Vzorec je limitou binomického stromu z lekce 13.
    #[test]
    fn formula_is_limit_of_tree() {
        for kind in OptionKind::ALL {
            let c = Contract { kind, ..CALL };
            assert!(close(finance::binomial_price(c, 2048), price(&c), 2e-3));
        }
    }

    #[test]
    fn heat_solution_matches_formula() {
        for kind in OptionKind::ALL {
            let c = Contract { kind, ..CALL };
            let coarse = HeatSolution::solve(c, 20, 0.4);
            let fine = HeatSolution::solve(c, 160, 0.4);
            let err = |h: &HeatSolution| {
                (70..=140)
                    .map(|s| (h.value(f64::from(s)) - price(&with(f64::from(s), 1.0, kind))).abs())
                    .fold(0.0, f64::max)
            };
            assert!(err(&fine) < 0.01, "{kind:?} {}", err(&fine));
            assert!(err(&coarse) > 10.0 * err(&fine));
        }
    }

    #[test]
    fn monte_carlo_matches_formula() {
        let payoffs = discounted_payoffs(&CALL, &simulate_prices(&CALL, 0.04, 200_000, 3));
        let sd = stats::variance(&payoffs).sqrt() / (payoffs.len() as f64).sqrt();
        assert!(close(stats::mean(&payoffs), price(&CALL), 3.0 * sd));
    }
    // Čísla z textu lekce 14.
    #[test]
    fn guide_numbers() {
        let put = Contract {
            kind: OptionKind::Put,
            ..CALL
        };
        let (d1, d2) = d1_d2(&CALL);
        assert!(close(d1, 0.3, 1e-12) && close(d2, 0.1, 1e-12));
        assert!(close(price(&CALL), 9.925, 5e-4) && close(price(&put), 6.004, 5e-4));
        assert!(close(delta(&CALL), 0.6179, 5e-5) && close(delta(&put), -0.3821, 5e-5));
        assert!(close(gamma(&CALL), 0.0191, 5e-5));
        assert!(close(stats::standard_normal_cdf(0.1), 0.540, 5e-4));
        assert!(close(stats::standard_normal_cdf(0.3), 0.6179, 5e-5));
        assert!(close(stats::standard_normal_cdf(-0.1), 0.460, 5e-4));
        // Strom z lekce 13 s 2048 kroky.
        assert!(close(finance::binomial_price(CALL, 2048), 9.924, 5e-4));
        // Monte Carlo (semínko 1).
        let prices = simulate_prices(&CALL, 0.04, 100_000, 1);
        let summary = |n: usize, prices: &[f64]| {
            let pay = discounted_payoffs(&CALL, &prices[..n]);
            let sd = stats::variance(&pay).sqrt();
            let exercised = pay.iter().filter(|&&v| v > 0.0).count() as f64 / n as f64;
            (stats::mean(&pay), sd / (n as f64).sqrt(), sd, exercised)
        };
        let (est, se, sd, ex) = summary(1000, &prices);
        assert!(close(est, 9.161, 5e-4) && close(se, 0.432, 5e-4) && close(sd, 13.66, 5e-3));
        assert!(close(ex, 0.525, 1e-9));
        let (est, se, _, ex) = summary(100_000, &prices);
        assert!(close(est, 9.909, 5e-4) && close(se, 0.0456, 5e-5) && close(ex, 0.540, 5e-4));
        let wrong = simulate_prices(&CALL, 0.08, 100_000, 1);
        let (est, _, _, ex) = summary(100_000, &wrong);
        assert!(close(est, 12.58, 5e-3) && close(ex, 0.617, 5e-4));
        // Rovnice vedení tepla na mřížce.
        let err = |h: &HeatSolution| {
            (70..=140)
                .map(|s| {
                    let s = f64::from(s);
                    (h.value(s) - price(&Contract { s0: s, ..CALL })).abs()
                })
                .fold(0.0, f64::max)
        };
        let coarse = HeatSolution::solve(CALL, 20, 0.4);
        assert!(coarse.steps == 5 && close(coarse.value(100.0), 10.099, 5e-4));
        assert!(close(err(&coarse), 0.269, 5e-4));
        let fine = HeatSolution::solve(CALL, 160, 0.4);
        assert!(fine.steps == 320 && close(fine.value(100.0), 9.929, 5e-4));
        assert!(close(err(&fine), 0.0041, 5e-5));
        for (pieces, expected) in [(40, 0.064), (80, 0.016)] {
            assert!(close(
                err(&HeatSolution::solve(CALL, pieces, 0.4)),
                expected,
                5e-4
            ));
        }
        let wild = HeatSolution::solve(CALL, 100, 0.55);
        assert!(wild.steps == 91 && close(wild.ratio, 0.549, 5e-4));
        assert!(err(&wild) > 1e5);
    }

    // Kontrolní otázky a cvičení lekce 14.
    #[test]
    fn exercises_match_guide() {
        // Bez úroku: C = 100·(Φ(0,1) − Φ(−0,1)) = 7,97; pravidlo 0,4·σ√T·S = 8.
        let r0 = Contract { rate: 0.0, ..CALL };
        assert!(close(price(&r0), 7.97, 5e-3));
        assert!(close(
            100.0 * 0.2 / (2.0 * std::f64::consts::PI).sqrt(),
            7.98,
            5e-3
        ));
        // S volatilitou 30 %: 13,75.
        assert!(close(price(&Contract { sigma: 0.3, ..CALL }), 13.75, 5e-3));
        // Rozpad času: Θ = rV − rSΔ − ½σ²S²Γ = −5,89 ročně, −0,024 denně.
        let theta = 0.04 * price(&CALL)
            - 0.04 * 100.0 * delta(&CALL)
            - 0.5 * 0.04 * 10_000.0 * gamma(&CALL);
        assert!(close(theta, -5.89, 5e-3) && close(theta / 250.0, -0.024, 5e-4));
        // Identita S·φ(d₁) = K·e^(−rτ)·φ(d₂).
        let (d1, d2) = d1_d2(&CALL);
        let phi = |z: f64| stats::normal_pdf(z, 0.0, 1.0);
        assert!(close(
            100.0 * phi(d1),
            100.0 * (-0.04f64).exp() * phi(d2),
            1e-12
        ));
        // Monte Carlo s chybou 0,01: (13,66/0,01)² ≈ 1,9 milionu cest.
        assert!(close((13.66f64 / 0.01).powi(2), 1.87e6, 5e3));
        // Parita: 9,925 − 6,004 = 3,92.
        let put = Contract {
            kind: OptionKind::Put,
            ..CALL
        };
        assert!(close(
            price(&CALL) - price(&put),
            100.0 - 100.0 * (-0.04f64).exp(),
            1e-9
        ));
    }

    // Při malé volatilitě mřížka nepokryje celý graf. I mimo ni musí cena souhlasit se vzorcem.
    #[test]
    fn heat_solution_is_right_outside_grid() {
        for kind in OptionKind::ALL {
            for (strike, sigma) in [(100.0, 0.05), (60.0, 0.1), (140.0, 0.05)] {
                let contract = |s0| Contract {
                    kind,
                    s0,
                    strike,
                    rate: 0.04,
                    sigma,
                    maturity: 1.0,
                };
                let solution = HeatSolution::solve(contract(100.0), 160, 0.4);
                for s in 50..=150 {
                    let s = f64::from(s);
                    let error = (solution.value(s) - price(&contract(s))).abs();
                    assert!(error < 0.003, "{kind:?} K={strike} S={s}: {error}");
                }
            }
        }
    }
}
