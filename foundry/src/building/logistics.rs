//! Bâtiments de logistique à un seul emplacement : routeur, trieur, pont.

use super::{Action, Building, BuildingKind, FilterPick, Inspect};
use crate::direction::Dir;
use crate::gfx;
use crate::item::{Inventory, Item};
use crate::research::Rules;
use crate::save::{Out, Tokens};
use macroquad::prelude::*;

// ---------------------------------------------------------------- Routeur

/// Redistribue chaque objet reçu vers les trois autres faces, à tour de rôle.
pub struct Router {
    slot: Option<(Item, Dir)>, // (item, face d'où il vient)
    cursor: usize,
}

impl Router {
    pub fn new() -> Self {
        Self { slot: None, cursor: 0 }
    }

    fn target(&self, from: Dir) -> Dir {
        let d = Dir::ALL[self.cursor % 4];
        if d == from {
            Dir::ALL[(self.cursor + 1) % 4]
        } else {
            d
        }
    }
}

impl Building for Router {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Router
    }

    fn dir(&self) -> Dir {
        Dir::Up
    }

    fn update(&mut self, _dt: f32, _rules: &Rules) {}

    fn peek_output(&self) -> Option<(Item, Dir)> {
        self.slot.map(|(item, from)| (item, self.target(from)))
    }

    fn pop_output(&mut self) -> Option<Item> {
        let (item, _) = self.slot.take()?;
        self.cursor = (self.cursor + 1) % 4;
        Some(item)
    }

    fn output_refused(&mut self) {
        self.cursor = (self.cursor + 1) % 4;
    }

    fn try_input(&mut self, item: Item, from: Dir, _rules: &Rules) -> bool {
        if self.slot.is_some() {
            return false;
        }
        self.slot = Some((item, from));
        true
    }

    fn save_state(&self, out: &mut Out) {
        match self.slot {
            Some((item, from)) => {
                out.flag(true).num(item.index()).dir(from);
            }
            None => {
                out.flag(false);
            }
        }
        out.num(self.cursor);
    }

    fn load_state(&mut self, t: &mut Tokens<'_>) {
        if t.flag() {
            let idx = t.usize();
            let from = t.dir();
            self.slot = Item::ALL.get(idx).copied().map(|item| (item, from));
        }
        self.cursor = t.usize() % 4;
    }

    fn drain(&mut self) -> Inventory {
        let mut inv = Inventory::default();
        if let Some((item, _)) = self.slot.take() {
            inv.add(item, 1);
        }
        inv
    }

    fn draw(&self, rect: Rect, _time: f32) {
        gfx::fill(rect, Color::new(0.10, 0.10, 0.12, 1.0));
        gfx::bevel(gfx::inset(rect, 0.06), Color::new(0.34, 0.26, 0.42, 1.0));
        let c = rect.center();
        draw_circle(c.x, c.y, rect.w * 0.26, Color::new(0.10, 0.08, 0.14, 1.0));
        draw_circle(c.x, c.y, rect.w * 0.20, Color::new(0.62, 0.45, 0.85, 1.0));
        for dir in Dir::ALL {
            gfx::output_marker(rect, dir, Color::new(1.0, 1.0, 1.0, 0.55));
        }
        if let Some((item, _)) = self.slot {
            gfx::item_icon(item, c, rect.w * 0.26);
        }
    }
}

// ----------------------------------------------------------------- Trieur

/// Les objets du filtre continuent tout droit, les autres partent sur les côtés.
pub struct Sorter {
    dir: Dir,
    filter: Option<Item>,
    slot: Option<Item>,
    flip: bool,
}

impl Sorter {
    pub fn new(dir: Dir) -> Self {
        Self { dir, filter: None, slot: None, flip: false }
    }

    fn exit_dir(&self, item: Item) -> Dir {
        if self.filter.is_none() || self.filter == Some(item) {
            self.dir
        } else if self.flip {
            self.dir.cw()
        } else {
            self.dir.cw().opposite()
        }
    }
}

impl Building for Sorter {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Sorter
    }

    fn dir(&self) -> Dir {
        self.dir
    }

    fn set_dir(&mut self, dir: Dir) {
        self.dir = dir;
    }

    fn update(&mut self, _dt: f32, _rules: &Rules) {}

    fn peek_output(&self) -> Option<(Item, Dir)> {
        self.slot.map(|item| (item, self.exit_dir(item)))
    }

    fn pop_output(&mut self) -> Option<Item> {
        let item = self.slot.take()?;
        self.flip = !self.flip;
        Some(item)
    }

    fn output_refused(&mut self) {
        if let Some(item) = self.slot {
            if self.exit_dir(item) != self.dir {
                self.flip = !self.flip; // essaie l'autre côté
            }
        }
    }

    fn try_input(&mut self, item: Item, from: Dir, _rules: &Rules) -> bool {
        if from == self.dir || self.slot.is_some() {
            return false;
        }
        self.slot = Some(item);
        true
    }

    fn inspect(&self, _rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new("Trieur");
        info.lines.push("Le filtre continue tout droit,".to_string());
        info.lines.push("le reste part sur les côtés.".to_string());
        info.filter = Some(FilterPick {
            label: "Filtre",
            current: self.filter,
            choices: Item::ALL.to_vec(),
        });
        Some(info)
    }

    fn apply(&mut self, action: Action, _player: &mut Inventory, _rules: &Rules) {
        if let Action::SetFilter(filter) = action {
            self.filter = filter;
        }
    }

    fn save_state(&self, out: &mut Out) {
        out.item_opt(self.filter).item_opt(self.slot).flag(self.flip);
    }

    fn load_state(&mut self, t: &mut Tokens<'_>) {
        self.filter = t.item_opt();
        self.slot = t.item_opt();
        self.flip = t.flag();
    }

    fn drain(&mut self) -> Inventory {
        let mut inv = Inventory::default();
        if let Some(item) = self.slot.take() {
            inv.add(item, 1);
        }
        inv
    }

    fn draw(&self, rect: Rect, _time: f32) {
        gfx::fill(rect, Color::new(0.10, 0.10, 0.12, 1.0));
        gfx::bevel(gfx::inset(rect, 0.06), Color::new(0.24, 0.38, 0.36, 1.0));
        // Flèche vers l'avant
        let lp = |u: f32, v: f32| gfx::local_point(rect, self.dir, u, v);
        let (a, b) = (lp(0.15, 0.0), lp(0.7, 0.0));
        draw_line(a.x, a.y, b.x, b.y, rect.w * 0.08, Color::new(1.0, 1.0, 1.0, 0.7));
        gfx::output_marker(rect, self.dir, Color::new(1.0, 1.0, 1.0, 0.9));
        // Pastille du filtre
        let c = rect.center();
        draw_circle(c.x, c.y, rect.w * 0.2, Color::new(0.05, 0.08, 0.08, 1.0));
        match self.filter {
            Some(item) => gfx::item_icon(item, c, rect.w * 0.26),
            None => draw_circle(c.x, c.y, rect.w * 0.07, Color::new(0.6, 0.6, 0.6, 1.0)),
        }
    }
}

// -------------------------------------------------------------------- Pont

/// Croise deux flux : un objet qui entre par une face ressort par la face opposée.
pub struct Junction {
    /// Un emplacement par direction de déplacement (indexé par `Dir::index`).
    slots: [Option<Item>; 4],
    cursor: usize,
}

impl Junction {
    pub fn new() -> Self {
        Self { slots: [None; 4], cursor: 0 }
    }

    fn pick(&self) -> Option<usize> {
        (0..4)
            .map(|k| (self.cursor + k) % 4)
            .find(|&i| self.slots[i].is_some())
    }
}

impl Building for Junction {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Junction
    }

    fn dir(&self) -> Dir {
        Dir::Up
    }

    fn update(&mut self, _dt: f32, _rules: &Rules) {}

    fn peek_output(&self) -> Option<(Item, Dir)> {
        let i = self.pick()?;
        Some((self.slots[i]?, Dir::ALL[i]))
    }

    fn pop_output(&mut self) -> Option<Item> {
        let i = self.pick()?;
        self.cursor = (i + 1) % 4;
        self.slots[i].take()
    }

    fn output_refused(&mut self) {
        if let Some(i) = self.pick() {
            self.cursor = (i + 1) % 4;
        }
    }

    fn try_input(&mut self, item: Item, from: Dir, _rules: &Rules) -> bool {
        let i = from.opposite().index();
        if self.slots[i].is_some() {
            return false;
        }
        self.slots[i] = Some(item);
        true
    }

    fn save_state(&self, out: &mut Out) {
        for slot in &self.slots {
            out.item_opt(*slot);
        }
        out.num(self.cursor);
    }

    fn load_state(&mut self, t: &mut Tokens<'_>) {
        for slot in self.slots.iter_mut() {
            *slot = t.item_opt();
        }
        self.cursor = t.usize() % 4;
    }

    fn drain(&mut self) -> Inventory {
        let mut inv = Inventory::default();
        for slot in self.slots.iter_mut() {
            if let Some(item) = slot.take() {
                inv.add(item, 1);
            }
        }
        inv
    }

    fn draw(&self, rect: Rect, _time: f32) {
        gfx::fill(rect, Color::new(0.10, 0.10, 0.12, 1.0));
        gfx::bevel(gfx::inset(rect, 0.06), Color::new(0.30, 0.31, 0.34, 1.0));
        let strip = Color::new(0.18, 0.19, 0.21, 1.0);
        let c = rect.center();
        draw_rectangle(rect.x + rect.w * 0.06, c.y - rect.h * 0.16, rect.w * 0.88, rect.h * 0.32, strip);
        draw_rectangle(c.x - rect.w * 0.16, rect.y + rect.h * 0.06, rect.w * 0.32, rect.h * 0.88, strip);
        for dir in Dir::ALL {
            let tip = gfx::local_point(rect, dir, 0.9, 0.0);
            let a = gfx::local_point(rect, dir, 0.72, -0.1);
            let b = gfx::local_point(rect, dir, 0.72, 0.1);
            draw_triangle(tip, a, b, Color::new(1.0, 0.85, 0.3, 0.7));
        }
        for (i, slot) in self.slots.iter().enumerate() {
            if let Some(item) = slot {
                gfx::item_icon(*item, gfx::local_point(rect, Dir::ALL[i], 0.68, 0.0), rect.w * 0.22);
            }
        }
    }
}
