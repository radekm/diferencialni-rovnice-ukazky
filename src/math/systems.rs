//! Soustavy dvou rovnic dx/dt = f(x, y), dy/dt = g(x, y) ve fázové rovině (lekce 5):
//! kroužení, spirála, sedlo a model dravec–kořist (Lotka–Volterra).

use std::f64::consts::PI;

use super::ode;

/// Model dravec–kořist (Lotka–Volterra):
/// dx/dt = a·x − b·x·y (kořist), dy/dt = c·x·y − d·y (dravci).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LotkaVolterra {
    /// Rychlost množení kořisti bez dravců.
    pub a: f64,
    /// Jak účinně dravci loví.
    pub b: f64,
    /// Kolik dravců „vyroste“ ze snědené kořisti.
    pub c: f64,
    /// Rychlost hynutí dravců bez potravy.
    pub d: f64,
}

impl LotkaVolterra {
    /// Výchozí parametry z lekce 5 (zajíci a rysi).
    pub const DEFAULT: Self = Self {
        a: 1.0,
        b: 0.1,
        c: 0.02,
        d: 0.5,
    };

    /// Parametry při rybolovu (lovu), který bere z obou populací stejný podíl ε za rok:
    /// kořist se množí pomaleji (a − ε), dravci hynou rychleji (d + ε).
    pub fn with_fishing(self, epsilon: f64) -> Self {
        Self {
            a: self.a - epsilon,
            d: self.d + epsilon,
            ..self
        }
    }

    /// Rychlosti změny [dx/dt, dy/dt] ve stavu [x, y].
    pub fn velocity(self, [x, y]: [f64; 2]) -> [f64; 2] {
        [self.a * x - self.b * x * y, self.c * x * y - self.d * y]
    }

    /// Rovnovážný stav s kladnými populacemi: (d/c, a/b).
    pub fn equilibrium(self) -> [f64; 2] {
        [self.d / self.c, self.a / self.b]
    }

    /// Veličina, která se podél každé trajektorie nemění:
    /// V = c·x − d·ln x + b·y − a·ln y.
    pub fn conserved(self, [x, y]: [f64; 2]) -> f64 {
        self.c * x - self.d * x.ln() + self.b * y - self.a * y.ln()
    }

    /// Perioda malých kmitů kolem rovnováhy: 2π/√(a·d).
    pub fn small_period(self) -> f64 {
        2.0 * PI / (self.a * self.d).sqrt()
    }
}

/// Vlastnosti jednoho oběhu trajektorie kolem rovnováhy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cycle {
    pub period: f64,
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
    /// Průměrné hodnoty x a y za jeden oběh.
    pub x_mean: f64,
    pub y_mean: f64,
}

/// Krok, se kterým se počítá oběh (v letech).
const CYCLE_STEP: f64 = 0.001;
/// Nejdelší doba, po kterou oběh hledáme.
pub const CYCLE_MAX_TIME: f64 = 500.0;

/// Proč oběh kolem rovnováhy neexistuje nebo ho neznáme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoCycle {
    /// Start leží přímo v rovnováze, nic se nemění.
    AtEquilibrium,
    /// Start nemá obě populace kladné, trajektorie není uzavřená smyčka.
    OutsideQuadrant,
    /// Oběh se do `CYCLE_MAX_TIME` nestihl uzavřít.
    TooLong,
}

/// Spočítá jeden oběh trajektorie z bodu `start` kolem rovnováhy. Oběh pozná podle toho,
/// že úhel průvodiče od rovnováhy k bodu urazí celých 2π.
pub fn cycle(model: LotkaVolterra, start: [f64; 2]) -> Result<Cycle, NoCycle> {
    let [ex, ey] = model.equilibrium();
    if start[0] <= 0.0 || start[1] <= 0.0 {
        return Err(NoCycle::OutsideQuadrant);
    }
    if (start[0] - ex).hypot(start[1] - ey) < 1e-9 {
        return Err(NoCycle::AtEquilibrium);
    }
    let angle = |[x, y]: [f64; 2]| (y - ey).atan2(x - ex);
    let mut state = start;
    let mut t = 0.0;
    let mut turned = 0.0;
    let mut previous_angle = angle(start);
    let mut cycle = Cycle {
        period: 0.0,
        x_min: start[0],
        x_max: start[0],
        y_min: start[1],
        y_max: start[1],
        x_mean: 0.0,
        y_mean: 0.0,
    };
    // Integrály x a y přes čas (lichoběžníky), z nich pak průměry.
    let (mut x_area, mut y_area) = (0.0, 0.0);
    while t < CYCLE_MAX_TIME {
        let next = ode::rk4_step_system(|_, s| model.velocity(s), t, state, CYCLE_STEP);
        let next_angle = angle(next);
        // Změna úhlu převedená do (−π, π].
        let mut delta = next_angle - previous_angle;
        if delta > PI {
            delta -= 2.0 * PI;
        } else if delta <= -PI {
            delta += 2.0 * PI;
        }
        if (turned + delta).abs() >= 2.0 * PI {
            // Oběh skončil uvnitř tohoto kroku: dopočítáme zlomek kroku lineárně.
            let fraction = (2.0 * PI - turned.abs()) / delta.abs();
            let h = fraction * CYCLE_STEP;
            let end: [f64; 2] = std::array::from_fn(|i| state[i] + fraction * (next[i] - state[i]));
            x_area += 0.5 * (state[0] + end[0]) * h;
            y_area += 0.5 * (state[1] + end[1]) * h;
            cycle.period = t + h;
            cycle.x_mean = x_area / cycle.period;
            cycle.y_mean = y_area / cycle.period;
            return Ok(cycle);
        }
        turned += delta;
        x_area += 0.5 * (state[0] + next[0]) * CYCLE_STEP;
        y_area += 0.5 * (state[1] + next[1]) * CYCLE_STEP;
        state = next;
        previous_angle = next_angle;
        t += CYCLE_STEP;
        cycle.x_min = cycle.x_min.min(state[0]);
        cycle.x_max = cycle.x_max.max(state[0]);
        cycle.y_min = cycle.y_min.min(state[1]);
        cycle.y_max = cycle.y_max.max(state[1]);
    }
    Err(NoCycle::TooLong)
}

/// Ukázkové soustavy ve fázové rovině.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlaneSystem {
    /// dx/dt = −y, dy/dt = x
    Rotation,
    /// dx/dt = −0,2·x − y, dy/dt = x − 0,2·y
    Spiral,
    /// dx/dt = x, dy/dt = −y
    Saddle,
    /// Lotka–Volterra s výchozími parametry.
    PredatorPrey,
}

/// Výřez fázové roviny [x_min, x_max] × [y_min, y_max].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneWindow {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
}

impl PlaneSystem {
    pub const ALL: [Self; 4] = [
        Self::Rotation,
        Self::Spiral,
        Self::Saddle,
        Self::PredatorPrey,
    ];

    /// Rychlosti [dx/dt, dy/dt] ve stavu [x, y].
    pub fn velocity(self, [x, y]: [f64; 2]) -> [f64; 2] {
        match self {
            Self::Rotation => [-y, x],
            Self::Spiral => [-0.2 * x - y, x - 0.2 * y],
            Self::Saddle => [x, -y],
            Self::PredatorPrey => LotkaVolterra::DEFAULT.velocity([x, y]),
        }
    }

    /// Zápis soustavy pro uživatelské rozhraní.
    pub fn label(self) -> &'static str {
        match self {
            Self::Rotation => "kroužení: x′ = −y, y′ = x",
            Self::Spiral => "spirála: x′ = −0,2x − y, y′ = x − 0,2y",
            Self::Saddle => "sedlo: x′ = x, y′ = −y",
            Self::PredatorPrey => "dravec–kořist: x′ = x − 0,1xy, y′ = 0,02xy − 0,5y",
        }
    }

    /// Výřez, ve kterém je soustava nejlépe vidět.
    pub fn window(self) -> PlaneWindow {
        match self {
            Self::Rotation | Self::Spiral | Self::Saddle => PlaneWindow {
                x_min: -3.0,
                x_max: 3.0,
                y_min: -3.0,
                y_max: 3.0,
            },
            Self::PredatorPrey => PlaneWindow {
                x_min: 0.0,
                x_max: 80.0,
                y_min: 0.0,
                y_max: 30.0,
            },
        }
    }

    /// Jak dlouho trajektorii kreslíme.
    pub fn duration(self) -> f64 {
        match self {
            Self::Rotation | Self::Spiral => 4.0 * PI,
            Self::Saddle => 4.0,
            Self::PredatorPrey => 30.0,
        }
    }

    /// Rovnovážné stavy soustavy.
    pub fn equilibria(self) -> Vec<[f64; 2]> {
        match self {
            Self::Rotation | Self::Spiral | Self::Saddle => vec![[0.0, 0.0]],
            Self::PredatorPrey => vec![[0.0, 0.0], LotkaVolterra::DEFAULT.equilibrium()],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn equilibria_have_zero_velocity() {
        for system in PlaneSystem::ALL {
            for point in system.equilibria() {
                let [u, v] = system.velocity(point);
                assert!(u.abs() < 1e-12 && v.abs() < 1e-12, "{system:?}");
            }
        }
    }

    // Cvičení z lekce 5: přesná řešení spirály a sedla.
    #[test]
    fn spiral_and_saddle_match_exact_solutions() {
        let f = |_, s| PlaneSystem::Spiral.velocity(s);
        for &(t, [x, y]) in &ode::solve_system(f, 0.0, [1.0, 0.0], 10.0, 1000, 1e9) {
            let r = (-0.2 * t).exp();
            assert!(close(x, r * t.cos(), 1e-9) && close(y, r * t.sin(), 1e-9));
        }
        // Po dvou otáčkách (t = 4π) zbude z poloměru e^(−0,8π).
        assert!(close((-0.8 * PI).exp(), 0.081, 5e-4));
        let f = |_, s| PlaneSystem::Saddle.velocity(s);
        for &(t, [x, y]) in &ode::solve_system(f, 0.0, [0.1, 2.0], 3.0, 300, 1e9) {
            assert!(close(x, 0.1 * t.exp(), 1e-9) && close(y, 2.0 * (-t).exp(), 1e-9));
            // Součin x·y se nemění: trajektorie jsou hyperboly.
            assert!(close(x * y, 0.2, 1e-9));
        }
    }

    // Čísla z textu lekce 5: zajíci a rysi.
    #[test]
    fn predator_prey_matches_guide() {
        let model = LotkaVolterra::DEFAULT;
        assert_eq!(model.equilibrium(), [25.0, 10.0]);
        assert!(close(model.small_period(), 8.89, 0.005));
        let c = cycle(model, [40.0, 10.0]).unwrap();
        assert!(close(c.period, 9.03, 0.005), "{}", c.period);
        assert!(close(c.x_min, 14.3, 0.05) && close(c.x_max, 40.0, 1e-9));
        assert!(close(c.y_min, 6.81, 0.005) && close(c.y_max, 14.05, 0.005));
        // Průměry za oběh jsou přesně rovnováha.
        assert!(close(c.x_mean, 25.0, 1e-3) && close(c.y_mean, 10.0, 1e-3));
        // Malý kmit kolem rovnováhy má periodu skoro 2π/√(ad).
        let small = cycle(model, [25.5, 10.0]).unwrap();
        assert!(close(small.period, model.small_period(), 0.01));
    }

    // Dravci mají maximum asi 1,86 roku po maximu kořisti.
    #[test]
    fn predators_lag_behind_prey() {
        let model = LotkaVolterra::DEFAULT;
        let points = ode::solve_system(|_, s| model.velocity(s), 0.0, [40.0, 10.0], 9.0, 9000, 1e9);
        let (t_peak, _) = points
            .iter()
            .copied()
            .max_by(|a, b| a.1[1].total_cmp(&b.1[1]))
            .unwrap();
        assert!(close(t_peak, 1.86, 0.005), "{t_peak}");
    }

    #[test]
    fn conserved_quantity_is_constant() {
        let model = LotkaVolterra::DEFAULT;
        let start = model.conserved([40.0, 10.0]);
        let points = ode::solve_system(
            |_, s| model.velocity(s),
            0.0,
            [40.0, 10.0],
            30.0,
            30_000,
            1e9,
        );
        for &(_, state) in &points {
            assert!(close(model.conserved(state), start, 1e-9));
        }
    }

    // Volterrův princip: rybolov ε = 0,2 posune průměry na 35 a 8.
    #[test]
    fn fishing_moves_averages() {
        let model = LotkaVolterra::DEFAULT.with_fishing(0.2);
        assert!(close(model.equilibrium()[0], 35.0, 1e-9));
        assert!(close(model.equilibrium()[1], 8.0, 1e-9));
        let c = cycle(model, [40.0, 10.0]).unwrap();
        assert!(close(c.x_mean, 35.0, 1e-3) && close(c.y_mean, 8.0, 1e-3));
        assert!(close(c.period, 8.45, 0.005), "{}", c.period);
    }

    // Cvičení z lekce 5: lov ε = 0,5 ⇒ průměrně 50 zajíců a 5 rysů; linearizace kolem (25, 10).
    #[test]
    fn exercise_numbers_match_guide() {
        let fished = LotkaVolterra::DEFAULT.with_fishing(0.5);
        assert!(close(fished.equilibrium()[0], 50.0, 1e-9));
        assert!(close(fished.equilibrium()[1], 5.0, 1e-9));
        let m = LotkaVolterra::DEFAULT;
        let [ex, ey] = m.equilibrium();
        // du/dt ≈ −b·x*·v, dv/dt ≈ c·y*·u
        assert!(close(m.b * ex, 2.5, 1e-12) && close(m.c * ey, 0.2, 1e-12));
        assert!(close(
            (m.b * ex * m.c * ey).sqrt(),
            (m.a * m.d).sqrt(),
            1e-12
        ));
        // Stav (25, 5): zajíci přibývají rychlostí 12,5, rysi se nemění.
        assert_eq!(m.velocity([25.0, 5.0]), [12.5, 0.0]);
    }

    #[test]
    fn missing_cycle_has_reason() {
        let model = LotkaVolterra::DEFAULT;
        assert_eq!(cycle(model, [25.0, 10.0]), Err(NoCycle::AtEquilibrium));
        assert_eq!(cycle(model, [25.0, 0.0]), Err(NoCycle::OutsideQuadrant));
        // Obří první vlna dravců stlačí kořist skoro na nulu a ta se vzpamatovává celá staletí.
        let slow = LotkaVolterra {
            a: 0.2,
            b: 0.3,
            c: 0.02,
            d: 0.1,
        };
        assert_eq!(cycle(slow, [100.0, 40.0]), Err(NoCycle::TooLong));
    }
}
