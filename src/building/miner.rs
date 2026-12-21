use super::{Building, BuildingKind, Inspect};
use crate::config::MINER_PERIOD;
use crate::direction::Dir;
use crate::gfx;
use crate::iso::Tile;
use crate::item::Item;
use crate::research::Rules;
use crate::save::{Out, Tokens};
use macroquad::prelude::*;
use std::f32::consts::FRAC_PI_2;

/// Extrait le minerai présent sous elle jusqu'à épuisement du gisement.
pub struct Miner {
    dir: Dir,
    ore: Item,
    progress: f32,
    ready: bool,
    active: bool,
}

impl Miner {
    pub fn new(dir: Dir, ore: Item) -> Self {
        Self { dir, ore, progress: 0.0, ready: false, active: true }
    }
}

impl Building for Miner {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Miner
    }

    fn dir(&self) -> Dir {
        self.dir
    }

    fn set_dir(&mut self, dir: Dir) {
        self.dir = dir;
    }

    fn update(&mut self, dt: f32, rules: &Rules) {
        if !self.active || self.ready {
            return; // épuisée, ou sortie bloquée
        }
        self.progress += dt * rules.miner_speed;
        if self.progress >= MINER_PERIOD {
            self.progress = 0.0;
            self.ready = true;
        }
    }

    fn peek_output(&self) -> Option<(Item, Dir)> {
        self.ready.then_some((self.ore, self.dir))
    }

    fn pop_output(&mut self) -> Option<Item> {
        if self.ready {
            self.ready = false;
            Some(self.ore)
        } else {
            None
        }
    }

    fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    fn inspect(&self, rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new("Foreuse");
        info.lines.push(format!("Extrait : {}", self.ore.label()));
        info.lines.push(format!("Vitesse : x{:.2}", rules.miner_speed));
        if !self.active {
            info.lines.push("Gisement épuisé !".to_string());
        }
        Some(info)
    }

    fn save_state(&self, out: &mut Out) {
        out.num(self.ore.index()).num(self.progress).flag(self.ready).flag(self.active);
    }

    fn load_state(&mut self, t: &mut Tokens<'_>) {
        if let Some(ore) = Item::ALL.get(t.usize()).copied() {
            self.ore = ore;
        }
        self.progress = t.f32();
        self.ready = t.flag();
        self.active = t.flag();
    }

    fn draw(&self, t: &Tile, time: f32) {
        let dark = Color::new(0.10, 0.10, 0.12, 1.0);
        t.block(0.06, 0.06, 0.94, 0.94, 0.0, 0.22, Color::new(0.46, 0.36, 0.27, 1.0));
        t.block(0.28, 0.28, 0.72, 0.72, 0.22, 0.62, Color::new(0.32, 0.34, 0.40, 1.0));
        // Fenêtre colorée du minerai sur la face avant de la tour
        t.face_v(0.72, 0.38, 0.62, 0.30, 0.46, self.ore.color());

        // Tête de forage qui tourne
        let spin = if self.ready || !self.active { 0.0 } else { time * 6.0 };
        for k in 0..4 {
            let a = spin + k as f32 * FRAC_PI_2;
            t.line((0.5, 0.5, 0.64), (0.5 + a.cos() * 0.2, 0.5 + a.sin() * 0.2, 0.64), t.hw * 0.07, dark);
        }
        t.disc(0.5, 0.5, 0.65, 0.07, Color::new(0.85, 0.85, 0.9, 1.0));

        if self.ready {
            gfx::item_icon(self.ore, t.pt(0.5, 0.5, 0.92), t.hw * 0.4);
        }
        if self.active {
            t.bar(if self.ready { 1.0 } else { self.progress / MINER_PERIOD }, Color::new(0.95, 0.95, 0.95, 0.9));
        } else {
            t.disc(0.5, 0.5, 0.67, 0.06, Color::new(1.0, 0.2, 0.2, 1.0)); // épuisée
        }
        t.marker(self.dir, 0.22, Color::new(1.0, 1.0, 1.0, 0.85));
    }
}
