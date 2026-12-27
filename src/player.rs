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
    moving: bool,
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
        Self { pos, facing: vec2(0.0, 1.0), walk_phase: 0.0, moving: false, mining: None, inventory }
    }

    pub fn pos(&self) -> Vec2 {
        self.pos
    }

    /// Direction du regard (dans le monde).
    pub fn facing(&self) -> Vec2 {
        self.facing
    }

    /// `input` est exprimé dans l'espace de l'écran (x vers la droite, y vers le bas).
    /// On le convertit en direction du monde (projection isométrique 2:1 inverse) pour que
    /// chaque touche déplace le joueur dans la direction visuelle correspondante :
    /// Z = vers le haut de l'écran, S = vers le bas, Q = gauche, D = droite, et deux touches = diagonale.
    /// La vitesse est constante à l'écran quelle que soit la direction.
    pub fn walk(&mut self, input: Vec2, dt: f32, world: &World, rules: &Rules) {
        self.moving = input != Vec2::ZERO;
        if !self.moving {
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
        world.walkable(p.x.floor() as i32, p.y.floor() as i32)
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

        // Le joueur se tourne vers ce qu'il mine.
        let to_target = vec2(tile.0 as f32 + 0.5, tile.1 as f32 + 0.5) - self.pos;
        if to_target.length() > 0.01 {
            self.facing = to_target.normalize();
        }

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
        let g = view.world_to_screen(self.pos);
        // Direction du regard exprimée à l'écran, et orientation par rapport à la caméra.
        let f = vec2(self.facing.x - self.facing.y, (self.facing.x + self.facing.y) * 0.5).normalize_or_zero();
        let away = f.y < -0.2; // de dos
        let mining = self.mining.is_some();

        let suit = Color::new(0.96, 0.52, 0.12, 1.0);
        let suit_dark = Color::new(0.72, 0.34, 0.07, 1.0);
        let boot = Color::new(0.17, 0.15, 0.14, 1.0);
        let skin = Color::new(0.94, 0.77, 0.62, 1.0);
        let helmet = Color::new(0.97, 0.82, 0.18, 1.0);
        let outline = Color::new(0.08, 0.04, 0.0, 0.9);

        let swing = if self.moving { self.walk_phase.sin() } else { 0.0 };
        let bob = if self.moving { (self.walk_phase * 2.0).sin().abs() * s * 0.03 } else { (time * 2.0).sin() * s * 0.008 };

        // Ombre et poussière de pas
        iso::ellipse(g, s * 0.28, s * 0.14, Color::new(0.0, 0.0, 0.0, 0.30));
        if self.moving {
            for k in 1..4 {
                let kf = k as f32;
                draw_circle(
                    g.x - f.x * s * 0.16 * kf,
                    g.y - f.y * s * 0.08 * kf + s * 0.02,
                    s * 0.04 * (1.0 + kf * 0.5),
                    Color::new(0.82, 0.76, 0.60, 0.28 * (1.0 - kf / 4.0)),
                );
            }
        }

        let torso = vec2(g.x, g.y - s * 0.44 - bob);

        // Sac à dos : derrière le torse quand on est de face ou de profil, devant quand on est de dos
        let pack_center = if away { torso } else { torso + vec2(-f.x * s * 0.15, -s * 0.02) };
        let draw_pack = || {
            let (w, h) = (s * 0.26, s * 0.30);
            draw_rectangle(pack_center.x - w / 2.0 - 1.5, pack_center.y - h / 2.0 - 1.5, w + 3.0, h + 3.0, outline);
            draw_rectangle(pack_center.x - w / 2.0, pack_center.y - h / 2.0, w, h, Color::new(0.34, 0.42, 0.36, 1.0));
            draw_rectangle(pack_center.x - w / 2.0, pack_center.y - h / 2.0, w, h * 0.3, Color::new(0.42, 0.52, 0.44, 1.0));
            draw_line(pack_center.x - w * 0.3, pack_center.y - h / 2.0, pack_center.x - w * 0.3, pack_center.y + h / 2.0, 2.0, Color::new(0.15, 0.2, 0.17, 1.0));
        };
        if !away {
            draw_pack();
        }

        // Jambes : balancement opposé, pied levé quand la jambe passe devant
        for k in [-1.0_f32, 1.0] {
            let sw = swing * k;
            let hip = vec2(g.x + k * s * 0.07, g.y - s * 0.30 - bob);
            let lift = sw.max(0.0) * s * 0.05;
            let foot = vec2(g.x + k * s * 0.08 + f.x * s * 0.10 * sw, g.y - s * 0.01 - lift + f.y * s * 0.04 * sw);
            draw_line(hip.x, hip.y, foot.x, foot.y, s * 0.12, outline);
            draw_line(hip.x, hip.y, foot.x, foot.y, s * 0.10, suit_dark);
            draw_circle(foot.x, foot.y, s * 0.08, outline);
            draw_circle(foot.x, foot.y, s * 0.068, boot);
        }

        // Torse : combinaison, ombrage, bande réfléchissante, ceinture
        iso::ellipse(torso + vec2(0.0, s * 0.01), s * 0.19, s * 0.225, outline);
        iso::ellipse(torso, s * 0.17, s * 0.205, suit);
        iso::ellipse(torso + vec2(s * 0.045, s * 0.06), s * 0.10, s * 0.12, Color::new(0.72, 0.34, 0.07, 0.55));
        draw_line(torso.x - s * 0.15, torso.y + s * 0.03, torso.x + s * 0.15, torso.y + s * 0.03, s * 0.035, Color::new(0.92, 0.96, 0.55, 1.0));
        draw_line(torso.x - s * 0.15, torso.y + s * 0.11, torso.x + s * 0.15, torso.y + s * 0.11, s * 0.035, boot);
        if away {
            draw_pack();
        }

        // Bras : balancement opposé aux jambes ; en minage, le bras droit manie la pioche
        for k in [-1.0_f32, 1.0] {
            let shoulder = torso + vec2(k * s * 0.17, -s * 0.10);
            if mining && k > 0.0 {
                let dir = if f.x >= 0.0 { 1.0 } else { -1.0 };
                let a = -1.0 + (time * 11.0).sin() * 0.9;
                let v = vec2(dir * a.cos(), a.sin());
                let hand = shoulder + v * s * 0.16;
                let tip = hand + v * s * 0.30;
                draw_line(shoulder.x, shoulder.y, hand.x, hand.y, s * 0.10, outline);
                draw_line(shoulder.x, shoulder.y, hand.x, hand.y, s * 0.08, suit);
                draw_line(hand.x, hand.y, tip.x, tip.y, s * 0.045, Color::new(0.50, 0.34, 0.18, 1.0)); // manche
                let side = vec2(-v.y, v.x) * s * 0.10;
                draw_line(tip.x - side.x, tip.y - side.y, tip.x + side.x, tip.y + side.y, s * 0.05, Color::new(0.75, 0.78, 0.84, 1.0)); // fer
                draw_circle(hand.x, hand.y, s * 0.05, boot);
            } else {
                let sw = -swing * k;
                let lift = sw.max(0.0) * s * 0.04;
                let hand = vec2(shoulder.x + k * s * 0.03 + f.x * s * 0.08 * sw, shoulder.y + s * 0.22 - lift);
                draw_line(shoulder.x, shoulder.y, hand.x, hand.y, s * 0.10, outline);
                draw_line(shoulder.x, shoulder.y, hand.x, hand.y, s * 0.08, suit);
                draw_circle(hand.x, hand.y, s * 0.05, boot);
            }
        }

        // Tête : casque jaune, visière, lampe frontale
        let head = vec2(torso.x + f.x * s * 0.03, torso.y - s * 0.30);
        draw_circle(head.x, head.y, s * 0.14, outline);
        draw_circle(head.x, head.y, s * 0.12, skin);
        draw_circle(head.x, head.y - s * 0.025, s * 0.125, helmet);
        draw_circle(head.x - s * 0.04, head.y - s * 0.07, s * 0.04, Color::new(1.0, 0.95, 0.6, 0.8)); // reflet du casque
        if !away {
            let face = vec2(head.x + f.x * s * 0.035, head.y + s * 0.035);
            iso::ellipse(face, s * 0.085, s * 0.07, skin);
            iso::ellipse(vec2(face.x + f.x * s * 0.01, face.y - s * 0.012), s * 0.08, s * 0.038, Color::new(0.12, 0.30, 0.38, 0.9)); // visière
            draw_circle(face.x - s * 0.03, face.y - s * 0.02, s * 0.012, Color::new(1.0, 1.0, 1.0, 0.85));
            draw_circle(head.x + f.x * s * 0.075, head.y - s * 0.07, s * 0.028, Color::new(1.0, 0.97, 0.7, 1.0)); // lampe
        }
        draw_line(head.x - s * 0.125, head.y - s * 0.005, head.x + s * 0.125, head.y - s * 0.005, s * 0.03, Color::new(0.75, 0.62, 0.12, 1.0));

        // Effets de minage : étincelles et jauge sur la tuile visée
        if let Some(m) = &self.mining {
            let target = view.world_to_screen(vec2(m.tile.0 as f32 + 0.5, m.tile.1 as f32 + 0.5)) - vec2(0.0, s * 0.08);
            let step = (time * 16.0).floor();
            for k in 0..6 {
                let seed = step * 1.7 + k as f32 * 7.31;
                let ang = (seed.sin() * 43758.5).fract().abs() * std::f32::consts::TAU;
                let len = s * (0.08 + 0.14 * (((seed * 1.3).sin() * 12345.6).fract().abs()));
                let (a, b) = (target + vec2(ang.cos(), ang.sin()) * s * 0.05, target + vec2(ang.cos(), ang.sin()) * len);
                draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(1.0, 0.85, 0.35, 0.9));
            }
            let t = m.progress / HAND_MINE_TIME;
            let (bx, by, bw) = (target.x - s * 0.4, target.y + s * 0.34, s * 0.8);
            draw_rectangle(bx - 1.0, by - 1.0, bw + 2.0, 7.0, Color::new(0.0, 0.0, 0.0, 0.7));
            draw_rectangle(bx, by, bw * t.clamp(0.0, 1.0), 5.0, Color::new(1.0, 0.85, 0.3, 1.0));
        }
    }
}
