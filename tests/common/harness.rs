//! A headless egui screen that can run frames and click, shared by every UI test.
use eframe::egui;
use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, vec2};
use std::ops::Range;

pub struct Screen {
    pub ctx: egui::Context,
    /// Held keys, applied to every frame and every click.
    pub modifiers: Modifiers,
    /// The modifiers egui has been told about so far.
    sent_modifiers: Modifiers,
    time: f64,
}

impl Screen {
    pub fn new() -> Self {
        Self {
            ctx: egui::Context::default(),
            modifiers: Modifiers::NONE,
            sent_modifiers: Modifiers::NONE,
            time: 0.0,
        }
    }

    /// A small gray texture, standing in for an icon or sprite.
    pub fn texture(&self, name: &str, width: usize, height: usize) -> egui::TextureHandle {
        let image = egui::ColorImage::filled([width, height], egui::Color32::GRAY);
        self.ctx.load_texture(name, image, Default::default())
    }

    fn run_frame<W>(
        &mut self,
        events: Vec<Event>,
        world: &mut W,
        run: &impl Fn(&mut egui::Ui, &mut W),
    ) -> egui::FullOutput {
        self.time += 0.05;
        let mut events = events;
        if self.modifiers != self.sent_modifiers {
            events.insert(0, Event::ModifiersChanged(self.modifiers));
            self.sent_modifiers = self.modifiers;
        }
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1400.0, 900.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        self.ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| run(ui, world));
        })
    }

    /// Run one frame. `world` holds whatever the tab under test needs, so the frame closure and the assertions can both reach it.
    pub fn frame<W>(
        &mut self,
        events: Vec<Event>,
        world: &mut W,
        run: &impl Fn(&mut egui::Ui, &mut W),
    ) {
        let mut output = self.run_frame(events, world, run);
        // There is no renderer here, so texture uploads have nowhere to go.
        output.textures_delta.clear();
    }

    /// The text egui painted in one frame, so tests can assert on the visible labels.
    pub fn texts<W>(&mut self, world: &mut W, run: &impl Fn(&mut egui::Ui, &mut W)) -> Vec<String> {
        let output = self.run_frame(Vec::new(), world, run);
        let mut texts = Vec::new();
        for clipped in &output.shapes {
            collect_text(&clipped.shape, &mut texts);
        }
        texts
    }

    pub fn settle<W>(&mut self, world: &mut W, run: &impl Fn(&mut egui::Ui, &mut W)) {
        for _ in 0..3 {
            self.frame(Vec::new(), world, run);
        }
    }

    pub fn click<W>(&mut self, pos: Pos2, world: &mut W, run: &impl Fn(&mut egui::Ui, &mut W)) {
        self.click_button(PointerButton::Primary, pos, world, run);
    }

    pub fn click_button<W>(
        &mut self,
        button: PointerButton,
        pos: Pos2,
        world: &mut W,
        run: &impl Fn(&mut egui::Ui, &mut W),
    ) {
        let modifiers = self.modifiers;
        let press = |pressed| Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers,
        };
        self.frame(vec![Event::PointerMoved(pos), press(true)], world, run);
        self.frame(vec![press(false)], world, run);
        self.frame(Vec::new(), world, run);
    }

    /// Click across a region, row by row, until `done` returns true. Returns whether it did.
    pub fn sweep<W>(
        &mut self,
        world: &mut W,
        run: &impl Fn(&mut egui::Ui, &mut W),
        xs: Range<i32>,
        ys: Range<i32>,
        step: (usize, usize),
        done: impl FnMut(&W) -> bool,
    ) -> bool {
        self.sweep_button(PointerButton::Primary, world, run, xs, ys, step, done)
    }

    pub fn sweep_button<W>(
        &mut self,
        button: PointerButton,
        world: &mut W,
        run: &impl Fn(&mut egui::Ui, &mut W),
        xs: Range<i32>,
        ys: Range<i32>,
        step: (usize, usize),
        mut done: impl FnMut(&W) -> bool,
    ) -> bool {
        for y in ys.step_by(step.1) {
            for x in xs.clone().step_by(step.0) {
                self.click_button(button, Pos2::new(x as f32, y as f32), world, run);
                if done(world) {
                    return true;
                }
            }
        }
        false
    }
}

fn collect_text(shape: &egui::Shape, out: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(text) => out.push(text.galley.text().to_string()),
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect_text(shape, out);
            }
        }
        _ => {}
    }
}
