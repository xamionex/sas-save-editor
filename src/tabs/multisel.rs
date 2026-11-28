use eframe::egui;
use egui::{Rect, Ui};
use std::collections::HashSet;

pub use sas_ui::grid::{CLICK_DIST, GridSel, MIN_BOX_SIZE, grid_scroll_source, paint_sel_outline};

/// How item upgrade levels are shown on grid icons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum UpgradeStyle {
    /// No upgrade indicator.
    #[default]
    Off,
    /// Arabic digits (0-10).
    Digits,
    /// Roman numerals (I, II, ... X).
    Roman,
}

/// Format an upgrade level per the given style ("" when off).
pub fn upgrade_label(style: UpgradeStyle, level: i32) -> String {
    match style {
        UpgradeStyle::Off => String::new(),
        UpgradeStyle::Digits => level.to_string(),
        UpgradeStyle::Roman => {
            const ROMAN: [&str; 11] = [
                "0", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X",
            ];
            ROMAN
                .get(level.clamp(0, 10) as usize)
                .copied()
                .unwrap_or("")
                .to_string()
        }
    }
}

/// Paint a small badge with `text` in a corner of `rect`.
/// `corner`: 0 = bottom-right, 1 = bottom-left.
fn paint_badge(ui: &egui::Ui, rect: Rect, text: &str, corner: u8) {
    if text.is_empty() {
        return;
    }
    let font_size = ui
        .style()
        .text_styles
        .get(&egui::TextStyle::Body)
        .map(|f| f.size)
        .unwrap_or(13.0)
        * 0.9;
    let font = egui::FontId::proportional(font_size);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font, egui::Color32::WHITE);
    let pad = 2.0;
    let badge_size = galley.size() + egui::vec2(pad * 2.0, pad);
    let badge_rect = match corner {
        // Bottom-right, used by upgrade and tier badges.
        0 => Rect::from_min_max(
            egui::pos2(rect.max.x - badge_size.x, rect.max.y - badge_size.y),
            rect.max,
        ),
        // Bottom-left, used by artifact seed badges.
        1 => Rect::from_min_max(
            egui::pos2(rect.min.x, rect.max.y - badge_size.y),
            egui::pos2(rect.min.x + badge_size.x, rect.max.y),
        ),
        // Top-right, used by stack count badges.
        _ => Rect::from_min_max(
            egui::pos2(rect.max.x - badge_size.x, rect.min.y),
            egui::pos2(rect.max.x, rect.min.y + badge_size.y),
        ),
    };
    let painter = ui.painter();
    painter.rect_filled(badge_rect, 3.0, egui::Color32::from_black_alpha(180));
    painter.rect_stroke(
        badge_rect,
        3.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_gray(120)),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        egui::pos2(badge_rect.min.x + pad, badge_rect.min.y + pad * 0.5),
        galley,
        egui::Color32::WHITE,
    );
}

/// Draw the stack count in the top-right corner of an icon, using the same badge style as the artifact seed and upgrade indicators.
pub fn paint_count_badge(ui: &egui::Ui, rect: Rect, count: i32) {
    if count <= 1 {
        return;
    }
    paint_badge(ui, rect, &count.to_string(), 2);
}

/// Paint the upgrade level badge in the bottom-right corner of the icon rect.
pub fn paint_upgrade_badge(ui: &egui::Ui, rect: Rect, style: UpgradeStyle, level: i32) {
    if style == UpgradeStyle::Off || level <= 0 {
        return;
    }
    paint_badge(ui, rect, &upgrade_label(style, level), 0);
}

/// Paint the artifact seed badge in the bottom-left corner of the icon rect.
pub fn paint_seed_badge(ui: &egui::Ui, rect: Rect, style: UpgradeStyle, seed: i32) {
    if style == UpgradeStyle::Off {
        return;
    }
    paint_badge(ui, rect, &seed.to_string(), 1);
}

/// Render a set of category checkboxes for the "Remove all by type" pickers.
/// Up to 9 categories render as a vertical list, more than 9 render in a 3-column grid inside a bounded scroll area, so the window never grows past the screen and stays closable.
pub fn category_checkboxes(ui: &mut Ui, cats: &[String], checked: &mut HashSet<String>) {
    if cats.len() > 9 {
        egui::ScrollArea::vertical()
            .max_height(300.0)
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                egui::Grid::new("remove_all_cats")
                    .spacing([16.0, 4.0])
                    .num_columns(3)
                    .show(ui, |ui| {
                        for (i, cat) in cats.iter().enumerate() {
                            let mut c = checked.contains(cat);
                            if ui.checkbox(&mut c, cat).changed() {
                                if c {
                                    checked.insert(cat.clone());
                                } else {
                                    checked.remove(cat);
                                }
                            }
                            if (i + 1) % 3 == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
    } else {
        for cat in cats {
            let mut c = checked.contains(cat);
            if ui.checkbox(&mut c, cat).changed() {
                if c {
                    checked.insert(cat.clone());
                } else {
                    checked.remove(cat);
                }
            }
        }
    }
}

/// Shared multi-selection help text shown by the "Mouse usage help" button.
pub const MULTISEL_HELP: &str = "Multi-select:\n\
    \u{2022} Left click: select an item\n\
    \u{2022} Ctrl + click: toggle an item in/out of the selection\n\
    \u{2022} Shift + click: select the range between the last click and the item (replaces the selection)\n\
    \u{2022} Shift + Ctrl + click: add the range to the selection\n\
    \u{2022} Shift + hold and drag: draw a selection box over the items to select\n\
    \u{2022} Shift + Ctrl + hold and drag: add the boxed items to the selection\n\
    \u{2022} Hold left click and drag: move the view\n\
    \n\
    Selected items are edited together in the sidebar.";

/// Draw a "Mouse usage help" button that opens a popup with the shared help text plus any tab-specific lines.
/// Call it in the tab header row.
pub fn mouse_help_button(ui: &mut Ui, extra_lines: &[&str]) {
    let mut open = false;
    ui.menu_button("Mouse usage help", |ui| {
        open = true;
        ui.label(egui::RichText::new(MULTISEL_HELP).weak());
        for line in extra_lines {
            ui.separator();
            ui.label(egui::RichText::new(*line).weak());
        }
    });
    let _ = open;
}
