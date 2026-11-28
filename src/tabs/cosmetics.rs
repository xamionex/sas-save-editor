//! Cosmetics tab shared by every game.
//! All game specific data goes through `CosmeticsBackend`, which describes the cosmetics as a list of slots, so this file owns the tile pickers, the preview panel and the dropdown fallback for both games.
use crate::config::SaveEditorConfig;
use crate::looks::{CosmeticsBackend, PreviewPanel, Readiness, SlotSpec, SlotStyle};
use eframe::egui;
use egui::Ui;
use std::collections::HashMap;

/// Draws a preview image inside a fixed tile box, keeping its aspect ratio.
/// The framed box is always the requested size, so tall and square previews share the same grid.
pub fn tile_image(
    ui: &mut Ui,
    tex: &Option<egui::TextureHandle>,
    tile_box: egui::Vec2,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(tile_box, egui::Sense::click());
    let visuals = ui.style().interact(&response);
    let mut stroke = visuals.bg_stroke;
    if stroke.color.a() == 0 {
        stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    }
    ui.painter().rect(
        rect,
        2.0,
        visuals.weak_bg_fill,
        stroke,
        egui::StrokeKind::Inside,
    );
    if let Some(tex) = tex {
        let inner = rect.shrink2(ui.spacing().button_padding);
        let size = tex.size_vec2();
        let scale = (inner.width() / size.x.max(1.0))
            .min(inner.height() / size.y.max(1.0))
            .max(0.01);
        let fitted = egui::Rect::from_center_size(inner.center(), size * scale);
        egui::Image::from_texture(tex).paint_at(ui, fitted);
    }
    response
}

/// Draw the cosmetics tab for whichever game `backend` belongs to.
pub fn show(ui: &mut Ui, config: &SaveEditorConfig, backend: &mut dyn CosmeticsBackend) {
    if let Readiness::Fallback { message } = backend.readiness() {
        show_fallback(ui, config, backend, &message);
        return;
    }
    let ctx = ui.ctx().clone();

    // The player preview sits under the options, so it stays visible while they scroll.
    let preview_height = (ui.available_height() * 0.35).clamp(150.0, 320.0);
    egui::Panel::bottom("cosmetics_player_preview")
        .frame(egui::Frame::side_top_panel(&ui.style()).inner_margin(egui::Margin::same(2)))
        .resizable(true)
        .default_size(preview_height)
        .min_size(120.0)
        .show(ui, |ui| {
            let panel = backend.preview(&ctx);
            show_preview(ui, &panel);
        });

    egui::ScrollArea::both()
        .scroll_source(crate::tabs::tile_grid::grid_scroll_source(ui))
        .auto_shrink([false; 2])
        .show_viewport(ui, |ui, viewport| {
            ui.style_mut().interaction.selectable_labels = false;
            let overscan = 3.0 * (config.item_icon_size + 2.0 * ui.spacing().button_padding.x);
            let cull_min = viewport.min.x - overscan;
            let cull_max = viewport.max.x + overscan;

            // Game specific controls come first, so they scroll with everything else instead of being pinned above it.
            backend.draw_header(ui, config);
            let specs = backend.slots();

            // Compose every tile once. The grid callback needs the textures while `backend` is
            // also borrowed by the button slots, so the tiles are collected up front.
            let mut textures: HashMap<(usize, i32), Option<egui::TextureHandle>> = HashMap::new();
            for spec in &specs {
                if matches!(spec.style, SlotStyle::Tiles { .. }) {
                    for choice in &spec.choices {
                        let texture = backend.tile(&ctx, spec.id, choice.value);
                        textures.insert((spec.id, choice.value), texture);
                    }
                }
            }

            let mut picked = None;
            for spec in &specs {
                match spec.style {
                    SlotStyle::Tiles { tall } => show_tile_slot(
                        ui,
                        config,
                        spec,
                        tall,
                        &textures,
                        &mut picked,
                        (cull_min, cull_max),
                    ),
                    SlotStyle::Buttons => show_button_slot(ui, config, backend, spec),
                    // Nothing in the game reads it, so only the dropdown fallback lists it.
                    SlotStyle::Unused => continue,
                }
                ui.add_space(6.0);
            }
            if let Some((slot, value)) = picked {
                backend.set_value(slot, value);
            }
        });
}

/// The label, then the current pick in gray.
fn show_slot_header(ui: &mut Ui, spec: &SlotSpec, font_size: f32) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("{}:", spec.label))
                .strong()
                .size(font_size),
        );
        ui.label(
            egui::RichText::new(&spec.current)
                .size(font_size)
                .color(egui::Color32::GRAY),
        );
    });
}

/// One cosmetic slot rendered as a single fixed-height row of sprite tiles.
fn show_tile_slot(
    ui: &mut Ui,
    config: &SaveEditorConfig,
    spec: &SlotSpec,
    tall: bool,
    textures: &HashMap<(usize, i32), Option<egui::TextureHandle>>,
    picked: &mut Option<(usize, i32)>,
    cull_x: (f32, f32),
) {
    let mut entries = Vec::with_capacity(spec.choices.len());
    let mut meta: Vec<(i32, Option<[u8; 3]>, Option<egui::TextureHandle>)> =
        Vec::with_capacity(spec.choices.len());
    for choice in &spec.choices {
        let id = meta.len();
        entries.push(crate::tabs::tile_grid::TileEntry {
            id,
            display_name: choice.name.clone(),
            extra_lines: 0,
        });
        meta.push((
            choice.value,
            choice.swatch,
            textures.get(&(spec.id, choice.value)).cloned().flatten(),
        ));
    }

    let icon_size = config.item_icon_size;
    let swatch_h =
        if config.cosmetic_color_swatches && meta.iter().any(|(_, swatch, _)| swatch.is_some()) {
            10.0
        } else {
            0.0
        };
    let group = crate::tabs::tile_grid::TileGroup {
        title: format!("{}:", spec.label),
        title_suffix: spec.current.clone(),
        entries,
        extra_height: if tall { icon_size * 1.4 } else { 0.0 } + swatch_h,
        center: true,
    };
    let selected = spec.selected;
    let cells = crate::tabs::tile_grid::tile_grid_row(
        ui,
        &group,
        crate::tabs::tile_grid::TileRowOptions {
            icon_size,
            font_size: config.grid_font_size,
            category_font_size: config.category_font_size,
            wrap_names: true,
            cull_x: Some(cull_x),
            is_selected: &|id| selected == Some(meta[id].0),
        },
        &mut |ui, entry, metrics, is_sel| {
            let (value, swatch, texture) = &meta[entry.id];
            let tile_box = if tall {
                egui::vec2(metrics.icon_size, metrics.icon_size * 2.4)
            } else {
                egui::vec2(metrics.icon_size, metrics.icon_size)
            };
            let response = tile_image(ui, texture, tile_box);
            if swatch_h > 0.0 {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(tile_box.x, swatch_h), egui::Sense::hover());
                if let Some([r, g, b]) = swatch {
                    ui.painter()
                        .rect_filled(rect, 1.0, egui::Color32::from_rgb(*r, *g, *b));
                }
            }
            crate::tabs::tile_grid::wrapped_label(
                ui,
                &entry.display_name,
                metrics.font_size,
                is_sel,
            );
            if response.clicked() {
                *picked = Some((spec.id, *value));
            }
            response.on_hover_text(format!("{} ({})", entry.display_name, value))
        },
    );
    for cell in cells {
        crate::tabs::tile_grid::paint_sel_outline(ui, cell.rect, cell.selected);
    }
}

/// Slots without an in-game sprite (class, crime) as text buttons, with notes describing what the current pick does.
fn show_button_slot(
    ui: &mut Ui,
    config: &SaveEditorConfig,
    backend: &mut dyn CosmeticsBackend,
    spec: &SlotSpec,
) {
    let font_size = config.grid_font_size;
    show_slot_header(ui, spec, config.category_font_size);
    let mut picked: Option<i32> = None;
    // Text-only slots, label selection disabled like the sprite rows.
    ui.horizontal_wrapped(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        for choice in &spec.choices {
            let selected = spec.selected == Some(choice.value);
            let response = ui.add(
                egui::Button::new(egui::RichText::new(&choice.name).size(font_size))
                    .selected(selected),
            );
            if response.clicked() {
                picked = Some(choice.value);
            }
            response.on_hover_text(format!("{} ({})", choice.name, choice.value));
        }
    });
    for note in &spec.notes {
        ui.add_space(2.0);
        if note.gray {
            ui.label(egui::RichText::new(&note.text).color(egui::Color32::GRAY));
        } else {
            ui.label(&note.text);
        }
    }
    if let Some(value) = picked {
        backend.set_value(spec.id, value);
    }
}

/// Body plus close-up of the current loadout, with the chosen names listed.
fn show_preview(ui: &mut Ui, panel: &PreviewPanel) {
    ui.horizontal(|ui| {
        let body_h = (ui.available_height() - 8.0).clamp(96.0, 260.0);
        if let Some(tex) = &panel.body {
            let size = tex.size_vec2();
            let scale = body_h / size.y.max(1.0);
            ui.add(egui::Image::from_texture(tex).fit_to_exact_size(size * scale));
        } else {
            ui.colored_label(egui::Color32::GRAY, &panel.body_missing);
        }
        let close_up_h = (body_h * 0.6).clamp(80.0, 180.0);
        if let Some(tex) = &panel.close_up {
            let size = tex.size_vec2();
            // Fit both dimensions, so a wide head crop zooms out instead of crowding the text.
            let max_w = (body_h * 0.9).max(60.0);
            let scale = (close_up_h / size.y.max(1.0))
                .min(max_w / size.x.max(1.0))
                .max(0.01);
            ui.add(egui::Image::from_texture(tex).fit_to_exact_size(size * scale));
        }
        ui.vertical(|ui| {
            for line in &panel.lines {
                let mut text = egui::RichText::new(&line.text);
                if line.bold {
                    text = text.strong();
                }
                match line.color {
                    Some(color) => {
                        ui.add(
                            egui::Label::new(text.color(color))
                                .wrap_mode(egui::TextWrapMode::Extend),
                        );
                    }
                    None => {
                        ui.label(text);
                    }
                }
            }
        });
    });
}

/// Old dropdown UI, used when the game folder (or its assets) is unavailable.
fn show_fallback(
    ui: &mut Ui,
    config: &SaveEditorConfig,
    backend: &mut dyn CosmeticsBackend,
    message: &str,
) {
    ui.colored_label(egui::Color32::YELLOW, message);

    for spec in backend.slots() {
        let mut picked: Option<i32> = None;
        let mut raw = spec.raw;
        ui.horizontal(|ui| {
            ui.label(format!("{}:", spec.label));

            if !spec.choices.is_empty() {
                // Each slot needs its own push_id so the combo boxes don't share state
                ui.push_id(spec.id, |ui| {
                    let selected_text = spec
                        .choices
                        .iter()
                        .find(|choice| Some(choice.value) == spec.selected)
                        .map(|choice| choice.name.clone())
                        .unwrap_or_else(|| format!("{}", spec.raw));

                    egui::ComboBox::from_label("")
                        .selected_text(selected_text)
                        .show_ui(ui, |ui| {
                            for choice in &spec.choices {
                                if ui
                                    .selectable_label(
                                        spec.selected == Some(choice.value),
                                        &choice.name,
                                    )
                                    .clicked()
                                {
                                    picked = Some(choice.value);
                                }
                            }
                        });
                });

                ui.add_space(8.0);
                // Show the raw numeric index alongside the name for reference
                ui.colored_label(egui::Color32::GRAY, format!("{}", spec.raw));
            } else {
                // Unused slot, bare drag value
                if ui
                    .add(
                        egui::DragValue::new(&mut raw)
                            .speed(config.drag_value_sensitivity)
                            .range(0..=999),
                    )
                    .changed()
                {
                    picked = Some(raw);
                }
            }
        });
        if let Some(value) = picked {
            backend.set_value(spec.id, value);
        }
    }
}
