//! Utilitaires de dessin 2D à plat (interface, icônes d'items).

use crate::building::Building;
use crate::iso::Tile;
use crate::item::Item;
use macroquad::prelude::*;
use std::f32::consts::PI;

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

/// Dessine un bâtiment en miniature isométrique dans une zone d'interface.
pub fn draw_preview(building: &dyn Building, area: Rect, time: f32) {
    let tile = Tile::preview(area);
    building.draw(&tile, time);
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
        Item::IronOre | Item::CopperOre | Item::Stone | Item::Coal | Item::Sand => {
            draw_circle(c.x, c.y, r + 1.0, outline);
            draw_circle(c.x, c.y, r, darken(col, 0.25));
            draw_circle(c.x - r * 0.2, c.y - r * 0.25, r * 0.62, col);
            draw_circle(c.x - r * 0.35, c.y - r * 0.4, r * 0.2, lighten(col, 0.3));
        }
        Item::Oil => {
            draw_circle(c.x, c.y, r + 1.0, Color::new(0.0, 0.0, 0.0, 0.8));
            draw_circle(c.x, c.y, r, col);
            draw_circle(c.x - r * 0.3, c.y - r * 0.35, r * 0.28, Color::new(0.45, 0.35, 0.75, 0.7)); // reflet irisé
        }
        Item::IronPlate | Item::CopperPlate | Item::Steel => {
            boxed(size, size * 0.7, col);
            draw_rectangle(c.x - size / 2.0, c.y - size * 0.35, size, size * 0.7 * 0.3, lighten(col, 0.25));
        }
        Item::Brick => {
            boxed(size, size * 0.6, col);
            let mortar = lighten(col, 0.25);
            draw_line(c.x - size / 2.0, c.y, c.x + size / 2.0, c.y, 1.0, mortar);
            draw_line(c.x - size * 0.1, c.y - size * 0.3, c.x - size * 0.1, c.y, 1.0, mortar);
            draw_line(c.x + size * 0.15, c.y, c.x + size * 0.15, c.y + size * 0.3, 1.0, mortar);
        }
        Item::Glass => {
            boxed(size * 0.9, size * 0.7, Color::new(col.r, col.g, col.b, 0.85));
            draw_line(c.x - size * 0.3, c.y + size * 0.2, c.x + size * 0.05, c.y - size * 0.25, 2.0, Color::new(1.0, 1.0, 1.0, 0.8));
        }
        Item::Silicon => {
            boxed(size * 0.9, size * 0.7, col);
            draw_circle(c.x - r * 0.3, c.y - r * 0.2, r * 0.12, Color::new(0.7, 0.85, 1.0, 1.0));
            draw_circle(c.x + r * 0.25, c.y + r * 0.15, r * 0.09, Color::new(0.7, 0.85, 1.0, 1.0));
        }
        Item::Plastic => {
            for (dx, dy) in [(-0.3_f32, 0.1_f32), (0.25, 0.15), (0.0, -0.25)] {
                draw_circle(c.x + dx * size, c.y + dy * size, r * 0.5 + 1.0, outline);
                draw_circle(c.x + dx * size, c.y + dy * size, r * 0.5, col);
            }
        }
        Item::Fuel => {
            boxed(size * 0.6, size * 0.85, col);
            draw_rectangle(c.x - size * 0.12, c.y - size * 0.5, size * 0.24, size * 0.14, darken(col, 0.5));
            draw_rectangle(c.x - size * 0.22, c.y - size * 0.05, size * 0.44, size * 0.2, Color::new(0.1, 0.1, 0.1, 0.5));
        }
        Item::Gear => {
            draw_circle(c.x, c.y, r + 1.0, outline);
            for k in 0..6 {
                let a = k as f32 * PI / 3.0;
                draw_circle(c.x + a.cos() * r * 0.8, c.y + a.sin() * r * 0.8, r * 0.3, col);
            }
            draw_circle(c.x, c.y, r * 0.75, col);
            draw_circle(c.x, c.y, r * 0.28, darken(col, 0.6));
        }
        Item::Circuit => {
            boxed(size, size, col);
            let gold = Color::new(0.95, 0.80, 0.30, 1.0);
            draw_line(c.x - size * 0.35, c.y - size * 0.20, c.x + size * 0.35, c.y - size * 0.20, size * 0.07, gold);
            draw_line(c.x - size * 0.35, c.y + size * 0.28, c.x + size * 0.35, c.y + size * 0.28, size * 0.07, gold);
            draw_rectangle(c.x - size * 0.15, c.y - size * 0.12, size * 0.3, size * 0.24, darken(col, 0.6));
        }
        Item::Battery => {
            boxed(size * 0.62, size * 0.9, col);
            draw_rectangle(c.x - size * 0.12, c.y - size * 0.55, size * 0.24, size * 0.1, Color::new(0.85, 0.85, 0.9, 1.0));
            draw_line(c.x - size * 0.14, c.y, c.x + size * 0.14, c.y, 2.0, WHITE);
            draw_line(c.x, c.y - size * 0.14, c.x, c.y + size * 0.14, 2.0, WHITE);
        }
        Item::Processor => {
            boxed(size * 0.7, size * 0.7, col);
            let pin = Color::new(0.9, 0.8, 0.4, 1.0);
            for k in 0..4 {
                let o = (k as f32 - 1.5) * size * 0.16;
                draw_line(c.x + o, c.y - size * 0.5, c.x + o, c.y - size * 0.35, 1.5, pin);
                draw_line(c.x + o, c.y + size * 0.35, c.x + o, c.y + size * 0.5, 1.5, pin);
            }
            draw_rectangle(c.x - size * 0.18, c.y - size * 0.18, size * 0.36, size * 0.36, Color::new(0.6, 0.65, 0.95, 1.0));
        }
        Item::RocketPart => {
            boxed(size * 0.42, size * 0.7, col);
            draw_triangle(
                vec2(c.x, c.y - size * 0.62),
                vec2(c.x - size * 0.21, c.y - size * 0.35),
                vec2(c.x + size * 0.21, c.y - size * 0.35),
                Color::new(0.9, 0.3, 0.3, 1.0),
            );
            draw_triangle(
                vec2(c.x - size * 0.21, c.y + size * 0.35),
                vec2(c.x - size * 0.42, c.y + size * 0.5),
                vec2(c.x - size * 0.21, c.y + size * 0.1),
                darken(col, 0.3),
            );
            draw_triangle(
                vec2(c.x + size * 0.21, c.y + size * 0.35),
                vec2(c.x + size * 0.42, c.y + size * 0.5),
                vec2(c.x + size * 0.21, c.y + size * 0.1),
                darken(col, 0.3),
            );
        }
        Item::RedPack | Item::BluePack | Item::PurplePack => {
            draw_circle(c.x, c.y, r + 1.0, outline);
            draw_circle(c.x, c.y, r, darken(col, 0.35));
            draw_circle(c.x, c.y, r * 0.75, col);
            draw_circle(c.x - r * 0.3, c.y - r * 0.3, r * 0.25, Color::new(1.0, 1.0, 1.0, 0.7));
        }
    }
}
