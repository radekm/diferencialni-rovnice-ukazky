//! Pravděpodobnost a statistika (lekce 10): průměr, rozptyl, histogram, normální rozdělení,
//! součty nezávislých náhodných pokusů a běžící průměr.

use std::f64::consts::PI;

use super::rng::Rng;

/// Aritmetický průměr.
pub fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// Rozptyl: průměr čtverců odchylek od průměru (dělíme počtem hodnot n).
pub fn variance(values: &[f64]) -> f64 {
    let m = mean(values);
    values.iter().map(|v| (v - m).powi(2)).sum::<f64>() / values.len() as f64
}

/// Hustota normálního rozdělení se střední hodnotou `mu` a směrodatnou odchylkou `sigma`.
pub fn normal_pdf(x: f64, mu: f64, sigma: f64) -> f64 {
    let z = (x - mu) / sigma;
    (-0.5 * z * z).exp() / (sigma * (2.0 * PI).sqrt())
}

/// Integrál funkce f od a do b Simpsonovým pravidlem se sudým počtem úseků `steps`.
pub fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64, steps: usize) -> f64 {
    let steps = steps.max(2) + steps % 2;
    let h = (b - a) / steps as f64;
    let inner: f64 = (1..steps)
        .map(|i| {
            let weight = if i % 2 == 1 { 4.0 } else { 2.0 };
            weight * f(a + h * i as f64)
        })
        .sum();
    (f(a) + inner + f(b)) * h / 3.0
}

/// Distribuční funkce standardního normálního rozdělení Φ(z) = P(Z ≤ z): plocha pod
/// zvonovou křivkou nalevo od z. Vzorec neexistuje, sčítáme ji numericky (Simpson od 0 do z).
pub fn standard_normal_cdf(z: f64) -> f64 {
    if !z.is_finite() {
        return if z > 0.0 { 1.0 } else { 0.0 };
    }
    // Dál než 40 směrodatných odchylek je plocha menší, než počítač rozliší.
    let z = z.clamp(-40.0, 40.0);
    let steps = ((z.abs() * 200.0).ceil() as usize).max(2);
    0.5 + simpson(|x| normal_pdf(x, 0.0, 1.0), 0.0, z, steps)
}

/// Pravděpodobnost, že normálně rozdělená veličina padne mezi a a b.
pub fn normal_probability(a: f64, b: f64, mu: f64, sigma: f64) -> f64 {
    standard_normal_cdf((b - mu) / sigma) - standard_normal_cdf((a - mu) / sigma)
}

/// Histogram: počty hodnot v přihrádkách stejné šířky.
#[derive(Clone, Debug)]
pub struct Histogram {
    /// Levý okraj první přihrádky.
    pub start: f64,
    /// Šířka přihrádky.
    pub width: f64,
    pub counts: Vec<usize>,
    /// Počet všech hodnot (i těch mimo přihrádky).
    pub total: usize,
}

impl Histogram {
    /// Roztřídí hodnoty do `bins` přihrádek šířky `width` počínaje `start`.
    pub fn new(values: &[f64], start: f64, width: f64, bins: usize) -> Self {
        let mut counts = vec![0; bins];
        for &v in values {
            let index = ((v - start) / width).floor();
            if index >= 0.0 && (index as usize) < bins {
                counts[index as usize] += 1;
            }
        }
        Self {
            start,
            width,
            counts,
            total: values.len(),
        }
    }

    /// Výška sloupce jako hustota: podíl hodnot v přihrádce dělený šířkou přihrádky.
    /// Plocha všech sloupců je pak 1, stejně jako plocha pod hustotou.
    pub fn density(&self, bin: usize) -> f64 {
        self.counts[bin] as f64 / (self.total as f64 * self.width)
    }

    /// Střed přihrádky.
    pub fn center(&self, bin: usize) -> f64 {
        self.start + self.width * (bin as f64 + 0.5)
    }
}

/// Jednoduchý náhodný pokus, jehož výsledky sčítáme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Experiment {
    /// Mince: +1 nebo −1 se stejnou pravděpodobností.
    Coin,
    /// Kostka: 1 až 6.
    Die,
    /// Rovnoměrné číslo z intervalu [0, 1).
    Uniform,
    /// Normálně rozdělené číslo se střední hodnotou 0 a rozptylem 1 (Box–Muller).
    Normal,
}

impl Experiment {
    pub const ALL: [Self; 4] = [Self::Coin, Self::Die, Self::Uniform, Self::Normal];

    pub fn label(self) -> &'static str {
        match self {
            Self::Coin => "mince (+1 / −1)",
            Self::Die => "kostka (1 až 6)",
            Self::Uniform => "náhodné číslo z [0, 1)",
            Self::Normal => "normální číslo (Box–Muller)",
        }
    }

    /// Jeden pokus.
    pub fn sample(self, rng: &mut Rng) -> f64 {
        match self {
            Self::Coin => f64::from(rng.coin()),
            Self::Die => f64::from(rng.die()),
            Self::Uniform => rng.uniform(),
            Self::Normal => rng.standard_normal(),
        }
    }

    /// Střední hodnota jednoho pokusu.
    pub fn mean(self) -> f64 {
        match self {
            Self::Coin => 0.0,
            Self::Die => 3.5,
            Self::Uniform => 0.5,
            Self::Normal => 0.0,
        }
    }

    /// Rozptyl jednoho pokusu.
    pub fn variance(self) -> f64 {
        match self {
            Self::Coin => 1.0,
            Self::Die => 35.0 / 12.0,
            Self::Uniform => 1.0 / 12.0,
            Self::Normal => 1.0,
        }
    }

    /// Možné výsledky jednoho pokusu a jejich pravděpodobnosti (jen u pokusů s konečně
    /// mnoha výsledky).
    pub fn outcomes(self) -> Option<Vec<(i64, f64)>> {
        match self {
            Self::Coin => Some(vec![(-1, 0.5), (1, 0.5)]),
            Self::Die => Some((1..=6).map(|k| (k, 1.0 / 6.0)).collect()),
            Self::Uniform | Self::Normal => None,
        }
    }

    /// Vzdálenost sousedních možných součtů (mince 2, kostka 1); u spojitých pokusů nic.
    pub fn lattice_step(self) -> Option<f64> {
        match self {
            Self::Coin => Some(2.0),
            Self::Die => Some(1.0),
            Self::Uniform | Self::Normal => None,
        }
    }
}

/// Přesné rozdělení součtu `n` nezávislých pokusů: možné součty a jejich pravděpodobnosti.
/// Počítá se postupně: rozdělení součtu k + 1 pokusů vznikne z rozdělení součtu k pokusů
/// tak, že ke každému součtu přičteme každý možný výsledek dalšího pokusu.
pub fn exact_sum_distribution(experiment: Experiment, n: usize) -> Option<Vec<(i64, f64)>> {
    let outcomes = experiment.outcomes()?;
    let mut distribution: Vec<(i64, f64)> = vec![(0, 1.0)];
    for _ in 0..n {
        let mut next: std::collections::BTreeMap<i64, f64> = std::collections::BTreeMap::new();
        for &(sum, p) in &distribution {
            for &(value, q) in &outcomes {
                *next.entry(sum + value).or_insert(0.0) += p * q;
            }
        }
        distribution = next.into_iter().collect();
    }
    Some(distribution)
}

/// `repetitions` krát sečte `n` nezávislých pokusů a vrátí všechny součty.
pub fn simulate_sums(experiment: Experiment, n: usize, repetitions: usize, seed: u64) -> Vec<f64> {
    let mut rng = Rng::new(seed);
    (0..repetitions)
        .map(|_| (0..n).map(|_| experiment.sample(&mut rng)).sum())
        .collect()
}

/// Běžící průměr hodů kostkou: k-tá hodnota je průměr prvních k + 1 hodů.
pub fn running_die_means(throws: usize, seed: u64) -> Vec<f64> {
    let mut rng = Rng::new(seed);
    let mut sum = 0.0;
    (1..=throws)
        .map(|k| {
            sum += f64::from(rng.die());
            sum / k as f64
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn mean_and_variance_of_small_data() {
        let data = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
        assert!(close(mean(&data), 5.0, 1e-15));
        assert!(close(variance(&data), 4.0, 1e-15));
    }

    // Čísla z textu lekce 10: kostka, mince, rovnoměrné číslo.
    #[test]
    fn single_experiments_match_guide() {
        // Kostka: střední hodnota 3,5, rozptyl 35/12 ≈ 2,917, odchylka ≈ 1,708.
        let die = Experiment::Die.outcomes().unwrap();
        let m: f64 = die.iter().map(|&(k, p)| k as f64 * p).sum();
        let v: f64 = die.iter().map(|&(k, p)| (k as f64 - m).powi(2) * p).sum();
        let squares: f64 = die.iter().map(|&(k, p)| (k * k) as f64 * p).sum();
        assert!(close(m, 3.5, 1e-12));
        assert!(close(v, Experiment::Die.variance(), 1e-12));
        assert!(close(v, 2.917, 5e-4) && close(v.sqrt(), 1.708, 5e-4));
        assert!(close(squares, 91.0 / 6.0, 1e-12) && close(squares, 15.17, 5e-3));
        // Rovnoměrné číslo: rozptyl 1/12 ≈ 0,0833, odchylka ≈ 0,2887 (integrálem).
        let var_uniform = simpson(|x| (x - 0.5).powi(2), 0.0, 1.0, 10);
        assert!(close(var_uniform, 1.0 / 12.0, 1e-15));
        assert!(close(var_uniform.sqrt(), 0.2887, 5e-5));
    }

    // Čísla z textu lekce 10: součty kostek a mincí.
    #[test]
    fn sums_match_guide() {
        // Dvě kostky: součet 7 s pravděpodobností 6/36.
        let two = exact_sum_distribution(Experiment::Die, 2).unwrap();
        let p7 = two.iter().find(|&&(s, _)| s == 7).unwrap().1;
        assert!(close(p7, 1.0 / 6.0, 1e-15));
        let p2 = two.iter().find(|&&(s, _)| s == 2).unwrap().1;
        assert!(close(p2, 1.0 / 36.0, 1e-15));
        // Deset kostek: střední hodnota 35, rozptyl 29,17, odchylka 5,40.
        let ten = exact_sum_distribution(Experiment::Die, 10).unwrap();
        let m: f64 = ten.iter().map(|&(s, p)| s as f64 * p).sum();
        let v: f64 = ten.iter().map(|&(s, p)| (s as f64 - m).powi(2) * p).sum();
        assert!(close(m, 35.0, 1e-9));
        assert!(close(v, 29.17, 5e-3) && close(v.sqrt(), 5.40, 5e-3));
        // Sto mincí: rozptyl 100, odchylka 10.
        let hundred = exact_sum_distribution(Experiment::Coin, 100).unwrap();
        let v: f64 = hundred.iter().map(|&(s, p)| (s as f64).powi(2) * p).sum();
        assert!(close(v, 100.0, 1e-9));
        // Sto mincí: součet 0 (50 panen) má pravděpodobnost asi 7,96 %, normální přiblížení
        // (hustota krát vzdálenost sousedních součtů 2) dá 7,98 %.
        let p0 = hundred.iter().find(|&&(s, _)| s == 0).unwrap().1;
        assert!(close(p0, 0.0796, 5e-5));
        assert!(close(2.0 * normal_pdf(0.0, 0.0, 10.0), 0.0798, 5e-5));
        // Součet v rozmezí −10 až 10 (45 až 55 panen) přesně 72,9 %.
        let inner: f64 = hundred
            .iter()
            .filter(|&&(s, _)| s.abs() <= 10)
            .map(|&(_, p)| p)
            .sum();
        assert!(close(inner, 0.729, 5e-4));
        // Krajní součty pásu ±1σ (−10 a 10) mají každý asi 5 % (přesně 4,85 %).
        let p10 = hundred.iter().find(|&&(s, _)| s == 10).unwrap().1;
        assert!(close(p10, 0.0485, 5e-5));
        // Tři sigmy: mimo pás asi jednou za 370 pokusů; hustota ve 3σ je e^(−4,5) ≈ 1,1 % vrcholu.
        let outside = 1.0 - normal_probability(-3.0, 3.0, 0.0, 1.0);
        assert!(close(1.0 / outside, 370.0, 0.5));
        assert!(close((-4.5f64).exp(), 0.0111, 5e-5));
        // Šest kostek: všechny šestky 1/46656.
        let six = exact_sum_distribution(Experiment::Die, 6).unwrap();
        assert!(close(six.last().unwrap().1, 1.0 / 46_656.0, 1e-18));
    }

    // Čísla z textu lekce 10: plochy pod normální křivkou.
    #[test]
    fn normal_areas_match_guide() {
        assert!(close(standard_normal_cdf(0.0), 0.5, 1e-15));
        assert!(close(normal_probability(-1.0, 1.0, 0.0, 1.0), 0.6827, 5e-5));
        assert!(close(normal_probability(-2.0, 2.0, 0.0, 1.0), 0.9545, 5e-5));
        assert!(close(normal_probability(-3.0, 3.0, 0.0, 1.0), 0.9973, 5e-5));
        // Hustota má plochu 1, střední hodnotu μ a rozptyl σ² (numericky).
        let (mu, sigma) = (100.0, 15.0);
        let area = simpson(
            |x| normal_pdf(x, mu, sigma),
            mu - 12.0 * sigma,
            mu + 12.0 * sigma,
            2000,
        );
        let m = simpson(
            |x| x * normal_pdf(x, mu, sigma),
            mu - 12.0 * sigma,
            mu + 12.0 * sigma,
            2000,
        );
        let v = simpson(
            |x| (x - mu).powi(2) * normal_pdf(x, mu, sigma),
            mu - 12.0 * sigma,
            mu + 12.0 * sigma,
            2000,
        );
        assert!(close(area, 1.0, 1e-12) && close(m, mu, 1e-9) && close(v, sigma * sigma, 1e-8));
        // IQ: nad 130 asi 2,28 %, mezi 85 a 115 asi 68,27 %, nad 145 asi 0,13 %.
        assert!(close(
            normal_probability(130.0, f64::INFINITY, 100.0, 15.0),
            0.02275,
            5e-6
        ));
        assert!(close(
            normal_probability(145.0, f64::INFINITY, 100.0, 15.0),
            0.00135,
            5e-6
        ));
        // Výška vrcholu standardní hustoty 1/√(2π) ≈ 0,399.
        assert!(close(normal_pdf(0.0, 0.0, 1.0), 0.3989, 5e-5));
        // Přesnost distribuční funkce: Φ(1,96) ≈ 0,975.
        assert!(close(standard_normal_cdf(1.96), 0.97500, 5e-6));
    }

    #[test]
    fn histogram_density_has_unit_area() {
        let values = simulate_sums(Experiment::Uniform, 3, 10_000, 5);
        let hist = Histogram::new(&values, 0.0, 0.1, 30);
        let area: f64 = (0..30).map(|i| hist.density(i) * hist.width).sum();
        assert!(close(area, 1.0, 1e-12));
    }

    // Simulace: průměr a rozptyl součtů se blíží teorii (n·μ a n·σ²).
    #[test]
    fn simulated_sums_follow_theory() {
        for experiment in Experiment::ALL {
            let n = 10;
            let sums = simulate_sums(experiment, n, 50_000, 1);
            let m = mean(&sums);
            let v = variance(&sums);
            let (tm, tv) = (
                n as f64 * experiment.mean(),
                n as f64 * experiment.variance(),
            );
            assert!(close(m, tm, 0.05 * tv.sqrt()), "{experiment:?} {m}");
            assert!(close(v, tv, 0.03 * tv), "{experiment:?} {v}");
        }
    }

    #[test]
    fn running_mean_approaches_three_and_half() {
        let means = running_die_means(100_000, 1);
        assert!(close(*means.last().unwrap(), 3.5, 0.02));
    }

    // Čísla z textu lekce 10, která pocházejí ze simulací v programu (10 000 opakování, semínko 1).
    #[test]
    fn simulations_match_guide() {
        let within = |sums: &[f64], mu: f64, sigma: f64| {
            sums.iter()
                .filter(|&&s| (s - mu).abs() <= sigma + 1e-9)
                .count() as f64
                / sums.len() as f64
        };
        let one = simulate_sums(Experiment::Die, 1, 10_000, 1);
        assert!(close(mean(&one), 3.506, 5e-4) && close(variance(&one), 2.902, 5e-4));
        let ten = simulate_sums(Experiment::Die, 10, 10_000, 1);
        assert!(close(mean(&ten), 35.04, 5e-3) && close(variance(&ten), 29.59, 5e-3));
        let sigma10 = (10.0 * Experiment::Die.variance()).sqrt();
        assert!(close(within(&ten, 35.0, sigma10), 0.685, 5e-4));
        let coins = simulate_sums(Experiment::Coin, 100, 10_000, 1);
        assert!(close(variance(&coins).sqrt(), 10.02, 5e-3));
        assert!(close(within(&coins, 0.0, 10.0), 0.729, 5e-4));
        let uniform = simulate_sums(Experiment::Uniform, 12, 10_000, 1);
        assert!(close(mean(&uniform), 5.99, 5e-3) && close(variance(&uniform), 0.9915, 5e-5));
        // Přesné podíly v pásu ±1σ: dvě kostky 66,7 %, deset kostek 68,7 %.
        let exact_within = |experiment: Experiment, n: usize, k: f64| {
            let mu = n as f64 * experiment.mean();
            let sigma = (n as f64 * experiment.variance()).sqrt();
            exact_sum_distribution(experiment, n)
                .unwrap()
                .iter()
                .filter(|&&(s, _)| (s as f64 - mu).abs() <= k * sigma + 1e-9)
                .map(|&(_, p)| p)
                .sum::<f64>()
        };
        assert!(close(
            exact_within(Experiment::Die, 2, 1.0),
            2.0 / 3.0,
            1e-12
        ));
        assert!(close(exact_within(Experiment::Die, 10, 1.0), 0.687, 5e-4));
        assert!(close(exact_within(Experiment::Die, 10, 2.0), 0.950, 5e-4));
        assert!(close(exact_within(Experiment::Coin, 100, 2.0), 0.965, 5e-4));
        // Běžící průměr: pět řad (semínka 1 až 5) po 10, 100 a 10 000 hodech.
        let expected = [
            (4.1, 3.63, 3.506),
            (3.6, 3.48, 3.528),
            (4.3, 3.39, 3.459),
            (3.8, 3.7, 3.492),
            (3.4, 3.61, 3.496),
        ];
        for (k, (a, b, c)) in expected.into_iter().enumerate() {
            let run = running_die_means(10_000, 1 + k as u64);
            assert!(close(run[9], a, 1e-9) && close(run[99], b, 1e-9));
            assert!(close(run[9_999], c, 5e-4), "{k}");
        }
        // Pás ±2σ/√n po 10, 100 a 10 000 hodech: 1,080, 0,342 a 0,034.
        let sigma = Experiment::Die.variance().sqrt();
        assert!(close(2.0 * sigma / 10f64.sqrt(), 1.080, 5e-4));
        assert!(close(2.0 * sigma / 10.0, 0.342, 5e-4));
        assert!(close(2.0 * sigma / 100.0, 0.034, 5e-4));
    }

    // Další čísla z textu a cvičení lekce 10.
    #[test]
    fn exercises_match_guide() {
        // Sázky rytíře de Méré.
        assert!(close(1.0 - (5.0f64 / 6.0).powi(4), 0.5177, 5e-5));
        assert!(close(1.0 - (35.0f64 / 36.0).powi(24), 0.4914, 5e-5));
        // Kolik hodů, aby měl průměr odchylku nejvýš 0,01: n ≥ (35/12)/0,0001 ≈ 29 167.
        let n = (35.0 / 12.0 / 1e-4f64).ceil();
        assert!(close(n, 29_167.0, 0.5));
        // Rovnoměrné číslo z [0, 2]: hustota 1/2, střední hodnota 1, rozptyl 1/3.
        let m = simpson(|x| 0.5 * x, 0.0, 2.0, 10);
        let v = simpson(|x| 0.5 * (x - 1.0).powi(2), 0.0, 2.0, 10);
        assert!(close(m, 1.0, 1e-15) && close(v, 1.0 / 3.0, 1e-15));
        // Inflexní body hustoty v ±1: druhá derivace (z² − 1)·φ(z) je tam nulová.
        let h = 1e-4;
        let second = |z: f64| {
            (normal_pdf(z + h, 0.0, 1.0) - 2.0 * normal_pdf(z, 0.0, 1.0)
                + normal_pdf(z - h, 0.0, 1.0))
                / (h * h)
        };
        assert!(second(1.0).abs() < 1e-6 && second(0.0) < 0.0 && second(2.0) > 0.0);
        // Von Neumannova metoda prostředních číslic: 1234 → 5227 → 3215 → 3362.
        let middle_square = |x: u64| (x * x / 100) % 10_000;
        assert_eq!(middle_square(1234), 5227);
        assert_eq!(middle_square(5227), 3215);
        assert_eq!(middle_square(3215), 3362);
        // Box–Muller pro U₁ = 0,5 a U₂ = 0: √(2 ln 2) ≈ 1,177.
        assert!(close((-2.0 * 0.5f64.ln()).sqrt(), 1.177, 5e-4));
    }
}
