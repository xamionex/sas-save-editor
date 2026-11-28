//! Salt and Sacrifice skill tree behind the shared tree interface.
use super::{Currency, NodeGeom, NodeText, Terms, TreeBackend, TreeStatus};
use crate::atlas::ItemAtlas;
use crate::items::Icon;
use eframe::egui::{self, Rect, pos2};
use sas_parser::SaveData;
use sas_parser::loot_catalog::LootCatalog;
use sas_parser::skilltree::{SKILL_IMG, SkillTreeCatalog};

pub struct Sas2Tree<'a> {
    pub save: &'a mut SaveData,
    pub catalog: Option<&'a SkillTreeCatalog>,
    pub catalog_error: Option<&'a str>,
    pub texture: Option<&'a egui::TextureHandle>,
    pub texture_error: Option<&'a str>,
    pub loot: Option<&'a LootCatalog>,
    pub atlas: Option<&'a ItemAtlas>,
}

impl Sas2Tree<'_> {
    fn stone_index(&self, currency: Currency) -> Option<usize> {
        let loot = self.loot?;
        match currency {
            Currency::Black => loot.black_starstone_index,
            Currency::Gray => loot.gray_starstone_index,
        }
    }
}

impl TreeBackend for Sas2Tree<'_> {
    fn status(&self) -> TreeStatus {
        if self.catalog.is_none() {
            return TreeStatus::Missing {
                message: "Skill tree catalog not loaded.".into(),
                error: self.catalog_error.map(str::to_string),
            };
        }
        if self.texture.is_none() {
            return TreeStatus::Missing {
                message: "Skill tree texture not loaded.".into(),
                error: self.texture_error.map(str::to_string),
            };
        }
        TreeStatus::Ready
    }

    fn texture(&self) -> Option<egui::TextureHandle> {
        self.texture.cloned()
    }

    fn nodes(&self) -> Vec<NodeGeom> {
        let (Some(catalog), Some(texture)) = (self.catalog, self.texture) else {
            return Vec::new();
        };
        let tex_size = texture.size_vec2();
        let tile_size = 128.0;
        let tiles_per_row = (tex_size.x / tile_size) as i32;
        catalog
            .nodes
            .iter()
            .map(|node| {
                let icon_idx = SKILL_IMG.get(node.node_type as usize).copied().unwrap_or(0);
                let tile_x = (icon_idx / tiles_per_row) as f32 * tile_size;
                let tile_y = (icon_idx % tiles_per_row) as f32 * tile_size;
                let uv = Rect::from_min_max(
                    pos2(tile_x / tex_size.x, tile_y / tex_size.y),
                    pos2(
                        (tile_x + tile_size) / tex_size.x,
                        (tile_y + tile_size) / tex_size.y,
                    ),
                );
                NodeGeom {
                    id: node.id,
                    x: node.loc_x,
                    y: node.loc_y,
                    parents: node.parents,
                    max_unlock: node.max_unlock(),
                    cost: node.cost,
                    uv,
                }
            })
            .collect()
    }

    fn describe(&self, id: usize) -> Option<NodeText> {
        let node = self.catalog?.nodes.get(id)?;
        Some(NodeText {
            title: node.titles[0].clone(),
            description: node.descriptions[0].clone(),
            type_line: node
                .stat_name()
                .unwrap_or("Weapon/Glyph unlock")
                .to_string(),
            value: node.value.to_string(),
        })
    }

    fn parent_titles(&self, id: usize) -> Vec<String> {
        let Some(catalog) = self.catalog else {
            return Vec::new();
        };
        let Some(node) = catalog.nodes.get(id) else {
            return Vec::new();
        };
        node.parents
            .iter()
            .filter(|&&parent| parent >= 0)
            .filter_map(|&parent| catalog.nodes.get(parent as usize))
            .map(|parent| parent.titles[0].clone())
            .collect()
    }

    fn terms(&self) -> Terms {
        Terms {
            black: "Black Starstones",
            gray: "Gray Starstones",
            plural: "starstones",
        }
    }

    fn level(&self, id: usize) -> i32 {
        self.save.stats.tree_unlocks.get(id).copied().unwrap_or(0)
    }

    fn set_level(&mut self, id: usize, level: i32) {
        if let Some(entry) = self.save.stats.tree_unlocks.get_mut(id) {
            *entry = level;
        }
    }

    fn point_budget(&self) -> Option<i32> {
        Some(self.save.stats.level - 1)
    }

    fn count(&self, currency: Currency) -> i32 {
        let Some(idx) = self.stone_index(currency) else {
            return 0;
        };
        self.save
            .equipment
            .inventory_items
            .iter()
            .find(|item| item.loot_idx == idx as i32)
            .map(|item| item.count)
            .unwrap_or(0)
    }

    fn adjust(&mut self, currency: Currency, delta: i32) {
        let idx = self.stone_index(currency);
        crate::app::SaveEditor::adjust_starstone(self.save, idx, delta);
    }

    fn currency_icon(&self, currency: Currency) -> Option<Icon> {
        let idx = self.stone_index(currency)?;
        let atlas = self.atlas?;
        let def = self.loot?.loot_defs.get(idx)?;
        let uv = atlas.icon_uv(def)?;
        Some(Icon {
            texture: egui::load::SizedTexture::from_handle(&atlas.texture),
            uv,
        })
    }

    fn class_slots(&self) -> usize {
        self.save.stats.class_unlocks.len()
    }

    fn class_unlock(&self, slot: usize) -> i32 {
        self.save
            .stats
            .class_unlocks
            .get(slot)
            .copied()
            .unwrap_or(-1)
    }

    fn set_class_unlock(&mut self, slot: usize, node: Option<usize>) {
        let Some(entry) = self.save.stats.class_unlocks.get_mut(slot) else {
            return;
        };
        *entry = node.map(|id| id as i32).unwrap_or(-1);
        // The first two slots feed the stat calculation, the third never did and is kept that way.
        if node.is_some() && slot < 2 {
            self.recalc();
        }
    }

    fn recalc(&mut self) {
        if let Some(catalog) = self.catalog {
            crate::app::SaveEditor::recalc_player_stats(self.save, catalog);
        }
    }
}
