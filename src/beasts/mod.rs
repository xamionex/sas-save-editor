//! A game-neutral view of the bestiary.
//! The bestiary tab is written once against `BeastBackend`, and each game keeps its own save layout, catalog and sprite loading behind it.

pub mod sas1;
pub mod sas2;

use eframe::egui;

/// One selectable beast in the grid.
pub struct BeastEntry {
    /// Opaque to the tab, only handed back to the backend.
    pub id: usize,
    pub title: String,
    /// Grouping label such as "Monster - SubType 0".
    pub category: String,
    pub texture: Option<egui::TextureHandle>,
}

/// Search shared by every game: the title or the numeric id contains the filter (already lowercase).
pub fn matches_filter(filter: &str, title: &str, id: usize) -> bool {
    title.to_lowercase().contains(filter) || id.to_string().contains(filter)
}

pub trait BeastBackend {
    /// True once the monster catalog is loaded. Without it there are no names or sprites.
    fn catalog_ready(&self) -> bool;
    /// Beasts that match `filter`, in display order. Textures are filled in as far as they have loaded.
    fn entries(&mut self, ctx: &egui::Context, filter: &str) -> Vec<BeastEntry>;
    fn exists(&self, id: usize) -> bool;
    /// Heading shown above the details of one beast.
    fn title(&self, id: usize) -> String;
    fn texture(&mut self, ctx: &egui::Context, id: usize) -> Option<egui::TextureHandle>;

    /// Names of the counters every beast has, such as "Kills" and "Deaths".
    fn counters(&self) -> &'static [&'static str];
    fn counter(&self, id: usize, counter: usize) -> i32;
    fn set_counter(&mut self, ids: &[usize], counter: usize, value: i32);
    /// Drop flags or counts, drawn below the counters of a single beast.
    fn draw_drops(&mut self, ui: &mut egui::Ui, id: usize);

    /// What to show while the catalog is missing. `error` is why it failed to load, if it did.
    fn show_without_catalog(&mut self, ui: &mut egui::Ui, drag_speed: f32, error: Option<&str>);
}
