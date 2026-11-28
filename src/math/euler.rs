//! Eulerova metoda (lekce 2): z bodu (t, y) uděláme krok Δt ve směru, který předepisuje
//! rovnice, tedy y ← y + f(t, y)·Δt.

/// Jeden krok Eulerovy metody s délkou kroku `h`.
pub fn euler_step(f: impl Fn(f64, f64) -> f64, t: f64, y: f64, h: f64) -> f64 {
    y + f(t, y) * h
}

/// Eulerova metoda z bodu (t0, y0) do času `t_end` s krokem přibližně `h`. Krok se upraví
/// tak, aby se do `t_end` vešel celý počet kroků. Vrací všechny body včetně počátečního.
pub fn euler(f: impl Fn(f64, f64) -> f64, t0: f64, y0: f64, t_end: f64, h: f64) -> Vec<[f64; 2]> {
    let steps = step_count(t0, t_end, h);
    let h = (t_end - t0) / steps as f64;
    let mut points = Vec::with_capacity(steps + 1);
    let mut y = y0;
    points.push([t0, y0]);
    for i in 0..steps {
        let t = t0 + h * i as f64;
        y = euler_step(&f, t, y, h);
        points.push([t + h, y]);
    }
    points
}

/// Kolik kroků délky zhruba `h` se vejde mezi `t0` a `t_end` (aspoň jeden).
pub fn step_count(t0: f64, t_end: f64, h: f64) -> usize {
    ((t_end - t0).abs() / h).round().max(1.0) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tabulka z lekce 2: dy/dt = y, y(0) = 1, hodnota v t = 1 je (1 + Δt)^(1/Δt).
    #[test]
    fn exponential_matches_guide_table() {
        for (h, expected) in [
            (1.0, 2.0),
            (0.5, 2.25),
            (0.25, 2.441_406_25),
            (0.1, 2.593_742_460_1),
            (0.01, 2.704_813_829_421_5),
        ] {
            let points = euler(|_, y| y, 0.0, 1.0, 1.0, h);
            let [t, y] = *points.last().unwrap();
            assert!((t - 1.0).abs() < 1e-12);
            assert!((y - expected).abs() < 1e-9, "h = {h}: {y}");
        }
    }

    // Cvičení 1 z lekce 2: dy/dt = t − y, y(0) = 2, Δt = 0,5.
    #[test]
    fn t_minus_y_matches_guide() {
        let points = euler(|t, y| t - y, 0.0, 2.0, 1.0, 0.5);
        assert_eq!(points, vec![[0.0, 2.0], [0.5, 1.0], [1.0, 0.75]]);
        let [_, y] = *euler(|t, y| t - y, 0.0, 2.0, 1.0, 0.1).last().unwrap();
        assert!((y - 1.046_035_320_3).abs() < 1e-9);
    }

    #[test]
    fn error_halves_with_step() {
        // Metoda prvního řádu: poloviční krok ⇒ zhruba poloviční chyba.
        let error = |h| {
            (std::f64::consts::E - euler(|_, y| y, 0.0, 1.0, 1.0, h)[(1.0 / h) as usize][1]).abs()
        };
        let ratio = error(0.01) / error(0.005);
        assert!((ratio - 2.0).abs() < 0.05, "{ratio}");
    }
}
