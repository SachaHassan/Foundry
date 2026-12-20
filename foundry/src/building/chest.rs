use super::{Building, BuildingKind};
use crate::direction::Dir;
use crate::gfx;
use crate::item::{Inventory, Item};
use macroquad::prelude::*;

/// Puits de stockage : accepte tout, par n'importe quelle face.
pub struct Chest {
    stock: Inventory,
}

impl Chest {
    pub fn new() -> Self {
        Self { stock: Inventory::default() }
    }
}

impl Building for Chest {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Chest
    }

    fn dir(&self) -> Dir {
        Dir::Up
    }

    fn update(&mut self, _dt: f32) {}

    fn try_input(&mut self, item: Item, _from: Dir) -> bool {
        self.stock.add(item, 1);
        true
    }

    fn store(&self) -> Option<&Inventory> {
        Some(&self.stock)
    }

    fn draw(&self, rect: Rect, _time: f32) {
        gfx::fill(rect, Color::new(0.10, 0.08, 0.06, 1.0));
        let body = gfx::inset(rect, 0.12);
        gfx::fill(body, Color::new(0.50, 0.33, 0.18, 1.0));
        draw_rectangle(body.x, body.y, body.w, body.h * 0.35, Color::new(0.62, 0.42, 0.24, 1.0));
        let (w, h) = (body.w * 0.18, body.h * 0.2);
        draw_rectangle(body.x + (body.w - w) / 2.0, body.y + body.h * 0.25, w, h, Color::new(0.95, 0.80, 0.25, 1.0));
    }
}
