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

const ELECTRIC_KW: f32 = 90.0;
const ELECTRIC_SPEED: f32 = 3.0;

/// Extrait le minerai présent sous elle jusqu'à épuisement du gisement.
/// La version électrique va 3x plus vite mais demande du courant.
pub struct Miner {
    kind: BuildingKind,
    dir: Dir,
    ore: Item,
    progress: f32,
    ready: bool,
    active: bool,
    power: f32,
}

impl Miner {
    pub fn new(kind: BuildingKind, dir: Dir, ore: Item) -> Self {
        let power = if kind == BuildingKind::ElectricMiner { 0.0 } else { 1.0 };
        Self { kind, dir, ore, progress: 0.0, ready: false, active: true, power }
    }

    fn electric(&self) -> bool {
        self.kind == BuildingKind::ElectricMiner
    }
}

impl Building for Miner {
    fn kind(&self) -> BuildingKind {
        self.kind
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
        let mult = if self.electric() { ELECTRIC_SPEED } else { 1.0 };
        self.progress += dt * rules.miner_speed * mult * self.power;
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

    fn power_demand(&self) -> f32 {
        if self.electric() && self.active && !self.ready {
            ELECTRIC_KW
        } else {
            0.0
        }
    }

    fn set_power(&mut self, satisfaction: f32) {
        self.power = satisfaction;
    }

    fn inspect(&self, rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new(self.kind.label());
        info.lines.push(format!("Extrait : {}", self.ore.label()));
        let mult = if self.electric() { ELECTRIC_SPEED } else { 1.0 };
        info.lines.push(format!("Vitesse : x{:.2}", rules.miner_speed * mult));
        if self.electric() {
            info.lines.push(format!("Électricité : {:.0} kW", ELECTRIC_KW));
        }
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
        let electric = self.electric();
        let dark = Color::new(0.10, 0.10, 0.12, 1.0);
        let base = if electric { Color::new(0.30, 0.34, 0.42, 1.0) } else { Color::new(0.46, 0.36, 0.27, 1.0) };
        let tower = if electric { Color::new(0.36, 0.55, 0.72, 1.0) } else { Color::new(0.32, 0.34, 0.40, 1.0) };
        t.block(0.06, 0.06, 0.94, 0.94, 0.0, 0.22, base);
        t.block(0.28, 0.28, 0.72, 0.72, 0.22, 0.62, tower);
        // Fenêtre colorée du minerai sur la face avant de la tour
        t.face_v(0.72, 0.38, 0.62, 0.30, 0.46, self.ore.color());

        // Tête de forage qui tourne (plus vite sur la version électrique)
        let running = !(self.ready || !self.active) && self.power > 0.05;
        let spin = if running { time * if electric { 14.0 } else { 6.0 } } else { 0.0 };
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
        if electric && self.power < 0.05 {
            t.bolt(1.0, Color::new(1.0, 0.25, 0.2, 1.0));
        }
        t.marker(self.dir, 0.22, Color::new(1.0, 1.0, 1.0, 0.85));
    }
}
