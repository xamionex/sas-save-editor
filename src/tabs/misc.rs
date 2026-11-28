//! SaS1-only tabs without SaS2 counterparts: Creeds, Sanctuaries, Salt and Randomizer.

pub mod sas1 {
    use crate::sas1_ui::Sas1State;
    use eframe::egui;
    use egui::{Ui, vec2};
    use sas_parser::sas1 as sas1_game;
    use sas_parser::sas1::names;
    use std::collections::HashMap;

    pub fn creeds(ui: &mut Ui, save: &mut sas1_game::SaveData, state: &Sas1State) {
        ui.heading("Creeds");
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("sas1_creeds")
                .num_columns(3)
                .striped(true)
                .show(ui, |ui| {
                    ui.label("Creed");
                    ui.label("Standing");
                    ui.label("Level");
                    ui.end_row();
                    for index in 0..10 {
                        ui.label(names::creed_name(index as i32));
                        ui.add(egui::DragValue::new(&mut save.creed_standing[index]));
                        ui.add(egui::DragValue::new(&mut save.creed_level[index]));
                        ui.end_row();
                    }
                });
            ui.separator();
            ui.heading("Creed unlocks");
            egui::Grid::new("sas1_creed_unlocks")
                .num_columns(5)
                .show(ui, |ui| {
                    ui.label("Creed");
                    for column in 0..4 {
                        ui.label(format!("Unlock {column}"));
                    }
                    ui.end_row();
                    for row in 0..10 {
                        ui.label(names::creed_name(row as i32));
                        for column in 0..4 {
                            ui.add(egui::DragValue::new(&mut save.creed_unlocks[row][column]));
                        }
                        ui.end_row();
                    }
                });
            ui.separator();
            ui.heading("NPC standing");
            egui::Grid::new("sas1_npc")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    ui.label("NPC");
                    ui.label("Standing");
                    ui.end_row();
                    for (index, value) in save.npc_standing.iter_mut().enumerate() {
                        let label = names::npc_monster_name(index)
                            .and_then(|name| {
                                state
                                    .monsters
                                    .as_ref()
                                    .and_then(|catalog| catalog.find(name))
                            })
                            .and_then(|monster| monster.title.first().cloned())
                            .unwrap_or_else(|| format!("NPC {index}"));
                        ui.label(label);
                        ui.add(egui::DragValue::new(value));
                        ui.end_row();
                    }
                });
        });
    }

    pub fn sanctuaries(ui: &mut Ui, save: &mut sas1_game::SaveData, state: &mut Sas1State) {
        ui.heading("Sanctuaries");
        let base_names: Vec<String> = (0..save.sanctuaries.len())
            .map(|index| {
                names::sanctuary_name(index)
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("Sanctuary {index}"))
            })
            .collect();
        let mut counts: HashMap<String, usize> = HashMap::new();
        for name in &base_names {
            *counts.entry(name.clone()).or_default() += 1;
        }
        let mut seen: HashMap<String, usize> = HashMap::new();
        let labels: Vec<String> = base_names
            .iter()
            .map(|name| {
                if counts.get(name).copied().unwrap_or(0) > 1 {
                    let occurrence = seen.entry(name.clone()).or_insert(0);
                    *occurrence += 1;
                    format!("{name} ({occurrence})")
                } else {
                    name.clone()
                }
            })
            .collect();
        egui::ScrollArea::both().show(ui, |ui| {
            egui::Grid::new("sas1_sanctuaries")
                .num_columns(9)
                .striped(true)
                .show(ui, |ui| {
                    ui.label("#");
                    ui.label("Preview");
                    ui.label("Name");
                    ui.label("Creed");
                    ui.label("Visits");
                    for index in 0..4 {
                        ui.label(format!("Merchant {}", index + 1));
                    }
                    ui.end_row();
                    for index in 0..save.sanctuaries.len() {
                        let (creed, visits, pilgrims) = {
                            let sanctuary = &save.sanctuaries[index];
                            (
                                sanctuary.creed,
                                sanctuary.visit_count,
                                sanctuary.pilgrims.clone(),
                            )
                        };
                        ui.label(index.to_string());
                        if let Some((handle, uv)) = state.sanctuary_preview(ui.ctx(), index) {
                            ui.add(
                                egui::Image::from_texture(&handle)
                                    .uv(uv)
                                    .fit_to_exact_size(vec2(96.0, 64.0)),
                            );
                        } else {
                            ui.allocate_space(vec2(96.0, 64.0));
                        }
                        ui.label(&labels[index]);
                        ui.horizontal(|ui| {
                            if let Some((handle, uv)) = state.creed_icon(ui.ctx(), creed) {
                                ui.add(
                                    egui::Image::from_texture(&handle)
                                        .uv(uv)
                                        .fit_to_exact_size(vec2(24.0, 24.0)),
                                );
                            } else {
                                ui.allocate_space(vec2(24.0, 24.0));
                            }
                            egui::ComboBox::from_id_salt(("sas1_sanct_creed", index))
                                .selected_text(names::creed_name(creed))
                                .show_ui(ui, |ui| {
                                    for choice in 0..10 {
                                        ui.selectable_value(
                                            &mut save.sanctuaries[index].creed,
                                            choice,
                                            names::creed_name(choice),
                                        );
                                    }
                                });
                        });
                        ui.add(
                            egui::DragValue::new(&mut save.sanctuaries[index].visit_count)
                                .range(0..=999999),
                        );
                        for pilgrim in 0..4 {
                            if save.sanctuaries[index].pilgrims.len() < 4 {
                                save.sanctuaries[index].pilgrims.resize(4, 0);
                            }
                            egui::ComboBox::from_id_salt(("sas1_sanct_pilgrim", index, pilgrim))
                                .selected_text(names::merchant_name(
                                    save.sanctuaries[index].pilgrims[pilgrim],
                                ))
                                .show_ui(ui, |ui| {
                                    for choice in 0..9 {
                                        ui.selectable_value(
                                            &mut save.sanctuaries[index].pilgrims[pilgrim],
                                            choice,
                                            names::merchant_name(choice),
                                        );
                                    }
                                });
                        }
                        ui.end_row();
                        let _ = (visits, pilgrims);
                    }
                });
        });
    }

    pub fn salt(ui: &mut Ui, save: &mut sas1_game::SaveData) {
        ui.horizontal(|ui| {
            ui.label("Salt:");
            ui.add(egui::DragValue::new(&mut save.salt).range(0..=i32::MAX));
            ui.label("Gold:");
            ui.add(egui::DragValue::new(&mut save.gold).range(0..=i32::MAX));
        });
        ui.separator();
        let mut has_owner = save.salt_owner.is_some();
        if ui.checkbox(&mut has_owner, "Dropped salt owner").changed() {
            save.salt_owner = if has_owner {
                Some(sas1_game::SaltOwner {
                    salt_tied_up: save.salt.max(0),
                    x: 0.0,
                    y: 0.0,
                })
            } else {
                None
            };
        }
        if let Some(owner) = &mut save.salt_owner {
            ui.horizontal(|ui| {
                ui.label("Salt tied up:");
                ui.add(egui::DragValue::new(&mut owner.salt_tied_up));
                ui.label("X:");
                ui.add(egui::DragValue::new(&mut owner.x));
                ui.label("Y:");
                ui.add(egui::DragValue::new(&mut owner.y));
            });
        }
        ui.separator();
        let mut has_statue = save.salt_statue.is_some();
        if ui.checkbox(&mut has_statue, "Salt statue").changed() {
            save.salt_statue = if has_statue {
                Some(sas1_game::SaltStatue::default())
            } else {
                None
            };
        }
        if let Some(statue) = &mut save.salt_statue {
            ui.horizontal(|ui| {
                ui.label("X:");
                ui.add(egui::DragValue::new(&mut statue.x));
                ui.label("Y:");
                ui.add(egui::DragValue::new(&mut statue.y));
                ui.label("Anim:");
                ui.add(egui::DragValue::new(&mut statue.anim));
                ui.label("Key:");
                ui.add(egui::DragValue::new(&mut statue.key));
                ui.label("Face:");
                ui.add(egui::DragValue::new(&mut statue.face));
                ui.label("Salt:");
                ui.add(egui::DragValue::new(&mut statue.salt));
            });
        }
    }

    pub fn randomizer(ui: &mut Ui, randomizer: &Option<sas1_game::RandomizerExt>) {
        let Some(randomizer) = randomizer else {
            ui.label("This save has no datN.rand randomizer extension.");
            return;
        };
        ui.label(format!("Seed {}", randomizer.seed));
        ui.label(format!("Version {}", randomizer.rand_version));
        ui.label(format!(
            "Challenges {} / {}",
            randomizer.challenge_5, randomizer.challenge_6
        ));
        ui.label(format!("Segments {}", randomizer.segments.len()));
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("sas1_rand_tiers")
                .num_columns(2)
                .show(ui, |ui| {
                    for tier in &randomizer.monster_tiers {
                        ui.label(&tier.name);
                        ui.label(tier.tier.to_string());
                        ui.end_row();
                    }
                });
        });
    }
}
