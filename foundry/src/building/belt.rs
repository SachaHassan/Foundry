use super::{Building, BuildingKind};
use crate::config::{BELT_SPACING, BELT_SPEED};
use crate::direction::Dir;
use crate::gfx;
use crate::item::Item;
use macroquad::prelude::*;
use std::f32::consts::PI;

struct BeltItem {
    item: Item,
    /// Position le long du convoyeur : 0 (entrée) -> 1 (sortie).
    pos: f32,
}

pub struct Belt {
    dir: Dir,
    /// Triés du plus avancé (index 0) au moins avancé.
    items: Vec<BeltItem>,
}

impl Belt {
    pub fn new(dir: Dir) -> Self {
        Self { dir, items: Vec::new() }
    }

    fn has_room_at(&self, pos: f32) -> bool {
        self.items.iter().all(|i| (i.pos - pos).abs() >= BELT_SPACING)
    }
}

impl Building for Belt {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Belt
    }

    fn dir(&self) -> Dir {
        self.dir
    }

    fn update(&mut self, dt: f32) {
        let mut limit = 1.0;
        for it in &mut self.items {
            let target = (it.pos + BELT_SPEED * dt).min(limit);
            it.pos = target.max(it.pos);
            limit = it.pos - BELT_SPACING;
        }
    }

    fn peek_output(&self) -> Option<Item> {
        self.items.first().filter(|i| i.pos >= 1.0).map(|i| i.item)
    }

    fn pop_output(&mut self) -> Option<Item> {
        self.peek_output()?;
        Some(self.items.remove(0).item)
    }

    fn try_input(&mut self, item: Item, from: Dir) -> bool {
        if from == self.dir {
            return false; // la source est devant : on ne reçoit pas à contre-sens
        }
        let pos = if from == self.dir.opposite() { 0.0 } else { 0.5 };
        if !self.has_room_at(pos) {
            return false;
        }
        self.items.push(BeltItem { item, pos });
        self.items.sort_by(|a, b| b.pos.total_cmp(&a.pos));
        true
    }

    fn draw(&self, rect: Rect, time: f32) {
        let lp = |u: f32, v: f32| gfx::local_point(rect, self.dir, u, v);

        gfx::fill(rect, Color::new(0.17, 0.18, 0.20, 1.0));

        // Rails latéraux
        for side in [-0.38_f32, 0.38] {
            let (a, b) = (lp(0.0, side), lp(1.0, side));
            draw_line(a.x, a.y, b.x, b.y, rect.w * 0.06, Color::new(0.35, 0.36, 0.40, 1.0));
        }

        // Chevrons animés qui défilent à la vitesse du convoyeur
        let thickness = rect.w * 0.05;
        let phase = (time * BELT_SPEED) % 0.5;
        for k in 0..2 {
            let u = phase + k as f32 * 0.5;
            let color = Color::new(1.0, 0.85, 0.30, (PI * u).sin() * 0.4);
            let tip = lp(u + 0.08, 0.0);
            for side in [-0.22_f32, 0.22] {
                let wing = lp(u - 0.08, side);
                draw_line(wing.x, wing.y, tip.x, tip.y, thickness, color);
            }
        }

        // Items transportés
        let size = rect.w * 0.26;
        for it in &self.items {
            let c = lp(0.12 + 0.76 * it.pos, 0.0);
            draw_rectangle(c.x - size / 2.0 - 1.0, c.y - size / 2.0 - 1.0, size + 2.0, size + 2.0, Color::new(0.0, 0.0, 0.0, 0.7));
            draw_rectangle(c.x - size / 2.0, c.y - size / 2.0, size, size, it.item.color());
        }
    }
}
