use super::{Action, Building, BuildingKind, Inspect};
use crate::config::{LAB_INPUT_CAP, LAB_PACK_TIME};
use crate::direction::Dir;
use crate::gfx;
use crate::iso::Tile;
use crate::item::{Inventory, Item};
use crate::research::Rules;
use crate::save::{Out, Tokens};
use macroquad::prelude::*;

const PACKS: [Item; 3] = [Item::RedPack, Item::BluePack, Item::PurplePack];

/// Consomme les packs de science dont la recherche en cours a besoin.
pub struct Lab {
    input: Inventory,
    working: Option<(Item, f32)>,
}

impl Lab {
    pub fn new() -> Self {
        Self { input: Inventory::default(), working: None }
    }
}

impl Building for Lab {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Lab
    }

    fn dir(&self) -> Dir {
        Dir::Up
    }

    fn update(&mut self, _dt: f32, _rules: &Rules) {}

    fn research_tick(&mut self, dt: f32, wanted: &Inventory, rules: &Rules) -> Option<Item> {
        if self.working.is_none() {
            for pack in PACKS {
                if self.input.get(pack) > 0 && wanted.get(pack) > 0 {
                    self.input.remove(pack, 1);
                    self.working = Some((pack, 0.0));
                    break;
                }
            }
        }
        let (item, elapsed) = self.working.as_mut()?;
        *elapsed += dt * rules.crafter_speed;
        if *elapsed >= LAB_PACK_TIME {
            let done = *item;
            self.working = None;
            return Some(done);
        }
        None
    }

    fn try_input(&mut self, item: Item, _from: Dir, _rules: &Rules) -> bool {
        if !PACKS.contains(&item) || self.input.get(item) >= LAB_INPUT_CAP {
            return false;
        }
        self.input.add(item, 1);
        true
    }

    fn inspect(&self, _rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new("Laboratoire");
        info.lines.push("Livrez des packs de science.".to_string());
        info.lines.push("Choisissez la recherche avec T.".to_string());
        if let Some((item, elapsed)) = self.working {
            info.lines.push(format!("Analyse : {}", item.label()));
            info.progress = Some(elapsed / LAB_PACK_TIME);
        }
        for item in PACKS {
            if self.input.get(item) > 0 {
                info.contents.push((item, self.input.get(item)));
            }
        }
        info.accepts = PACKS.to_vec();
        Some(info)
    }

    fn apply(&mut self, action: Action, player: &mut Inventory, rules: &Rules) {
        match action {
            Action::Take(item, n) => {
                self.input.move_to(player, item, n, rules.backpack);
            }
            Action::Put(item, n) => {
                if PACKS.contains(&item) {
                    player.move_to(&mut self.input, item, n, LAB_INPUT_CAP);
                }
            }
            _ => {}
        }
    }

    fn can_pull(&self) -> bool {
        true
    }

    fn save_state(&self, out: &mut Out) {
        out.inv(&self.input);
        match self.working {
            Some((item, elapsed)) => {
                out.flag(true).num(item.index()).num(elapsed);
            }
            None => {
                out.flag(false);
            }
        }
    }

    fn load_state(&mut self, t: &mut Tokens<'_>) {
        self.input = t.inv();
        self.working = if t.flag() {
            let idx = t.usize();
            let elapsed = t.f32();
            Item::ALL.get(idx).copied().map(|item| (item, elapsed))
        } else {
            None
        };
    }

    fn drain(&mut self) -> Inventory {
        let mut inv = std::mem::take(&mut self.input);
        if let Some((item, _)) = self.working.take() {
            inv.add(item, 1);
        }
        inv
    }

    fn draw(&self, t: &Tile, time: f32) {
        t.block(0.08, 0.08, 0.92, 0.92, 0.0, 0.28, Color::new(0.30, 0.36, 0.46, 1.0));
        t.disc(0.5, 0.5, 0.285, 0.36, Color::new(0.10, 0.12, 0.16, 1.0));

        // Dôme de verre, qui s'illumine quand une analyse est en cours
        let dome = t.pt(0.5, 0.5, 0.48);
        crate::iso::ellipse(dome, t.hw * 0.40, t.hh * 0.95, Color::new(0.55, 0.75, 0.95, 0.55));
        match self.working {
            Some((item, _)) => {
                let pulse = 0.6 + 0.4 * (time * 5.0).sin();
                let col = item.color();
                crate::iso::ellipse(dome, t.hw * 0.26 * pulse, t.hh * 0.6 * pulse, Color::new(col.r, col.g, col.b, 0.95));
            }
            None => crate::iso::ellipse(dome, t.hw * 0.10, t.hh * 0.25, Color::new(0.35, 0.45, 0.60, 1.0)),
        }
        draw_circle(dome.x - t.hw * 0.16, dome.y - t.hh * 0.45, t.hw * 0.05, Color::new(1.0, 1.0, 1.0, 0.7));

        // Antenne clignotante
        t.line((0.84, 0.16, 0.28), (0.84, 0.16, 0.8), t.hw * 0.04, Color::new(0.7, 0.7, 0.75, 1.0));
        let blink = if (time * 2.0).fract() < 0.5 { 1.0 } else { 0.25 };
        t.disc(0.84, 0.16, 0.82, 0.05, Color::new(1.0 * blink, 0.2 * blink, 0.2 * blink, 1.0));

        // Packs en attente
        for (i, pack) in PACKS.iter().enumerate() {
            if self.input.get(*pack) > 0 {
                gfx::item_icon(*pack, t.pt(0.2 + 0.3 * i as f32, 0.78, 0.30), t.hw * 0.3);
            }
        }
        if let Some((_, elapsed)) = self.working {
            t.bar(elapsed / LAB_PACK_TIME, Color::new(1.0, 1.0, 1.0, 0.9));
        }
    }
}
