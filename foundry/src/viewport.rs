//! Caméra 2D : conversions monde <-> écran, suivi du joueur et zoom.
//! Le monde est exprimé en tuiles (1 tuile = 1.0).

use crate::config::{MAX_ZOOM, MIN_ZOOM};
use macroquad::prelude::*;

pub struct Viewport {
    center: Vec2,
    zoom: f32, // pixels par tuile
}

impl Viewport {
    pub fn new(center: Vec2, zoom: f32) -> Self {
        Self { center, zoom }
    }

    fn screen_center() -> Vec2 {
        vec2(screen_width(), screen_height()) * 0.5
    }

    pub fn world_to_screen(&self, p: Vec2) -> Vec2 {
        (p - self.center) * self.zoom + Self::screen_center()
    }

    pub fn screen_to_world(&self, p: Vec2) -> Vec2 {
        (p - Self::screen_center()) / self.zoom + self.center
    }

    pub fn tile_rect(&self, x: i32, y: i32) -> Rect {
        let top_left = self.world_to_screen(vec2(x as f32, y as f32));
        Rect::new(top_left.x, top_left.y, self.zoom, self.zoom)
    }

    pub fn tile_at(&self, screen: Vec2) -> (i32, i32) {
        let w = self.screen_to_world(screen);
        (w.x.floor() as i32, w.y.floor() as i32)
    }

    /// Tuiles visibles (x0, y0, x1, y1), bornes incluses, limitées à la carte.
    pub fn visible_tiles(&self, map_w: i32, map_h: i32) -> (i32, i32, i32, i32) {
        let top_left = self.screen_to_world(Vec2::ZERO);
        let bottom_right = self.screen_to_world(vec2(screen_width(), screen_height()));
        (
            (top_left.x.floor() as i32).max(0),
            (top_left.y.floor() as i32).max(0),
            (bottom_right.x.floor() as i32).min(map_w - 1),
            (bottom_right.y.floor() as i32).min(map_h - 1),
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
