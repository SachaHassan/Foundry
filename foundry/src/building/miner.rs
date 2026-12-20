use super::{Building, BuildingKind};
use crate::config::MINER_PERIOD;
use crate::direction::Dir;
use crate::gfx;
use crate::item::Item;
use macroquad::prelude::*;
use std::f32::consts::FRAC_PI_2;

/// Extrait indéfiniment le minerai présent sous elle.
pub struct Miner {
    dir: Dir,
    ore: Item,
    progress: f32,
    ready: bool,
}

impl Miner {
    pub fn new(dir: Dir, ore: Item) -> Self {
        Self { dir, ore, progress: 0.0, ready: false }
    }
}

impl Building for Miner {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Miner
    }

    fn dir(&self) -> Dir {
        self.dir
    }

    fn update(&mut self, dt: f32) {
        if self.ready {
            return; // sortie bloquée : on attend que le minerai parte
        }
        self.progress += dt;
        if self.progress >= MINER_PERIOD {
            self.progress = 0.0;
            self.ready = true;
        }
    }

    fn peek_output(&self) -> Option<Item> {
        self.ready.then_some(self.ore)
    }

    fn pop_output(&mut self) -> Option<Item> {
        if self.ready {
            self.ready = false;
            Some(self.ore)
        } else {
            None
        }
    }

    fn draw(&self, rect: Rect, time: f32) {
        let dark = Color::new(0.08, 0.08, 0.10, 1.0);
        gfx::fill(rect, dark);
        gfx::fill(gfx::inset(rect, 0.08), Color::new(0.40, 0.32, 0.24, 1.0));

        let c = rect.center();
        let r = rect.w * 0.30;
        draw_circle(c.x, c.y, r, dark);
        draw_circle(c.x, c.y, r * 0.82, self.ore.color());
        let spin = if self.ready { 0.0 } else { time * 5.0 };
        for k in 0..4 {
            let a = spin + k as f32 * FRAC_PI_2;
            draw_line(c.x, c.y, c.x + a.cos() * r * 0.82, c.y + a.sin() * r * 0.82, rect.w * 0.05, dark);
        }

        let t = if self.ready { 1.0 } else { self.progress / MINER_PERIOD };
        gfx::progress_bar(rect, t, Color::new(0.95, 0.95, 0.95, 0.9));
        gfx::output_marker(rect, self.dir, Color::new(1.0, 1.0, 1.0, 0.85));
    }
}
