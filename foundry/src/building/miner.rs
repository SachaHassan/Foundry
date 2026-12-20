use super::{Building, BuildingKind, Inspect};
use crate::config::MINER_PERIOD;
use crate::direction::Dir;
use crate::gfx;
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

    fn draw(&self, rect: Rect, time: f32) {
        let dark = Color::new(0.08, 0.08, 0.10, 1.0);
        gfx::fill(rect, dark);
        gfx::bevel(gfx::inset(rect, 0.06), Color::new(0.44, 0.35, 0.26, 1.0));

        let c = rect.center();
        let r = rect.w * 0.30;
        draw_circle(c.x, c.y, r, dark);
        draw_circle(c.x, c.y, r * 0.82, self.ore.color());
        let spin = if self.ready || !self.active { 0.0 } else { time * 5.0 };
        for k in 0..4 {
            let a = spin + k as f32 * FRAC_PI_2;
            draw_line(c.x, c.y, c.x + a.cos() * r * 0.82, c.y + a.sin() * r * 0.82, rect.w * 0.05, dark);
        }
        draw_circle(c.x, c.y, r * 0.18, Color::new(0.8, 0.8, 0.85, 1.0));

        let t = if self.ready { 1.0 } else { self.progress / MINER_PERIOD };
        gfx::progress_bar(rect, t, Color::new(0.95, 0.95, 0.95, 0.9));
        gfx::output_marker(rect, self.dir, Color::new(1.0, 1.0, 1.0, 0.85));
        if !self.active {
            gfx::fill(rect, Color::new(0.0, 0.0, 0.0, 0.5));
        }
    }
}
