//! A game-neutral view of the character cosmetics.
//! The cosmetics tab is written once against `CosmeticsBackend`. Each game keeps its own cosmetic fields, catalogs, sprite composer and class rules behind it, and describes them as a list of slots.

pub mod sas1;
pub mod sas2;

use crate::config::SaveEditorConfig;
use eframe::egui;

/// One option of a slot.
pub struct Choice {
    /// What is stored in the save when this choice is picked.
    pub value: i32,
    pub name: String,
    /// Color shown under the tile, for color slots.
    pub swatch: Option<[u8; 3]>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlotStyle {
    /// A grid of tiles, each showing the character with that choice applied.
    /// `tall` slots preview the full body, the others a head or face.
    Tiles { tall: bool },
    /// Plain text buttons, for choices with no sprite such as the class.
    Buttons,
    /// A reserved slot nothing reads. Only the dropdown fallback lists it.
    Unused,
}

pub struct Note {
    pub text: String,
    /// Gray notes are explanations, the others are details of the current pick.
    pub gray: bool,
}

pub struct SlotSpec {
    /// Opaque to the tab, only handed back to the backend.
    pub id: usize,
    pub label: &'static str,
    pub style: SlotStyle,
    /// Shown beside the label, such as "Short (1)".
    pub current: String,
    /// The choice to highlight.
    pub selected: Option<i32>,
    /// The stored number, shown in the dropdown fallback.
    pub raw: i32,
    pub choices: Vec<Choice>,
    pub notes: Vec<Note>,
}

pub struct PreviewLine {
    pub text: String,
    pub bold: bool,
    pub color: Option<egui::Color32>,
}

/// Content of the player preview panel under the options.
pub struct PreviewPanel {
    pub body: Option<egui::TextureHandle>,
    /// Shown instead of the body when it could not be composed.
    pub body_missing: String,
    pub close_up: Option<egui::TextureHandle>,
    pub lines: Vec<PreviewLine>,
}

pub enum Readiness {
    Ready,
    /// The sprites cannot be composed, so the tab shows plain dropdowns and this message.
    Fallback {
        message: String,
    },
}

pub trait CosmeticsBackend {
    /// Called first on every frame. Loads whatever the preview needs, and says whether tiles can be drawn.
    fn readiness(&mut self) -> Readiness;
    fn slots(&self) -> Vec<SlotSpec>;
    fn set_value(&mut self, slot: usize, value: i32);
    /// The character with `choice` applied to `slot`, or None while it is not available.
    fn tile(
        &mut self,
        ctx: &egui::Context,
        slot: usize,
        choice: i32,
    ) -> Option<egui::TextureHandle>;
    fn preview(&mut self, ctx: &egui::Context) -> PreviewPanel;
    /// Game specific controls above the first slot.
    fn draw_header(&mut self, _ui: &mut egui::Ui, _config: &SaveEditorConfig) {}
}
