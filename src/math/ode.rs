//! Numerické řešení obyčejných diferenciálních rovnic prvního řádu dy/dt = f(t, y)
//! a soustav takových rovnic (lekce 5).
//!
//! Zatím jen metoda Runge–Kutta 4. řádu, kterou program kreslí „přesná“ řešení.
//! Jak funguje, vysvětlí lekce 8; jednodušší Eulerovu metodu lekce 2.

/// Jeden krok metody Runge–Kutta 4. řádu z bodu (t, y) s krokem h.
pub fn rk4_step(f: impl Fn(f64, f64) -> f64, t: f64, y: f64, h: f64) -> f64 {
    let k1 = f(t, y);
    let k2 = f(t + h / 2.0, y + h / 2.0 * k1);
    let k3 = f(t + h / 2.0, y + h / 2.0 * k2);
    let k4 = f(t + h, y + h * k3);
    y + h / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4)
}

/// Vyřeší rovnici z počátečního bodu (t0, y0) do času `t_end` (ten může být i menší než t0,
/// pak se počítá pozpátku v čase) zadaným počtem kroků. Výpočet skončí dřív, pokud
/// řešení uteče mimo |y| ≤ `y_limit` nebo přestane být konečné.
pub fn solve(
    f: impl Fn(f64, f64) -> f64,
    t0: f64,
    y0: f64,
    t_end: f64,
    steps: usize,
    y_limit: f64,
) -> Vec<[f64; 2]> {
    let h = (t_end - t0) / steps as f64;
    let mut points = Vec::with_capacity(steps + 1);
    let (mut t, mut y) = (t0, y0);
    points.push([t, y]);
    for i in 1..=steps {
        y = rk4_step(&f, t, y, h);
        // Čas počítáme z indexu, aby se nesčítaly zaokrouhlovací chyby.
        t = t0 + h * i as f64;
        if !y.is_finite() {
            break;
        }
        points.push([t, y]);
        if y.abs() > y_limit {
            break;
        }
    }
    points
}

/// Stav soustavy N rovnic v jednom čase: (t, [y₁, …, y_N]).
pub type SystemPoint<const N: usize> = (f64, [f64; N]);

/// Součet `y + h·k` po složkách.
fn add_scaled<const N: usize>(y: [f64; N], h: f64, k: [f64; N]) -> [f64; N] {
    std::array::from_fn(|i| y[i] + h * k[i])
}

/// Jeden krok metody Runge–Kutta 4. řádu pro soustavu dy/dt = f(t, y), kde y je vektor.
/// Je to přesně stejný postup jako pro jednu rovnici, jen se počítá se všemi složkami naráz.
pub fn rk4_step_system<const N: usize>(
    f: impl Fn(f64, [f64; N]) -> [f64; N],
    t: f64,
    y: [f64; N],
    h: f64,
) -> [f64; N] {
    let k1 = f(t, y);
    let k2 = f(t + h / 2.0, add_scaled(y, h / 2.0, k1));
    let k3 = f(t + h / 2.0, add_scaled(y, h / 2.0, k2));
    let k4 = f(t + h, add_scaled(y, h, k3));
    std::array::from_fn(|i| y[i] + h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]))
}

/// Vyřeší soustavu z počátečního stavu `y0` v čase `t0` do času `t_end` zadaným počtem kroků.
/// Výpočet skončí dřív, pokud některá složka přesáhne v absolutní hodnotě `limit`
/// nebo přestane být konečná.
pub fn solve_system<const N: usize>(
    f: impl Fn(f64, [f64; N]) -> [f64; N],
    t0: f64,
    y0: [f64; N],
    t_end: f64,
    steps: usize,
    limit: f64,
) -> Vec<SystemPoint<N>> {
    let h = (t_end - t0) / steps as f64;
    let mut points = Vec::with_capacity(steps + 1);
    let mut y = y0;
    points.push((t0, y));
    for i in 1..=steps {
        y = rk4_step_system(&f, t0 + h * (i - 1) as f64, y, h);
        if y.iter().any(|v| !v.is_finite()) {
            break;
        }
        points.push((t0 + h * i as f64, y));
        if y.iter().any(|v| v.abs() > limit) {
            break;
        }
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exponential_growth_matches_exact_solution() {
        // dy/dt = 0,5·y, y(0) = 2  ⇒  y = 2·e^(0,5 t)
        let points = solve(|_, y| 0.5 * y, 0.0, 2.0, 4.0, 400, 1e9);
        let [t, y] = *points.last().unwrap();
        assert!((t - 4.0).abs() < 1e-12);
        assert!((y - 2.0 * (0.5f64 * 4.0).exp()).abs() < 1e-9);
    }

    #[test]
    fn backward_in_time() {
        // Stejná rovnice pozpátku: y(−2) = 2·e^(−1).
        let points = solve(|_, y| 0.5 * y, 0.0, 2.0, -2.0, 200, 1e9);
        let [t, y] = *points.last().unwrap();
        assert!((t + 2.0).abs() < 1e-12);
        assert!((y - 2.0 * (-1.0f64).exp()).abs() < 1e-10);
    }

    #[test]
    fn t_minus_y_matches_exact_solution() {
        // dy/dt = t − y, y(0) = 2  ⇒  y = t − 1 + 3·e^(−t)
        let points = solve(|t, y| t - y, 0.0, 2.0, 3.0, 300, 1e9);
        for &[t, y] in &points {
            let exact = t - 1.0 + 3.0 * (-t).exp();
            assert!((y - exact).abs() < 1e-9, "t = {t}");
        }
    }

    // Cvičení 2 z lekce 1: řešení dy/dt = t − y s y(0) = 2 má minimum v t = ln 3, y = ln 3.
    #[test]
    fn t_minus_y_minimum_matches_guide() {
        let points = solve(|t, y| t - y, 0.0, 2.0, 3.0, 30_000, 1e9);
        let [t_min, y_min] = points
            .iter()
            .copied()
            .min_by(|a, b| a[1].total_cmp(&b[1]))
            .unwrap();
        assert!((t_min - 3f64.ln()).abs() < 1e-3);
        assert!((y_min - 3f64.ln()).abs() < 1e-6);
    }

    // Cvičení 1 a 4 z lekce 1.
    #[test]
    fn growth_values_match_guide() {
        let [_, y] = *solve(|_, y| 0.5 * y, 0.0, 3.0, 2.0, 200, 1e9)
            .last()
            .unwrap();
        assert!((y - 8.154_845).abs() < 1e-5);
        let [_, y] = *solve(|_, y| 0.05 * y, 0.0, 1000.0, 10.0, 200, 1e9)
            .last()
            .unwrap();
        assert!((y - 1648.721).abs() < 1e-3);
    }

    #[test]
    fn stops_when_solution_escapes() {
        // dy/dt = y² s y(0) = 1 má řešení 1/(1 − t), které v t = 1 uteče do nekonečna.
        let points = solve(|_, y| y * y, 0.0, 1.0, 2.0, 2000, 100.0);
        let [t, y] = *points.last().unwrap();
        assert!(t < 1.0 && y > 100.0);
    }

    #[test]
    fn rotation_system_matches_exact_solution() {
        // dx/dt = −y, dy/dt = x, (x, y)(0) = (1, 0)  ⇒  x = cos t, y = sin t.
        let points = solve_system(|_, [x, y]| [-y, x], 0.0, [1.0, 0.0], 10.0, 1000, 1e9);
        for &(t, [x, y]) in &points {
            assert!(
                (x - t.cos()).abs() < 1e-9 && (y - t.sin()).abs() < 1e-9,
                "t = {t}"
            );
        }
    }

    #[test]
    fn system_with_time_dependence() {
        // Soustava z jedné rovnice dy/dt = t − y musí dát totéž co `solve`.
        let single = solve(|t, y| t - y, 0.0, 2.0, 3.0, 300, 1e9);
        let system = solve_system(|t, [y]| [t - y], 0.0, [2.0], 3.0, 300, 1e9);
        for (a, b) in single.iter().zip(&system) {
            assert!((a[0] - b.0).abs() < 1e-12 && (a[1] - b.1[0]).abs() < 1e-12);
        }
    }
}
