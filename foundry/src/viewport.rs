//! Caméra isométrique : conversions monde <-> écran, suivi du joueur et zoom.
//! Le monde est exprimé en tuiles (1 tuile = 1.0) ; le zoom règle la taille des losanges.

use crate::config::{MAX_ZOOM, MIN_ZOOM};
use crate::iso::Tile;
use macroquad::prelude::*;

pub struct Viewport {
    center: Vec2,
    zoom: f32,
}

impl Viewport {
    pub fn new(center: Vec2, zoom: f32) -> Self {
        Self { center, zoom }
    }

    fn screen_center() -> Vec2 {
        vec2(screen_width(), screen_height()) * 0.5
    }

    /// Demi-largeur d'un losange de tuile, en pixels.
    pub fn hw(&self) -> f32 {
        self.zoom * 0.8
    }

    fn hh(&self) -> f32 {
        self.zoom * 0.4
    }

    /// Projette un point du monde (au sol) sur l'écran.
    pub fn world_to_screen(&self, p: Vec2) -> Vec2 {
        let d = p - self.center;
        Self::screen_center() + vec2((d.x - d.y) * self.hw(), (d.x + d.y) * self.hh())
    }

    /// Opération inverse : point du monde (au sol) sous un pixel.
    pub fn screen_to_world(&self, p: Vec2) -> Vec2 {
        let d = p - Self::screen_center();
        let (a, b) = (d.x / self.hw(), d.y / self.hh());
        self.center + vec2((a + b) * 0.5, (b - a) * 0.5)
    }

    pub fn tile(&self, x: i32, y: i32) -> Tile {
        Tile::new(self.world_to_screen(vec2(x as f32, y as f32)), self.hw())
    }

    pub fn tile_at(&self, screen: Vec2) -> (i32, i32) {
        let w = self.screen_to_world(screen);
        (w.x.floor() as i32, w.y.floor() as i32)
    }

    /// Le pixel `p` est-il sur le volume d'une tuile (losange relevé à mi-hauteur `z`) ?
    pub fn hits_tile(&self, x: i32, y: i32, z: f32, p: Vec2) -> bool {
        let tile = self.tile(x, y);
        let c = tile.pt(0.5, 0.5, z);
        (p.x - c.x).abs() / tile.hw + (p.y - c.y).abs() / tile.hh <= 1.0
    }

    /// Tuiles à dessiner (x0, y0, x1, y1), bornes incluses, limitées à la carte.
    /// Marge à l'avant : les bâtiments hauts dépassent vers le haut de l'écran.
    pub fn visible_tiles(&self, map_w: i32, map_h: i32) -> (i32, i32, i32, i32) {
        let (sw, sh) = (screen_width(), screen_height());
        let mut min = vec2(f32::MAX, f32::MAX);
        let mut max = vec2(f32::MIN, f32::MIN);
        for corner in [Vec2::ZERO, vec2(sw, 0.0), vec2(0.0, sh), vec2(sw, sh)] {
            let w = self.screen_to_world(corner);
            min = min.min(w);
            max = max.max(w);
        }
        (
            (min.x.floor() as i32 - 1).max(0),
            (min.y.floor() as i32 - 1).max(0),
            (max.x.ceil() as i32 + 3).min(map_w - 1),
            (max.y.ceil() as i32 + 3).min(map_h - 1),
        )
    }

    pub fn set_center(&mut self, center: Vec2) {
        self.center = center;
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Se rapproche en douceur de `target` (indépendant du framerate).
    pub fn follow(&mut self, target: Vec2, dt: f32) {
        self.center += (target - self.center) * (1.0 - (-8.0 * dt).exp());
    }

    /// Zoome en gardant fixe le point du monde sous le curseur.
    pub fn zoom_at(&mut self, cursor: Vec2, factor: f32) {
        let before = self.screen_to_world(cursor);
        self.zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let after = self.screen_to_world(cursor);
        self.center += before - after;
    }
}
