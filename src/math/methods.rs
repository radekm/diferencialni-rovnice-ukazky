//! Srovnání numerických metod (lekce 8): Euler, Heun a Runge–Kutta 4. řádu, jejich chyba,
//! řád a stabilita.

use super::{euler, ode};

/// Numerická metoda pro rovnici dy/dt = f(t, y).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Euler,
    Heun,
    Rk4,
}

impl Method {
    pub const ALL: [Self; 3] = [Self::Euler, Self::Heun, Self::Rk4];

    pub fn label(self) -> &'static str {
        match self {
            Self::Euler => "Euler",
            Self::Heun => "Heun",
            Self::Rk4 => "RK4",
        }
    }

    /// Kolikrát metoda za jeden krok spočítá pravou stranu f.
    pub fn evaluations_per_step(self) -> usize {
        match self {
            Self::Euler => 1,
            Self::Heun => 2,
            Self::Rk4 => 4,
        }
    }

    /// Řád metody: chyba je zhruba úměrná h^řád.
    pub fn order(self) -> u32 {
        match self {
            Self::Euler => 1,
            Self::Heun => 2,
            Self::Rk4 => 4,
        }
    }

    /// Jeden krok délky h z bodu (t, y).
    pub fn step(self, f: impl Fn(f64, f64) -> f64, t: f64, y: f64, h: f64) -> f64 {
        match self {
            Self::Euler => euler::euler_step(f, t, y, h),
            Self::Heun => heun_step(f, t, y, h),
            Self::Rk4 => ode::rk4_step(f, t, y, h),
        }
    }

    /// Řešení z (t0, y0) do `t_end` zadaným počtem stejně dlouhých kroků. Vrací všechny body.
    pub fn solve(
        self,
        f: impl Fn(f64, f64) -> f64,
        t0: f64,
        y0: f64,
        t_end: f64,
        steps: usize,
    ) -> Vec<[f64; 2]> {
        let h = (t_end - t0) / steps as f64;
        let mut points = Vec::with_capacity(steps + 1);
        let mut y = y0;
        points.push([t0, y0]);
        for i in 0..steps {
            let t = t0 + h * i as f64;
            y = self.step(&f, t, y, h);
            points.push([t + h, y]);
        }
        points
    }
}

/// Jeden krok Heunovy metody: Eulerem odhadneme konec kroku, spočítáme sklon tam a krok
/// uděláme s průměrem sklonu na začátku a na konci (lichoběžník).
pub fn heun_step(f: impl Fn(f64, f64) -> f64, t: f64, y: f64, h: f64) -> f64 {
    let start_slope = f(t, y);
    let end_slope = f(t + h, y + h * start_slope);
    y + h * 0.5 * (start_slope + end_slope)
}

/// Ukázkové rovnice s přesným řešením.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestEquation {
    /// dy/dt = y, y(0) = 1, do t = 1: přesně e^t.
    Growth,
    /// dy/dt = t − y, y(0) = 2, do t = 3: přesně t − 1 + 3e^(−t).
    TMinusY,
    /// dy/dt = −20·y, y(0) = 1, do t = 1: přesně e^(−20t).
    FastDecay,
}

impl TestEquation {
    pub const ALL: [Self; 3] = [Self::Growth, Self::TMinusY, Self::FastDecay];

    pub fn label(self) -> &'static str {
        match self {
            Self::Growth => "dy/dt = y, y(0) = 1",
            Self::TMinusY => "dy/dt = t − y, y(0) = 2",
            Self::FastDecay => "dy/dt = −20·y, y(0) = 1",
        }
    }

    pub fn rate(self, t: f64, y: f64) -> f64 {
        match self {
            Self::Growth => y,
            Self::TMinusY => t - y,
            Self::FastDecay => -20.0 * y,
        }
    }

    pub fn initial(self) -> f64 {
        match self {
            Self::Growth | Self::FastDecay => 1.0,
            Self::TMinusY => 2.0,
        }
    }

    /// Konec časového intervalu.
    pub fn end(self) -> f64 {
        match self {
            Self::Growth | Self::FastDecay => 1.0,
            Self::TMinusY => 3.0,
        }
    }

    pub fn exact(self, t: f64) -> f64 {
        match self {
            Self::Growth => t.exp(),
            Self::TMinusY => t - 1.0 + 3.0 * (-t).exp(),
            Self::FastDecay => (-20.0 * t).exp(),
        }
    }

    /// Numerické řešení zvolenou metodou s `steps` kroky.
    pub fn solve(self, method: Method, steps: usize) -> Vec<[f64; 2]> {
        method.solve(
            |t, y| self.rate(t, y),
            0.0,
            self.initial(),
            self.end(),
            steps,
        )
    }

    /// Absolutní chyba na konci intervalu.
    pub fn error(self, method: Method, steps: usize) -> f64 {
        // `solve` vrací vždy aspoň počáteční bod, takže chyba nastat nemůže.
        let [t, y] = *self
            .solve(method, steps)
            .last()
            .expect("solution contains the initial point");
        (y - self.exact(t)).abs()
    }
}

/// Odhad řádu z chyb při dvou různých krocích: sklon přímky v log–log grafu.
pub fn estimated_order(step_a: f64, error_a: f64, step_b: f64, error_b: f64) -> f64 {
    (error_a / error_b).log10() / (step_a / step_b).log10()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    fn relative(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance * b.abs()
    }

    // Tabulka chyb z lekce 8: dy/dt = y, y(0) = 1, chyba v t = 1.
    #[test]
    fn growth_errors_match_guide() {
        let eq = TestEquation::Growth;
        let rows = [
            (4, 0.2769, 0.02343, 7.19e-5),
            (10, 0.1245, 0.004201, 2.084e-6),
            (100, 0.01347, 4.497e-5, 2.246e-10),
            (1000, 0.001358, 4.527e-7, 2.04e-14),
        ];
        for (steps, euler, heun, rk4) in rows {
            assert!(
                relative(eq.error(Method::Euler, steps), euler, 1e-3),
                "{steps}"
            );
            assert!(
                relative(eq.error(Method::Heun, steps), heun, 1e-3),
                "{steps}"
            );
            // Při tisíci krocích RK4 už rozhodují zaokrouhlovací chyby, stačí řádově.
            let tolerance = if steps == 1000 { 0.1 } else { 1e-3 };
            assert!(
                relative(eq.error(Method::Rk4, steps), rk4, tolerance),
                "{steps}"
            );
        }
    }

    // Stejná cena: 40 vyhodnocení f.
    #[test]
    fn equal_cost_matches_guide() {
        let eq = TestEquation::Growth;
        assert!(relative(eq.error(Method::Euler, 40), 0.0332, 1e-3));
        assert!(relative(eq.error(Method::Heun, 20), 0.001091, 1e-3));
        assert!(relative(eq.error(Method::Rk4, 10), 2.084e-6, 1e-3));
    }

    #[test]
    fn orders_match_theory() {
        let eq = TestEquation::TMinusY;
        for method in Method::ALL {
            let (h1, h2) = (3.0 / 30.0, 3.0 / 60.0);
            let order = estimated_order(h1, eq.error(method, 30), h2, eq.error(method, 60));
            assert!(
                close(order, f64::from(method.order()), 0.1),
                "{method:?}: {order}"
            );
        }
        // Odhad řádu z tabulky pro Eulera: z 0,01347 na 0,001358 při desetkrát kratším kroku.
        assert!(close(
            estimated_order(0.01, 0.01347, 0.001, 0.001358),
            1.0,
            0.01
        ));
    }

    // Lekce 8: Euler na dy/dt = −20y s krokem 0,125 „vybuchne“.
    #[test]
    fn fast_decay_stability_matches_guide() {
        let eq = TestEquation::FastDecay;
        let [_, y] = *eq.solve(Method::Euler, 8).last().unwrap();
        assert!(close(y, 1.5f64.powi(8), 1e-9));
        assert!(close(y, 25.63, 0.005));
        assert!(close(eq.exact(1.0), 2.06e-9, 5e-12));
        // S krokem 0,1 je faktor 1 − 20·0,1 = −1: hodnota jen přeskakuje mezi 1 a −1.
        let points = eq.solve(Method::Euler, 10);
        assert!(points.iter().all(|p| close(p[1].abs(), 1.0, 1e-12)));
        // S krokem 0,0625 je faktor −0,25: stabilní.
        let [_, y] = *eq.solve(Method::Euler, 16).last().unwrap();
        assert!(y.abs() < 1e-9);
        // RK4 s krokem 0,125 zůstane malé.
        let [_, y] = *eq.solve(Method::Rk4, 8).last().unwrap();
        assert!(close(y, 0.0313, 5e-5));
    }

    // Heunův krok pro dy/dt = y násobí hodnotu 1 + h + h²/2.
    #[test]
    fn heun_factor_for_growth() {
        let h = 0.1;
        assert!(close(
            heun_step(|_, y| y, 0.0, 1.0, h),
            1.0 + h + h * h / 2.0,
            1e-15
        ));
        assert!(close(
            ode::rk4_step(|_, y| y, 0.0, 1.0, h),
            1.0 + h + h * h / 2.0 + h.powi(3) / 6.0 + h.powi(4) / 24.0,
            1e-15
        ));
    }

    // Další čísla z textu a cvičení lekce 8.
    #[test]
    fn exercises_match_guide() {
        // Heun na dy/dt = −20y s krokem 0,125 také vybuchne: faktor 1,625.
        let eq = TestEquation::FastDecay;
        let [_, y] = *eq.solve(Method::Heun, 8).last().unwrap();
        assert!(close(y, 1.625f64.powi(8), 1e-9) && close(y, 48.62, 0.005));
        // Hranice stability RK4 pro dy/dt = −20y: asi h = 0,139.
        let rk4_factor = |h: f64| ode::rk4_step(|_, y| -20.0 * y, 0.0, 1.0, h);
        assert!(rk4_factor(0.139).abs() < 1.0 && rk4_factor(0.14).abs() > 1.0);
        // Cvičení 1: jeden Heunův krok h = 0,5 pro dy/dt = y.
        assert!(close(heun_step(|_, y| y, 0.0, 1.0, 0.5), 1.625, 1e-15));
        assert!(close(0.5f64.exp(), 1.6487, 5e-5));
        // Cvičení 3: kolik kroků na chybu 10⁻⁶ (C ≈ 1,358 pro Eulera, asi 1,36 milionu kroků).
        let growth = TestEquation::Growth;
        assert!(growth.error(Method::Euler, 1_360_000) < 1.0e-6);
        assert!(growth.error(Method::Euler, 1_300_000) > 1.0e-6);
        // Odhad C·n⁻⁴ s C = 2,084·10⁻⁶·10⁴ dá n ≈ 12; přesně 12 kroků dá 1,02·10⁻⁶, stačí 13.
        assert!(close((2.084e-6 * 1e4 / 1e-6f64).powf(0.25), 12.0, 0.05));
        assert!(close(growth.error(Method::Rk4, 12), 1.02e-6, 5e-9));
        assert!(growth.error(Method::Rk4, 13) < 1.0e-6);
        // Cvičení 6: Heun na kroužení zvětší r² každým krokem (1 + h⁴/4)-krát;
        // za otáčku (63 kroků s h = 0,1) vzroste r asi 1,0008-krát.
        let h = 0.1f64;
        let (x, y) = (1.0, 0.0);
        let (kx1, ky1) = (-y, x);
        let (px, py) = (x + h * kx1, y + h * ky1);
        let (kx2, ky2) = (-py, px);
        let (nx, ny) = (x + h / 2.0 * (kx1 + kx2), y + h / 2.0 * (ky1 + ky2));
        assert!(close(nx * nx + ny * ny, 1.0 + h.powi(4) / 4.0, 1e-15));
        assert!(close((1.0 + h.powi(4) / 4.0).powf(31.5), 1.0008, 5e-5));
    }
}
