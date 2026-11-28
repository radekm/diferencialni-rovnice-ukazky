//! Model SIR pro šíření nemoci (lekce 6). Veličiny s, i, r jsou podíly populace (0 až 1):
//! vnímaví (susceptible), infekční (infectious) a odstranění (removed: uzdravení a imunní).
//!
//! ds/dt = −β·s·i, di/dt = β·s·i − γ·i, dr/dt = γ·i.

use super::ode::{self, SystemPoint};

/// Parametry modelu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sir {
    /// Rychlost nakažení: kolik lidí za den nakazí jeden infekční ve zcela vnímavé populaci.
    pub beta: f64,
    /// Rychlost uzdravení: 1/γ je průměrná doba nemoci ve dnech.
    pub gamma: f64,
}

/// Počáteční stav: podíly vnímavých, infekčních a odstraněných (součet je 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SirState {
    pub s: f64,
    pub i: f64,
    pub r: f64,
}

impl SirState {
    /// Počáteční stav, kdy je podíl `vaccinated` populace očkovaný (je rovnou mezi
    /// odstraněnými) a podíl `infected` nakažený. Zbytek je vnímavý.
    pub fn with_vaccination(vaccinated: f64, infected: f64) -> Self {
        Self {
            s: 1.0 - vaccinated - infected,
            i: infected,
            r: vaccinated,
        }
    }
}

/// Vrchol epidemie: kdy je infekčních nejvíc a kolik.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peak {
    pub day: f64,
    pub infectious: f64,
}

impl Sir {
    /// Základní reprodukční číslo R₀ = β/γ: kolik lidí nakazí jeden nemocný ve zcela
    /// vnímavé populaci za celou dobu své nemoci.
    pub fn r0(self) -> f64 {
        self.beta / self.gamma
    }

    /// Pravé strany soustavy pro stav [s, i, r].
    pub fn velocity(self, [s, i, _r]: [f64; 3]) -> [f64; 3] {
        let infections = self.beta * s * i;
        let recoveries = self.gamma * i;
        [-infections, infections - recoveries, recoveries]
    }

    /// Průběh epidemie od počátečního stavu do dne `days` (RK4, `steps` kroků).
    pub fn simulate(self, start: SirState, days: f64, steps: usize) -> Vec<SystemPoint<3>> {
        ode::solve_system(
            |_, state| self.velocity(state),
            0.0,
            [start.s, start.i, start.r],
            days,
            steps,
            f64::INFINITY,
        )
    }

    /// Nejvyšší podíl infekčních podle vzorce z lekce 6. Epidemie se rozjede jen tehdy,
    /// když R₀·s₀ > 1; jinak infekčních od začátku jen ubývá a vrcholem je start.
    pub fn peak_infectious(self, start: SirState) -> f64 {
        let r0 = self.r0();
        if r0 * start.s <= 1.0 {
            start.i
        } else {
            start.i + start.s - (1.0 + (r0 * start.s).ln()) / r0
        }
    }

    /// Vrchol epidemie spočítaný numericky (den a výška).
    pub fn peak(self, start: SirState, days: f64, steps: usize) -> Peak {
        self.simulate(start, days, steps)
            .iter()
            .map(|&(t, [_, i, _])| Peak {
                day: t,
                infectious: i,
            })
            .max_by(|a, b| a.infectious.total_cmp(&b.infectious))
            .unwrap_or(Peak {
                day: 0.0,
                infectious: start.i,
            })
    }

    /// Podíl vnímavých, který zbude po skončení epidemie (s∞). Řeší rovnici
    /// s∞ − ln(s∞)/R₀ = s₀ + i₀ − ln(s₀)/R₀ půlením intervalu.
    pub fn final_susceptible(self, start: SirState) -> f64 {
        let r0 = self.r0();
        let target = start.s + start.i - start.s.ln() / r0;
        let g = |s: f64| s - s.ln() / r0 - target;
        // Funkce g klesá na (0, 1/R₀] a hledaný kořen leží pod min(s₀, 1/R₀).
        let (mut lo, mut hi) = (1e-300, start.s.min(1.0 / r0));
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if g(mid) > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    }

    /// Podíl populace, který nemoc za celou epidemii prodělá (včetně počátečních nakažených).
    pub fn ever_infected(self, start: SirState) -> f64 {
        start.s + start.i - self.final_susceptible(start)
    }
}

/// Práh kolektivní imunity: jaký podíl populace musí být imunní, aby se nemoc nešířila.
pub fn herd_immunity_threshold(r0: f64) -> f64 {
    (1.0 - 1.0 / r0).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    const BASE: Sir = Sir {
        beta: 0.3,
        gamma: 0.1,
    };

    #[test]
    fn population_is_conserved() {
        let points = BASE.simulate(SirState::with_vaccination(0.0, 0.001), 200.0, 2000);
        for &(_, [s, i, r]) in &points {
            assert!(close(s + i + r, 1.0, 1e-12));
        }
    }

    // Čísla z textu lekce 6: β = 0,3, γ = 0,1, na začátku nakažené 0,1 % populace.
    #[test]
    fn base_epidemic_matches_guide() {
        assert!(close(BASE.r0(), 3.0, 1e-12));
        let start = SirState::with_vaccination(0.0, 0.001);
        let peak = BASE.peak(start, 200.0, 20_000);
        assert!(close(peak.day, 38.4, 0.05), "{}", peak.day);
        assert!(close(peak.infectious, 0.3008, 5e-5));
        // Vzorec pro vrchol souhlasí s numerikou.
        assert!(close(BASE.peak_infectious(start), peak.infectious, 1e-6));
        // Přibližný vzorec pro i₀ → 0, s₀ → 1: 1 − (1 + ln 3)/3.
        assert!(close(1.0 - (1.0 + 3f64.ln()) / 3.0, 0.3005, 5e-5));
        assert!(close(BASE.ever_infected(start), 0.941, 5e-4));
        // Na konci simulace (300 dní) je s skoro přesně s∞.
        let (_, [s, _, _]) = *BASE.simulate(start, 300.0, 30_000).last().unwrap();
        assert!(close(s, BASE.final_susceptible(start), 1e-6));
        // Doba zdvojení na začátku: ln 2/(β − γ).
        assert!(close(2f64.ln() / (BASE.beta - BASE.gamma), 3.47, 0.005));
    }

    // Vrchol je v okamžiku, kdy s klesne na 1/R₀.
    #[test]
    fn peak_is_at_threshold() {
        let start = SirState::with_vaccination(0.0, 0.001);
        let points = BASE.simulate(start, 200.0, 20_000);
        let (_, [s, _, _]) = points
            .iter()
            .copied()
            .max_by(|a, b| a.1[1].total_cmp(&b.1[1]))
            .unwrap();
        assert!(close(s, 1.0 / 3.0, 1e-3));
    }

    // Zploštění křivky: β = 0,2 (R₀ = 2).
    #[test]
    fn flattening_matches_guide() {
        let sir = Sir {
            beta: 0.2,
            gamma: 0.1,
        };
        let start = SirState::with_vaccination(0.0, 0.001);
        let peak = sir.peak(start, 200.0, 20_000);
        assert!(close(peak.day, 67.6, 0.05), "{}", peak.day);
        assert!(close(peak.infectious, 0.1539, 5e-5));
        assert!(close(sir.ever_infected(start), 0.797, 5e-4));
    }

    // Očkování 50 % a 70 % při R₀ = 3.
    #[test]
    fn vaccination_matches_guide() {
        let start = SirState::with_vaccination(0.5, 0.001);
        let peak = BASE.peak(start, 200.0, 20_000);
        assert!(close(peak.day, 99.6, 0.05), "{}", peak.day);
        assert!(close(peak.infectious, 0.0322, 5e-5));
        assert!(close(BASE.ever_infected(start), 0.293, 5e-4));
        assert!(close(BASE.ever_infected(start) / 0.5, 0.585, 5e-4));
        // Při 70 % se nemoc nerozjede: infekčních od začátku ubývá.
        let start = SirState::with_vaccination(0.7, 0.001);
        assert!(BASE.r0() * start.s < 1.0);
        assert_eq!(BASE.peak_infectious(start), 0.001);
        assert!(close(BASE.ever_infected(start), 0.0087, 5e-5));
        let points = BASE.simulate(start, 50.0, 500);
        assert!(points.windows(2).all(|w| w[1].1[1] < w[0].1[1]));
    }

    #[test]
    fn herd_immunity_matches_guide() {
        assert!(close(herd_immunity_threshold(3.0), 2.0 / 3.0, 1e-12));
        assert!(close(herd_immunity_threshold(12.0), 0.917, 5e-4));
        assert!(close(herd_immunity_threshold(18.0), 0.944, 5e-4));
        assert_eq!(herd_immunity_threshold(0.8), 0.0);
    }

    // Bez nakažování (β = 0) je ∫ i dt = i₀/γ: průměrná doba nemoci 1/γ.
    #[test]
    fn mean_duration_is_one_over_gamma() {
        let sir = Sir {
            beta: 0.0,
            gamma: 0.1,
        };
        let points = sir.simulate(SirState::with_vaccination(0.0, 0.01), 300.0, 30_000);
        let area: f64 = points
            .windows(2)
            .map(|w| 0.5 * (w[0].1[1] + w[1].1[1]) * (w[1].0 - w[0].0))
            .sum();
        assert!(close(area / 0.01, 10.0, 1e-3));
    }

    // Cvičení z lekce 6.
    #[test]
    fn exercises_match_guide() {
        // 1: chřipka s β = 0,9 a γ = 1/3.
        let flu = Sir {
            beta: 0.9,
            gamma: 1.0 / 3.0,
        };
        assert!(close(flu.r0(), 2.7, 1e-12));
        assert!(close(herd_immunity_threshold(2.7), 0.630, 5e-4));
        assert!(close(1.0 - (1.0 + 2.7f64.ln()) / 2.7, 0.262, 5e-4));
        assert!(close(2f64.ln() / (0.9 - 1.0 / 3.0), 1.22, 0.005));
        // 2: R₀ = 2, i₀ → 0: ln s∞ = R₀(s∞ − 1) má řešení s∞ ≈ 0,203.
        let tiny = Sir {
            beta: 0.2,
            gamma: 0.1,
        };
        let s_inf = tiny.final_susceptible(SirState::with_vaccination(0.0, 1e-12));
        assert!(close(s_inf, 0.2032, 5e-5));
        assert!(close(s_inf.ln(), 2.0 * (s_inf - 1.0), 1e-9));
        // 4: R₀ = 4 a 60 % očkovaných: přibližně 3,25 %, v programu (i₀ = 0,1 %) 3,31 %.
        assert!(close(0.4 - (1.0 + 1.6f64.ln()) / 4.0, 0.0325, 5e-5));
        let r4 = Sir {
            beta: 0.4,
            gamma: 0.1,
        };
        let start = SirState::with_vaccination(0.6, 0.001);
        assert!(close(r4.peak_infectious(start), 0.0331, 5e-5));
        // 5: β = 0,6, γ = 0,2 má stejné R₀ = 3: stejný vrchol i celkový počet, dvakrát dřív.
        let fast = Sir {
            beta: 0.6,
            gamma: 0.2,
        };
        let start = SirState::with_vaccination(0.0, 0.001);
        let peak = fast.peak(start, 200.0, 20_000);
        assert!(close(peak.day, 19.2, 0.05), "{}", peak.day);
        assert!(close(peak.infectious, 0.3008, 5e-5));
        assert!(close(fast.ever_infected(start), 0.941, 5e-4));
        // 6: zdvojení za 3 dny, nemoc 7 dní ⇒ β ≈ 0,374, R₀ ≈ 2,62.
        let beta = 2f64.ln() / 3.0 + 1.0 / 7.0;
        assert!(close(beta, 0.374, 5e-4));
        assert!(close(beta * 7.0, 2.62, 0.005));
    }

    // Doby zdvojení na začátku, jak je ukazuje program (s₀ = 1 − očkovaní − 0,1 %).
    #[test]
    fn doubling_times_in_program() {
        let doubling = |beta: f64, s0: f64| 2f64.ln() / (beta * s0 - 0.1);
        assert!(close(doubling(0.3, 0.999), 3.47, 0.005));
        assert!(close(doubling(0.2, 0.999), 6.95, 0.005));
        assert!(close(doubling(0.3, 0.499), 13.95, 0.005));
    }
}
