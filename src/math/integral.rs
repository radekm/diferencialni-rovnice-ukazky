//! Integrál jako součet obdélníčků (lekce 2).

/// Funkce, jejichž integrál ukazujeme. Ke každé známe primitivní funkci, takže umíme
/// spočítat i přesnou hodnotu integrálu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Integrand {
    Linear,
    Square,
    Cosine,
}

impl Integrand {
    pub const ALL: [Self; 3] = [Self::Linear, Self::Square, Self::Cosine];

    pub fn label(self) -> &'static str {
        match self {
            Self::Linear => "f(t) = t",
            Self::Square => "f(t) = t²",
            Self::Cosine => "f(t) = cos t",
        }
    }

    pub fn value(self, t: f64) -> f64 {
        match self {
            Self::Linear => t,
            Self::Square => t * t,
            Self::Cosine => t.cos(),
        }
    }

    /// Primitivní funkce F, tedy funkce s derivací F′ = f.
    pub fn antiderivative(self, t: f64) -> f64 {
        match self {
            Self::Linear => t * t / 2.0,
            Self::Square => t * t * t / 3.0,
            Self::Cosine => t.sin(),
        }
    }

    /// Přesná hodnota integrálu od a do b podle hlavní věty: F(b) − F(a).
    pub fn exact_integral(self, a: f64, b: f64) -> f64 {
        self.antiderivative(b) - self.antiderivative(a)
    }
}

/// Levé body obdélníčků: interval [a, b] rozdělíme na n stejných dílků a výška každého
/// obdélníčku je hodnota funkce na jeho levém kraji (stejně jako v Eulerově metodě).
pub fn left_points(a: f64, b: f64, n: usize) -> impl Iterator<Item = f64> {
    let h = (b - a) / n as f64;
    (0..n).map(move |i| a + h * i as f64)
}

/// Součet ploch n obdélníčků s výškami v levých bodech.
pub fn left_sum(f: impl Fn(f64) -> f64, a: f64, b: f64, n: usize) -> f64 {
    let h = (b - a) / n as f64;
    left_points(a, b, n).map(|t| f(t) * h).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Čísla z textu lekce 2.
    #[test]
    fn square_on_unit_interval_matches_guide() {
        assert!((left_sum(|t| t * t, 0.0, 1.0, 10) - 0.285).abs() < 1e-12);
        assert!((left_sum(|t| t * t, 0.0, 1.0, 100) - 0.328_35).abs() < 1e-12);
        assert!((Integrand::Square.exact_integral(0.0, 1.0) - 1.0 / 3.0).abs() < 1e-15);
    }

    #[test]
    fn exercises_match_guide() {
        // Cvičení 3: ∫₀³ t² dt = 9, levý součet se 3 obdélníčky je 5.
        assert!((Integrand::Square.exact_integral(0.0, 3.0) - 9.0).abs() < 1e-12);
        assert!((left_sum(|t| t * t, 0.0, 3.0, 3) - 5.0).abs() < 1e-12);
        // Cvičení 5: ∫₋₂² t dt = 0, levé součty se 4 a 100 obdélníčky jsou −2 a −0,08.
        assert!(Integrand::Linear.exact_integral(-2.0, 2.0).abs() < 1e-15);
        assert!((left_sum(|t| t, -2.0, 2.0, 4) + 2.0).abs() < 1e-12);
        assert!((left_sum(|t| t, -2.0, 2.0, 100) + 0.08).abs() < 1e-12);
        // Příklad v textu: ∫₀² t dt = 2.
        assert!((Integrand::Linear.exact_integral(0.0, 2.0) - 2.0).abs() < 1e-15);
    }

    #[test]
    fn antiderivatives_are_correct() {
        let h = 1e-6;
        for f in Integrand::ALL {
            for t in [-1.5, 0.3, 2.0] {
                let numeric = (f.antiderivative(t + h) - f.antiderivative(t - h)) / (2.0 * h);
                assert!((numeric - f.value(t)).abs() < 1e-6, "{f:?} at {t}");
            }
        }
    }
}
