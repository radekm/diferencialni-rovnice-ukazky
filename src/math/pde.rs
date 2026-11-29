//! Rovnice vedení tepla v tyči (lekce 9): ∂u/∂t = D·∂²u/∂x² na úsečce 0 ≤ x ≤ L.
//!
//! Tyč rozdělíme na `segments` stejných kousků délky Δx = L/segments; teplotu známe v uzlech
//! x_i = i·Δx, i = 0, …, segments. Explicitní schéma je Eulerova metoda pro soustavu rovnic
//! du_i/dt = D·(u_{i+1} − 2u_i + u_{i−1})/Δx², jedna rovnice pro každý uzel:
//!
//! u_i(nový) = u_i + r·(u_{i+1} − 2u_i + u_{i−1}),   r = D·Δt/Δx².
//!
//! Schéma je stabilní, jen když r ≤ 1/2.

use std::f64::consts::PI;

/// Co se děje na koncích tyče.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Boundary {
    /// Konce drží stálou teplotu (například jsou ponořené do velké nádoby s vodou).
    Fixed { left: f64, right: f64 },
    /// Konce jsou izolované: teplo jimi neteče, ∂u/∂x = 0.
    Insulated,
}

/// Tyč: délka, teplotní vodivost a rozdělení na kousky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rod {
    /// Délka tyče L (cm).
    pub length: f64,
    /// Teplotní vodivost D (cm²/s).
    pub diffusivity: f64,
    /// Počet kousků mřížky; uzlů je o jeden víc.
    pub segments: usize,
}

impl Rod {
    /// Vzdálenost sousedních uzlů Δx.
    pub fn dx(&self) -> f64 {
        self.length / self.segments as f64
    }

    /// Poloha i-tého uzlu.
    pub fn node(&self, i: usize) -> f64 {
        self.dx() * i as f64
    }

    /// Poměr r = D·Δt/Δx², podle kterého se pozná stabilita.
    pub fn ratio(&self, dt: f64) -> f64 {
        self.diffusivity * dt / self.dx().powi(2)
    }

    /// Nejdelší stabilní krok Δt = Δx²/(2D), tedy r = 1/2.
    pub fn stability_limit(&self) -> f64 {
        self.dx().powi(2) / (2.0 * self.diffusivity)
    }

    /// Hodnoty zadané funkce v uzlech mřížky.
    pub fn sample(&self, f: impl Fn(f64) -> f64) -> Vec<f64> {
        (0..=self.segments).map(|i| f(self.node(i))).collect()
    }
}

/// Jeden krok explicitního schématu s poměrem `r`. Upraví teploty v uzlech na místě.
pub fn explicit_step(u: &mut [f64], r: f64, boundary: Boundary) {
    let n = u.len();
    if n < 2 {
        return;
    }
    let old = u.to_vec();
    for i in 1..n - 1 {
        u[i] = old[i] + r * (old[i + 1] - 2.0 * old[i] + old[i - 1]);
    }
    match boundary {
        Boundary::Fixed { left, right } => {
            u[0] = left;
            u[n - 1] = right;
        }
        Boundary::Insulated => {
            // Za koncem si představíme zrcadlový uzel se stejnou teplotou jako soused
            // (u_{−1} = u_1), takže teplo koncem neteče.
            u[0] = old[0] + 2.0 * r * (old[1] - old[0]);
            u[n - 1] = old[n - 1] + 2.0 * r * (old[n - 2] - old[n - 1]);
        }
    }
}

/// Počáteční teploty v uzlech; u pevných konců se krajní uzly nastaví na teplotu konců.
pub fn initial_state(rod: &Rod, profile: impl Fn(f64) -> f64, boundary: Boundary) -> Vec<f64> {
    let mut u = rod.sample(profile);
    if let Boundary::Fixed { left, right } = boundary {
        u[0] = left;
        let last = u.len() - 1;
        u[last] = right;
    }
    u
}

/// Výsledek simulace: teploty v uzlech po každém kroku (včetně počátečního stavu).
pub struct Simulation {
    pub dt: f64,
    pub states: Vec<Vec<f64>>,
}

impl Simulation {
    /// Spustí explicitní schéma s krokem `dt` na `steps` kroků.
    pub fn run(rod: &Rod, initial: Vec<f64>, boundary: Boundary, dt: f64, steps: usize) -> Self {
        let r = rod.ratio(dt);
        let mut states = Vec::with_capacity(steps + 1);
        let mut u = initial;
        states.push(u.clone());
        for _ in 0..steps {
            explicit_step(&mut u, r, boundary);
            states.push(u.clone());
        }
        Self { dt, states }
    }

    /// Stav v čase nejbližším k `t` (po celém počtu kroků, nejvýš poslední stav).
    pub fn at(&self, t: f64) -> (f64, &[f64]) {
        // Drobná rezerva, aby třeba 3/0,15 nevyšlo jako 19,999… kroků.
        let index = ((t / self.dt + 1e-9).floor().max(0.0) as usize).min(self.states.len() - 1);
        (index as f64 * self.dt, &self.states[index])
    }
}

/// Rozdíl teploty od průměru sousedů vynásobený 2/Δx²: odhad druhé derivace ∂²u/∂x²
/// v i-tém uzlu, (u_{i+1} − 2u_i + u_{i−1})/Δx².
pub fn second_difference(u: &[f64], i: usize, dx: f64) -> f64 {
    (u[i + 1] - 2.0 * u[i] + u[i - 1]) / (dx * dx)
}

/// Odhad první derivace v i-tém uzlu centrální diferencí (u_{i+1} − u_{i−1})/(2Δx).
pub fn central_difference(u: &[f64], i: usize, dx: f64) -> f64 {
    (u[i + 1] - u[i - 1]) / (2.0 * dx)
}

/// Průměrná teplota tyče (lichoběžníkovým pravidlem: krajní uzly mají poloviční váhu).
/// U izolované tyče se nemění, protože teplo neuniká.
pub fn mean_temperature(u: &[f64]) -> f64 {
    let n = u.len();
    if n < 2 {
        return u.first().copied().unwrap_or(0.0);
    }
    let inner: f64 = u[1..n - 1].iter().sum();
    (inner + 0.5 * (u[0] + u[n - 1])) / (n - 1) as f64
}

/// Rovnovážný (ustálený) stav: u pevných konců přímka mezi teplotami konců, u izolovaných
/// konců konstantní průměrná teplota na začátku.
pub fn equilibrium(rod: &Rod, initial: &[f64], boundary: Boundary) -> Vec<f64> {
    match boundary {
        Boundary::Fixed { left, right } => rod.sample(|x| left + (right - left) * x / rod.length),
        Boundary::Insulated => vec![mean_temperature(initial); rod.segments + 1],
    }
}

/// Rychlost, jakou slábne vlnka sin(kπx/L): D·(kπ/L)². Vlnka se za čas t zmenší e^(−rychlost·t)-krát.
pub fn mode_decay_rate(rod: &Rod, k: usize) -> f64 {
    rod.diffusivity * (k as f64 * PI / rod.length).powi(2)
}

/// Kolikrát explicitní schéma zvětší vlnku sin(kπx/L) za jeden krok: 1 − 4r·sin²(kπΔx/(2L)).
/// Schéma je stabilní, když je to v absolutní hodnotě nejvýš 1 pro všechna k.
pub fn mode_factor(rod: &Rod, dt: f64, k: usize) -> f64 {
    let r = rod.ratio(dt);
    let s = (k as f64 * PI / (2.0 * rod.segments as f64)).sin();
    1.0 - 4.0 * r * s * s
}

/// Přesné řešení pro počáteční profil base + Σ a_k·sin(kπx/L) s konci drženými na `base`:
/// každá vlnka slábne svou rychlostí D·(kπ/L)².
pub fn exact_sine_series(rod: &Rod, base: f64, waves: &[(usize, f64)], x: f64, t: f64) -> f64 {
    base + waves
        .iter()
        .map(|&(k, a)| {
            a * (-mode_decay_rate(rod, k) * t).exp() * (k as f64 * PI * x / rod.length).sin()
        })
        .sum::<f64>()
}

/// Počáteční profily teploty, ze kterých si čtenář vybírá.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    /// 20 + 80·sin(πx/L): jedna vlna, konce 20 °C.
    Wave,
    /// 20 + 60·sin(πx/L) + 20·sin(5πx/L): velká a malá vlna.
    TwoWaves,
    /// 100 °C na prostřední pětině tyče, jinde 20 °C.
    HotMiddle,
    /// Celá tyč 20 °C; levý konec se ponoří do vroucí vody (100 °C).
    BoilingEnd,
}

impl Profile {
    pub const ALL: [Self; 4] = [
        Self::Wave,
        Self::TwoWaves,
        Self::HotMiddle,
        Self::BoilingEnd,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Wave => "jedna vlna",
            Self::TwoWaves => "velká a malá vlna",
            Self::HotMiddle => "horký střed",
            Self::BoilingEnd => "konec ve vroucí vodě",
        }
    }

    /// Teplota v místě x tyče délky `length` na začátku.
    pub fn value(self, x: f64, length: f64) -> f64 {
        let s = x / length;
        match self {
            Self::Wave => 20.0 + 80.0 * (PI * s).sin(),
            Self::TwoWaves => 20.0 + 60.0 * (PI * s).sin() + 20.0 * (5.0 * PI * s).sin(),
            Self::HotMiddle => {
                // Přesně na hraně horkého úseku je teplota průměrem obou stran (60 °C),
                // takže průměrná teplota na mřížce vyjde stejně jako u spojitého profilu.
                let edge = (s - 0.4).abs().min((s - 0.6).abs());
                if edge < 1e-9 {
                    60.0
                } else if (0.4..=0.6).contains(&s) {
                    100.0
                } else {
                    20.0
                }
            }
            Self::BoilingEnd => 20.0,
        }
    }

    /// Doporučené teploty konců pro tento profil (levý, pravý).
    pub fn end_temperatures(self) -> (f64, f64) {
        match self {
            Self::BoilingEnd => (100.0, 20.0),
            _ => (20.0, 20.0),
        }
    }

    /// Rozklad na vlnky (k, amplituda) kolem 20 °C, pokud je profil součtem sinů.
    pub fn sine_waves(self) -> Option<&'static [(usize, f64)]> {
        match self {
            Self::Wave => Some(&[(1, 80.0)]),
            Self::TwoWaves => Some(&[(1, 60.0), (5, 20.0)]),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    /// Tyč z textu lekce 9: 10 cm, D = 1 cm²/s, 20 kousků po 0,5 cm.
    fn guide_rod() -> Rod {
        Rod {
            length: 10.0,
            diffusivity: 1.0,
            segments: 20,
        }
    }

    const ROOM: Boundary = Boundary::Fixed {
        left: 20.0,
        right: 20.0,
    };

    // Čísla z textu lekce 9: stabilita mřížky.
    #[test]
    fn stability_numbers_match_guide() {
        let rod = guide_rod();
        assert!(close(rod.dx(), 0.5, 1e-15));
        assert!(close(rod.stability_limit(), 0.125, 1e-15));
        assert!(close(rod.ratio(0.1), 0.4, 1e-12));
        assert!(close(rod.ratio(0.15), 0.6, 1e-12));
        // Čistá pila (+1, −1, +1, …) se násobí 1 − 4r; pro r = 0,6 je to −1,4.
        let mut saw: Vec<f64> = (0..=20)
            .map(|i| if i % 2 == 0 { 1.0 } else { -1.0 })
            .collect();
        saw[0] = 0.0;
        saw[20] = 0.0;
        let mut zig = saw.clone();
        explicit_step(
            &mut zig,
            0.6,
            Boundary::Fixed {
                left: 0.0,
                right: 0.0,
            },
        );
        // Uzly uvnitř (ne u konců) se násobí přesně 1 − 4r.
        assert!(close(zig[5], -(1.0 - 4.0 * 0.6), 1e-12));
        // Nejjemnější vlnka mřížky (k = 19) se s Δt = 0,15 násobí asi −1,385.
        assert!(close(mode_factor(&rod, 0.15, 19), -1.385, 5e-4));
        // S Δt = 0,1 je faktor nejjemnější vlnky asi −0,59, s Δt = 0,125 asi −0,988.
        assert!(close(mode_factor(&rod, 0.1, 19), -0.590, 5e-4));
        assert!(close(mode_factor(&rod, 0.125, 19), -0.988, 5e-4));
        // Poloviční Δx: čtvrtinový krok, dvojnásobek uzlů, tedy osminásobná práce.
        let finer = Rod {
            segments: 40,
            ..rod
        };
        assert!(close(finer.stability_limit(), 0.125 / 4.0, 1e-15));
    }

    // Jedna vlnka sin(πx/L) je vlastní tvar mřížky: schéma ji násobí přesně mode_factor.
    #[test]
    fn single_mode_is_multiplied_by_factor() {
        let rod = guide_rod();
        let dt = 0.1;
        let mut u = rod.sample(|x| (PI * x / rod.length).sin());
        let before = u[7];
        explicit_step(
            &mut u,
            rod.ratio(dt),
            Boundary::Fixed {
                left: 0.0,
                right: 0.0,
            },
        );
        assert!(close(u[7], before * mode_factor(&rod, dt, 1), 1e-14));
    }

    // Čísla z textu lekce 9: slábnutí vln a srovnání s přesným řešením.
    #[test]
    fn wave_decay_matches_guide() {
        let rod = guide_rod();
        let rate1 = mode_decay_rate(&rod, 1);
        assert!(close(rate1, 0.0987, 5e-5));
        assert!(close(2f64.ln() / rate1, 7.02, 5e-3));
        let rate5 = mode_decay_rate(&rod, 5);
        assert!(close(rate5 / rate1, 25.0, 1e-12));
        assert!(close(2f64.ln() / rate5, 0.281, 5e-4));
        // Malá vlna po 1 s: 20·e^(−2,467) ≈ 1,70 °C; velká 60·e^(−0,0987) ≈ 54,4 °C.
        assert!(close(20.0 * (-rate5).exp(), 1.70, 5e-3));
        assert!(close(60.0 * (-rate1).exp(), 54.4, 0.05));
        // Vrchol jedné vlny po 10 s: 20 + 80·e^(−0,987) ≈ 49,8 °C.
        let peak = exact_sine_series(&rod, 20.0, &[(1, 80.0)], 5.0, 10.0);
        assert!(close(peak, 49.8, 0.05));

        // Numerické řešení s Δt = 0,1 sedí s přesným na desetiny stupně.
        let initial = initial_state(&rod, |x| Profile::Wave.value(x, 10.0), ROOM);
        let sim = Simulation::run(&rod, initial, ROOM, 0.1, 100);
        let (t, u) = sim.at(10.0);
        assert!(close(t, 10.0, 1e-9));
        assert!(close(u[10], peak, 0.1), "{}", u[10]);
    }

    // Čísla z textu lekce 9: parciální derivace jedné vlny v bodě x = 2,5 cm, t = 5 s.
    #[test]
    fn partial_derivatives_match_guide() {
        let rod = guide_rod();
        let (x, t) = (2.5, 5.0);
        let decay = (-mode_decay_rate(&rod, 1) * t).exp();
        let k = PI / 10.0;
        let u = 20.0 + 80.0 * decay * (k * x).sin();
        let u_x = 80.0 * decay * k * (k * x).cos();
        let u_t = -mode_decay_rate(&rod, 1) * 80.0 * decay * (k * x).sin();
        let u_xx = -k * k * 80.0 * decay * (k * x).sin();
        assert!(close(decay, 0.6105, 5e-5));
        assert!(close(u, 54.53, 5e-3));
        assert!(close(u_x, 10.85, 5e-3));
        assert!(close(u_t, -3.408, 5e-4));
        assert!(close(u_xx, -3.408, 5e-4));
        // Rovnice vedení tepla: ∂u/∂t = D·∂²u/∂x².
        assert!(close(u_t, rod.diffusivity * u_xx, 1e-12));

        // Odhady z mřížky, které ukazuje program, jsou blízko.
        let initial = initial_state(&rod, |x| Profile::Wave.value(x, 10.0), ROOM);
        let sim = Simulation::run(&rod, initial, ROOM, 0.1, 100);
        let (_, now) = sim.at(t);
        let i = 5;
        assert!(close(now[i], u, 0.1));
        assert!(close(central_difference(now, i, rod.dx()), u_x, 0.1));
        assert!(close(second_difference(now, i, rod.dx()), u_xx, 0.02));
    }

    // Čísla z textu lekce 9: horký střed v izolované tyči se vyrovná na 36 °C.
    #[test]
    fn insulated_rod_conserves_heat() {
        let rod = guide_rod();
        let initial = initial_state(
            &rod,
            |x| Profile::HotMiddle.value(x, 10.0),
            Boundary::Insulated,
        );
        let mean = mean_temperature(&initial);
        // Spojitě 20 + 80·(2/10) = 36 °C. Na mřížce: uzly 9 až 11 mají 100 °C, hrany 8 a 12
        // mají 60 °C, zbytek 20 °C: (3·100 + 2·60 + 14·20 + 2·½·20)/20 = 36 °C.
        assert!(close(mean, 36.0, 1e-12));
        let sim = Simulation::run(&rod, initial, Boundary::Insulated, 0.1, 2000);
        let (_, end) = sim.at(200.0);
        assert!(end.iter().all(|&v| close(v, mean, 1e-6)));
        assert!(close(mean_temperature(end), mean, 1e-9));
        // Na jemnější mřížce vyjde průměr stejně.
        let fine = Rod {
            segments: 50,
            ..rod
        };
        let fine_initial = initial_state(
            &fine,
            |x| Profile::HotMiddle.value(x, 10.0),
            Boundary::Insulated,
        );
        assert!(close(mean_temperature(&fine_initial), 36.0, 1e-9));
    }

    // Konec ve vroucí vodě: ustálený stav je přímka 100 − 8x.
    #[test]
    fn boiling_end_approaches_line() {
        let rod = guide_rod();
        let boundary = Boundary::Fixed {
            left: 100.0,
            right: 20.0,
        };
        let initial = initial_state(&rod, |x| Profile::BoilingEnd.value(x, 10.0), boundary);
        let line = equilibrium(&rod, &initial, boundary);
        assert!(close(line[10], 60.0, 1e-12));
        assert!(close(line[4], 100.0 - 8.0 * 2.0, 1e-12));
        let sim = Simulation::run(&rod, initial, boundary, 0.1, 1000);
        let (_, end) = sim.at(100.0);
        for (a, b) in end.iter().zip(&line) {
            assert!(close(*a, *b, 0.01));
        }
    }

    // Lekce 9: s Δt = 0,15 horký střed „vybuchne“, s Δt = 0,1 ne.
    #[test]
    fn explosion_matches_guide() {
        let rod = guide_rod();
        let initial = initial_state(&rod, |x| Profile::HotMiddle.value(x, 10.0), ROOM);
        let stable = Simulation::run(&rod, initial.clone(), ROOM, 0.1, 600);
        assert!(
            stable
                .states
                .iter()
                .flatten()
                .all(|&v| (20.0 - 1e-9..=100.0 + 1e-9).contains(&v))
        );
        let unstable = Simulation::run(&rod, initial, ROOM, 0.15, 400);
        let max_dev = |u: &[f64]| u.iter().fold(0.0f64, |m, &v| m.max((v - 20.0).abs()));
        // Nejjemnější vlnka roste 1,385-krát za krok, za 100 kroků (15 s) asi 10¹⁴-krát.
        let (_, late) = unstable.at(15.0);
        assert!(max_dev(late) > 1e10, "{}", max_dev(late));
        assert!(close(1.385f64.powi(100).log10(), 14.1, 0.05));
    }

    // Další čísla z textu a cvičení lekce 9 (tyč 10 cm, D = 1, 20 kousků, Δt = 0,1 s).
    #[test]
    fn program_numbers_match_guide() {
        let rod = guide_rod();
        let hot = initial_state(&rod, |x| Profile::HotMiddle.value(x, 10.0), ROOM);
        // Horký střed po 2 s: uprostřed 50,21 °C.
        let sim = Simulation::run(&rod, hot.clone(), ROOM, 0.1, 600);
        assert!(close(sim.at(2.0).1[10], 50.21, 5e-3));
        // Izolovaná tyč po 5 s: uprostřed 40,04 °C, na konci 31,98 °C, průměr pořád 36 °C.
        let ins = Simulation::run(&rod, hot.clone(), Boundary::Insulated, 0.1, 100);
        let (_, u) = ins.at(5.0);
        assert!(close(u[10], 40.04, 5e-3) && close(u[0], 31.98, 5e-3));
        assert!(close(mean_temperature(u), 36.0, 1e-9));
        // Konec ve vroucí vodě po 10 s: uprostřed 41,11 °C (přímka by dala 60 °C).
        let boil = Boundary::Fixed {
            left: 100.0,
            right: 20.0,
        };
        let initial = initial_state(&rod, |x| Profile::BoilingEnd.value(x, 10.0), boil);
        let sim = Simulation::run(&rod, initial, boil, 0.1, 100);
        assert!(close(sim.at(10.0).1[10], 41.11, 5e-3));
        // Výbuch s Δt = 0,15: po 1,5 s nejvýš 76,70 °C a nejníž 15,36 °C, po 3 s 343,5 °C.
        let un = Simulation::run(&rod, hot.clone(), ROOM, 0.15, 100);
        let max = |u: &[f64]| u.iter().copied().fold(f64::MIN, f64::max);
        let min = |u: &[f64]| u.iter().copied().fold(f64::MAX, f64::min);
        assert!(close(max(un.at(1.5).1), 76.70, 5e-3));
        assert!(close(min(un.at(1.5).1), 15.36, 5e-3));
        assert!(close(max(un.at(3.0).1), 343.5, 0.05));
        assert!(max(un.at(6.0).1) > 1e5);
        // Velká a malá vlna po 1 s: vrchol přesně 76,06 °C, na mřížce 75,73 °C.
        let two = initial_state(&rod, |x| Profile::TwoWaves.value(x, 10.0), ROOM);
        let sim = Simulation::run(&rod, two, ROOM, 0.1, 10);
        let exact = exact_sine_series(&rod, 20.0, &[(1, 60.0), (5, 20.0)], 5.0, 1.0);
        assert!(close(exact, 76.06, 5e-3));
        assert!(close(sim.at(1.0).1[10], 75.73, 5e-3));
        // Jeden krok zmenší velkou vlnu 0,99015-krát, přesně by to bylo 0,99018-krát.
        assert!(close(mode_factor(&rod, 0.1, 1), 0.99015, 5e-6));
        assert!(close(
            (-mode_decay_rate(&rod, 1) * 0.1).exp(),
            0.99018,
            5e-6
        ));
        // Cvičení: s r = 1/2 je nová teplota průměrem sousedů.
        let mut u = vec![20.0, 30.0, 70.0, 40.0, 20.0];
        explicit_step(&mut u, 0.5, ROOM);
        assert_eq!(u, vec![20.0, 45.0, 35.0, 45.0, 20.0]);
    }

    // Lekce 9: hladká vlna s Δt = 0,15 vypadá 10 s v pořádku, pak ji zaokrouhlovací chyby
    // (v nichž je trochu pily) rozbijí.
    #[test]
    fn smooth_wave_explodes_later() {
        let rod = guide_rod();
        let initial = initial_state(&rod, |x| Profile::Wave.value(x, 10.0), ROOM);
        let sim = Simulation::run(&rod, initial, ROOM, 0.15, 400);
        let exact = exact_sine_series(&rod, 20.0, &[(1, 80.0)], 5.0, 10.0);
        assert!(close(sim.at(10.0).1[10], exact, 0.5));
        assert!(sim.at(20.0).1[10].abs() > 1000.0);
        // Cvičení 4: poločas vlny je úměrný L²/D.
        let half = 2f64.ln() / mode_decay_rate(&rod, 1);
        assert!(close(4.0 * half, 28.1, 0.05));
        let steel = Rod {
            diffusivity: 0.12,
            ..rod
        };
        assert!(close(2f64.ln() / mode_decay_rate(&steel, 1), 58.5, 0.05));
    }
}
