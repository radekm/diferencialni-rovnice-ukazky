//! Náhodná procházka a Brownův pohyb (lekce 11).
//!
//! Náhodná procházka dělá kroky ±Δx po čase Δt podle hodu mincí. Když se zjemňuje krok
//! s Δx = √Δt, blíží se Brownovu pohybu W(t): přírůstek za čas s má normální rozdělení
//! se střední hodnotou 0 a rozptylem s.

use super::rng::Rng;
use super::stats;

/// Náhodné procházky s kroky ±1: pro každého chodce polohy po 0, 1, …, `steps` krocích.
pub fn random_walks(walkers: usize, steps: usize, seed: u64) -> Vec<Vec<f64>> {
    let mut rng = Rng::new(seed);
    (0..walkers)
        .map(|_| {
            let mut x = 0.0;
            let mut path = Vec::with_capacity(steps + 1);
            path.push(0.0);
            for _ in 0..steps {
                x += f64::from(rng.coin());
                path.push(x);
            }
            path
        })
        .collect()
}

/// Jak velký krok Δx udělat při zjemňování časového kroku Δt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scaling {
    /// Δx = √Δt: správná volba, vede k Brownovu pohybu.
    SquareRoot,
    /// Δx = Δt: jako u hladkého pohybu; náhoda se vytratí.
    Linear,
    /// Δx = ⁴√Δt: příliš velké kroky; rozptyl roste nade všechny meze.
    FourthRoot,
}

impl Scaling {
    pub const ALL: [Self; 3] = [Self::SquareRoot, Self::Linear, Self::FourthRoot];

    pub fn label(self) -> &'static str {
        match self {
            Self::SquareRoot => "Δx = √Δt",
            Self::Linear => "Δx = Δt",
            Self::FourthRoot => "Δx = ⁴√Δt",
        }
    }

    /// Délka kroku Δx pro časový krok Δt.
    pub fn step(self, dt: f64) -> f64 {
        match self {
            Self::SquareRoot => dt.sqrt(),
            Self::Linear => dt,
            Self::FourthRoot => dt.sqrt().sqrt(),
        }
    }

    /// Rozptyl polohy v čase `t` po n = t/Δt krocích: n·Δx².
    pub fn variance_at(self, t: f64, steps: usize) -> f64 {
        let dt = t / steps as f64;
        steps as f64 * self.step(dt).powi(2)
    }
}

/// Procházky s `steps` kroky na intervalu [0, t] a délkou kroku podle `scaling`.
pub fn scaled_walks(
    walkers: usize,
    steps: usize,
    t: f64,
    scaling: Scaling,
    seed: u64,
) -> Vec<Vec<f64>> {
    let dx = scaling.step(t / steps as f64);
    random_walks(walkers, steps, seed)
        .into_iter()
        .map(|path| path.into_iter().map(|x| x * dx).collect())
        .collect()
}

/// Jedna cesta Brownova pohybu na [0, t] v `steps` + 1 bodech: W(0) = 0 a přírůstky √Δt·Z.
pub fn brownian_path(steps: usize, t: f64, rng: &mut Rng) -> Vec<f64> {
    let sd = (t / steps as f64).sqrt();
    let mut w = 0.0;
    let mut path = Vec::with_capacity(steps + 1);
    path.push(0.0);
    for _ in 0..steps {
        w += sd * rng.standard_normal();
        path.push(w);
    }
    path
}

/// Cesty X(t) = μ·t + σ·W(t) na [0, t_end] (Brownův pohyb s driftem).
pub fn drift_paths(
    paths: usize,
    steps: usize,
    t_end: f64,
    mu: f64,
    sigma: f64,
    seed: u64,
) -> Vec<Vec<f64>> {
    let mut rng = Rng::new(seed);
    let dt = t_end / steps as f64;
    (0..paths)
        .map(|_| {
            brownian_path(steps, t_end, &mut rng)
                .into_iter()
                .enumerate()
                .map(|(i, w)| mu * dt * i as f64 + sigma * w)
                .collect()
        })
        .collect()
}

/// Hustota polohy Brownova pohybu v čase t: normální se střední hodnotou 0 a rozptylem t.
/// Je to zároveň řešení rovnice ∂p/∂t = ½·∂²p/∂x² vycházející z jednoho bodu.
pub fn heat_kernel(x: f64, t: f64) -> f64 {
    stats::normal_pdf(x, 0.0, t.sqrt())
}

/// Součet čtverců přírůstků cesty (kvadratická variace). U Brownova pohybu na [0, t] je blízko t.
pub fn quadratic_variation(path: &[f64]) -> f64 {
    path.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::pde;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    fn finals(paths: &[Vec<f64>]) -> Vec<f64> {
        paths.iter().map(|p| *p.last().unwrap()).collect()
    }

    // Čísla z textu lekce 11: procházka po 100 krocích.
    #[test]
    fn walk_spread_matches_guide() {
        let walks = random_walks(2000, 100, 1);
        let ends = finals(&walks);
        assert!(close(stats::mean(&ends), 0.0, 0.5));
        assert!(close(stats::variance(&ends), 100.0, 6.0));
        // Návrat do nuly po 100 krocích: 7,96 %.
        let p0 = stats::exact_sum_distribution(stats::Experiment::Coin, 100)
            .unwrap()
            .into_iter()
            .find(|&(s, _)| s == 0)
            .unwrap()
            .1;
        assert!(close(p0, 0.0796, 5e-5));
    }

    // Rozdělení polohy procházky se vyvíjí přesně podle explicitního schématu z lekce 9 s r = 1/2.
    #[test]
    fn walk_distribution_is_heat_scheme() {
        let n = 20;
        let mut u = vec![0.0; 2 * n + 3];
        u[n + 1] = 1.0;
        for _ in 0..n {
            pde::explicit_step(
                &mut u,
                0.5,
                pde::Boundary::Fixed {
                    left: 0.0,
                    right: 0.0,
                },
            );
        }
        let exact = stats::exact_sum_distribution(stats::Experiment::Coin, n).unwrap();
        for (s, p) in exact {
            let index = (n as i64 + 1 + s) as usize;
            assert!(close(u[index], p, 1e-15));
        }
    }

    // Čísla z textu lekce 11: zjemňování kroku.
    #[test]
    fn scaling_matches_guide() {
        assert!(close(
            Scaling::SquareRoot.variance_at(1.0, 1000),
            1.0,
            1e-12
        ));
        assert!(close(Scaling::Linear.variance_at(1.0, 1000), 0.001, 1e-15));
        assert!(close(
            Scaling::FourthRoot.variance_at(1.0, 1000),
            31.62,
            5e-3
        ));
        // Simulace s 2000 chodci tomu odpovídá.
        for scaling in Scaling::ALL {
            let ends = finals(&scaled_walks(2000, 1000, 1.0, scaling, 3));
            let theory = scaling.variance_at(1.0, 1000);
            assert!(
                close(stats::variance(&ends), theory, 0.08 * theory),
                "{scaling:?}"
            );
        }
        // Přírůstek za dt = 0,0001 je typicky √dt = 0,01, stokrát víc než dt.
        assert!(close(0.0001f64.sqrt() / 0.0001, 100.0, 1e-9));
    }

    // Brownův pohyb: přírůstky mají rozptyl úměrný času, kvadratická variace je blízko t.
    #[test]
    fn brownian_path_properties() {
        let mut rng = Rng::new(5);
        let ends: Vec<f64> = (0..20_000)
            .map(|_| *brownian_path(50, 2.0, &mut rng).last().unwrap())
            .collect();
        assert!(close(stats::variance(&ends), 2.0, 0.06));
        let path = brownian_path(100_000, 1.0, &mut rng);
        assert!(close(quadratic_variation(&path), 1.0, 0.02));
    }

    // Čísla z textu lekce 11: drift a šum (μ = 8 % a σ = 20 % za rok).
    #[test]
    fn drift_numbers_match_guide() {
        let (mu, sigma) = (8.0, 20.0);
        let day = 1.0 / 250.0;
        assert!(close(mu * day, 0.032, 1e-12));
        assert!(close(sigma * f64::sqrt(day), 1.265, 5e-4));
        assert!(close((sigma / mu).powi(2), 6.25, 1e-12));
        let loss = |t: f64| stats::standard_normal_cdf(-mu * t / (sigma * t.sqrt()));
        assert!(close(loss(1.0), 0.3446, 5e-5));
        assert!(close(loss(25.0), 0.02275, 5e-6));
        assert!(close(loss(day), 0.4899, 5e-5));
        // Simulace odpovídá teorii.
        let ends = finals(&drift_paths(4000, 100, 1.0, mu, sigma, 1));
        assert!(close(stats::mean(&ends), 8.0, 1.0));
        assert!(close(stats::variance(&ends).sqrt(), 20.0, 0.8));
    }

    // Hustota e^(−x²/2t)/√(2πt) řeší ∂p/∂t = ½·∂²p/∂x²; v lekci 9 je šíře √(2Dt).
    #[test]
    fn heat_kernel_solves_heat_equation() {
        let (x, t, h) = (0.7, 1.3, 1e-4);
        let p_t = (heat_kernel(x, t + h) - heat_kernel(x, t - h)) / (2.0 * h);
        let p_xx =
            (heat_kernel(x + h, t) - 2.0 * heat_kernel(x, t) + heat_kernel(x - h, t)) / (h * h);
        assert!(close(p_t, 0.5 * p_xx, 1e-6));
        // Lekce 9 (D = 1 cm²/s): šíře √(2Dt) po 1 s a po 100 s.
        assert!(close(2f64.sqrt(), 1.414, 5e-4));
        assert!(close(200f64.sqrt(), 14.14, 5e-3));
    }

    // Čísla z textu lekce 11, která ukazuje program (semínko 1).
    #[test]
    fn program_numbers_match_guide() {
        // 2000 procházek po 100 krocích.
        let ends = finals(&random_walks(2000, 100, 1));
        assert!(close(stats::mean(&ends), -0.054, 5e-4));
        assert!(close(stats::variance(&ends), 103.1, 0.05));
        let zero = ends.iter().filter(|&&x| x == 0.0).count() as f64 / ends.len() as f64;
        assert!(close(zero, 0.072, 5e-5));
        // Zjemňování: 1000 chodců, 1000 kroků do času 1.
        let var = |scaling| stats::variance(&finals(&scaled_walks(1000, 1000, 1.0, scaling, 1)));
        assert!(close(var(Scaling::SquareRoot), 0.9872, 5e-5));
        assert!(close(var(Scaling::Linear), 0.0009872, 5e-8));
        assert!(close(var(Scaling::FourthRoot), 31.22, 5e-3));
        // Mikroskop: cesta s 2¹⁸ kroky, okno kolem t = 0,5 při zvětšení 256×.
        let steps = 1usize << 18;
        let path = brownian_path(steps, 1.0, &mut Rng::new(1));
        assert!(close(quadratic_variation(&path), 1.0, 0.005));
        let dt = 1.0 / steps as f64;
        let half = 0.5 / 256.0;
        let first = ((0.5 - half) / dt).floor() as usize;
        let last = ((0.5 + half) / dt).ceil() as usize;
        let window = &path[first..=last];
        let (lo, hi) = window
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &w| {
                (a.min(w), b.max(w))
            });
        assert!(close(hi - lo, 0.0888, 5e-5));
        assert!(close(quadratic_variation(window), 0.00347, 5e-6));
        assert!(close(2.0 * half, 0.003906, 5e-7) && close((2.0 * half).sqrt(), 0.0625, 1e-12));
    }

    // Kontrolní otázky a cvičení lekce 11.
    #[test]
    fn exercises_match_guide() {
        // Týden: drift 8/52 ≈ 0,15 %, šum 20/√52 ≈ 2,8 %.
        assert!(close(8.0 / 52.0, 0.154, 5e-4) && close(20.0 / 52f64.sqrt(), 2.77, 5e-3));
        // Čtyři kroky: rozptyl 4, návrat do nuly 6/16.
        let four = stats::exact_sum_distribution(stats::Experiment::Coin, 4).unwrap();
        let v: f64 = four.iter().map(|&(s, p)| (s * s) as f64 * p).sum();
        assert!(close(v, 4.0, 1e-12));
        assert!(close(four[2].1, 6.0 / 16.0, 1e-15));
        // √dt proti dt: den 15,8, minuta 312.
        assert!(close(250f64.sqrt(), 15.8, 0.05) && close(97_500f64.sqrt(), 312.0, 0.5));
        // Cukr: 1/(2D) ≈ 96 000 s ≈ 27 h; na 2 cm čtyřikrát déle, asi 4,5 dne.
        let t = 1.0 / (2.0 * 5.2e-6);
        assert!(close(t, 96_154.0, 1.0) && close(t / 3600.0, 26.7, 0.05));
        assert!(close(4.0 * t / 86_400.0, 4.45, 0.01));
        // Jak dlouho držet akcii: √T ≥ 1,645·20/8, T ≥ 16,9 roku; tam je ztráta 5 %.
        let horizon = (1.645f64 * 20.0 / 8.0).powi(2);
        assert!(close(horizon, 16.9, 0.05));
        let loss = stats::standard_normal_cdf(-8.0 * 16.9f64.sqrt() / 20.0);
        assert!(close(loss, 0.050, 5e-4));
        assert!(close(stats::standard_normal_cdf(-1.645), 0.05, 5e-5));
        // Volatilita 40 %: drift se vyrovná šumu za 25 let. Po 1000 krocích dav asi ±32.
        assert!(close((40.0f64 / 8.0).powi(2), 25.0, 1e-12));
        assert!(close(1000f64.sqrt(), 31.6, 0.05));
    }
}
