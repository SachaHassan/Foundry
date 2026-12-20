use super::{Action, Building, BuildingKind, Inspect};
use crate::config::{LAB_INPUT_CAP, LAB_PACK_TIME};
use crate::direction::Dir;
use crate::gfx;
use crate::item::{Inventory, Item};
use crate::research::Rules;
use crate::save::{Out, Tokens};
use macroquad::prelude::*;

const PACKS: [Item; 2] = [Item::RedPack, Item::BluePack];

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

    fn draw(&self, rect: Rect, time: f32) {
        gfx::fill(rect, Color::new(0.08, 0.08, 0.10, 1.0));
        gfx::bevel(gfx::inset(rect, 0.06), Color::new(0.30, 0.36, 0.46, 1.0));
        let c = rect.center();
        draw_circle(c.x, c.y, rect.w * 0.30, Color::new(0.05, 0.07, 0.10, 1.0));
        match self.working {
            Some((item, _)) => {
                let pulse = 0.6 + 0.4 * (time * 5.0).sin();
                let col = item.color();
                draw_circle(c.x, c.y, rect.w * 0.26 * pulse, Color::new(col.r, col.g, col.b, 0.9));
                draw_circle_lines(c.x, c.y, rect.w * 0.30, 2.0, Color::new(1.0, 1.0, 1.0, 0.6));
            }
            None => draw_circle(c.x, c.y, rect.w * 0.12, Color::new(0.35, 0.45, 0.60, 1.0)),
        }
        // Petites éprouvettes de packs en attente
        for (i, pack) in PACKS.iter().enumerate() {
            if self.input.get(*pack) > 0 {
                gfx::item_icon(*pack, vec2(rect.x + rect.w * (0.28 + 0.44 * i as f32), rect.y + rect.h * 0.84), rect.w * 0.18);
            }
        }
        if let Some((_, elapsed)) = self.working {
            gfx::progress_bar(rect, elapsed / LAB_PACK_TIME, Color::new(1.0, 1.0, 1.0, 0.9));
        }
    }
}
