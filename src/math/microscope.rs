//! Matematika „kalkulového mikroskopu“ z lekce 0.
//!
//! Vezmeme bod x₀ na grafu funkce, posuneme se o malé Δx a porovnáme skutečnou změnu
//! funkce Δy s odhadem podle tečny f′(x₀)·Δx. Rozdíl je zhruba ½·f″(x₀)·(Δx)², tedy
//! „druhého řádu“: když Δx zmenšíme desetkrát, rozdíl se zmenší zhruba stokrát.

/// Ukázkové funkce, na které se můžeme dívat mikroskopem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleFunction {
    Square,
    Cube,
    Sine,
    Exp,
}

impl SampleFunction {
    pub const ALL: [Self; 4] = [Self::Square, Self::Cube, Self::Sine, Self::Exp];

    /// Zápis funkce pro uživatelské rozhraní.
    pub fn label(self) -> &'static str {
        match self {
            Self::Square => "y = x²",
            Self::Cube => "y = x³",
            Self::Sine => "y = sin x",
            Self::Exp => "y = eˣ",
        }
    }

    /// Hodnota funkce.
    pub fn value(self, x: f64) -> f64 {
        match self {
            Self::Square => x * x,
            Self::Cube => x * x * x,
            Self::Sine => x.sin(),
            Self::Exp => x.exp(),
        }
    }

    /// Přesná derivace (vzorcem, ne numericky).
    pub fn derivative(self, x: f64) -> f64 {
        match self {
            Self::Square => 2.0 * x,
            Self::Cube => 3.0 * x * x,
            Self::Sine => x.cos(),
            Self::Exp => x.exp(),
        }
    }
}

/// Co vidíme pod mikroskopem v okolí bodu x₀ při kroku Δx.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MicroscopeView {
    pub x0: f64,
    pub y0: f64,
    pub dx: f64,
    /// Skutečná změna funkce: f(x₀ + Δx) − f(x₀).
    pub dy: f64,
    /// Sklon tečny f′(x₀).
    pub slope: f64,
    /// Změna podle tečny: f′(x₀)·Δx.
    pub tangent_dy: f64,
    /// O kolik se křivka odchýlí od tečny: Δy − f′(x₀)·Δx.
    pub error: f64,
}

impl MicroscopeView {
    pub fn new(function: SampleFunction, x0: f64, dx: f64) -> Self {
        let y0 = function.value(x0);
        let dy = function.value(x0 + dx) - y0;
        let slope = function.derivative(x0);
        let tangent_dy = slope * dx;
        Self {
            x0,
            y0,
            dx,
            dy,
            slope,
            tangent_dy,
            error: dy - tangent_dy,
        }
    }

    /// Poměr Δy/Δx, tedy sklon sečny. Při malém Δx je skoro stejný jako sklon tečny.
    pub fn ratio(&self) -> f64 {
        self.dy / self.dx
    }

    /// Bod na tečně v místě x.
    pub fn tangent_at(&self, x: f64) -> f64 {
        self.y0 + self.slope * (x - self.x0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn derivatives_match_numerical_estimate() {
        let h = 1e-6;
        for function in SampleFunction::ALL {
            for x in [-1.3, 0.0, 0.4, 2.0] {
                let numeric = (function.value(x + h) - function.value(x - h)) / (2.0 * h);
                assert!(
                    close(numeric, function.derivative(x), 1e-6),
                    "{function:?} at {x}"
                );
            }
        }
    }

    // Čísla z textu lekce 0 (y = x², x₀ = 1). Když se tady něco změní, je potřeba upravit
    // i učebnici.
    #[test]
    fn square_at_one_matches_guide() {
        let view = MicroscopeView::new(SampleFunction::Square, 1.0, 1.0);
        assert!(close(view.dy, 3.0, 1e-12));
        assert!(close(view.tangent_dy, 2.0, 1e-12));
        assert!(close(view.error, 1.0, 1e-12));

        let view = MicroscopeView::new(SampleFunction::Square, 1.0, 0.1);
        assert!(close(view.dy, 0.21, 1e-12));
        assert!(close(view.ratio(), 2.1, 1e-12));
        assert!(close(view.error, 0.01, 1e-12));

        let view = MicroscopeView::new(SampleFunction::Square, 1.0, 0.01);
        assert!(close(view.dy, 0.0201, 1e-12));
        assert!(close(view.ratio(), 2.01, 1e-10));
        assert!(close(view.error, 0.0001, 1e-12));
    }

    // Cvičení 5 z lekce 0: y = x³ u bodu x₀ = 1, odchylka / (Δx)² = 3 + Δx.
    #[test]
    fn cube_at_one_matches_guide() {
        for (dx, dy, error, normalized) in [
            (1.0, 7.0, 4.0, 4.0),
            (0.1, 0.331, 0.031, 3.1),
            (0.01, 0.030301, 0.000301, 3.01),
        ] {
            let view = MicroscopeView::new(SampleFunction::Cube, 1.0, dx);
            assert!(close(view.dy, dy, 1e-12));
            assert!(close(view.error, error, 1e-12));
            assert!(close(view.error / (dx * dx), normalized, 1e-9));
        }
    }

    #[test]
    fn exp_at_zero_matches_guide() {
        let view = MicroscopeView::new(SampleFunction::Exp, 0.0, 0.01);
        assert!(close(view.slope, 1.0, 1e-15));
        assert!(close(view.dy, 0.010050167, 1e-9));
    }

    #[test]
    fn error_is_second_order() {
        // Pro x² je odchylka od tečny přesně (Δx)².
        for dx in [1.0, 0.1, 0.01, 0.001] {
            let view = MicroscopeView::new(SampleFunction::Square, 1.0, dx);
            assert!(close(view.error, dx * dx, 1e-12));
        }
        // Pro eˣ v nule je odchylka zhruba ½(Δx)².
        let view = MicroscopeView::new(SampleFunction::Exp, 0.0, 0.001);
        assert!(close(view.error / (0.001 * 0.001), 0.5, 1e-3));
    }
}
