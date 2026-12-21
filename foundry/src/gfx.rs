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
    match item {
        Item::IronOre | Item::CopperOre | Item::Stone | Item::Coal => {
            draw_circle(c.x, c.y, r + 1.0, outline);
            draw_circle(c.x, c.y, r, darken(col, 0.25));
            draw_circle(c.x - r * 0.2, c.y - r * 0.25, r * 0.62, col);
            draw_circle(c.x - r * 0.35, c.y - r * 0.4, r * 0.2, lighten(col, 0.3));
        }
        Item::IronPlate | Item::CopperPlate | Item::Steel => {
            let (w, h) = (size, size * 0.7);
            draw_rectangle(c.x - w / 2.0 - 1.0, c.y - h / 2.0 - 1.0, w + 2.0, h + 2.0, outline);
            draw_rectangle(c.x - w / 2.0, c.y - h / 2.0, w, h, col);
            draw_rectangle(c.x - w / 2.0, c.y - h / 2.0, w, h * 0.3, lighten(col, 0.25));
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
            let s = size;
            draw_rectangle(c.x - s / 2.0 - 1.0, c.y - s / 2.0 - 1.0, s + 2.0, s + 2.0, outline);
            draw_rectangle(c.x - s / 2.0, c.y - s / 2.0, s, s, col);
            let gold = Color::new(0.95, 0.80, 0.30, 1.0);
            draw_line(c.x - s * 0.35, c.y - s * 0.20, c.x + s * 0.35, c.y - s * 0.20, s * 0.07, gold);
            draw_line(c.x - s * 0.35, c.y + s * 0.28, c.x + s * 0.35, c.y + s * 0.28, s * 0.07, gold);
            draw_rectangle(c.x - s * 0.15, c.y - s * 0.12, s * 0.3, s * 0.24, darken(col, 0.6));
        }
        Item::RedPack | Item::BluePack => {
            draw_circle(c.x, c.y, r + 1.0, outline);
            draw_circle(c.x, c.y, r, darken(col, 0.35));
            draw_circle(c.x, c.y, r * 0.75, col);
            draw_circle(c.x - r * 0.3, c.y - r * 0.3, r * 0.25, Color::new(1.0, 1.0, 1.0, 0.7));
        }
    }
}
