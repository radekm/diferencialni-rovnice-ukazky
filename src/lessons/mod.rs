//! Lekce: každá lekce učebnice má jednu interaktivní vizualizaci.

mod intro;
mod l00_microscope;
mod l01_slope_field;
mod l02_euler;
mod l03_growth;
mod l04_linear;
mod l05_systems;
mod l06_sir;
mod l07_oscillator;
mod l08_methods;
mod l09_heat;
mod l10_chance;
mod l11_brownian;
mod l12_ito;
mod l13_options;
mod l14_black_scholes;
mod widgets;

use anyhow::bail;

/// Pojmenovaný přednastavený stav vizualizace. Slouží hlavně pro screenshoty do učebnice.
pub struct Scene {
    /// Jednoznačný identifikátor napříč všemi lekcemi; zároveň název obrázku v `guide/img/`.
    pub id: &'static str,
    /// Krátký popis, co scéna ukazuje.
    pub description: &'static str,
}

/// Společné rozhraní všech lekcí.
pub trait Lesson {
    /// Krátký identifikátor, např. `"l01"`.
    fn id(&self) -> &'static str;

    /// Název lekce zobrazený v postranním panelu.
    fn title(&self) -> &'static str;

    /// Vykreslí ovládací prvky a grafy lekce.
    fn ui(&mut self, ui: &mut egui::Ui);

    /// Scény, které lekce nabízí.
    fn scenes(&self) -> &'static [Scene];

    /// Nastaví vizualizaci do stavu dané scény.
    fn apply_scene(&mut self, scene_id: &str) -> anyhow::Result<()>;
}

/// Naformátuje číslo s daným počtem desetinných míst, s desetinnou čárkou, jak je v češtině
/// zvykem, a s typografickým minusem (−). Záporné číslo, které se zaokrouhlí na nulu, je `0`.
/// Obrovská čísla se zapíšou s exponentem a výsledek, který přetekl (nekonečno, NaN), slovem.
pub fn format_number(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return "přeteklo".to_owned();
    }
    if value.abs() >= 1e12 {
        return format_significant(value, 4);
    }
    let digits = format!("{:.decimals$}", value.abs()).replace('.', ",");
    let is_zero = digits.chars().all(|c| matches!(c, '0' | ','));
    if value < 0.0 && !is_zero {
        format!("−{digits}")
    } else {
        digits
    }
}

/// Druhý sčítanec ve vzorci: znaménko, mezera a velikost čísla (`+ 5`, `− 15`), aby ve vzorci
/// nevzniklo „20 + −15“. Velikost čísla naformátuje `format`.
pub fn format_term(value: f64, format: impl Fn(f64) -> String) -> String {
    let sign = if value < 0.0 { '−' } else { '+' };
    format!("{sign} {}", format(value.abs()))
}

/// Popisek počtu: 10 000 místo 10000.
fn format_count(value: usize) -> String {
    let digits = value.to_string();
    let mut result = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            result.push(' ');
        }
        result.push(c);
    }
    result
}

/// Naformátuje číslo na daný počet platných číslic, s desetinnou čárkou a bez koncových
/// nul (`2,010` → `2,01`). Velmi malá a obrovská čísla zapíše jako `1·10⁻⁸` nebo `3·10²⁰`, aby se
/// nemusely počítat nuly.
pub fn format_significant(value: f64, digits: usize) -> String {
    if value == 0.0 || !value.is_finite() {
        return format_number(value, 0);
    }
    let magnitude = value.abs().log10().floor() as i32;
    if (-4..9).contains(&magnitude) {
        let decimals = (digits as i32 - 1 - magnitude).max(0) as usize;
        return trim_zeros(format_number(value, decimals));
    }
    let mut magnitude = magnitude;
    let mut mantissa = value / 10f64.powi(magnitude);
    // Zaokrouhlením může mantisa přetéct na 10 (9,99·10⁻⁶ na dvě číslice), pak je to 1·10⁻⁵.
    let rounding = 10f64.powi(digits.saturating_sub(1) as i32);
    if (mantissa.abs() * rounding).round() >= 10.0 * rounding {
        magnitude += 1;
        mantissa = value.signum();
    }
    format!(
        "{}·10{}",
        trim_zeros(format_number(mantissa, digits.saturating_sub(1))),
        superscript(magnitude)
    )
}

/// Odstraní koncové nuly za desetinnou čárkou (a případně i samotnou čárku).
fn trim_zeros(text: String) -> String {
    if text.contains(',') {
        text.trim_end_matches('0').trim_end_matches(',').to_owned()
    } else {
        text
    }
}

/// Převede celé číslo na horní index (−8 → ⁻⁸).
pub fn superscript(value: i32) -> String {
    value
        .to_string()
        .chars()
        .map(|c| match c {
            '-' => '⁻',
            '0' => '⁰',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '4' => '⁴',
            '5' => '⁵',
            '6' => '⁶',
            '7' => '⁷',
            '8' => '⁸',
            '9' => '⁹',
            other => other,
        })
        .collect()
}

/// Popisek značky na ose grafu s desetinnou čárkou. Počet desetinných míst odpovídá
/// vzdálenosti značek (krok 0,1 → jedno místo, krok 5 → žádné).
pub fn axis_label(mark: egui_plot::GridMark, _range: &std::ops::RangeInclusive<f64>) -> String {
    let decimals = (-mark.step_size.log10().floor()).max(0.0) as usize;
    format_number(mark.value, decimals)
}

/// Popisek logaritmické osy (vynášíme log₁₀ hodnoty): v celých číslech k napíše 10^k, jinde nic.
pub fn log_label(mark: egui_plot::GridMark, _range: &std::ops::RangeInclusive<f64>) -> String {
    let rounded = mark.value.round();
    if (mark.value - rounded).abs() < 1e-9 {
        format!("10{}", superscript(rounded as i32))
    } else {
        String::new()
    }
}

/// Mřížka s hlavními čarami zhruba po pětinách rozsahu (kroky 1, 2, 5, 10, 20, 50…) a do sebe
/// zapadajícími jemnějšími čarami po desetinách a pětinách hlavního kroku. Úzké grafy
/// by se standardní mřížkou po mocninách deseti zůstaly bez popisků osy x.
pub fn nice_spacer(range: f64) -> Box<dyn Fn(egui_plot::GridInput) -> Vec<egui_plot::GridMark>> {
    let target = range / 5.0;
    let power = 10f64.powf(target.log10().floor());
    let big = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * power)
        .find(|&step| step >= target)
        .unwrap_or(10.0 * power);
    egui_plot::uniform_grid_spacer(move |_| [big / 10.0, big / 5.0, big])
}

/// Řidší mřížka pro vysoké grafy: hlavní čáry zhruba po čtvrtinách rozsahu, vedlejší po pětinách
/// hlavního kroku. Standardní mřížka by u malých hodnot hustoty popsala každou setinu.
pub fn coarse_spacer(range: f64) -> Box<dyn Fn(egui_plot::GridInput) -> Vec<egui_plot::GridMark>> {
    let target = range / 4.0;
    let power = 10f64.powf(target.log10().floor());
    let big = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * power)
        .find(|&step| step >= target)
        .unwrap_or(10.0 * power);
    // Vedlejší čáry po pětinách: kroky 1, 2, 5 dělené pěti jsou zase „hezká“ desetinná čísla.
    egui_plot::uniform_grid_spacer(move |_| [big / 5.0, big, 10.0 * big])
}

/// Všechny lekce v pořadí, v jakém jsou v učebnici.
pub fn all_lessons() -> Vec<Box<dyn Lesson>> {
    vec![
        Box::new(intro::Intro::default()),
        Box::new(l00_microscope::Microscope::default()),
        Box::new(l01_slope_field::SlopeField::default()),
        Box::new(l02_euler::EulerLesson::default()),
        Box::new(l03_growth::GrowthLesson::default()),
        Box::new(l04_linear::LinearLesson::default()),
        Box::new(l05_systems::SystemsLesson::default()),
        Box::new(l06_sir::SirLesson::default()),
        Box::new(l07_oscillator::OscillatorLesson::default()),
        Box::new(l08_methods::MethodsLesson::default()),
        Box::new(l09_heat::HeatLesson::default()),
        Box::new(l10_chance::ChanceLesson::default()),
        Box::new(l11_brownian::BrownianLesson::default()),
        Box::new(l12_ito::ItoLesson::default()),
        Box::new(l13_options::OptionsLesson::default()),
        Box::new(l14_black_scholes::BlackScholesLesson::default()),
    ]
}

/// Identifikátory všech scén ze všech lekcí.
pub fn all_scene_ids() -> Vec<&'static str> {
    all_lessons()
        .iter()
        .flat_map(|lesson| lesson.scenes().iter().map(|scene| scene.id))
        .collect()
}

/// Najde index lekce, která obsahuje danou scénu.
pub fn find_scene(scene_id: &str) -> anyhow::Result<usize> {
    let lessons = all_lessons();
    match lessons
        .iter()
        .position(|lesson| lesson.scenes().iter().any(|scene| scene.id == scene_id))
    {
        Some(index) => Ok(index),
        None => bail!("unknown scene: {scene_id} (use --list-scenes)"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_number_uses_decimal_comma() {
        assert_eq!(format_number(0.1666, 2), "0,17");
        assert_eq!(format_number(-3.0, 1), "−3,0");
        assert_eq!(format_number(-0.004, 2), "0,00");
    }

    #[test]
    fn format_significant_examples() {
        assert_eq!(format_significant(2.1, 4), "2,1");
        assert_eq!(format_significant(2.0, 4), "2");
        assert_eq!(format_significant(0.0001, 4), "0,0001");
        assert_eq!(format_significant(0.0201, 3), "0,0201");
        assert_eq!(format_significant(1234.6, 3), "1235");
        assert_eq!(format_significant(0.0, 3), "0");
        assert_eq!(format_significant(1.0e-8, 2), "1·10⁻⁸");
        assert_eq!(format_significant(-2.5e-6, 2), "−2,5·10⁻⁶");
        assert_eq!(format_significant(3.0e20, 3), "3·10²⁰");
        assert_eq!(format_significant(f64::NAN, 3), "přeteklo");
        assert_eq!(format_significant(9.99e-6, 2), "1·10⁻⁵");
        assert_eq!(format_significant(-9.996e-5, 3), "−1·10⁻⁴");
    }

    #[test]
    fn format_term_puts_sign_first() {
        assert_eq!(format_term(-15.0, |v| format_number(v, 0)), "− 15");
        assert_eq!(format_term(2.5, |v| format_number(v, 1)), "+ 2,5");
    }

    #[test]
    fn format_count_groups_thousands() {
        assert_eq!(format_count(999), "999");
        assert_eq!(format_count(100_000), "100 000");
    }

    #[test]
    fn scene_ids_are_unique() {
        let mut ids = all_scene_ids();
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count, "duplicate scene id");
    }

    #[test]
    fn lesson_ids_are_unique() {
        let mut ids: Vec<_> = all_lessons().iter().map(|lesson| lesson.id()).collect();
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count, "duplicate lesson id");
    }

    #[test]
    fn every_scene_can_be_applied() {
        for mut lesson in all_lessons() {
            for scene in lesson.scenes() {
                lesson.apply_scene(scene.id).unwrap();
            }
        }
    }

    /// Popisky, které by na obrazovce znamenaly chybu: nečíselné hodnoty a dvě znaménka za sebou.
    fn suspicious(text: &str) -> bool {
        let not_a_number = text
            .split(|c: char| !c.is_alphabetic())
            .any(|word| word == "NaN" || word == "inf");
        // Tak dlouhé číslo bez exponentu nikdo nepřečte.
        let longest_number = text
            .split(|c: char| !c.is_ascii_digit())
            .map(str::len)
            .max()
            .unwrap_or(0);
        not_a_number
            || longest_number > 12
            || ["+ −", "− −", "+ -", "− -", "--", "−-"]
                .iter()
                .any(|pattern| text.contains(pattern))
    }

    #[test]
    fn scenes_render_without_broken_numbers() {
        for mut lesson in all_lessons() {
            for scene in lesson.scenes() {
                lesson.apply_scene(scene.id).unwrap();
                for text in widgets::testing::render(lesson.as_mut()) {
                    assert!(!suspicious(&text), "{}: {text}", scene.id);
                }
            }
        }
    }

    // Všechny posuvníky na minimu a pak na maximu: nic nesmí spadnout ani ukázat NaN.
    #[test]
    fn scenes_survive_extreme_sliders() {
        use widgets::testing::{Extreme, force_sliders, render};
        let mut found = Vec::new();
        for extreme in [Extreme::Min, Extreme::Max] {
            force_sliders(Some(extreme));
            for mut lesson in all_lessons() {
                for scene in lesson.scenes() {
                    lesson.apply_scene(scene.id).unwrap();
                    for text in render(lesson.as_mut()) {
                        if suspicious(&text) {
                            found.push(format!("{} {extreme:?}: {text}", scene.id));
                        }
                    }
                }
            }
        }
        force_sliders(None);
        assert!(found.is_empty(), "{}", found.join("\n"));
    }
}
