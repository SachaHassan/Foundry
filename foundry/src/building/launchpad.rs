use super::{Action, Building, BuildingKind, Inspect};
use crate::config::{LAUNCH_FUEL, LAUNCH_KW, LAUNCH_PARTS, LAUNCH_TIME};
use crate::direction::Dir;
use crate::iso::{self, Tile};
use crate::item::{Inventory, Item};
use crate::research::Rules;
use crate::save::{Out, Tokens};
use macroquad::prelude::*;

const NEEDS: [(Item, u32); 2] = [(Item::RocketPart, LAUNCH_PARTS), (Item::Fuel, LAUNCH_FUEL)];

/// Objectif final : une fois chargé en pièces de fusée et carburant, et alimenté en électricité,
/// le compte à rebours démarre ; la fusée part et la partie est gagnée.
pub struct LaunchPad {
    input: Inventory,
    progress: f32,
    power: f32,
    launched: bool,
}

impl LaunchPad {
    pub fn new() -> Self {
        Self { input: Inventory::default(), progress: 0.0, power: 0.0, launched: false }
    }

    fn loaded(&self) -> bool {
        !self.launched && self.input.contains_all(&NEEDS)
    }
}

impl Building for LaunchPad {
    fn kind(&self) -> BuildingKind {
        BuildingKind::LaunchPad
    }

    fn dir(&self) -> Dir {
        Dir::Up
    }

    fn update(&mut self, dt: f32, _rules: &Rules) {
        if self.loaded() {
            self.progress += dt * self.power;
            if self.progress >= LAUNCH_TIME {
                self.launched = true;
                self.input.take(&NEEDS);
            }
        }
    }

    fn can_pull(&self) -> bool {
        true
    }

    fn try_input(&mut self, item: Item, _from: Dir, _rules: &Rules) -> bool {
        let Some(&(_, need)) = NEEDS.iter().find(|&&(i, _)| i == item) else {
            return false;
        };
        if self.launched || self.input.get(item) >= need {
            return false;
        }
        self.input.add(item, 1);
        true
    }

    fn power_demand(&self) -> f32 {
        if self.loaded() {
            LAUNCH_KW
        } else {
            0.0
        }
    }

    fn set_power(&mut self, satisfaction: f32) {
        self.power = satisfaction;
    }

    fn launched(&self) -> bool {
        self.launched
    }

    fn inspect(&self, _rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new("Pas de tir");
        if self.launched {
            info.lines.push("La fusée a décollé : victoire !".to_string());
            return Some(info);
        }
        info.lines.push(format!("Pièces de fusée : {} / {}", self.input.get(Item::RocketPart), LAUNCH_PARTS));
        info.lines.push(format!("Carburant : {} / {}", self.input.get(Item::Fuel), LAUNCH_FUEL));
        if self.loaded() {
            info.lines.push(format!("Compte à rebours : {:.0} s (électricité {:.0} kW)", LAUNCH_TIME - self.progress, LAUNCH_KW));
            info.progress = Some(self.progress / LAUNCH_TIME);
        } else {
            info.lines.push("Livrez tout pour lancer le compte à rebours.".to_string());
        }
        for (item, _) in NEEDS {
            if self.input.get(item) > 0 {
                info.contents.push((item, self.input.get(item)));
            }
        }
        info.accepts = NEEDS.iter().map(|&(i, _)| i).collect();
        Some(info)
    }

    fn apply(&mut self, action: Action, player: &mut Inventory, rules: &Rules) {
        match action {
            Action::Take(item, n) => {
                self.input.move_to(player, item, n, rules.backpack);
            }
            Action::Put(item, n) => {
                if let Some(&(_, need)) = NEEDS.iter().find(|&&(i, _)| i == item) {
                    if !self.launched {
                        player.move_to(&mut self.input, item, n, need);
                    }
                }
            }
            _ => {}
        }
    }

    fn drain(&mut self) -> Inventory {
        std::mem::take(&mut self.input)
    }

    fn save_state(&self, out: &mut Out) {
        out.inv(&self.input).num(self.progress).flag(self.launched);
    }

    fn load_state(&mut self, t: &mut Tokens<'_>) {
        self.input = t.inv();
        self.progress = t.f32();
        self.launched = t.flag();
    }

    fn draw(&self, t: &Tile, time: f32) {
        // Dalle et portique
        t.block(0.02, 0.02, 0.98, 0.98, 0.0, 0.08, Color::new(0.50, 0.50, 0.52, 1.0));
        t.block(0.10, 0.10, 0.18, 0.18, 0.08, 1.2, Color::new(0.55, 0.30, 0.25, 1.0));
        t.block(0.82, 0.82, 0.90, 0.90, 0.08, 1.2, Color::new(0.55, 0.30, 0.25, 1.0));

        if self.launched {
            t.disc(0.5, 0.5, 0.09, 0.28, Color::new(0.1, 0.1, 0.1, 0.8)); // trace de brûlure
            return;
        }

        // La fusée
        let countdown = self.loaded() && self.progress > 0.1;
        let shake = if countdown { (time * 40.0).sin() * 0.004 } else { 0.0 };
        let (u, v) = (0.5 + shake, 0.5);
        t.block(u - 0.12, v - 0.12, u + 0.12, v + 0.12, 0.08, 1.35, Color::new(0.92, 0.93, 0.96, 1.0));
        t.face_v(v + 0.12, u - 0.12, u + 0.12, 0.5, 0.62, Color::new(0.85, 0.2, 0.2, 1.0));
        draw_triangle(t.pt(u, v, 1.85), t.pt(u - 0.12, v + 0.12, 1.35), t.pt(u + 0.12, v - 0.12, 1.35), Color::new(0.85, 0.2, 0.2, 1.0));
        t.block(u - 0.2, v - 0.04, u - 0.12, v + 0.04, 0.08, 0.5, Color::new(0.6, 0.62, 0.68, 1.0));
        t.block(u + 0.12, v - 0.04, u + 0.2, v + 0.04, 0.08, 0.5, Color::new(0.6, 0.62, 0.68, 1.0));

        if countdown {
            let base = t.pt(0.5, 0.5, 0.08);
            let flame = 0.6 + 0.4 * (time * 30.0).sin();
            iso::ellipse(base, t.hw * 0.25, t.hh * 0.5 * flame, Color::new(1.0, 0.6, 0.15, 0.9));
            iso::ellipse(base, t.hw * 0.14, t.hh * 0.3 * flame, Color::new(1.0, 0.95, 0.6, 0.95));
        }
        t.bar(self.progress / LAUNCH_TIME, Color::new(1.0, 0.8, 0.3, 0.95));
    }
}
