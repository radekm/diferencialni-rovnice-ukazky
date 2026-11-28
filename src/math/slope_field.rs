//! Rovnice prvního řádu dy/dt = f(t, y), které ukazujeme ve směrovém poli (lekce 1).

/// Ukázkové rovnice. Rovnice růstu má parametr k.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FieldEquation {
    /// dy/dt = k·y
    Growth { k: f64 },
    /// dy/dt = t − y
    TMinusY,
    /// dy/dt = y(1 − y)
    Logistic,
    /// dy/dt = t
    Time,
}

/// Výřez roviny (t, y), ve kterém se rovnice zobrazuje.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub t_min: f64,
    pub t_max: f64,
    pub y_min: f64,
    pub y_max: f64,
}

impl FieldEquation {
    /// Pravá strana rovnice: sklon řešení v bodě (t, y).
    pub fn slope(self, t: f64, y: f64) -> f64 {
        match self {
            Self::Growth { k } => k * y,
            Self::TMinusY => t - y,
            Self::Logistic => y * (1.0 - y),
            Self::Time => t,
        }
    }

    /// Zápis rovnice pro uživatelské rozhraní.
    pub fn label(self) -> &'static str {
        match self {
            Self::Growth { .. } => "dy/dt = k·y",
            Self::TMinusY => "dy/dt = t − y",
            Self::Logistic => "dy/dt = y(1 − y)",
            Self::Time => "dy/dt = t",
        }
    }

    /// Výřez, ve kterém je na rovnici nejlépe vidět.
    pub fn window(self) -> Window {
        match self {
            Self::Growth { .. } => Window {
                t_min: -2.0,
                t_max: 6.0,
                y_min: -4.0,
                y_max: 4.0,
            },
            Self::TMinusY => Window {
                t_min: -2.0,
                t_max: 5.0,
                y_min: -3.0,
                y_max: 5.0,
            },
            Self::Logistic => Window {
                t_min: -4.0,
                t_max: 6.0,
                y_min: -0.5,
                y_max: 1.5,
            },
            Self::Time => Window {
                t_min: -3.0,
                t_max: 3.0,
                y_min: -3.0,
                y_max: 4.0,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Hodnoty použité v textu lekce 1.
    #[test]
    fn slopes_match_guide() {
        assert_eq!(FieldEquation::TMinusY.slope(1.0, 3.0), -2.0);
        assert_eq!(FieldEquation::Growth { k: 0.5 }.slope(0.0, 2.0), 1.0);
        assert_eq!(FieldEquation::Growth { k: 0.05 }.slope(0.0, 1000.0), 50.0);
        assert_eq!(FieldEquation::Logistic.slope(0.0, 0.5), 0.25);
        assert_eq!(FieldEquation::Logistic.slope(5.0, 1.0), 0.0);
    }
}
