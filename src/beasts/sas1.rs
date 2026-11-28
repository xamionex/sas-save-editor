//! Salt and Sanctuary bestiary behind the shared beast interface.
use super::{BeastBackend, BeastEntry, matches_filter};
use crate::sas1_ui::Sas1State;
use eframe::egui;
use sas_parser::sas1::SaveData;

/// How many sprites may be composed in one frame.
/// SaS1 sprites are assembled on the spot, so loading all of them at once would freeze the window.
const TEXTURES_PER_FRAME: usize = 6;

const BEAST_DROP_SLOTS: usize = 6;

/// What the grid needs from a catalog monster, copied out so the sprite cache can borrow the state mutably.
struct MonsterInfo {
    title: String,
    name: String,
    def: String,
    texture: String,
    type_name: &'static str,
}

pub struct Sas1Beasts<'a> {
    pub save: &'a mut SaveData,
    pub state: &'a mut Sas1State,
    loads_left: usize,
}

impl<'a> Sas1Beasts<'a> {
    pub fn new(save: &'a mut SaveData, state: &'a mut Sas1State) -> Self {
        Self {
            save,
            state,
            loads_left: TEXTURES_PER_FRAME,
        }
    }

    fn info(&self, id: usize) -> Option<MonsterInfo> {
        let monster = self.state.monsters.as_ref()?.monsters.get(id)?;
        Some(MonsterInfo {
            title: monster
                .title
                .first()
                .filter(|title| !title.is_empty())
                .cloned()
                .unwrap_or_else(|| monster.name.clone()),
            name: monster.name.clone(),
            def: monster.def.clone(),
            texture: monster.texture.clone(),
            type_name: monster.type_name(),
        })
    }

    fn name_of(&self, id: usize) -> Option<String> {
        Some(self.state.monsters.as_ref()?.monsters.get(id)?.name.clone())
    }

    fn texture_for(
        &mut self,
        ctx: &egui::Context,
        info: &MonsterInfo,
    ) -> Option<egui::TextureHandle> {
        if let Some(handle) = self.state.monster_textures.get(&info.name) {
            return Some(handle.clone());
        }
        if self.state.monster_texture_failed.contains(&info.name) {
            return None;
        }
        if self.loads_left == 0 {
            // Come back next frame for the rest.
            ctx.request_repaint();
            return None;
        }
        self.loads_left -= 1;
        let handle = self
            .state
            .monster_texture(ctx, &info.name, &info.def, &info.texture);
        if handle.is_none() {
            self.state.monster_texture_failed.insert(info.name.clone());
        }
        handle
    }
}

impl BeastBackend for Sas1Beasts<'_> {
    fn catalog_ready(&self) -> bool {
        self.state.monsters.is_some()
    }

    fn entries(&mut self, ctx: &egui::Context, filter: &str) -> Vec<BeastEntry> {
        let ids: Vec<usize> = match self.state.monsters.as_ref() {
            Some(catalog) => catalog
                .monsters
                .iter()
                .enumerate()
                .filter(|(_, monster)| monster.bestiary)
                .map(|(id, _)| id)
                .collect(),
            None => return Vec::new(),
        };
        let mut entries = Vec::new();
        for id in ids {
            let Some(info) = self.info(id) else {
                continue;
            };
            if !matches_filter(filter, &info.title, id) {
                continue;
            }
            let texture = self.texture_for(ctx, &info);
            entries.push(BeastEntry {
                id,
                title: info.title,
                category: info.type_name.to_string(),
                texture,
            });
        }
        entries
    }

    fn exists(&self, id: usize) -> bool {
        self.state
            .monsters
            .as_ref()
            .and_then(|catalog| catalog.monsters.get(id))
            .is_some_and(|monster| monster.bestiary)
    }

    fn title(&self, id: usize) -> String {
        self.info(id)
            .map(|info| info.title)
            .unwrap_or_else(|| format!("Beast {}", id))
    }

    fn texture(&mut self, ctx: &egui::Context, id: usize) -> Option<egui::TextureHandle> {
        let info = self.info(id)?;
        self.texture_for(ctx, &info)
    }

    fn counters(&self) -> &'static [&'static str] {
        &["Kills", "Killed by"]
    }

    fn counter(&self, id: usize, counter: usize) -> i32 {
        let Some(name) = self.name_of(id) else {
            return 0;
        };
        self.save
            .beasts
            .get(&name)
            .map(|beast| {
                if counter == 0 {
                    beast.kills
                } else {
                    beast.killed_by
                }
            })
            .unwrap_or(0)
    }

    fn set_counter(&mut self, ids: &[usize], counter: usize, value: i32) {
        for &id in ids {
            let Some(name) = self.name_of(id) else {
                continue;
            };
            // A beast the player never met has no entry yet, so editing one creates it.
            let beast = self.save.beasts.entry(name).or_default();
            if counter == 0 {
                beast.kills = value;
            } else {
                beast.killed_by = value;
            }
        }
    }

    fn draw_drops(&mut self, ui: &mut egui::Ui, id: usize) {
        let Some(name) = self.name_of(id) else {
            return;
        };
        let labels: Vec<String> = self
            .state
            .monsters
            .as_ref()
            .and_then(|catalog| catalog.monsters.get(id))
            .map(|monster| {
                monster
                    .drops
                    .iter()
                    .map(|drop| drop.drop_loot.clone())
                    .collect()
            })
            .unwrap_or_default();
        let mut drops = self
            .save
            .beasts
            .get(&name)
            .map(|beast| beast.drops.clone())
            .unwrap_or_default();
        drops.resize(BEAST_DROP_SLOTS, 0);

        ui.label("Drops:");
        let mut changed = false;
        for (slot, count) in drops.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                match labels.get(slot).filter(|label| !label.is_empty()) {
                    Some(label) => ui.label(label),
                    None => ui.label(format!("Drop {slot}")),
                };
                changed |= ui.add(egui::DragValue::new(count)).changed();
            });
        }
        if changed {
            self.save.beasts.entry(name).or_default().drops = drops;
        }
    }

    fn show_without_catalog(&mut self, ui: &mut egui::Ui, drag_speed: f32, _error: Option<&str>) {
        ui.label("Load the game folder to view the bestiary.");
        egui::ScrollArea::vertical()
            .max_height(400.0)
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for (name, beast) in self.save.beasts.iter_mut() {
                    ui.collapsing(name.as_str(), |ui| {
                        for (label, value) in [
                            ("Kills:", &mut beast.kills),
                            ("Killed by:", &mut beast.killed_by),
                        ] {
                            ui.horizontal(|ui| {
                                ui.label(label);
                                ui.add(
                                    egui::DragValue::new(value)
                                        .speed(drag_speed)
                                        .range(0..=9999),
                                );
                            });
                        }
                    });
                }
            });
    }
}
