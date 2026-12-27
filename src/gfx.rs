//! Utilitaires de dessin 2D à plat (interface, icônes d'items).

use crate::building::{draw_surface, Building, BuildingKind};
use crate::direction::Dir;
use crate::iso::Tile;
use crate::item::Item;
use macroquad::prelude::*;
use std::f32::consts::TAU;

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

pub fn lighten(c: Color, k: f32) -> Color {
    Color::new((c.r + k).min(1.0), (c.g + k).min(1.0), (c.b + k).min(1.0), c.a)
}

pub fn darken(c: Color, k: f32) -> Color {
    Color::new(c.r * (1.0 - k), c.g * (1.0 - k), c.b * (1.0 - k), c.a)
}

/// Interpolation linéaire entre deux couleurs.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

/// Dessine un bâtiment en miniature isométrique dans une zone d'interface.
pub fn draw_preview(building: &dyn Building, area: Rect, time: f32) {
    let tile = Tile::preview(area);
    building.draw(&tile, time);
}

/// Aperçu de n'importe quel type de construction, y compris les surfaces (sol, passerelle).
pub fn draw_kind_preview(kind: BuildingKind, dir: Dir, area: Rect, time: f32) {
    if let Some(building) = kind.create(dir, Some(Item::IronOre)) {
        draw_preview(building.as_ref(), area, time);
    } else if let Some(surface) = kind.surface() {
        draw_surface(surface, &Tile::preview(area), 0, 0);
    }
}

// ------------------------------------------------------------ Icônes d'items

/// Rectangle orienté (dents d'engrenage, anses...).
fn rot_rect(c: Vec2, angle: f32, len: f32, wid: f32, col: Color) {
    let d = vec2(angle.cos(), angle.sin());
    let p = vec2(-d.y, d.x);
    let (a, b) = (c - d * (len / 2.0) - p * (wid / 2.0), c + d * (len / 2.0) - p * (wid / 2.0));
    let (e, f) = (c + d * (len / 2.0) + p * (wid / 2.0), c - d * (len / 2.0) + p * (wid / 2.0));
    draw_triangle(a, b, e, col);
    draw_triangle(a, e, f, col);
}

/// Caillou à facettes éclairé depuis le haut à gauche. `rot` varie la silhouette.
fn chunk(c: Vec2, r: f32, col: Color, rot: usize) {
    const N: usize = 7;
    const RAD: [f32; N] = [1.0, 0.84, 0.97, 0.80, 1.0, 0.88, 0.93];
    let mut pts = [Vec2::ZERO; N];
    for (i, p) in pts.iter_mut().enumerate() {
        let a = i as f32 / N as f32 * TAU - 0.4;
        let k = RAD[(i + rot) % N];
        *p = vec2(c.x + a.cos() * r * k, c.y + a.sin() * r * 0.88 * k);
    }
    let outline = Color::new(0.0, 0.0, 0.0, 0.7);
    for i in 0..N {
        let (p, q) = (c + (pts[i] - c) * 1.15, c + (pts[(i + 1) % N] - c) * 1.15);
        draw_triangle(c, p, q, outline);
    }
    let center = c + vec2(-r * 0.10, -r * 0.12);
    for i in 0..N {
        let a = (i as f32 + 0.5) / N as f32 * TAU - 0.4;
        let shade = a.cos() * -0.55 + a.sin() * -0.8;
        let color = if shade > 0.0 { lighten(col, 0.25 * shade) } else { darken(col, -shade * 0.35) };
        draw_triangle(center, pts[i], pts[(i + 1) % N], color);
    }
}

/// Lingot : dessus clair en trapèze, face avant plus sombre, reflet.
fn ingot(c: Vec2, size: f32, col: Color) {
    let (w, h) = (size, size * 0.58);
    let th = h * 0.42;
    let (x0, x1, y0, y1) = (c.x - w / 2.0, c.x + w / 2.0, c.y - h / 2.0, c.y + h / 2.0);
    let outline = Color::new(0.0, 0.0, 0.0, 0.7);
    draw_rectangle(x0 - 1.0, y0 - 1.0, w + 2.0, h + 2.0, outline);
    // face avant
    draw_rectangle(x0, y0 + th, w, h - th, darken(col, 0.28));
    // dessus (trapèze)
    let (a, b) = (vec2(x0 + w * 0.16, y0), vec2(x1 - w * 0.16, y0));
    draw_triangle(a, b, vec2(x1, y0 + th), lighten(col, 0.12));
    draw_triangle(a, vec2(x1, y0 + th), vec2(x0, y0 + th), lighten(col, 0.12));
    // reflet et arête
    draw_line(x0 + w * 0.22, y0 + th * 0.45, x0 + w * 0.5, y0 + th * 0.45, 1.5, Color::new(1.0, 1.0, 1.0, 0.55));
    draw_line(x0, y0 + th, x1, y0 + th, 1.0, lighten(col, 0.3));
}

/// Icône d'un item centrée sur `c`, de largeur `size` (convoyeurs, interface, minerais au sol).
pub fn item_icon(item: Item, c: Vec2, size: f32) {
    let col = item.color();
    let outline = Color::new(0.0, 0.0, 0.0, 0.65);
    let r = size * 0.5;
    let boxed = |w: f32, h: f32, color: Color| {
        draw_rectangle(c.x - w / 2.0 - 1.0, c.y - h / 2.0 - 1.0, w + 2.0, h + 2.0, outline);
        draw_rectangle(c.x - w / 2.0, c.y - h / 2.0, w, h, color);
    };
    match item {
        Item::IronOre | Item::CopperOre | Item::Stone | Item::Coal => {
            chunk(c + vec2(r * 0.38, r * 0.30), r * 0.58, darken(col, 0.12), 3);
            chunk(c + vec2(-r * 0.08, -r * 0.05), r * 0.82, col, 0);
            match item {
                Item::IronOre => {
                    for (dx, dy) in [(-0.35_f32, -0.3_f32), (0.1, -0.05), (-0.1, 0.25)] {
                        draw_circle(c.x + dx * r, c.y + dy * r, r * 0.09, Color::new(0.82, 0.88, 0.98, 1.0));
                    }
                }
                Item::CopperOre => {
                    draw_circle(c.x - r * 0.3, c.y - r * 0.25, r * 0.13, Color::new(1.0, 0.62, 0.28, 1.0));
                    draw_circle(c.x + r * 0.15, c.y + r * 0.05, r * 0.10, Color::new(0.35, 0.72, 0.58, 1.0));
                    draw_circle(c.x - r * 0.1, c.y + r * 0.3, r * 0.08, Color::new(1.0, 0.62, 0.28, 1.0));
                }
                Item::Coal => {
                    draw_circle(c.x - r * 0.35, c.y - r * 0.38, r * 0.11, Color::new(0.75, 0.78, 0.9, 0.9));
                    draw_circle(c.x + r * 0.1, c.y - r * 0.1, r * 0.06, Color::new(0.75, 0.78, 0.9, 0.7));
                }
                _ => {
                    draw_line(c.x - r * 0.2, c.y - r * 0.4, c.x + r * 0.05, c.y + r * 0.1, 1.2, Color::new(0.2, 0.2, 0.2, 0.6));
                    draw_line(c.x + r * 0.05, c.y + r * 0.1, c.x - r * 0.1, c.y + r * 0.4, 1.2, Color::new(0.2, 0.2, 0.2, 0.6));
                }
            }
        }
        Item::Sand => {
            // petit tas de sable : grains empilés
            for (dx, dy, k) in [(-0.45_f32, 0.3_f32, 0.28_f32), (0.0, 0.32, 0.3), (0.45, 0.3, 0.26), (-0.2, 0.0, 0.26), (0.2, 0.02, 0.27), (0.0, -0.3, 0.25)] {
                draw_circle(c.x + dx * r, c.y + dy * r, r * k + 1.0, outline);
            }
            for (dx, dy, k) in [(-0.45_f32, 0.3_f32, 0.28_f32), (0.0, 0.32, 0.3), (0.45, 0.3, 0.26), (-0.2, 0.0, 0.26), (0.2, 0.02, 0.27), (0.0, -0.3, 0.25)] {
                draw_circle(c.x + dx * r, c.y + dy * r, r * k, col);
                draw_circle(c.x + dx * r - r * 0.07, c.y + dy * r - r * 0.08, r * k * 0.4, lighten(col, 0.18));
            }
        }
        Item::Oil => {
            // goutte : disque + pointe
            draw_triangle(vec2(c.x, c.y - r * 1.0), vec2(c.x - r * 0.62, c.y + r * 0.1), vec2(c.x + r * 0.62, c.y + r * 0.1), outline);
            draw_circle(c.x, c.y + r * 0.22, r * 0.72, outline);
            draw_triangle(vec2(c.x, c.y - r * 0.9), vec2(c.x - r * 0.55, c.y + r * 0.1), vec2(c.x + r * 0.55, c.y + r * 0.1), col);
            draw_circle(c.x, c.y + r * 0.22, r * 0.66, col);
            draw_circle(c.x - r * 0.25, c.y + r * 0.05, r * 0.2, Color::new(0.5, 0.4, 0.85, 0.75));
            draw_circle(c.x - r * 0.3, c.y - r * 0.02, r * 0.07, Color::new(1.0, 1.0, 1.0, 0.8));
        }
        Item::IronPlate | Item::CopperPlate | Item::Steel => ingot(c, size, col),
        Item::Brick => {
            boxed(size, size * 0.62, col);
            draw_rectangle(c.x - size / 2.0, c.y - size * 0.31, size, size * 0.12, lighten(col, 0.18));
            let mortar = lighten(col, 0.3);
            draw_line(c.x - size / 2.0, c.y + size * 0.0, c.x + size / 2.0, c.y + size * 0.0, 1.0, mortar);
            draw_line(c.x - size * 0.12, c.y - size * 0.19, c.x - size * 0.12, c.y, 1.0, mortar);
            draw_line(c.x + size * 0.18, c.y, c.x + size * 0.18, c.y + size * 0.31, 1.0, mortar);
        }
        Item::Glass => {
            boxed(size * 0.9, size * 0.72, Color::new(col.r, col.g, col.b, 0.9));
            draw_rectangle_lines(c.x - size * 0.45, c.y - size * 0.36, size * 0.9, size * 0.72, 1.5, lighten(col, 0.25));
            draw_line(c.x - size * 0.32, c.y + size * 0.22, c.x + size * 0.02, c.y - size * 0.26, 2.2, Color::new(1.0, 1.0, 1.0, 0.85));
            draw_line(c.x - size * 0.12, c.y + size * 0.26, c.x + size * 0.16, c.y - size * 0.08, 1.4, Color::new(1.0, 1.0, 1.0, 0.5));
        }
        Item::Silicon => {
            // cristal sombre à reflets bleutés
            chunk(c, r * 0.92, col, 2);
            draw_circle(c.x - r * 0.3, c.y - r * 0.25, r * 0.12, Color::new(0.7, 0.88, 1.0, 1.0));
            draw_circle(c.x + r * 0.2, c.y + r * 0.1, r * 0.08, Color::new(0.7, 0.88, 1.0, 1.0));
            draw_line(c.x - r * 0.4, c.y + r * 0.2, c.x + r * 0.1, c.y - r * 0.4, 1.2, Color::new(0.7, 0.88, 1.0, 0.7));
        }
        Item::Plastic => {
            for (dx, dy) in [(-0.3_f32, 0.12_f32), (0.28, 0.16), (0.0, -0.26), (-0.05, 0.3)] {
                draw_circle(c.x + dx * size, c.y + dy * size, r * 0.5 + 1.0, outline);
            }
            for (dx, dy) in [(-0.3_f32, 0.12_f32), (0.28, 0.16), (0.0, -0.26), (-0.05, 0.3)] {
                draw_circle(c.x + dx * size, c.y + dy * size, r * 0.5, col);
                draw_circle(c.x + dx * size - r * 0.12, c.y + dy * size - r * 0.14, r * 0.15, Color::new(1.0, 1.0, 1.0, 0.9));
            }
        }
        Item::Fuel => {
            // jerrycan
            boxed(size * 0.62, size * 0.8, col);
            draw_rectangle(c.x - size * 0.31, c.y - size * 0.4, size * 0.62, size * 0.12, lighten(col, 0.2));
            draw_rectangle(c.x - size * 0.1, c.y - size * 0.55, size * 0.22, size * 0.16, darken(col, 0.5));
            draw_rectangle_lines(c.x - size * 0.34, c.y - size * 0.52, size * 0.2, size * 0.18, 1.5, outline);
            draw_rectangle(c.x - size * 0.2, c.y - size * 0.02, size * 0.4, size * 0.22, Color::new(0.1, 0.1, 0.1, 0.55));
            draw_line(c.x - size * 0.12, c.y + size * 0.1, c.x + size * 0.12, c.y + size * 0.1, 1.5, Color::new(1.0, 0.9, 0.3, 0.9));
        }
        Item::Gear => {
            for k in 0..8 {
                let a = k as f32 / 8.0 * TAU;
                let p = c + vec2(a.cos(), a.sin()) * (r * 0.84);
                rot_rect(p, a, r * 0.42 + 2.0, r * 0.34 + 2.0, outline);
            }
            draw_circle(c.x, c.y, r * 0.78, outline);
            for k in 0..8 {
                let a = k as f32 / 8.0 * TAU;
                let p = c + vec2(a.cos(), a.sin()) * (r * 0.84);
                rot_rect(p, a, r * 0.42, r * 0.34, col);
            }
            draw_circle(c.x, c.y, r * 0.74, col);
            draw_circle(c.x + r * 0.08, c.y + r * 0.1, r * 0.6, darken(col, 0.18)); // ombre intérieure
            draw_circle(c.x - r * 0.04, c.y - r * 0.04, r * 0.58, lighten(col, 0.06));
            draw_circle(c.x, c.y, r * 0.24, Color::new(0.08, 0.07, 0.05, 1.0)); // trou central
            draw_circle(c.x - r * 0.35, c.y - r * 0.4, r * 0.1, Color::new(1.0, 1.0, 1.0, 0.6));
        }
        Item::Circuit => {
            boxed(size, size, col);
            let trace = Color::new(0.95, 0.82, 0.35, 1.0);
            let t = size * 0.05;
            draw_line(c.x - size * 0.4, c.y - size * 0.3, c.x - size * 0.1, c.y - size * 0.3, t, trace);
            draw_line(c.x - size * 0.1, c.y - size * 0.3, c.x - size * 0.1, c.y - size * 0.1, t, trace);
            draw_line(c.x + size * 0.4, c.y + size * 0.3, c.x + size * 0.12, c.y + size * 0.3, t, trace);
            draw_line(c.x + size * 0.12, c.y + size * 0.3, c.x + size * 0.12, c.y + size * 0.1, t, trace);
            draw_line(c.x - size * 0.4, c.y + size * 0.32, c.x - size * 0.12, c.y + size * 0.32, t, trace);
            draw_rectangle(c.x - size * 0.16, c.y - size * 0.14, size * 0.32, size * 0.28, Color::new(0.1, 0.12, 0.12, 1.0));
            draw_rectangle(c.x - size * 0.12, c.y - size * 0.1, size * 0.1, size * 0.08, Color::new(0.35, 0.4, 0.4, 1.0));
            for (dx, dy) in [(-0.4_f32, -0.3_f32), (0.4, 0.3), (-0.4, 0.32), (0.4, -0.35)] {
                draw_circle(c.x + dx * size, c.y + dy * size, size * 0.04, trace);
            }
        }
        Item::Battery => {
            boxed(size * 0.62, size * 0.88, darken(col, 0.1));
            draw_rectangle(c.x - size * 0.31, c.y - size * 0.44, size * 0.2, size * 0.88, lighten(col, 0.22)); // reflet latéral
            draw_rectangle(c.x - size * 0.12, c.y - size * 0.55, size * 0.24, size * 0.1, Color::new(0.88, 0.88, 0.92, 1.0));
            draw_rectangle(c.x - size * 0.31, c.y - size * 0.3, size * 0.62, size * 0.1, Color::new(0.1, 0.12, 0.14, 0.7));
            draw_line(c.x - size * 0.14, c.y + size * 0.1, c.x + size * 0.14, c.y + size * 0.1, 2.0, WHITE);
            draw_line(c.x, c.y - size * 0.04, c.x, c.y + size * 0.24, 2.0, WHITE);
        }
        Item::Processor => {
            let pin = Color::new(0.92, 0.82, 0.42, 1.0);
            for k in 0..5 {
                let o = (k as f32 - 2.0) * size * 0.15;
                draw_line(c.x + o, c.y - size * 0.5, c.x + o, c.y - size * 0.32, 1.6, pin);
                draw_line(c.x + o, c.y + size * 0.32, c.x + o, c.y + size * 0.5, 1.6, pin);
                draw_line(c.x - size * 0.5, c.y + o, c.x - size * 0.32, c.y + o, 1.6, pin);
                draw_line(c.x + size * 0.32, c.y + o, c.x + size * 0.5, c.y + o, 1.6, pin);
            }
            boxed(size * 0.66, size * 0.66, col);
            draw_rectangle(c.x - size * 0.22, c.y - size * 0.22, size * 0.44, size * 0.44, Color::new(0.55, 0.6, 0.92, 1.0));
            draw_rectangle(c.x - size * 0.22, c.y - size * 0.22, size * 0.44, size * 0.1, Color::new(0.75, 0.8, 1.0, 1.0));
            draw_circle(c.x - size * 0.26, c.y - size * 0.26, size * 0.03, WHITE);
        }
        Item::RocketPart => {
            boxed(size * 0.42, size * 0.7, col);
            draw_rectangle(c.x - size * 0.21, c.y - size * 0.1, size * 0.42, size * 0.1, Color::new(0.85, 0.2, 0.2, 1.0));
            draw_circle(c.x, c.y - size * 0.22, size * 0.07, Color::new(0.2, 0.5, 0.75, 1.0));
            draw_triangle(
                vec2(c.x, c.y - size * 0.64),
                vec2(c.x - size * 0.21, c.y - size * 0.35),
                vec2(c.x + size * 0.21, c.y - size * 0.35),
                Color::new(0.9, 0.3, 0.3, 1.0),
            );
            for s in [-1.0_f32, 1.0] {
                draw_triangle(
                    vec2(c.x + s * size * 0.21, c.y + size * 0.35),
                    vec2(c.x + s * size * 0.44, c.y + size * 0.52),
                    vec2(c.x + s * size * 0.21, c.y + size * 0.1),
                    darken(col, 0.3),
                );
            }
        }
        Item::RedPack | Item::BluePack | Item::PurplePack => {
            // fiole : panse ronde, goulot, bouchon, liquide et reflet
            let body = vec2(c.x, c.y + r * 0.22);
            draw_circle(body.x, body.y, r * 0.78 + 1.0, outline);
            draw_rectangle(c.x - r * 0.2 - 1.0, c.y - r * 0.85 - 1.0, r * 0.4 + 2.0, r * 0.8 + 2.0, outline);
            draw_circle(body.x, body.y, r * 0.78, Color::new(0.75, 0.88, 0.95, 0.35));
            draw_circle(body.x, body.y + r * 0.1, r * 0.66, darken(col, 0.2));
            draw_circle(body.x - r * 0.05, body.y + r * 0.05, r * 0.6, col);
            draw_rectangle(c.x - r * 0.18, c.y - r * 0.7, r * 0.36, r * 0.6, Color::new(0.75, 0.88, 0.95, 0.4));
            draw_rectangle(c.x - r * 0.24, c.y - r * 0.98, r * 0.48, r * 0.2, Color::new(0.55, 0.38, 0.22, 1.0));
            draw_circle(body.x - r * 0.3, body.y - r * 0.15, r * 0.14, Color::new(1.0, 1.0, 1.0, 0.8));
        }
    }
}
