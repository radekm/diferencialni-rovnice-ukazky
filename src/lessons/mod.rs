//! Lekce: každá lekce učebnice má jednu interaktivní vizualizaci.

mod intro;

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

/// Naformátuje číslo s daným počtem desetinných míst a s desetinnou čárkou, jak je v češtině zvykem.
pub fn format_number(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}").replace('.', ",")
}

/// Popisek značky na ose grafu s desetinnou čárkou. Počet desetinných míst odpovídá
/// vzdálenosti značek (krok 0,1 → jedno místo, krok 5 → žádné).
pub fn axis_label(mark: egui_plot::GridMark, _range: &std::ops::RangeInclusive<f64>) -> String {
    let decimals = (-mark.step_size.log10().floor()).max(0.0) as usize;
    format_number(mark.value, decimals)
}

/// Všechny lekce v pořadí, v jakém jsou v učebnici.
pub fn all_lessons() -> Vec<Box<dyn Lesson>> {
    vec![Box::new(intro::Intro::default())]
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
        assert_eq!(format_number(-3.0, 1), "-3,0");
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
}
