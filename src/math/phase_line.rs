//! Autonomní rovnice dy/dt = f(y) a jejich fázová přímka (lekce 4): rovnovážné stavy
//! a jejich stabilita.

use super::linear;

/// Jak se chovají řešení v okolí rovnovážného stavu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stability {
    /// Řešení z okolí se k rovnováze vracejí (f mění znaménko z + na −).
    Stable,
    /// Řešení z okolí od rovnováhy utíkají (f mění znaménko z − na +).
    Unstable,
    /// Z jedné strany se řešení vracejí, z druhé utíkají (f znaménko nemění).
    SemiStable,
}

impl Stability {
    /// Český název pro uživatelské rozhraní.
    pub fn label(self) -> &'static str {
        match self {
            Self::Stable => "stabilní",
            Self::Unstable => "nestabilní",
            Self::SemiStable => "polostabilní",
        }
    }
}

/// Rovnovážný stav: hodnota y*, ve které f(y*) = 0, a jeho stabilita.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equilibrium {
    pub y: f64,
    pub stability: Stability,
}

/// Autonomní rovnice, které ukazujeme na fázové přímce.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AutonomousEquation {
    /// dy/dt = a·y + b
    Affine { a: f64, b: f64 },
    /// dy/dt = r·y·(1 − y/K) − h (logistický růst s odlovem h za jednotku času)
    Logistic { r: f64, capacity: f64, harvest: f64 },
    /// dy/dt = y − y³
    Cubic,
}

/// Pod touto hodnotou považujeme sklon f'(y*) za nulový.
const FLAT_SLOPE: f64 = 1e-9;

impl AutonomousEquation {
    /// Pravá strana f(y).
    pub fn rate(self, y: f64) -> f64 {
        match self {
            Self::Affine { a, b } => a * y + b,
            Self::Logistic {
                r,
                capacity,
                harvest,
            } => r * y * (1.0 - y / capacity) - harvest,
            Self::Cubic => y - y * y * y,
        }
    }

    /// Derivace pravé strany f'(y). Rozhoduje o stabilitě rovnováhy.
    pub fn rate_slope(self, y: f64) -> f64 {
        match self {
            Self::Affine { a, .. } => a,
            Self::Logistic { r, capacity, .. } => r * (1.0 - 2.0 * y / capacity),
            Self::Cubic => 1.0 - 3.0 * y * y,
        }
    }

    /// Je pravá strana nulová pro každé y (dy/dt = 0)? Pak je rovnovážný stav každé y.
    pub fn is_identically_zero(self) -> bool {
        matches!(self, Self::Affine { a, b } if a == 0.0 && b == 0.0)
    }

    /// Všechny rovnovážné stavy seřazené podle velikosti. Počítají se přesně ze vzorců.
    pub fn equilibria(self) -> Vec<Equilibrium> {
        let roots: Vec<f64> = match self {
            // Pro a = 0 a b = 0 je rovnovážný stav každé y (viz `is_identically_zero`).
            Self::Affine { a, b } => linear::affine_equilibrium(a, b).into_iter().collect(),
            Self::Logistic {
                r,
                capacity,
                harvest,
            } => {
                // r·y − (r/K)·y² − h = 0  ⇒  y = K/2 · (1 ± √(1 − 4h/(rK))).
                let discriminant = 1.0 - 4.0 * harvest / (r * capacity);
                if discriminant < -1e-12 {
                    Vec::new()
                } else if discriminant.abs() <= 1e-12 {
                    vec![capacity / 2.0]
                } else {
                    let half_width = capacity / 2.0 * discriminant.sqrt();
                    vec![capacity / 2.0 - half_width, capacity / 2.0 + half_width]
                }
            }
            Self::Cubic => vec![-1.0, 0.0, 1.0],
        };
        roots
            .into_iter()
            .map(|y| Equilibrium {
                y,
                stability: self.classify(y),
            })
            .collect()
    }

    /// Stabilita podle znaménka f'(y*); když je f'(y*) = 0, rozhodne znaménko f kolem y*.
    fn classify(self, y: f64) -> Stability {
        let slope = self.rate_slope(y);
        if slope < -FLAT_SLOPE {
            Stability::Stable
        } else if slope > FLAT_SLOPE {
            Stability::Unstable
        } else {
            let eps = 1e-3 * y.abs().max(1.0);
            let (left, right) = (self.rate(y - eps), self.rate(y + eps));
            match (left > 0.0, right > 0.0) {
                (true, false) => Stability::Stable,
                (false, true) => Stability::Unstable,
                _ => Stability::SemiStable,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn affine_equilibrium_and_stability() {
        let eq = AutonomousEquation::Affine { a: -0.5, b: 1.0 }.equilibria();
        assert_eq!(eq.len(), 1);
        assert!((eq[0].y - 2.0).abs() < 1e-12);
        assert_eq!(eq[0].stability, Stability::Stable);
        let eq = AutonomousEquation::Affine { a: 0.05, b: -50.0 }.equilibria();
        assert!((eq[0].y - 1000.0).abs() < 1e-9);
        assert_eq!(eq[0].stability, Stability::Unstable);
        assert!(
            AutonomousEquation::Affine { a: 0.0, b: 1.0 }
                .equilibria()
                .is_empty()
        );
    }

    // Čísla z textu lekce 4: rybník s K = 1000, r = 1 za rok.
    #[test]
    fn fish_pond_matches_guide() {
        let pond = |harvest| AutonomousEquation::Logistic {
            r: 1.0,
            capacity: 1000.0,
            harvest,
        };
        // Bez odlovu: 0 nestabilní, 1000 stabilní.
        let eq = pond(0.0).equilibria();
        assert!((eq[0].y).abs() < 1e-9 && (eq[1].y - 1000.0).abs() < 1e-9);
        assert_eq!(eq[0].stability, Stability::Unstable);
        assert_eq!(eq[1].stability, Stability::Stable);
        // Největší přírůstek je v polovině kapacity: r·K/4 = 250 ryb za rok.
        assert!((pond(0.0).rate(500.0) - 250.0).abs() < 1e-9);
        // Odlov 160 ryb za rok: rovnováhy 200 (nestabilní) a 800 (stabilní).
        let eq = pond(160.0).equilibria();
        assert!((eq[0].y - 200.0).abs() < 1e-9 && (eq[1].y - 800.0).abs() < 1e-9);
        assert_eq!(eq[0].stability, Stability::Unstable);
        assert_eq!(eq[1].stability, Stability::Stable);
        // Odlov 250: jediná polostabilní rovnováha 500.
        let eq = pond(250.0).equilibria();
        assert_eq!(eq.len(), 1);
        assert!((eq[0].y - 500.0).abs() < 1e-9);
        assert_eq!(eq[0].stability, Stability::SemiStable);
        // Odlov 260: žádná rovnováha, populace vymře.
        assert!(pond(260.0).equilibria().is_empty());
        // Odlov 210 (cvičení): rovnováhy 500 ± 200.
        let eq = pond(210.0).equilibria();
        assert!((eq[0].y - 300.0).abs() < 1e-9 && (eq[1].y - 700.0).abs() < 1e-9);
    }

    #[test]
    fn cubic_has_two_stable_states() {
        let eq = AutonomousEquation::Cubic.equilibria();
        let kinds: Vec<_> = eq.iter().map(|e| e.stability).collect();
        assert_eq!(
            kinds,
            [Stability::Stable, Stability::Unstable, Stability::Stable]
        );
    }

    #[test]
    fn semi_stable_by_sign() {
        // Logistická rovnice s odlovem h = rK/4 má pravou stranu −(r/K)(y − K/2)² ≤ 0.
        let equation = AutonomousEquation::Logistic {
            r: 2.0,
            capacity: 1.0,
            harvest: 0.5,
        };
        assert!(equation.rate(0.4) < 0.0 && equation.rate(0.6) < 0.0);
        assert_eq!(equation.equilibria()[0].stability, Stability::SemiStable);
    }
}
