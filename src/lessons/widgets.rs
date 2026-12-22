//! Společné prvky rozhraní, které používá víc lekcí: posuvníky, grafy s pevným výřezem,
//! ovládání semínka a kreslení náhodných cest.

use std::ops::RangeInclusive;

use egui::Color32;
use egui_plot::Plot;

use super::axis_label;

/// Přečte číslo, jak ho člověk napíše do políčka u posuvníku: s desetinnou čárkou i tečkou,
/// s mezerami mezi tisíci a případně s jednotkou `×` nebo `%` na konci.
fn parse_number(text: &str) -> Option<f64> {
    let cleaned: String = text
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            ',' => '.',
            '−' => '-',
            other => other,
        })
        .collect();
    cleaned.trim_end_matches(['×', '%']).parse().ok()
}

/// Posuvník, do kterého jde číslo i napsat s desetinnou čárkou. Všechny posuvníky v aplikaci
/// se vytvářejí tudy: `egui::Slider::new` sám čárku nepřečte a napsanou hodnotu tiše zahodí.
pub fn number_slider<Num: egui::emath::Numeric>(
    value: &mut Num,
    range: RangeInclusive<Num>,
) -> egui::Slider<'_> {
    #[cfg(test)]
    testing::force_extreme(value, &range);
    egui::Slider::new(value, range).custom_parser(parse_number)
}

/// Posuvník pro mocniny: hodnota je exponent 0 až `max`, ale ukazuje se (a píše) přímo mocnina
/// `base`^exponent s příponou `suffix`. Napsané číslo se zaokrouhlí na nejbližší mocninu.
pub fn power_slider<'a>(
    exponent: &'a mut u32,
    max: u32,
    base: u32,
    suffix: &'a str,
) -> egui::Slider<'a> {
    number_slider(exponent, 0..=max)
        .custom_formatter(move |value, _| format!("{}{suffix}", u64::from(base).pow(value as u32)))
        .custom_parser(move |text| parse_exponent(text, base))
}

/// Exponent mocniny `base`, která je (na logaritmické stupnici) nejblíž napsanému číslu.
fn parse_exponent(text: &str, base: u32) -> Option<f64> {
    parse_number(text)
        .filter(|&number| number > 0.0)
        .map(|number| number.log(f64::from(base)).round())
}

/// Graf bez možnosti posouvání a přibližování myší; rozsah os určí lekce.
pub fn static_plot(id: &str, width: f32, height: f32) -> Plot<'static> {
    Plot::new(id)
        .width(width.max(150.0))
        .height(height.max(60.0))
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .allow_double_click_reset(false)
        .x_axis_formatter(axis_label)
        .y_axis_formatter(axis_label)
}

/// Políčko se semínkem náhodného generátoru a tlačítko, které vezme další semínko.
pub fn seed_controls(ui: &mut egui::Ui, seed: &mut u64) {
    ui.label("semínko:");
    ui.add(egui::DragValue::new(seed).range(0..=u64::MAX / 2));
    if ui.button("Nové semínko").clicked() {
        *seed += 1;
    }
}

/// Barvy jednotlivých cest v grafech.
pub const PATH_COLORS: [Color32; 6] = [
    Color32::from_rgb(31, 119, 180),
    Color32::from_rgb(255, 127, 14),
    Color32::from_rgb(44, 160, 44),
    Color32::from_rgb(148, 103, 189),
    Color32::from_rgb(140, 86, 75),
    Color32::from_rgb(23, 190, 207),
];

/// Trochu průhledná barva cesty s daným pořadím (barvy se opakují).
pub fn path_color(index: usize) -> Color32 {
    PATH_COLORS[index % PATH_COLORS.len()].gamma_multiply(0.8)
}

/// Body cesty v časech 0, dt, 2·dt, … (nejvýš `max_points` bodů, ostatní se přeskočí).
pub fn path_points(path: &[f64], dt: f64, max_points: usize) -> Vec<[f64; 2]> {
    let stride = path.len().div_ceil(max_points).max(1);
    path.iter()
        .enumerate()
        .filter(|(i, _)| i % stride == 0 || *i == path.len() - 1)
        .map(|(i, &x)| [dt * i as f64, x])
        .collect()
}

/// Vykreslení lekcí bez okna, aby šlo rozhraní testovat.
#[cfg(test)]
pub mod testing {
    use std::cell::Cell;
    use std::ops::RangeInclusive;

    use crate::lessons::Lesson;

    /// Krajní hodnota, na kterou se v testu nastaví všechny posuvníky.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Extreme {
        Min,
        Max,
    }

    thread_local! {
        static FORCED: Cell<Option<Extreme>> = const { Cell::new(None) };
    }

    /// Nastaví (nebo zruší) vynucenou krajní hodnotu pro posuvníky v tomto vlákně.
    pub fn force_sliders(extreme: Option<Extreme>) {
        FORCED.set(extreme);
    }

    pub fn force_extreme<Num: Copy>(value: &mut Num, range: &RangeInclusive<Num>) {
        match FORCED.get() {
            Some(Extreme::Min) => *value = *range.start(),
            Some(Extreme::Max) => *value = *range.end(),
            None => {}
        }
    }

    pub fn context() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::app::font_definitions());
        ctx
    }

    /// Vykreslí jeden snímek s danými událostmi a vrátí všechny texty, které se nakreslily.
    pub fn frame(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        ui_fn: impl FnMut(&mut egui::Ui),
    ) -> Vec<String> {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1060.0, 800.0),
            )),
            events,
            focused: true,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, ui_fn);
        // Textury nemá kdo nahrát na grafickou kartu, egui chce vědět, že je zahazujeme schválně.
        output.textures_delta.clear();
        let mut texts = Vec::new();
        for clipped in &output.shapes {
            collect_texts(&clipped.shape, &mut texts);
        }
        texts
    }

    /// Vykreslí několik snímků lekce (rozložení se ustálí až po pár snímcích) a vrátí texty.
    pub fn render(lesson: &mut dyn Lesson) -> Vec<String> {
        let ctx = context();
        frame(&ctx, Vec::new(), |ui| lesson.ui(ui));
        frame(&ctx, Vec::new(), |ui| lesson.ui(ui))
    }

    fn collect_texts(shape: &egui::Shape, texts: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => texts.push(text.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect_texts(s, texts)),
            _ => {}
        }
    }

    /// Napíše text do políčka u posuvníku, který kreslí `ui_fn` (první prvek na stránce).
    pub fn type_into_slider(text: &str, mut ui_fn: impl FnMut(&mut egui::Ui)) {
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        };
        let ctx = context();
        // První tabulátor vybere posuvník, druhý políčko s číslem.
        for events in [
            vec![],
            vec![],
            vec![key(egui::Key::Tab)],
            vec![],
            vec![key(egui::Key::Tab)],
            vec![],
            vec![],
            vec![egui::Event::Text(text.to_owned())],
            vec![],
            vec![key(egui::Key::Enter)],
            vec![],
        ] {
            frame(&ctx, events, &mut ui_fn);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lessons::format_number;

    #[test]
    fn parses_czech_numbers() {
        assert_eq!(parse_number("0,25"), Some(0.25));
        assert_eq!(parse_number("0.25"), Some(0.25));
        assert_eq!(parse_number(" −1,5 "), Some(-1.5));
        assert_eq!(parse_number("10 000"), Some(10_000.0));
        assert_eq!(parse_number("100×"), Some(100.0));
        assert_eq!(parse_number("abc"), None);
    }

    #[test]
    fn typed_decimal_comma_changes_slider() {
        let mut value = 0.5f64;
        testing::type_into_slider("0,25", |ui| {
            ui.add(
                number_slider(&mut value, 0.01..=1.0)
                    .custom_formatter(|value, _| format_number(value, 2)),
            );
        });
        assert!((value - 0.25).abs() < 1e-12, "{value}");
    }

    // Do posuvníku mocnin se píše mocnina, ne exponent.
    #[test]
    fn typed_power_selects_exponent() {
        for (text, expected) in [("64", 6), ("1", 0), ("100", 7), ("9999", 9)] {
            let mut exponent = 2;
            testing::type_into_slider(text, |ui| {
                ui.add(power_slider(&mut exponent, 9, 2, "×"));
            });
            assert_eq!(exponent, expected, "{text}");
        }
    }
}
