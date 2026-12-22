//! Le joueur : déplacement, inventaire, minage manuel.

use crate::config::{HAND_MINE_TIME, PLAYER_SPEED};
use crate::iso;
use crate::item::{Inventory, Item};
use crate::research::Rules;
use crate::save::{Out, Tokens};
use crate::viewport::Viewport;
use crate::world::{Ground, World};
use macroquad::prelude::*;

struct Mining {
    tile: (i32, i32),
    progress: f32,
}

pub struct Player {
    pos: Vec2,
    facing: Vec2,
    walk_phase: f32,
    mining: Option<Mining>,
    pub inventory: Inventory,
}

impl Player {
    pub fn new(pos: Vec2) -> Self {
        let mut inventory = Inventory::default();
        // Kit de départ : de quoi poser les premières machines.
        inventory.add_all(&[
            (Item::IronPlate, 50),
            (Item::Gear, 12),
            (Item::Circuit, 8),
            (Item::Stone, 15),
        ]);
        Self { pos, facing: vec2(0.0, 1.0), walk_phase: 0.0, mining: None, inventory }
    }

    pub fn pos(&self) -> Vec2 {
        self.pos
    }

    /// `input` est exprimé dans l'espace de l'écran (x vers la droite, y vers le bas).
    /// On le convertit en direction du monde (projection isométrique 2:1 inverse) pour que
    /// chaque touche déplace le joueur dans la direction visuelle correspondante :
    /// Z = vers le haut de l'écran, S = vers le bas, Q = gauche, D = droite, et deux touches = diagonale.
    /// La vitesse est constante à l'écran quelle que soit la direction.
    pub fn walk(&mut self, input: Vec2, dt: f32, world: &World, rules: &Rules) {
        if input == Vec2::ZERO {
            return;
        }
        let screen = input.normalize();
        let dir = vec2(screen.x * 0.5 + screen.y, screen.y - screen.x * 0.5);
        self.facing = dir.normalize();
        let step = dir * PLAYER_SPEED * rules.player_speed * dt;
        // Axes séparés pour glisser le long des obstacles.
        let try_x = self.pos + vec2(step.x, 0.0);
        if Self::walkable(world, try_x) {
            self.pos = try_x;
        }
        let try_y = self.pos + vec2(0.0, step.y);
        if Self::walkable(world, try_y) {
            self.pos = try_y;
        }
        self.walk_phase += dt * 10.0;
    }

    fn walkable(world: &World, p: Vec2) -> bool {
        matches!(
            world.terrain().get(p.x.floor() as i32, p.y.floor() as i32),
            Some(ground) if ground != Ground::Water
        )
    }

    pub fn can_reach(&self, x: i32, y: i32, rules: &Rules) -> bool {
        let center = vec2(x as f32 + 0.5, y as f32 + 0.5);
        self.pos.distance(center) <= rules.reach
    }

    pub fn stop_mining(&mut self) {
        self.mining = None;
    }

    /// Mine à la main la tuile visée (appelé chaque frame tant que le bouton est maintenu).
    /// Renvoie vrai quand une unité vient d'être minée.
    pub fn mine(&mut self, tile: (i32, i32), dt: f32, world: &mut World, rules: &Rules) -> bool {
        let ore = world
            .terrain()
            .get(tile.0, tile.1)
            .and_then(Ground::ore)
            .filter(|item| item.hand_minable());
        let ok = ore.is_some()
            && self.can_reach(tile.0, tile.1, rules)
            && world.building(tile.0, tile.1).is_none();
        let Some(item) = ore.filter(|_| ok) else {
            self.mining = None;
            return false;
        };

        let mining = self.mining.get_or_insert(Mining { tile, progress: 0.0 });
        if mining.tile != tile {
            *mining = Mining { tile, progress: 0.0 };
        }
        mining.progress += dt * rules.hand_mining;
        let mut got = false;
        if mining.progress >= HAND_MINE_TIME {
            mining.progress = 0.0;
            if self.inventory.get(item) < rules.backpack {
                if let Some(mined) = world.extract(tile.0, tile.1) {
                    self.inventory.add(mined, 1);
                    got = true;
                }
            }
        }
        got
    }

    pub fn save_line(&self) -> String {
        let mut out = Out::new("P");
        out.num(self.pos.x).num(self.pos.y).inv(&self.inventory);
        out.finish()
    }

    pub fn load(&mut self, t: &mut Tokens<'_>) {
        let (x, y) = (t.f32(), t.f32());
        self.pos = vec2(x, y);
        self.inventory = t.inv();
    }

    pub fn draw(&self, view: &Viewport, time: f32) {
        let s = view.zoom();
        let ground = view.world_to_screen(self.pos);

        // Faisceau de minage + jauge sur la tuile visée
        if let Some(m) = &self.mining {
            let target = view.world_to_screen(vec2(m.tile.0 as f32 + 0.5, m.tile.1 as f32 + 0.5)) - vec2(0.0, s * 0.1);
            let hand = ground - vec2(0.0, s * 0.45);
            let flicker = 0.6 + 0.4 * (time * 30.0).sin();
            draw_line(hand.x, hand.y, target.x, target.y, 2.5, Color::new(1.0, 0.8, 0.3, 0.7 * flicker));
            draw_circle(target.x, target.y, s * 0.12 * flicker, Color::new(1.0, 0.9, 0.5, 0.8));
            let t = m.progress / HAND_MINE_TIME;
            let (bx, by, bw) = (target.x - s * 0.4, target.y + s * 0.3, s * 0.8);
            draw_rectangle(bx, by, bw, 5.0, Color::new(0.0, 0.0, 0.0, 0.6));
            draw_rectangle(bx, by, bw * t.clamp(0.0, 1.0), 5.0, Color::new(1.0, 0.85, 0.3, 1.0));
        }

        // Ombre au sol puis personnage légèrement surélevé
        let bob = self.walk_phase.sin().abs() * s * 0.04;
        iso::ellipse(ground, s * 0.30, s * 0.15, Color::new(0.0, 0.0, 0.0, 0.30));
        let c = ground - vec2(0.0, s * 0.30 + bob);
        let outline = Color::new(0.1, 0.05, 0.0, 1.0);
        draw_circle(c.x, c.y, s * 0.27, outline);
        draw_circle(c.x, c.y, s * 0.23, Color::new(0.96, 0.55, 0.14, 1.0)); // combinaison
        draw_circle(c.x - s * 0.07, c.y - s * 0.08, s * 0.09, Color::new(1.0, 0.75, 0.40, 0.8));

        // Tête, décalée dans le sens de la marche (direction convertie en écran)
        let f = vec2(self.facing.x - self.facing.y, (self.facing.x + self.facing.y) * 0.5);
        let head = vec2(c.x + f.x * s * 0.07, c.y - s * 0.20 + f.y * s * 0.05);
        draw_circle(head.x, head.y, s * 0.14, outline);
        draw_circle(head.x, head.y, s * 0.115, Color::new(0.93, 0.76, 0.60, 1.0));
        draw_circle(head.x, head.y - s * 0.03, s * 0.12, Color::new(0.95, 0.85, 0.20, 1.0)); // casque
        draw_rectangle(head.x - s * 0.13, head.y - s * 0.02, s * 0.26, s * 0.03, Color::new(0.95, 0.85, 0.20, 1.0));
    }
}
