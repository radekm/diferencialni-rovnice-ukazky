//! Exponenciální růst a rozpad, úročení (lekce 3).

use std::f64::consts::LN_2;

/// Řešení rovnice dy/dt = k·y s y(0) = y0.
pub fn exponential(y0: f64, k: f64, t: f64) -> f64 {
    y0 * (k * t).exp()
}

/// Doba zdvojení (pro k > 0) nebo poločas (pro k < 0): ln 2 / |k|.
/// Pro k = 0 se nic nemění, vrací nekonečno.
pub fn doubling_time(k: f64) -> f64 {
    if k == 0.0 {
        f64::INFINITY
    } else {
        LN_2 / k.abs()
    }
}

/// Zůstatek po `years` letech při roční sazbě `rate` (0,05 = 5 %) a připisování úroku
/// `per_year`krát ročně. Úrok se připisuje jen na konci každého období, mezi tím zůstatek stojí.
pub fn compound(principal: f64, rate: f64, per_year: u32, years: f64) -> f64 {
    let periods = (years * f64::from(per_year) + 1e-9).floor();
    principal * (1.0 + rate / f64::from(per_year)).powf(periods)
}

/// Zůstatek při spojitém úročení: řešení rovnice dy/dt = r·y.
pub fn continuous(principal: f64, rate: f64, years: f64) -> f64 {
    exponential(principal, rate, years)
}

/// Body „schodů“ pro graf zůstatku při připisování `per_year`krát ročně až do `years` let.
pub fn compound_staircase(principal: f64, rate: f64, per_year: u32, years: f64) -> Vec<[f64; 2]> {
    let periods = (years * f64::from(per_year) + 1e-9).floor() as u32;
    let period = 1.0 / f64::from(per_year);
    let factor = 1.0 + rate / f64::from(per_year);
    let mut points = Vec::with_capacity(2 * periods as usize + 2);
    let mut balance = principal;
    points.push([0.0, balance]);
    for i in 1..=periods {
        let t = f64::from(i) * period;
        // Vodorovně do konce období, pak skok nahoru o připsaný úrok.
        points.push([t, balance]);
        balance *= factor;
        points.push([t, balance]);
    }
    points.push([years, balance]);
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    // Tabulka z lekce 3: 1000 Kč, 5 % ročně, 10 let.
    #[test]
    fn compounding_matches_guide_table() {
        assert!(close(compound(1000.0, 0.05, 1, 10.0), 1628.89, 0.005));
        assert!(close(compound(1000.0, 0.05, 4, 10.0), 1643.62, 0.005));
        assert!(close(compound(1000.0, 0.05, 12, 10.0), 1647.01, 0.005));
        assert!(close(compound(1000.0, 0.05, 365, 10.0), 1648.66, 0.005));
        assert!(close(continuous(1000.0, 0.05, 10.0), 1648.72, 0.005));
    }

    // Úrok 100 % ročně z 1 Kč na jeden rok: blíží se e.
    #[test]
    fn hundred_percent_matches_guide() {
        assert!(close(compound(1.0, 1.0, 1, 1.0), 2.0, 1e-12));
        assert!(close(compound(1.0, 1.0, 12, 1.0), 2.613_035, 1e-6));
        assert!(close(compound(1.0, 1.0, 365, 1.0), 2.714_567, 1e-6));
        assert!(close(continuous(1.0, 1.0, 1.0), std::f64::consts::E, 1e-12));
    }

    #[test]
    fn doubling_times_match_guide() {
        assert!(close(doubling_time(0.5), 1.386_294, 1e-6));
        assert!(close(doubling_time(-0.5), 1.386_294, 1e-6));
        assert!(close(doubling_time(0.3), 2.310_491, 1e-6));
        assert!(close(doubling_time(0.05), 13.862_944, 1e-6));
        // Za dobu zdvojení se hodnota opravdu zdvojí.
        let t = doubling_time(0.3);
        assert!(close(exponential(3.0, 0.3, t), 6.0, 1e-12));
    }

    // Další čísla z textu lekce 3.
    #[test]
    fn other_guide_numbers() {
        // Doba zdvojení pro k = 0,1 a 7 %.
        assert!(close(doubling_time(0.1), 6.931, 1e-3));
        assert!(close(doubling_time(0.07), 9.902, 1e-3));
        // Pravidlo 70: 5 % s ročním připisováním zdvojí vklad za ln 2 / ln 1,05 let.
        assert!(close(2f64.ln() / 1.05f64.ln(), 14.21, 0.005));
        // Spojitě 4,9 % dá za rok víc než 5 % ročně.
        assert!(close(continuous(1.0, 0.049, 1.0) - 1.0, 0.050_22, 1e-5));
        // Dnešní hodnota 1000 Kč za 10 let při 5 % spojitě.
        assert!(close(continuous(1000.0, -0.05, 10.0), 606.53, 0.005));
        // Uhlík 14: poločas 5730 let, zbylo 30 % ⇒ stáří.
        let lambda = std::f64::consts::LN_2 / 5730.0;
        assert!(close((1.0f64 / 0.3).ln() / lambda, 9952.8, 0.1));
        // Lék: 200 mg, poločas 4 h, po 12 h.
        assert!(close(
            exponential(200.0, -std::f64::consts::LN_2 / 4.0, 12.0),
            25.0,
            1e-9
        ));
        // dy/dt = t·y, y(0) = 2 ⇒ y(2) = 2e².
        assert!(close(2.0 * 2f64.exp(), 14.778, 1e-3));
    }

    #[test]
    fn staircase_ends_at_compound_value() {
        let points = compound_staircase(1000.0, 0.05, 4, 10.0);
        let [t, y] = *points.last().unwrap();
        assert!(close(t, 10.0, 1e-12));
        assert!(close(y, compound(1000.0, 0.05, 4, 10.0), 1e-9));
    }
}
