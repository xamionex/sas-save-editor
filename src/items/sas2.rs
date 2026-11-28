//! Salt and Sacrifice inventory behind the shared item interface.
use super::{CatalogEntry, DefView, Icon, InvEntry, ItemBackend, ItemParams, Target, UpgradeField};
use crate::atlas::ItemAtlas;
use sas_parser::loot_catalog::{LootCatalog, LootDef, LootFieldValue};
use sas_parser::{Item, SaveData, loot_names};

/// Artifacts store their seed in the upgrade field (or `artifact_seed` in modded saves), so their upgrade drag must not clamp to 0..=10.
fn is_artifact(def: &LootDef) -> bool {
    def.type_ == 6 && (3..=5).contains(&def.sub_type)
}

fn category_of(def: &LootDef) -> String {
    format!(
        "{} - {}",
        loot_names::get_type_name(def.type_),
        loot_names::get_subtype_name(def.type_, def.sub_type)
    )
}

pub struct Sas2Items<'a> {
    pub save: &'a mut SaveData,
    pub catalog: Option<&'a LootCatalog>,
    pub atlas: Option<&'a ItemAtlas>,
}

impl Sas2Items<'_> {
    fn def_at(&self, loot_idx: i32) -> Option<&LootDef> {
        self.catalog
            .and_then(|catalog| catalog.loot_defs.get(loot_idx as usize))
    }

    fn icon_for(&self, def: Option<&LootDef>) -> Option<Icon> {
        let atlas = self.atlas?;
        let uv = atlas.icon_uv(def?)?;
        Some(Icon {
            texture: egui::load::SizedTexture::from_handle(&atlas.texture),
            uv,
        })
    }

    fn def_view(def: &LootDef) -> DefView {
        let fields = def
            .fields
            .iter()
            .map(|field| {
                let name = loot_names::get_field_name(def.type_, field.id);
                let value = match &field.value {
                    LootFieldValue::Float(v) => format!("{:.2}", v),
                    LootFieldValue::Int(v) => v.to_string(),
                    LootFieldValue::Bool(v) => v.to_string(),
                    LootFieldValue::String(v) => v.clone(),
                };
                (name.to_string(), value)
            })
            .collect();
        DefView {
            name: def.name.clone(),
            title: def.title.first().cloned().unwrap_or_default(),
            description: def.description.first().cloned().unwrap_or_default(),
            type_line: category_of(def),
            cost_line: format!("Cost: {:.0}", def.cost),
            fields,
        }
    }

    fn any_artifact(&self, indices: &[usize]) -> bool {
        indices.iter().any(|&idx| {
            self.save
                .equipment
                .inventory_items
                .get(idx)
                .and_then(|item| self.def_at(item.loot_idx))
                .is_some_and(is_artifact)
        })
    }

    fn catalog_artifact(&self, id: usize) -> bool {
        self.catalog
            .and_then(|catalog| catalog.loot_defs.get(id))
            .is_some_and(is_artifact)
    }
}

impl ItemBackend for Sas2Items<'_> {
    fn catalog_ready(&self) -> bool {
        self.catalog.is_some()
    }

    fn has_stockpile(&self) -> bool {
        true
    }

    fn inventory(&self) -> Vec<InvEntry> {
        self.save
            .equipment
            .inventory_items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let def = self.def_at(item.loot_idx);
                let artifact = def.is_some_and(is_artifact);
                let seed = artifact.then(|| crate::artifact::artifact_seed(item));
                // Artifacts have no 0-10 upgrade, their upgrade field holds the seed, so the badge shows the tier (seed / 2000).
                let badge_level = match seed {
                    Some(seed) => crate::artifact::artifact_tier(seed),
                    None => item.upgrade,
                };
                InvEntry {
                    index,
                    name: def.map(|d| d.name.clone()).unwrap_or_default(),
                    title: def
                        .and_then(|d| d.title.first())
                        .cloned()
                        .unwrap_or_else(|| format!("Item {}", item.loot_idx)),
                    has_def: def.is_some(),
                    category: def.map(category_of).unwrap_or_else(|| "Other".to_string()),
                    icon: self.icon_for(def),
                    count: item.count,
                    badge_level,
                    seed,
                    stockpiled: item.stock_piled,
                    id_text: item.loot_idx.to_string(),
                }
            })
            .collect()
    }

    fn contains(&self, index: usize) -> bool {
        index < self.save.equipment.inventory_items.len()
    }

    fn item_def(&self, index: usize) -> Option<DefView> {
        let item = self.save.equipment.inventory_items.get(index)?;
        self.def_at(item.loot_idx).map(Self::def_view)
    }

    fn item_params(&self, index: usize) -> Option<ItemParams> {
        let item = self.save.equipment.inventory_items.get(index)?;
        let upgrade = if self.any_artifact(&[index]) {
            crate::artifact::artifact_seed(item)
        } else {
            item.upgrade
        };
        Some(ItemParams {
            count: item.count,
            upgrade,
        })
    }

    fn set_counts(&mut self, indices: &[usize], count: i32) {
        for &idx in indices {
            if let Some(item) = self.save.equipment.inventory_items.get_mut(idx) {
                item.count = count;
            }
        }
    }

    fn set_upgrades(&mut self, indices: &[usize], upgrade: i32) {
        let any_artifact = self.any_artifact(indices);
        for &idx in indices {
            if let Some(item) = self.save.equipment.inventory_items.get_mut(idx) {
                item.upgrade = upgrade;
                if any_artifact {
                    item.artifact_seed = upgrade;
                }
            }
        }
    }

    fn upgrade_field(&self, target: Target) -> UpgradeField {
        let artifact = match target {
            Target::Items(indices) => self.any_artifact(indices),
            Target::Catalog(id) => self.catalog_artifact(id),
        };
        if artifact {
            UpgradeField {
                label: "Seed",
                min: 0,
                max: 82000,
            }
        } else {
            UpgradeField {
                label: "Upgrade",
                min: 0,
                max: 10,
            }
        }
    }

    fn upgrade_note(&self, target: Target, upgrade: i32) -> Option<String> {
        let artifact = match target {
            Target::Items(&[single]) => self.any_artifact(&[single]),
            Target::Items(_) => false,
            Target::Catalog(id) => self.catalog_artifact(id),
        };
        artifact.then(|| format!("Tier: {}", crate::artifact::artifact_tier(upgrade)))
    }

    fn swap(&mut self, a: usize, b: usize) {
        self.save.equipment.inventory_items.swap(a, b);
    }

    fn remove(&mut self, indices: &[usize]) {
        let mut sorted: Vec<usize> = indices.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        for idx in sorted.into_iter().rev() {
            if idx < self.save.equipment.inventory_items.len() {
                self.save.equipment.inventory_items.remove(idx);
            }
        }
    }

    fn clone_item(&mut self, index: usize) -> Option<usize> {
        let items = &mut self.save.equipment.inventory_items;
        let clone = items.get(index)?.clone();
        items.push(clone);
        Some(items.len() - 1)
    }

    fn catalog(&self) -> Vec<CatalogEntry> {
        let Some(catalog) = self.catalog else {
            return Vec::new();
        };
        catalog
            .loot_defs
            .iter()
            .enumerate()
            .map(|(id, def)| CatalogEntry {
                id,
                name: def.name.clone(),
                title: def.title.first().cloned().unwrap_or_default(),
                category: category_of(def),
                icon: self.icon_for(Some(def)),
                id_text: id.to_string(),
            })
            .collect()
    }

    fn catalog_def(&self, id: usize) -> Option<DefView> {
        self.catalog
            .and_then(|catalog| catalog.loot_defs.get(id))
            .map(Self::def_view)
    }

    fn add(&mut self, id: usize, params: ItemParams, stockpile: bool) -> bool {
        self.save.equipment.inventory_items.push(Item {
            loot_idx: id as i32,
            count: params.count,
            upgrade: params.upgrade,
            stock_piled: stockpile,
            artifact_seed: -1,
            item_version: 0,
            rarity: 1,
        });
        true
    }
}
