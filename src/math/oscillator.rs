//! Závaží na pružině (lekce 7): m·x″ + c·x′ + k·x = 0. Převedeno na soustavu prvního řádu
//! dx/dt = v, dv/dt = (−k·x − c·v)/m.

use super::ode::{self, SystemPoint};

/// Parametry oscilátoru.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oscillator {
    /// Hmotnost závaží m (kg).
    pub mass: f64,
    /// Tuhost pružiny k (N/m).
    pub stiffness: f64,
    /// Tlumení c (kg/s): brzdná síla je −c·v.
    pub damping: f64,
}

/// Druh pohybu podle síly tlumení.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regime {
    /// Bez tlumení: kmitá věčně.
    Undamped,
    /// Slabé tlumení: kmitá a rozkmit se zmenšuje.
    Underdamped,
    /// Kritické tlumení: nejslabší tlumení, při kterém závaží nepřekmitne.
    Critical,
    /// Silné tlumení: plíží se k rovnováze bez kmitání.
    Overdamped,
}

impl Regime {
    pub fn label(self) -> &'static str {
        match self {
            Self::Undamped => "bez tlumení: kmitá věčně",
            Self::Underdamped => "slabé tlumení: tlumené kmity",
            Self::Critical => "kritické tlumení",
            Self::Overdamped => "silné tlumení: bez kmitů",
        }
    }
}

/// Relativní tolerance, se kterou považujeme tlumení za kritické.
const CRITICAL_TOLERANCE: f64 = 1e-9;

impl Oscillator {
    /// Úhlová frekvence netlumených kmitů ω₀ = √(k/m).
    pub fn omega0(self) -> f64 {
        (self.stiffness / self.mass).sqrt()
    }

    /// Perioda netlumených kmitů T = 2π·√(m/k).
    pub fn period(self) -> f64 {
        2.0 * std::f64::consts::PI / self.omega0()
    }

    /// Rychlost útlumu α = c/(2m): rozkmit slábne jako e^(−α t).
    pub fn decay_rate(self) -> f64 {
        self.damping / (2.0 * self.mass)
    }

    /// Kritické tlumení c = 2·√(k·m).
    pub fn critical_damping(self) -> f64 {
        2.0 * (self.stiffness * self.mass).sqrt()
    }

    pub fn regime(self) -> Regime {
        let critical = self.critical_damping();
        if self.damping == 0.0 {
            Regime::Undamped
        } else if (self.damping - critical).abs() <= CRITICAL_TOLERANCE * critical {
            Regime::Critical
        } else if self.damping < critical {
            Regime::Underdamped
        } else {
            Regime::Overdamped
        }
    }

    /// Úhlová frekvence tlumených kmitů ω_d = √(ω₀² − α²) (jen pro slabé tlumení).
    pub fn damped_omega(self) -> Option<f64> {
        let squared = self.omega0().powi(2) - self.decay_rate().powi(2);
        (squared > 0.0).then(|| squared.sqrt())
    }

    /// Rychlosti změny [dx/dt, dv/dt] ve stavu [x, v].
    pub fn velocity(self, [x, v]: [f64; 2]) -> [f64; 2] {
        [v, (-self.stiffness * x - self.damping * v) / self.mass]
    }

    /// Celková energie: pohybová ½·m·v² plus energie pružiny ½·k·x².
    pub fn energy(self, [x, v]: [f64; 2]) -> f64 {
        0.5 * self.mass * v * v + 0.5 * self.stiffness * x * x
    }

    /// Numerické řešení (RK4) od stavu [x0, v0] do času `t_end`.
    pub fn simulate(self, start: [f64; 2], t_end: f64, steps: usize) -> Vec<SystemPoint<2>> {
        ode::solve_system(
            |_, state| self.velocity(state),
            0.0,
            start,
            t_end,
            steps,
            f64::INFINITY,
        )
    }

    /// Přesná poloha v čase t podle vzorců z lekce 7.
    pub fn exact_position(self, [x0, v0]: [f64; 2], t: f64) -> f64 {
        let alpha = self.decay_rate();
        match self.regime() {
            Regime::Undamped | Regime::Underdamped => {
                // Pro slabé tlumení ω_d vždy existuje.
                let omega = self.damped_omega().unwrap_or(self.omega0());
                let b = (v0 + alpha * x0) / omega;
                (-alpha * t).exp() * (x0 * (omega * t).cos() + b * (omega * t).sin())
            }
            Regime::Critical => (x0 + (v0 + alpha * x0) * t) * (-alpha * t).exp(),
            Regime::Overdamped => {
                let root = (alpha * alpha - self.omega0().powi(2)).sqrt();
                let (l1, l2) = (-alpha + root, -alpha - root);
                let c1 = (v0 - l2 * x0) / (l1 - l2);
                let c2 = x0 - c1;
                c1 * (l1 * t).exp() + c2 * (l2 * t).exp()
            }
        }
    }
}

/// Od kdy zůstává výchylka natrvalo menší než `tolerance` (podle numerického řešení
/// do času `t_end`). Vrací `None`, pokud se do té doby neustálí.
pub fn settling_time(
    oscillator: Oscillator,
    start: [f64; 2],
    tolerance: f64,
    t_end: f64,
    steps: usize,
) -> Option<f64> {
    let points = oscillator.simulate(start, t_end, steps);
    match points.iter().rposition(|&(_, [x, _])| x.abs() > tolerance) {
        // Výchylka byla celou dobu malá.
        None => Some(0.0),
        Some(last_outside) => points.get(last_outside + 1).map(|&(t, _)| t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    fn spring(damping: f64) -> Oscillator {
        Oscillator {
            mass: 1.0,
            stiffness: 4.0,
            damping,
        }
    }

    const START: [f64; 2] = [0.2, 0.0];

    #[test]
    fn exact_solutions_match_numerics() {
        for (damping, start) in [
            (0.0, START),
            (0.4, START),
            (4.0, START),
            (10.0, START),
            (1.0, [0.0, 1.0]),
            (6.0, [-0.3, 0.5]),
        ] {
            let osc = spring(damping);
            for &(t, [x, _]) in &osc.simulate(start, 10.0, 10_000) {
                assert!(
                    close(x, osc.exact_position(start, t), 1e-9),
                    "c = {damping}, t = {t}"
                );
            }
        }
    }

    // Čísla z textu lekce 7: m = 1 kg, k = 4 N/m, x(0) = 0,2 m, v(0) = 0.
    #[test]
    fn undamped_numbers_match_guide() {
        let osc = spring(0.0);
        assert!(close(osc.omega0(), 2.0, 1e-12));
        assert!(close(osc.period(), std::f64::consts::PI, 1e-12));
        assert!(close(osc.energy(START), 0.08, 1e-12));
        // Největší rychlost z energie: ½·m·v² = 0,08 ⇒ v = 0,4 m/s = ω·x0.
        assert!(close(
            (2.0 * osc.energy(START) / osc.mass).sqrt(),
            0.4,
            1e-12
        ));
        // Energie se zachovává.
        for &(_, state) in &osc.simulate(START, 20.0, 20_000) {
            assert!(close(osc.energy(state), 0.08, 1e-9));
        }
        // Po půl periodě je závaží na druhé straně, po celé zpátky.
        assert!(close(
            osc.exact_position(START, osc.period() / 2.0),
            -0.2,
            1e-12
        ));
        assert!(close(osc.exact_position(START, osc.period()), 0.2, 1e-12));
    }

    #[test]
    fn damped_numbers_match_guide() {
        let osc = spring(0.4);
        assert_eq!(osc.regime(), Regime::Underdamped);
        assert!(close(osc.decay_rate(), 0.2, 1e-12));
        let omega = osc.damped_omega().unwrap();
        assert!(close(omega, 1.99, 0.005));
        let period = 2.0 * std::f64::consts::PI / omega;
        assert!(close(period, 3.157, 5e-4));
        // Za jednu periodu klesne rozkmit na e^(−α T) ≈ 0,53.
        assert!(close((-0.2 * period).exp(), 0.532, 5e-4));
        // Obálka v čase 10 s: 0,2·e^(−2) ≈ 0,027 m.
        assert!(close(0.2 * (-2f64).exp(), 0.027, 5e-4));
        // V čase 2 s zbývá zhruba polovina energie (0,03994 J z 0,08 J).
        let (_, state) = *osc.simulate(START, 2.0, 2000).last().unwrap();
        assert!(close(osc.energy(state), 0.03994, 5e-6));
        // Energie ubývá: dE/dt = −c·v².
        let points = osc.simulate(START, 1.0, 10_000);
        for w in points.windows(2) {
            let (t0, s0) = w[0];
            let (t1, s1) = w[1];
            let rate = (osc.energy(s1) - osc.energy(s0)) / (t1 - t0);
            let v = 0.5 * (s0[1] + s1[1]);
            assert!(close(rate, -0.4 * v * v, 1e-4));
        }
    }

    #[test]
    fn critical_and_overdamped_match_guide() {
        assert!(close(spring(0.0).critical_damping(), 4.0, 1e-12));
        assert_eq!(spring(4.0).regime(), Regime::Critical);
        assert_eq!(spring(10.0).regime(), Regime::Overdamped);
        // Kritické: x = (0,2 + 0,4·t)·e^(−2t).
        for t in [0.0f64, 0.5, 1.0, 3.0] {
            let expected = (0.2 + 0.4 * t) * (-2.0 * t).exp();
            assert!(close(spring(4.0).exact_position(START, t), expected, 1e-12));
        }
        // Silné tlumení c = 10: kořeny λ = −5 ± √21.
        assert!(close(-5.0 + 21f64.sqrt(), -0.417, 5e-4));
        assert!(close(-5.0 - 21f64.sqrt(), -9.583, 5e-4));
    }

    // Doba ustálení na 1 % (2 mm) pro různá tlumení: text lekce 7 a cvičení.
    #[test]
    fn settling_times_match_guide() {
        let settle = |c| settling_time(spring(c), START, 0.002, 30.0, 60_000).unwrap();
        assert!(close(settle(2.0), 4.39, 0.005));
        assert!(close(settle(3.4), 2.23, 0.005));
        assert!(close(settle(4.0), 3.32, 0.005));
        assert!(close(settle(10.0), 11.14, 0.005));
        // Program počítá do 60 s s krokem 0,001 s.
        let weak = settling_time(spring(0.4), START, 0.002, 60.0, 60_000).unwrap();
        assert!(close(weak, 22.40, 0.005), "{weak}");
        // Při c = 3,4 závaží jednou maličko překmitne: nejmenší poloha asi −1,26 mm.
        let min = spring(3.4)
            .simulate(START, 10.0, 10_000)
            .iter()
            .fold(f64::INFINITY, |m, &(_, [x, _])| m.min(x));
        assert!(close(min, -0.00126, 5e-6));
        // Bez tlumení se neustálí nikdy.
        assert!(settling_time(spring(0.0), START, 0.002, 30.0, 60_000).is_none());
    }

    // Cvičení z lekce 7.
    #[test]
    fn exercises_match_guide() {
        // 1: x″ = −9x, x(0) = 0, v(0) = 0,6 ⇒ x = 0,2·sin 3t, T = 2π/3.
        let osc = Oscillator {
            mass: 1.0,
            stiffness: 9.0,
            damping: 0.0,
        };
        for t in [0.3f64, 1.0, 2.5] {
            assert!(close(
                osc.exact_position([0.0, 0.6], t),
                0.2 * (3.0 * t).sin(),
                1e-12
            ));
        }
        assert!(close(osc.period(), 2.09, 0.005));
        // 2: kolo auta, m = 250 kg, k = 25 000 N/m.
        let car = Oscillator {
            mass: 250.0,
            stiffness: 25_000.0,
            damping: 0.0,
        };
        assert!(close(car.omega0(), 10.0, 1e-12));
        assert!(close(car.period(), 0.628, 5e-4));
        assert!(close(car.critical_damping(), 5000.0, 1e-9));
        // 3: kritické tlumení, x = t·e^(−2t) (x(0) = 0, v(0) = 1).
        let critical = spring(4.0);
        for t in [0.2f64, 1.0, 3.0] {
            assert!(close(
                critical.exact_position([0.0, 1.0], t),
                t * (-2.0 * t).exp(),
                1e-12
            ));
        }
        // 6: sekundové kyvadlo, L = g·(T/2π)² pro T = 2 s.
        let g = 9.81;
        assert!(close(g / std::f64::consts::PI.powi(2), 0.994, 5e-4));
    }
}
