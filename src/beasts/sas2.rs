//! Salt and Sacrifice bestiary behind the shared beast interface.
use super::{BeastBackend, BeastEntry, matches_filter};
use crate::atlas::MonsterTextureCache;
use eframe::egui;
use sas_parser::monster_catalog::MonsterCatalog;
use sas_parser::{BestiaryBeast, SaveData};

pub struct Sas2Beasts<'a> {
    pub save: &'a mut SaveData,
    pub catalog: Option<&'a MonsterCatalog>,
    pub textures: &'a mut MonsterTextureCache,
}

fn title_of(catalog: Option<&MonsterCatalog>, id: usize) -> Option<&str> {
    catalog?
        .monsters
        .get(id)?
        .titles
        .first()
        .map(String::as_str)
}

impl BeastBackend for Sas2Beasts<'_> {
    fn catalog_ready(&self) -> bool {
        self.catalog.is_some()
    }

    fn entries(&mut self, ctx: &egui::Context, filter: &str) -> Vec<BeastEntry> {
        let Some(catalog) = self.catalog else {
            return Vec::new();
        };
        let mut entries = Vec::new();
        for id in 0..self.save.bestiary.beasts.len() {
            let name = title_of(Some(catalog), id).unwrap_or("");
            if !matches_filter(filter, name, id) {
                continue;
            }
            let monster = catalog.monsters.get(id);
            let texture =
                monster.and_then(|def| self.textures.get_or_assemble(ctx, &def.def, &def.texture));
            // Same names as the resalinated app, for example "Monster - SubType 0" or "Trap - SubType 1".
            let category = monster
                .map(|m| {
                    format!(
                        "{} - SubType {}",
                        sas_parser::monster_names::get_monster_type_name(m.type_),
                        m.sub_type
                    )
                })
                .unwrap_or_else(|| "Unknown".to_string());
            entries.push(BeastEntry {
                id,
                title: name.to_string(),
                category,
                texture,
            });
        }
        entries
    }

    fn exists(&self, id: usize) -> bool {
        id < self.save.bestiary.beasts.len()
    }

    fn title(&self, id: usize) -> String {
        title_of(self.catalog, id)
            .map(str::to_string)
            .unwrap_or_else(|| format!("Beast {}", id))
    }

    fn texture(&mut self, ctx: &egui::Context, id: usize) -> Option<egui::TextureHandle> {
        let def = self.catalog?.monsters.get(id)?;
        self.textures.get_or_assemble(ctx, &def.def, &def.texture)
    }

    fn counters(&self) -> &'static [&'static str] {
        &["Kills", "Deaths"]
    }

    fn counter(&self, id: usize, counter: usize) -> i32 {
        self.save
            .bestiary
            .beasts
            .get(id)
            .map(|beast| {
                if counter == 0 {
                    beast.kills
                } else {
                    beast.deaths
                }
            })
            .unwrap_or(0)
    }

    fn set_counter(&mut self, ids: &[usize], counter: usize, value: i32) {
        for &id in ids {
            if let Some(beast) = self.save.bestiary.beasts.get_mut(id) {
                if counter == 0 {
                    beast.kills = value;
                } else {
                    beast.deaths = value;
                }
            }
        }
    }

    fn draw_drops(&mut self, ui: &mut egui::Ui, id: usize) {
        let Some(beast) = self.save.bestiary.beasts.get_mut(id) else {
            return;
        };
        draw_drop_flags(ui, beast);
    }

    fn show_without_catalog(&mut self, ui: &mut egui::Ui, drag_speed: f32, error: Option<&str>) {
        egui::ScrollArea::vertical()
            .max_height(400.0)
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for (idx, beast) in self.save.bestiary.beasts.iter_mut().enumerate() {
                    ui.collapsing(format!("Beast {}", idx), |ui| {
                        for (label, value) in
                            [("Kills:", &mut beast.kills), ("Deaths:", &mut beast.deaths)]
                        {
                            ui.horizontal(|ui| {
                                ui.label(label);
                                ui.add(
                                    egui::DragValue::new(value)
                                        .speed(drag_speed)
                                        .range(0..=9999),
                                );
                            });
                        }
                        draw_drop_flags(ui, beast);
                    });
                }
            });
        if let Some(err) = error {
            ui.colored_label(
                egui::Color32::RED,
                format!("Monster catalog error: {}", err),
            );
        }
    }
}

fn draw_drop_flags(ui: &mut egui::Ui, beast: &mut BestiaryBeast) {
    ui.label("Drops:");
    for (drop_idx, drop) in beast.drops.iter_mut().enumerate() {
        ui.checkbox(drop, format!("Drop {}", drop_idx));
    }
}
