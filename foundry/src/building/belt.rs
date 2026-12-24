use super::{Building, BuildingKind};
use crate::config::{BELT_PULL_MIN, BELT_SPACING, BELT_SPEED, FAST_BELT_SPEED};
use crate::direction::Dir;
use crate::gfx;
use crate::iso::Tile;
use crate::item::{Inventory, Item};
use crate::research::Rules;
use crate::save::{Out, Tokens};
use macroquad::prelude::*;
use std::f32::consts::PI;

struct BeltItem {
    item: Item,
    /// Position le long du convoyeur : 0 (entrée) -> 1 (sortie).
    pos: f32,
}

/// Convoyeur normal ou rapide (même logique, vitesse différente).
pub struct Belt {
    kind: BuildingKind,
    dir: Dir,
    speed: f32,
    /// Triés du plus avancé (index 0) au moins avancé.
    items: Vec<BeltItem>,
}

impl Belt {
    pub fn new(kind: BuildingKind, dir: Dir) -> Self {
        let speed = if kind == BuildingKind::FastBelt { FAST_BELT_SPEED } else { BELT_SPEED };
        Self { kind, dir, speed, items: Vec::new() }
    }

    fn has_room_at(&self, pos: f32) -> bool {
        self.items.iter().all(|i| (i.pos - pos).abs() >= BELT_SPACING)
    }
}

impl Building for Belt {
    fn kind(&self) -> BuildingKind {
        self.kind
    }

    fn dir(&self) -> Dir {
        self.dir
    }

    fn set_dir(&mut self, dir: Dir) {
        self.dir = dir;
    }

    fn update(&mut self, dt: f32, _rules: &Rules) {
        let mut limit = 1.0;
        for it in &mut self.items {
            let target = (it.pos + self.speed * dt).min(limit);
            it.pos = target.max(it.pos);
            limit = it.pos - BELT_SPACING;
        }
    }

    fn peek_output(&self) -> Option<(Item, Dir)> {
        self.items
            .first()
            .filter(|i| i.pos >= 1.0)
            .map(|i| (i.item, self.dir))
    }

    fn pop_output(&mut self) -> Option<Item> {
        self.peek_output()?;
        Some(self.items.remove(0).item)
    }

    fn try_input(&mut self, item: Item, from: Dir, _rules: &Rules) -> bool {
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

    fn pullable(&self, toward: Dir) -> Vec<Item> {
        if self.dir != toward {
            return Vec::new(); // ce convoyeur ne pointe pas vers le voisin
        }
        let mut out = Vec::new();
        for it in &self.items {
            if it.pos >= BELT_PULL_MIN && !out.contains(&it.item) {
                out.push(it.item);
            }
        }
        out
    }

    fn take_item(&mut self, item: Item) {
        if let Some(i) = self.items.iter().position(|it| it.item == item && it.pos >= BELT_PULL_MIN) {
            self.items.remove(i);
        }
    }

    fn save_state(&self, out: &mut Out) {
        out.num(self.items.len());
        for it in &self.items {
            out.num(it.item.index()).num(it.pos);
        }
    }

    fn load_state(&mut self, t: &mut Tokens<'_>) {
        let n = t.usize().min(8);
        self.items.clear();
        for _ in 0..n {
            let idx = t.usize();
            let pos = t.f32().clamp(0.0, 1.0);
            if let Some(item) = Item::ALL.get(idx).copied() {
                self.items.push(BeltItem { item, pos });
            }
        }
        self.items.sort_by(|a, b| b.pos.total_cmp(&a.pos));
    }

    fn drain(&mut self) -> Inventory {
        let mut inv = Inventory::default();
        for it in self.items.drain(..) {
            inv.add(it.item, 1);
        }
        inv
    }

    fn draw(&self, t: &Tile, time: f32) {
        let fast = self.kind == BuildingKind::FastBelt;
        let dir = self.dir;
        let lp = |a: f32, b: f32, z: f32| t.dir_pt(dir, a, b, z);

        let base = if fast { Color::new(0.13, 0.17, 0.28, 1.0) } else { Color::new(0.17, 0.18, 0.20, 1.0) };
        t.quad(0.0, 0.0, 1.0, 1.0, 0.0, base);

        // Rails latéraux surélevés
        let rail = if fast { Color::new(0.35, 0.50, 0.75, 1.0) } else { Color::new(0.38, 0.39, 0.43, 1.0) };
        let along_u = matches!(dir, Dir::Right | Dir::Left);
        for (a, b) in [(0.0_f32, 0.10_f32), (0.90, 1.0)] {
            if along_u {
                t.block(0.0, a, 1.0, b, 0.0, 0.07, rail);
            } else {
                t.block(a, 0.0, b, 1.0, 0.0, 0.07, rail);
            }
        }

        // Chevrons animés qui défilent à la vitesse du convoyeur
        let chevron = if fast { (0.45, 0.85, 1.0) } else { (1.0, 0.85, 0.30) };
        let thickness = t.hw * 0.07;
        let phase = (time * self.speed) % 0.5;
        for k in 0..2 {
            let u = phase + k as f32 * 0.5;
            let color = Color::new(chevron.0, chevron.1, chevron.2, (PI * u).sin() * 0.45);
            let tip = lp(u + 0.08, 0.0, 0.01);
            for side in [-0.22_f32, 0.22] {
                let wing = lp(u - 0.08, side, 0.01);
                draw_line(wing.x, wing.y, tip.x, tip.y, thickness, color);
            }
        }

        // Items transportés
        for it in &self.items {
            gfx::item_icon(it.item, lp(0.12 + 0.76 * it.pos, 0.0, 0.14), t.hw * 0.42);
        }
    }
}
