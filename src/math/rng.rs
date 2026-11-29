//! Vlastní generátor pseudonáhodných čísel (lekce 10). Žádná knihovna: chceme, aby šel
//! přečíst, a hlavně aby se stejným semínkem (seed) dával vždy stejná čísla, takže jsou
//! screenshoty i testy opakovatelné.
//!
//! Generátor je xoshiro256** (David Blackman a Sebastiano Vigna, 2018). Jeho stav jsou čtyři
//! 64bitová čísla, která se v každém kroku promíchají posuny, rotacemi a XORy. Ze semínka
//! se stav naplní pomocným generátorem SplitMix64.

use std::f64::consts::PI;

/// Pomocný generátor SplitMix64: z jednoho čísla udělá posloupnost dobře promíchaných čísel.
/// Používáme ho jen na naplnění stavu hlavního generátoru ze semínka.
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Generátor pseudonáhodných čísel xoshiro256**.
#[derive(Clone, Debug)]
pub struct Rng {
    state: [u64; 4],
    /// Druhé normálně rozdělené číslo z Box–Mullerovy metody, které čeká na použití.
    spare_normal: Option<f64>,
}

impl Rng {
    /// Generátor se zadaným semínkem. Stejné semínko dá vždy stejnou posloupnost.
    pub fn new(seed: u64) -> Self {
        let mut s = seed;
        let state = [
            splitmix64(&mut s),
            splitmix64(&mut s),
            splitmix64(&mut s),
            splitmix64(&mut s),
        ];
        Self {
            state,
            spare_normal: None,
        }
    }

    /// Další 64bitové číslo.
    pub fn next_u64(&mut self) -> u64 {
        let [s0, s1, s2, s3] = &mut self.state;
        let result = s1.wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = *s1 << 17;
        *s2 ^= *s0;
        *s3 ^= *s1;
        *s1 ^= *s2;
        *s0 ^= *s3;
        *s2 ^= t;
        *s3 = s3.rotate_left(45);
        result
    }

    /// Rovnoměrně rozložené číslo z intervalu [0, 1). Bere horních 53 bitů, což je přesně
    /// tolik, kolik jich má mantisa čísla f64.
    pub fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// Celé číslo od 0 do n − 1, každé se stejnou pravděpodobností.
    pub fn below(&mut self, n: u64) -> u64 {
        // Odmítáme hodnoty z neúplného posledního „kola“, aby žádné číslo nebylo zvýhodněné.
        let zone = u64::MAX - u64::MAX % n;
        loop {
            let value = self.next_u64();
            if value < zone {
                return value % n;
            }
        }
    }

    /// Hod kostkou: 1 až 6.
    pub fn die(&mut self) -> u32 {
        self.below(6) as u32 + 1
    }

    /// Hod mincí: +1 (panna) nebo −1 (orel).
    pub fn coin(&mut self) -> i32 {
        if self.next_u64() >> 63 == 0 { 1 } else { -1 }
    }

    /// Číslo s normálním rozdělením se střední hodnotou 0 a rozptylem 1 (Box–Mullerova metoda).
    ///
    /// Ze dvou rovnoměrných čísel U₁, U₂ dostaneme dvě nezávislá normální:
    /// √(−2 ln U₁)·cos(2π U₂) a √(−2 ln U₁)·sin(2π U₂). Druhé si schováme na příště.
    pub fn standard_normal(&mut self) -> f64 {
        if let Some(value) = self.spare_normal.take() {
            return value;
        }
        // 1 − U je v intervalu (0, 1], takže logaritmus nikdy nedostane nulu.
        let u1 = 1.0 - self.uniform();
        let u2 = self.uniform();
        let radius = (-2.0 * u1.ln()).sqrt();
        let angle = 2.0 * PI * u2;
        self.spare_normal = Some(radius * angle.sin());
        radius * angle.cos()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_numbers() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        let mut c = Rng::new(43);
        assert_ne!(Rng::new(42).next_u64(), c.next_u64());
    }

    // Referenční hodnoty SplitMix64 pro semínko 1234567 (z původní implementace Sebastiana Vigny).
    #[test]
    fn splitmix_reference_values() {
        let mut s = 1_234_567u64;
        assert_eq!(splitmix64(&mut s), 6_457_827_717_110_365_317);
        assert_eq!(splitmix64(&mut s), 3_203_168_211_198_807_973);
        assert_eq!(splitmix64(&mut s), 9_817_491_932_198_370_423);
    }

    #[test]
    fn uniform_has_right_mean_and_variance() {
        let mut rng = Rng::new(1);
        let n = 200_000;
        let values: Vec<f64> = (0..n).map(|_| rng.uniform()).collect();
        assert!(values.iter().all(|&u| (0.0..1.0).contains(&u)));
        let mean = values.iter().sum::<f64>() / n as f64;
        let var = values.iter().map(|u| (u - mean).powi(2)).sum::<f64>() / n as f64;
        assert!((mean - 0.5).abs() < 0.005);
        assert!((var - 1.0 / 12.0).abs() < 0.002);
    }

    #[test]
    fn die_is_fair() {
        let mut rng = Rng::new(7);
        let mut counts = [0u32; 6];
        let n = 600_000;
        for _ in 0..n {
            counts[(rng.die() - 1) as usize] += 1;
        }
        for count in counts {
            assert!((f64::from(count) / f64::from(n) - 1.0 / 6.0).abs() < 0.003);
        }
    }

    #[test]
    fn normal_has_right_moments() {
        let mut rng = Rng::new(3);
        let n = 200_000;
        let values: Vec<f64> = (0..n).map(|_| rng.standard_normal()).collect();
        let mean = values.iter().sum::<f64>() / n as f64;
        let var = values.iter().map(|z| (z - mean).powi(2)).sum::<f64>() / n as f64;
        assert!(mean.abs() < 0.01);
        assert!((var - 1.0).abs() < 0.01);
        // Asi 68,3 % hodnot leží mezi −1 a 1.
        let inside = values.iter().filter(|z| z.abs() < 1.0).count() as f64 / n as f64;
        assert!((inside - 0.6827).abs() < 0.005);
    }
}
