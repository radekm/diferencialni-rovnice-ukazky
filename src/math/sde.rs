//! Stochastické diferenciální rovnice (lekce 12).
//!
//! Geometrický Brownův pohyb dS = μ·S·dt + σ·S·dW, jeho přesné řešení
//! S(t) = S₀·exp((μ − σ²/2)·t + σ·W(t)) a rozdělení, Eulerova–Maruyamova metoda a součty
//! mocnin přírůstků Brownova pohybu (součet (ΔW)² se blíží délce intervalu).

use std::f64::consts::PI;

use super::brownian;
use super::rng::Rng;
use super::stats;

/// Geometrický Brownův pohyb dS = μ·S·dt + σ·S·dW s počáteční hodnotou S₀.
/// Drift μ a volatilita σ jsou za rok jako desetinná čísla (8 % = 0,08).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gbm {
    pub s0: f64,
    pub mu: f64,
    pub sigma: f64,
}

impl Gbm {
    /// Tempo růstu logaritmu ceny: μ − σ²/2 (Itôova oprava).
    pub fn log_drift(&self) -> f64 {
        self.mu - 0.5 * self.sigma * self.sigma
    }

    /// Přesné řešení v čase t pro hodnotu Brownova pohybu W(t) = w.
    pub fn exact(&self, t: f64, w: f64) -> f64 {
        self.s0 * (self.log_drift() * t + self.sigma * w).exp()
    }

    /// Chybné „řešení“ S₀·exp(μ·t + σ·W), které by vyšlo, kdybychom (dW)² zahodili.
    pub fn naive(&self, t: f64, w: f64) -> f64 {
        self.s0 * (self.mu * t + self.sigma * w).exp()
    }

    /// Střední hodnota E[S(t)] = S₀·e^(μt).
    pub fn mean(&self, t: f64) -> f64 {
        self.s0 * (self.mu * t).exp()
    }

    /// Medián S(t) = S₀·e^((μ − σ²/2)t): polovina cest skončí níž, polovina výš.
    pub fn median(&self, t: f64) -> f64 {
        self.s0 * (self.log_drift() * t).exp()
    }

    /// Hodnota, pod kterou skončí podíl cest Φ(z): S₀·exp((μ − σ²/2)t + σ√t·z).
    pub fn quantile(&self, t: f64, z: f64) -> f64 {
        self.s0 * (self.log_drift() * t + self.sigma * t.sqrt() * z).exp()
    }

    /// Směrodatná odchylka S(t): S₀·e^(μt)·√(e^(σ²t) − 1).
    pub fn std_dev(&self, t: f64) -> f64 {
        self.mean(t) * ((self.sigma * self.sigma * t).exp() - 1.0).sqrt()
    }

    /// Pravděpodobnost, že S(t) skončí pod hodnotou `level`.
    pub fn probability_below(&self, t: f64, level: f64) -> f64 {
        let spread = self.sigma * t.sqrt();
        let gap = (level / self.s0).ln() - self.log_drift() * t;
        if spread == 0.0 {
            return if gap > 0.0 { 1.0 } else { 0.0 };
        }
        stats::standard_normal_cdf(gap / spread)
    }

    /// Hustota S(t) (logaritmicko-normální rozdělení). ln S je normální, a protože
    /// d(ln s) = ds/s, je hustota S hustota ln S dělená s. Bez náhody (σ = 0 nebo t = 0) je S(t)
    /// jediné číslo a hustotu nemá; vracíme 0.
    pub fn density(&self, t: f64, s: f64) -> f64 {
        if s <= 0.0 || self.sigma * t.sqrt() == 0.0 {
            return 0.0;
        }
        let m = self.s0.ln() + self.log_drift() * t;
        stats::normal_pdf(s.ln(), m, self.sigma * t.sqrt()) / s
    }

    /// Simulace `paths` cest přesného řešení s `steps` kroky na [0, t_end]. Celé cesty si
    /// pamatuje jen pro prvních `kept` (ke kreslení), od všech ostatních jen koncové hodnoty.
    pub fn simulate(
        &self,
        paths: usize,
        steps: usize,
        t_end: f64,
        seed: u64,
        kept: usize,
    ) -> Simulation {
        let mut rng = Rng::new(seed);
        let dt = t_end / steps as f64;
        let mut kept_paths = Vec::with_capacity(kept.min(paths));
        let mut finals = Vec::with_capacity(paths);
        for index in 0..paths {
            let w = brownian::brownian_path(steps, t_end, &mut rng);
            finals.push(self.exact(t_end, w[steps]));
            if index < kept {
                kept_paths.push(
                    w.iter()
                        .enumerate()
                        .map(|(i, &w)| self.exact(dt * i as f64, w))
                        .collect(),
                );
            }
        }
        Simulation {
            paths: kept_paths,
            finals,
        }
    }

    /// Eulerova–Maruyamova metoda s přírůstky dané cesty Brownova pohybu (krok dt).
    pub fn euler_maruyama(&self, dt: f64, w_path: &[f64]) -> Vec<f64> {
        euler_maruyama(self.s0, |s| self.mu * s, |s| self.sigma * s, dt, w_path)
    }
}

/// Výsledek [`Gbm::simulate`].
#[derive(Clone, Debug)]
pub struct Simulation {
    /// Celé cesty (jen několik prvních).
    pub paths: Vec<Vec<f64>>,
    /// Koncové hodnoty všech cest.
    pub finals: Vec<f64>,
}

/// Eulerova–Maruyamova metoda pro dX = a(X)·dt + b(X)·dW:
/// X_{k+1} = X_k + a(X_k)·Δt + b(X_k)·ΔW_k, kde ΔW_k jsou přírůstky cesty `w_path`.
pub fn euler_maruyama(
    x0: f64,
    drift: impl Fn(f64) -> f64,
    diffusion: impl Fn(f64) -> f64,
    dt: f64,
    w_path: &[f64],
) -> Vec<f64> {
    let mut x = x0;
    let mut result = Vec::with_capacity(w_path.len());
    result.push(x);
    for w in w_path.windows(2) {
        x += drift(x) * dt + diffusion(x) * (w[1] - w[0]);
        result.push(x);
    }
    result
}

/// Hrubší cesta: každý `factor`-tý bod jemné cesty. Přírůstky hrubé cesty jsou součty
/// `factor` po sobě jdoucích jemných přírůstků, takže jde pořád o tutéž cestu.
pub fn coarsen(path: &[f64], factor: usize) -> Vec<f64> {
    path.iter().step_by(factor.max(1)).copied().collect()
}

/// Součet |ΔW|^p přes všechny přírůstky cesty.
pub fn power_variation(path: &[f64], p: i32) -> f64 {
    path.windows(2).map(|w| (w[1] - w[0]).abs().powi(p)).sum()
}

/// Průběžný součet (ΔW)²: hodnota po 0, 1, …, n přírůstcích.
pub fn running_quadratic_variation(path: &[f64]) -> Vec<f64> {
    let mut sum = 0.0;
    let mut result = Vec::with_capacity(path.len());
    result.push(0.0);
    for w in path.windows(2) {
        sum += (w[1] - w[0]).powi(2);
        result.push(sum);
    }
    result
}

/// Střední hodnota součtu |ΔW|^p pro n přírůstků na intervalu délky t (p = 1, 2, 3).
/// Každý přírůstek je √(t/n)·Z a E|Z| = √(2/π), E[Z²] = 1, E|Z|³ = 2·√(2/π).
pub fn expected_power_variation(t: f64, n: usize, p: i32) -> f64 {
    let moment = match p {
        1 => (2.0 / PI).sqrt(),
        2 => 1.0,
        3 => 2.0 * (2.0 / PI).sqrt(),
        _ => f64::NAN,
    };
    n as f64 * (t / n as f64).powf(f64::from(p) / 2.0) * moment
}

/// Směrodatná odchylka součtu (ΔW)² pro n přírůstků na intervalu délky t: t·√(2/n).
/// Každý čtverec má rozptyl 2·(Δt)², protože E[Z⁴] = 3.
pub fn quadratic_variation_sd(t: f64, n: usize) -> f64 {
    t * (2.0 / n as f64).sqrt()
}

/// Průměrná chyba Eulerovy–Maruyamovy metody v čase t_end pro počty kroků 1, 2, 4, …, 2^max_level.
/// Pro každou z `paths` cest Brownova pohybu (spočítaných s 2^max_level kroky) se metoda
/// pustí s hrubšími kroky po téže cestě a porovná s přesným řešením. Vrací také průměrnou
/// chybu chybného „řešení“ bez Itôovy opravy.
pub fn strong_errors(
    gbm: &Gbm,
    t_end: f64,
    max_level: u32,
    paths: usize,
    seed: u64,
) -> StrongErrors {
    let fine = 1usize << max_level;
    let mut rng = Rng::new(seed);
    let mut sums = vec![0.0; max_level as usize + 1];
    let mut naive_sum = 0.0;
    for _ in 0..paths {
        let path = brownian::brownian_path(fine, t_end, &mut rng);
        let w_end = path[fine];
        let exact = gbm.exact(t_end, w_end);
        naive_sum += (gbm.naive(t_end, w_end) - exact).abs();
        for (level, sum) in sums.iter_mut().enumerate() {
            let steps = 1usize << level;
            let coarse = coarsen(&path, fine / steps);
            let em = gbm.euler_maruyama(t_end / steps as f64, &coarse);
            *sum += (em[steps] - exact).abs();
        }
    }
    StrongErrors {
        errors: sums
            .into_iter()
            .enumerate()
            .map(|(level, sum)| (1usize << level, sum / paths as f64))
            .collect(),
        naive: naive_sum / paths as f64,
    }
}

/// Výsledek [`strong_errors`].
#[derive(Clone, Debug)]
pub struct StrongErrors {
    /// Dvojice (počet kroků, průměrná chyba v koncovém čase).
    pub errors: Vec<(usize, f64)>,
    /// Průměrná chyba „řešení“ S₀·exp(μt + σW), které zapomnělo na −σ²/2.
    pub naive: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    const STOCK: Gbm = Gbm {
        s0: 100.0,
        mu: 0.08,
        sigma: 0.20,
    };

    // Přesné řešení splňuje rovnici: Eulerova–Maruyamova metoda se k němu s jemnějším
    // krokem blíží a chyba klesá zhruba jako √Δt (řád ½).
    #[test]
    fn euler_maruyama_converges_to_exact() {
        let gbm = Gbm {
            sigma: 0.5,
            ..STOCK
        };
        let result = strong_errors(&gbm, 1.0, 12, 300, 2);
        let e = &result.errors;
        assert!(e[12].1 < e[4].1 / 8.0);
        // Řád ½: 64krát jemnější krok, chyba asi 8krát menší.
        let order = (e[4].1 / e[10].1).log2() / 6.0;
        assert!(close(order, 0.5, 0.1), "{order}");
        // Chybné „řešení“ se nezlepšuje.
        assert!(result.naive > 10.0 * e[12].1);
    }

    #[test]
    fn generic_euler_maruyama_without_noise_is_euler() {
        // Bez náhody (cesta W = 0) je to obyčejná Eulerova metoda pro dy/dt = y.
        let w = vec![0.0; 11];
        let y = euler_maruyama(1.0, |y| y, |_| 0.0, 0.1, &w);
        assert!(close(y[10], 1.1f64.powi(10), 1e-12));
    }

    // Rozdělení S(T): simulace odpovídá vzorcům pro střední hodnotu, medián a hustotu.
    #[test]
    fn gbm_distribution_matches_formulas() {
        let gbm = Gbm {
            sigma: 0.3,
            ..STOCK
        };
        let ends = gbm.simulate(20_000, 20, 2.0, 4, 0).finals;
        assert!(close(stats::mean(&ends), gbm.mean(2.0), 1.0));
        assert!(close(stats::variance(&ends).sqrt(), gbm.std_dev(2.0), 1.5));
        let below = ends.iter().filter(|&&s| s < gbm.median(2.0)).count() as f64 / 20_000.0;
        assert!(close(below, 0.5, 0.01));
        assert!(close(
            gbm.probability_below(2.0, gbm.median(2.0)),
            0.5,
            1e-9
        ));
        // Hustota má plochu 1.
        let area = stats::simpson(|s| gbm.density(2.0, s), 1e-6, 2000.0, 200_000);
        assert!(close(area, 1.0, 1e-6));
    }

    // Itôovo lemma pro W²: W(t)² = 2·Σ W·ΔW + Σ (ΔW)² platí přesně (součet se vyruší),
    // a Σ (ΔW)² se blíží t.
    #[test]
    fn w_squared_identity() {
        let path = brownian::brownian_path(100_000, 1.0, &mut Rng::new(9));
        let ito_sum: f64 = path.windows(2).map(|w| w[0] * (w[1] - w[0])).sum();
        let qv = power_variation(&path, 2);
        assert!(close(path[100_000].powi(2), 2.0 * ito_sum + qv, 1e-9));
        assert!(close(qv, 1.0, 0.02));
    }

    // Součty |ΔW|, (ΔW)² a |ΔW|³ odpovídají teorii.
    #[test]
    fn power_variations_match_theory() {
        let mut rng = Rng::new(11);
        let n = 4096;
        let mut sums = [0.0; 3];
        let repetitions = 200;
        for _ in 0..repetitions {
            let path = brownian::brownian_path(n, 2.0, &mut rng);
            for (p, sum) in sums.iter_mut().enumerate() {
                *sum += power_variation(&path, p as i32 + 1) / repetitions as f64;
            }
        }
        for (p, sum) in sums.into_iter().enumerate() {
            let theory = expected_power_variation(2.0, n, p as i32 + 1);
            assert!(close(sum, theory, 0.01 * theory), "p = {}", p + 1);
        }
        assert!(close(quadratic_variation_sd(1.0, 2), 1.0, 1e-12));
    }

    // Čísla z textu lekce 12.
    #[test]
    fn guide_numbers() {
        // Taylor e^x v nule s krokem 0,1: 1,10517 proti 1 + 0,1 + 0,005.
        assert!(close(0.1f64.exp(), 1.10517, 5e-6));
        // Akcie μ = 8 %, σ = 20 %, S₀ = 100.
        assert!(close(STOCK.log_drift(), 0.06, 1e-12));
        assert!(close(STOCK.median(1.0), 106.18, 5e-3));
        assert!(close(STOCK.mean(1.0), 108.33, 5e-3));
        assert!(close(STOCK.probability_below(1.0, 100.0), 0.3821, 5e-5));
        assert!(close(STOCK.median(25.0), 448.17, 5e-3));
        assert!(close(STOCK.mean(25.0), 738.91, 5e-3));
        assert!(close(STOCK.probability_below(25.0, 100.0), 0.0668, 5e-5));
        // Volatilní akcie σ = 50 % za 10 let.
        let wild = Gbm {
            sigma: 0.5,
            ..STOCK
        };
        assert!(close(wild.log_drift(), -0.045, 1e-12));
        assert!(close(wild.median(10.0), 63.76, 5e-3));
        assert!(close(wild.mean(10.0), 222.55, 5e-3));
        assert!(close(wild.probability_below(10.0, 100.0), 0.6120, 5e-5));
        // Nahoru a dolů o 10 %: 0,99. O 50 %: 0,75.
        assert!(close(1.1 * 0.9, 0.99, 1e-12) && close(1.5 * 0.5, 0.75, 1e-12));
        // 95% pás za rok: 2,5 % a 97,5 % cest.
        assert!(close(STOCK.quantile(1.0, -1.96), 71.75, 5e-3));
        assert!(close(STOCK.quantile(1.0, 1.96), 157.15, 5e-3));
        // Směrodatná odchylka ceny za rok.
        assert!(close(STOCK.std_dev(1.0), 21.88, 5e-3));
    }
    // Čísla z textu lekce 12, která ukazuje program (semínko 1, 10 000 cest po 250 krocích).
    #[test]
    fn program_numbers_match_guide() {
        let summary = |sigma: f64, t: f64| {
            let gbm = Gbm { sigma, ..STOCK };
            let finals = gbm.simulate(10_000, 250, t, 1, 30).finals;
            let mut sorted = finals.clone();
            sorted.sort_by(f64::total_cmp);
            let below = finals.iter().filter(|&&s| s < 100.0).count() as f64 / 10_000.0;
            (stats::mean(&finals), sorted[5000], below)
        };
        let (mean, median, below) = summary(0.2, 1.0);
        assert!(close(mean, 108.53, 5e-3) && close(median, 106.13, 5e-3));
        assert!(close(below, 0.385, 5e-4));
        let (mean, median, below) = summary(0.2, 25.0);
        assert!(close(mean, 757.17, 5e-3) && close(median, 447.13, 5e-3));
        assert!(close(below, 0.068, 5e-4));
        let (mean, median, below) = summary(0.5, 10.0);
        assert!(close(mean, 237.34, 5e-3) && close(median, 63.53, 5e-3));
        assert!(close(below, 0.608, 5e-4));
        // Součet (ΔW)² na [0, 1] pro jednu cestu se 2¹⁶ kroky a hrubší kroky po ní.
        let path = brownian::brownian_path(1 << 16, 1.0, &mut Rng::new(1));
        let sums = |n: usize| {
            let coarse = coarsen(&path, (1 << 16) / n);
            [1, 2, 3].map(|p| power_variation(&coarse, p))
        };
        let [abs, qv, cube] = sums(4);
        assert!(close(qv, 1.397, 5e-4) && close(abs, 2.121, 5e-4) && close(cube, 1.004, 5e-4));
        let [abs, qv, cube] = sums(4096);
        assert!(close(qv, 1.021, 5e-4) && close(abs, 51.64, 5e-3) && close(cube, 0.0256, 5e-5));
        assert!(close(quadratic_variation_sd(1.0, 4), 0.71, 5e-3));
        assert!(close(quadratic_variation_sd(1.0, 4096), 0.022, 5e-4));
        assert!(close(expected_power_variation(1.0, 4096, 1), 51.06, 5e-3));
        assert!(close(expected_power_variation(1.0, 4096, 3), 0.0249, 5e-5));
        // Euler–Maruyama: σ = 50 %, cesta se 4096 kroky do času 1.
        let gbm = Gbm {
            sigma: 0.5,
            ..STOCK
        };
        let w = brownian::brownian_path(4096, 1.0, &mut Rng::new(1));
        assert!(close(gbm.exact(1.0, w[4096]), 71.41, 5e-3));
        assert!(close(gbm.naive(1.0, w[4096]), 80.92, 5e-3));
        let em = |n: usize| gbm.euler_maruyama(1.0 / n as f64, &coarsen(&w, 4096 / n))[n];
        assert!(close(em(8), 75.54, 5e-3) && close(em(512), 71.64, 5e-3));
        let errors = strong_errors(&gbm, 1.0, 12, 1000, 1);
        assert!(close(errors.errors[3].1, 5.11, 5e-3));
        assert!(close(errors.errors[6].1, 1.97, 5e-3));
        assert!(close(errors.errors[9].1, 0.673, 5e-4));
        assert!(close(errors.naive, 14.33, 5e-3));
    }
    // Kontrolní otázky a cvičení lekce 12.
    #[test]
    fn exercises_match_guide() {
        // Taylor e^x: chyba tečny 0,0052, rozvoje do 2. řádu 0,00017.
        let e = 0.1f64.exp();
        assert!(close(e - 1.1, 0.0052, 5e-5) && close(e - 1.105, 0.00017, 5e-6));
        // Odmocnina ze 4,1.
        let truth = 4.1f64.sqrt();
        let first = 2.0 + 0.25 * 0.1;
        let second = first - 0.5 / 32.0 * 0.01;
        assert!(close(truth, 2.0248457, 5e-8));
        assert!(close(second, 2.02484375, 1e-12));
        assert!(close(first - truth, 0.000154, 5e-7) && close(truth - second, 0.0000019, 5e-8));
        assert!(close((first - truth) / (truth - second), 80.0, 2.0));
        // Průměr exponenciály: E[e^W(t)] = e^(t/2).
        let mut rng = Rng::new(3);
        let values: Vec<f64> = (0..200_000)
            .map(|_| (2f64.sqrt() * rng.standard_normal()).exp())
            .collect();
        assert!(close(stats::mean(&values), 1f64.exp(), 0.03));
        // Nahoru a dolů o 10 %: 0,99^50 ≈ 0,605 proti e^(−0,5) ≈ 0,607.
        assert!(close(0.99f64.powi(50), 0.605, 5e-4) && close((-0.5f64).exp(), 0.607, 5e-4));
        // Medián tempem 10 − 4,5 = 5,5 %; medián klesá od σ = 40 %.
        assert!(close(0.10 - 0.5 * 0.3 * 0.3, 0.055, 1e-12));
        let flat = Gbm {
            sigma: 0.4,
            ..STOCK
        };
        assert!(close(flat.log_drift(), 0.0, 1e-12));
        // Odmocnina z ceny: drift μ/2 − σ²/8 a volatilita σ/2 dají exponent μ/2 − σ²/4.
        let (mu, sigma) = (STOCK.mu, STOCK.sigma);
        let root = Gbm {
            s0: 10.0,
            mu: mu / 2.0 - sigma * sigma / 8.0,
            sigma: sigma / 2.0,
        };
        assert!(close(
            root.log_drift(),
            mu / 2.0 - sigma * sigma / 4.0,
            1e-15
        ));
        assert!(close(
            root.exact(2.0, 0.7),
            STOCK.exact(2.0, 0.7).sqrt(),
            1e-12
        ));
        // Euler–Maruyama ručně: dva kroky s Δt = 0,25, Z = 1 a −0,5.
        let w = [0.0, 0.5, 0.25];
        let em = STOCK.euler_maruyama(0.25, &w);
        assert!(close(em[1], 112.0, 1e-9) && close(em[2], 108.64, 1e-9));
        assert!(close(STOCK.exact(0.5, 0.25), 108.33, 5e-3));
        assert!(close(STOCK.naive(0.5, 0.25), 109.42, 5e-3));
        assert!(close(em[2] - STOCK.exact(0.5, 0.25), 0.31, 5e-3));
        assert!(close(power_variation(&w, 2), 0.3125, 1e-12));
        // Řád ½: dvakrát víc kroků zmenší chybu √2-krát, tedy o 29 %; 64krát víc kroků 7,6krát.
        assert!(close(1.0 - 0.5f64.sqrt(), 0.29, 5e-3));
        assert!(close(5.111 / 0.673, 7.6, 0.05));
        // Čtvrtá mocnina: součet n mincí má E[S⁴] = 3n² − 2n (pro n = 4 je to 40), takže
        // E[(S/√n)⁴] = 3 − 2/n → 3; normální čísla z generátoru mají E[Z⁴] ≈ 3.
        for n in [4, 10, 100] {
            let fourth: f64 = stats::exact_sum_distribution(stats::Experiment::Coin, n)
                .unwrap()
                .iter()
                .map(|&(s, p)| (s as f64).powi(4) * p)
                .sum();
            let n = n as f64;
            assert!(close(fourth, 3.0 * n * n - 2.0 * n, 1e-6));
        }
        let mut rng = Rng::new(4);
        let fourth: Vec<f64> = (0..200_000)
            .map(|_| rng.standard_normal().powi(4))
            .collect();
        assert!(close(stats::mean(&fourth), 3.0, 0.05));
    }

    #[test]
    fn density_without_noise_is_zero() {
        let gbm = Gbm {
            s0: 100.0,
            mu: 0.08,
            sigma: 0.0,
        };
        assert_eq!(gbm.density(1.0, gbm.median(1.0)), 0.0);
    }
}
