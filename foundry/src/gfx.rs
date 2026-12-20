//! Petits utilitaires de dessin partagés par les bâtiments et l'interface.

use crate::direction::Dir;
use macroquad::prelude::*;

/// Point en coordonnées locales à une tuile orientée.
/// `u` : 0 (arrière) -> 1 (avant, côté sortie). `v` : -0.5..0.5 en travers.
pub fn local_point(rect: Rect, dir: Dir, u: f32, v: f32) -> Vec2 {
    let forward = dir.vec();
    let right = vec2(-forward.y, forward.x);
    rect.center() + forward * ((u - 0.5) * rect.w) + right * (v * rect.w)
}

pub fn fill(rect: Rect, color: Color) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
}

/// Rectangle réduit de `k` (fraction de la taille) sur chaque bord.
pub fn inset(rect: Rect, k: f32) -> Rect {
    Rect::new(
        rect.x + rect.w * k,
        rect.y + rect.h * k,
        rect.w * (1.0 - 2.0 * k),
        rect.h * (1.0 - 2.0 * k),
    )
}

/// Petit triangle indiquant la face de sortie.
pub fn output_marker(rect: Rect, dir: Dir, color: Color) {
    let tip = local_point(rect, dir, 1.0, 0.0);
    let a = local_point(rect, dir, 0.82, -0.14);
    let b = local_point(rect, dir, 0.82, 0.14);
    draw_triangle(tip, a, b, color);
}

pub fn progress_bar(rect: Rect, t: f32, color: Color) {
    let (x, y) = (rect.x + rect.w * 0.12, rect.y + rect.h * 0.80);
    let (w, h) = (rect.w * 0.76, rect.h * 0.08);
    draw_rectangle(x, y, w, h, Color::new(0.0, 0.0, 0.0, 0.55));
    draw_rectangle(x, y, w * t.clamp(0.0, 1.0), h, color);
}
