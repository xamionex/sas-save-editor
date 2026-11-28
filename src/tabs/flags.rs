use crate::app::SaveEditor;
use eframe::egui;
use egui::{ScrollArea, Ui};
use sas_parser::SaveData;
use sas_parser::types::ng_level;

/// Shared flag list editor used by both game backends.
pub fn flag_list(ui: &mut Ui, flags: &mut Vec<String>) -> bool {
    let mut changed = false;
    ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
        let mut to_remove = None;
        for (i, flag) in flags.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                changed |= ui.text_edit_singleline(flag).changed();
                if ui.button("Remove").clicked() {
                    to_remove = Some(i);
                }
            });
        }
        if let Some(i) = to_remove {
            flags.remove(i);
            changed = true;
        }
    });
    ui.horizontal(|ui| {
        if ui.button("Add Flag").clicked() {
            flags.push(String::new());
            changed = true;
        }
    });
    changed
}

impl SaveEditor {
    pub fn show_flags_ui(&mut self, ui: &mut Ui, save: &mut SaveData) {
        ui.label("Flags:");
        if flag_list(ui, &mut save.flags.flags) {
            ng_level::update_ng_level(&mut save.flags);
        }

        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Bounty Seed:");
            ui.add(
                egui::DragValue::new(&mut save.flags.bounty_seed)
                    .speed(self.config.drag_value_sensitivity)
                    .range(0..=999999),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Bounties Complete (bitmask):");
            ui.add(
                egui::DragValue::new(&mut save.flags.bounties_complete)
                    .speed(self.config.drag_value_sensitivity)
                    .range(0..=999999),
            );
        });

        self.add_ng_level_label(ui, save);
        ui.label("Note: NG level is derived from flags.");
        ui.label(
            "Flags that preserve across NG cycles: v$t_AREA_NOWHERE, dawnlight_saved, shroud_saved, blueheart_saved, oath_saved, sheriff_saved, chaos_saved. \
             The flag $1ntr0 is automatically added if missing.",
        );
    }
}

pub mod sas1 {
    use crate::sas1_ui::Sas1State;
    use eframe::egui;
    use egui::Ui;
    use sas_parser::sas1 as sas1_game;

    pub fn flags(ui: &mut Ui, save: &mut sas1_game::SaveData, _state: &mut Sas1State) {
        crate::tabs::flags::flag_list(ui, &mut save.flags);
    }
}
