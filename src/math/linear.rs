//! Lineární rovnice prvního řádu (lekce 4): dy/dt = a·y + b, Newtonův zákon ochlazování,
//! logistický růst a odezva na periodicky se měnící okolí.

use std::f64::consts::PI;

/// Rovnovážný stav rovnice dy/dt = a·y + b, tedy y* = −b/a. Pro a = 0 žádný jediný
/// rovnovážný stav není (buď se mění všechno stejně rychle, nebo nic).
pub fn affine_equilibrium(a: f64, b: f64) -> Option<f64> {
    if a == 0.0 { None } else { Some(-b / a) }
}

/// Řešení rovnice dy/dt = a·y + b s y(0) = y0: y = y* + (y0 − y*)·e^(a t).
/// Pro a = 0 je to přímka y0 + b·t.
pub fn affine_solution(a: f64, b: f64, y0: f64, t: f64) -> f64 {
    match affine_equilibrium(a, b) {
        Some(equilibrium) => equilibrium + (y0 - equilibrium) * (a * t).exp(),
        None => y0 + b * t,
    }
}

/// Newtonův zákon ochlazování dT/dt = −k·(T − okolí): teplota v čase t.
pub fn cooling(initial: f64, ambient: f64, k: f64, t: f64) -> f64 {
    ambient + (initial - ambient) * (-k * t).exp()
}

/// Za jak dlouho dosáhne teplota při ochlazování (ohřívání) hodnoty `target`.
/// Vrací `None`, pokud ji nedosáhne nikdy (cíl neleží mezi počáteční teplotou a okolím).
pub fn cooling_time_to(initial: f64, ambient: f64, k: f64, target: f64) -> Option<f64> {
    let ratio = (target - ambient) / (initial - ambient);
    // Poměr musí být v (0, 1]: cíl je na stejné straně od okolí a blíž k němu.
    if k > 0.0 && ratio > 0.0 && ratio <= 1.0 {
        Some(-ratio.ln() / k)
    } else {
        None
    }
}

/// Řešení logistické rovnice dN/dt = r·N·(1 − N/K) s N(0) = n0:
/// N = K / (1 + (K − n0)/n0 · e^(−r t)).
pub fn logistic(n0: f64, r: f64, capacity: f64, t: f64) -> f64 {
    capacity / (1.0 + (capacity - n0) / n0 * (-r * t).exp())
}

/// Čas, kdy logistické řešení dosáhne hodnoty `target` (mezi n0 a K).
pub fn logistic_time_to(n0: f64, r: f64, capacity: f64, target: f64) -> Option<f64> {
    // Z N = K/(1 + A e^(−rt)) plyne e^(−rt) = (K/N − 1)/A.
    let a = (capacity - n0) / n0;
    let ratio = (capacity / target - 1.0) / a;
    if r > 0.0 && ratio > 0.0 && ratio <= 1.0 {
        Some(-ratio.ln() / r)
    } else {
        None
    }
}

/// Úhlová rychlost denního cyklu (jedna perioda za 24 hodin).
pub const DAILY_OMEGA: f64 = 2.0 * PI / 24.0;

/// Teplota venku během dne: průměr ± amplituda, nejtepleji ve 14 hodin.
pub fn daily_outside(mean: f64, amplitude: f64, t_hours: f64) -> f64 {
    mean + amplitude * (DAILY_OMEGA * (t_hours - 8.0)).sin()
}

/// Ustálená odezva rovnice dT/dt = −k·(T − T_venku(t)) na sinusové kolísání venkovní teploty
/// s úhlovou rychlostí ω: (poměr amplitud uvnitř/venku, zpoždění v hodinách).
/// Poměr je 1/√(1 + (ω/k)²), zpoždění arctg(ω/k)/ω.
pub fn periodic_response(k: f64, omega: f64) -> (f64, f64) {
    let ratio = 1.0 / (1.0 + (omega / k).powi(2)).sqrt();
    let lag = (omega / k).atan() / omega;
    (ratio, lag)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::ode;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    /// Konstanta k z Newtonova zákona, když teplota klesla z `first` na `second`
    /// za čas `elapsed` (postup z cvičení lekce 4).
    fn cooling_constant(first: f64, second: f64, ambient: f64, elapsed: f64) -> f64 {
        ((first - ambient) / (second - ambient)).ln() / elapsed
    }

    #[test]
    fn affine_solution_matches_numerics() {
        for (a, b, y0) in [(-0.5, 1.0, 0.0), (0.5, -1.0, 2.5), (0.0, 3.0, 1.0)] {
            let points = ode::solve(|_, y| a * y + b, 0.0, y0, 4.0, 400, 1e9);
            let [t, y] = *points.last().unwrap();
            assert!(close(y, affine_solution(a, b, y0, t), 1e-8), "a = {a}");
        }
    }

    // Čísla z textu lekce 4: čaj 90 °C v pokoji 20 °C, k = 0,1 za minutu.
    #[test]
    fn tea_numbers_match_guide() {
        assert!(close(cooling(90.0, 20.0, 0.1, 10.0), 45.75, 0.005));
        assert!(close(cooling(90.0, 20.0, 0.1, 30.0), 23.49, 0.005));
        let t60 = cooling_time_to(90.0, 20.0, 0.1, 60.0).unwrap();
        assert!(close(t60, 5.60, 0.005));
        assert!(close(cooling(90.0, 20.0, 0.1, t60), 60.0, 1e-9));
        // Pod teplotu pokoje čaj nikdy nevychladne.
        assert!(cooling_time_to(90.0, 20.0, 0.1, 15.0).is_none());
        // Studená limonáda 5 °C se ohřívá k 20 °C.
        assert!(close(cooling(5.0, 20.0, 0.1, 10.0), 14.48, 0.005));
    }

    // Kontrolní otázka a cvičení z lekce 4: tělo 37 °C, pokoj 20 °C, 29 °C a po hodině 27 °C.
    #[test]
    fn time_of_death_matches_guide() {
        let k = cooling_constant(29.0, 27.0, 20.0, 1.0);
        assert!(close(k, 0.2513, 5e-5));
        let t = cooling_time_to(37.0, 20.0, k, 29.0).unwrap();
        assert!(close(t, 2.53, 0.005));
    }

    // Spoření s výběry: dy/dt = 0,05·y − 50, rovnováha 1000 Kč.
    #[test]
    fn savings_with_withdrawals_match_guide() {
        assert!(close(
            affine_equilibrium(0.05, -50.0).unwrap(),
            1000.0,
            1e-9
        ));
        // Z 800 Kč se účet vyprázdní za ln 5 / 0,05 let.
        let t = 5f64.ln() / 0.05;
        assert!(close(t, 32.19, 0.005));
        assert!(close(affine_solution(0.05, -50.0, 800.0, t), 0.0, 1e-9));
        // Z 1200 Kč roste: po 10 letech.
        assert!(close(
            affine_solution(0.05, -50.0, 1200.0, 10.0),
            1329.74,
            0.005
        ));
    }

    // Cvičení: 1 000 000 Kč při 4 % spojitě, výběr 50 000 Kč ročně ⇒ peníze dojdou za ln 5 / 0,04.
    #[test]
    fn pension_exercise_matches_guide() {
        assert!(close(
            affine_equilibrium(0.04, -40_000.0).unwrap(),
            1e6,
            1e-6
        ));
        let equilibrium = affine_equilibrium(0.04, -50_000.0).unwrap();
        assert!(close(equilibrium, 1_250_000.0, 1e-6));
        let t = 5f64.ln() / 0.04;
        assert!(close(t, 40.24, 0.005));
        assert!(close(affine_solution(0.04, -50_000.0, 1e6, t), 0.0, 1e-6));
    }

    // Infuze: 3 mg za hodinu, odbourávání 0,2 za hodinu ⇒ rovnováha 15 mg, 90 % za ln 10/0,2.
    #[test]
    fn infusion_matches_guide() {
        assert!(close(affine_equilibrium(-0.2, 3.0).unwrap(), 15.0, 1e-12));
        let t = 10f64.ln() / 0.2;
        assert!(close(t, 11.51, 0.005));
        assert!(close(affine_solution(-0.2, 3.0, 0.0, t), 13.5, 1e-9));
    }

    // Ryby v rybníce: K = 1000, r = 1 za rok, N(0) = 50.
    #[test]
    fn logistic_numbers_match_guide() {
        let t_half = logistic_time_to(50.0, 1.0, 1000.0, 500.0).unwrap();
        assert!(close(t_half, 2.94, 0.005));
        assert!(close(t_half, 19f64.ln(), 1e-12));
        assert!(close(logistic(50.0, 1.0, 1000.0, 1.0), 125.2, 0.05));
        assert!(close(logistic(50.0, 1.0, 1000.0, 5.0), 886.5, 0.05));
        // Numerické řešení souhlasí se vzorcem.
        let points = ode::solve(|_, n| n * (1.0 - n / 1000.0), 0.0, 50.0, 8.0, 800, 1e9);
        for &[t, n] in &points {
            assert!(close(n, logistic(50.0, 1.0, 1000.0, t), 1e-6), "t = {t}");
        }
        // Exponenciála bez omezení by ve stejném čase t = 5 dala 50·e⁵.
        assert!(close(50.0 * 5f64.exp(), 7420.7, 0.05));
    }

    // Dům: k = 0,2 za hodinu (a 0,05 pro dobře izolovaný), venku 15 ± 10 °C.
    #[test]
    fn house_response_matches_guide() {
        let (ratio, lag) = periodic_response(0.2, DAILY_OMEGA);
        assert!(close(10.0 * ratio, 6.07, 0.005));
        assert!(close(lag, 3.51, 0.005));
        let (ratio, lag) = periodic_response(0.05, DAILY_OMEGA);
        assert!(close(10.0 * ratio, 1.88, 0.005));
        assert!(close(lag, 5.28, 0.005));
    }

    // Ustálená odezva spočítaná numericky: maximum ve čtvrtém dni má být o `lag` po 14. hodině
    // a amplituda `ratio`krát menší.
    #[test]
    fn house_numerics_agree_with_formula() {
        let k = 0.2;
        let f = |t: f64, temp: f64| -k * (temp - daily_outside(15.0, 10.0, t));
        let points = ode::solve(f, 0.0, 15.0, 96.0, 96_000, 1e9);
        let last_day: Vec<[f64; 2]> = points.into_iter().filter(|p| p[0] >= 72.0).collect();
        let [t_max, temp_max] = last_day
            .iter()
            .copied()
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        let (ratio, lag) = periodic_response(k, DAILY_OMEGA);
        assert!(close(t_max - 72.0, 14.0 + lag, 0.01));
        assert!(close(temp_max, 15.0 + 10.0 * ratio, 1e-3));
    }

    // Cvičení z lekce 4: dy/dt + 2y = e^(−t), y(0) = 3 ⇒ y = e^(−t) + 2·e^(−2t).
    #[test]
    fn integrating_factor_exercise() {
        let points = ode::solve(|t, y| (-t).exp() - 2.0 * y, 0.0, 3.0, 3.0, 300, 1e9);
        for &[t, y] in &points {
            let exact = (-t).exp() + 2.0 * (-2.0 * t).exp();
            assert!(close(y, exact, 1e-8), "t = {t}");
        }
        // dy/dt = 2t·(1 − y), y(0) = 0 ⇒ y = 1 − e^(−t²).
        let points = ode::solve(|t, y| 2.0 * t * (1.0 - y), 0.0, 0.0, 2.0, 200, 1e9);
        let [t, y] = *points.last().unwrap();
        assert!(close(y, 1.0 - (-t * t).exp(), 1e-8));
        assert!(close(1.0 - (-1f64).exp(), 0.632, 5e-4));
    }
}
