//! Dessin du monde : terrain, ombres, puis bâtiments (uniquement les tuiles visibles).

use crate::direction::Dir;
use crate::gfx;
use crate::item::Item;
use crate::viewport::Viewport;
use crate::world::{tile_noise, Ground, Terrain, World};
use macroquad::prelude::*;
use std::f32::consts::PI;

pub fn draw_world(world: &World, view: &Viewport, time: f32) {
    let terrain = world.terrain();
    let (x0, y0, x1, y1) = view.visible_tiles(terrain.width() as i32, terrain.height() as i32);

    for y in y0..=y1 {
        for x in x0..=x1 {
            if let Some(ground) = terrain.get(x, y) {
                draw_ground(terrain, ground, x, y, view, time);
            }
        }
    }
    // Les ombres d'abord, pour qu'elles ne recouvrent pas les bâtiments voisins.
    for y in y0..=y1 {
        for x in x0..=x1 {
            if let Some(building) = world.building(x, y) {
                if building.kind().casts_shadow() {
                    gfx::shadow(view.tile_rect(x, y));
                }
            }
        }
    }
    for y in y0..=y1 {
        for x in x0..=x1 {
            if let Some(building) = world.building(x, y) {
                building.draw(view.tile_rect(x, y), time);
            }
        }
    }
}

fn draw_ground(terrain: &Terrain, ground: Ground, x: i32, y: i32, view: &Viewport, time: f32) {
    let rect = view.tile_rect(x, y);
    let n = tile_noise(x, y, 0);
    // Légèrement plus grand pour éviter les coutures entre tuiles.
    let (w, h) = (rect.w + 1.0, rect.h + 1.0);

    match ground {
        Ground::Water => {
            let shimmer = (time * 1.5 + x as f32 * 0.7 + y as f32 * 0.4).sin() * 0.03;
            draw_rectangle(rect.x, rect.y, w, h, Color::new(0.10, 0.28 + shimmer, 0.52 + shimmer, 1.0));
            // Petites vaguelettes claires qui glissent
            for k in 0..2u32 {
                let phase = (time * 0.35 + n * 6.0 + k as f32 * 0.5).fract();
                let wx = rect.x + rect.w * (0.1 + 0.5 * tile_noise(x, y, 20 + k));
                let wy = rect.y + rect.h * phase;
                draw_line(wx, wy, wx + rect.w * 0.28, wy, 1.5, Color::new(1.0, 1.0, 1.0, 0.16 * (PI * phase).sin()));
            }
        }
        Ground::Grass | Ground::Ore(_) => {
            draw_rectangle(rect.x, rect.y, w, h, Color::new(0.17 + 0.04 * n, 0.35 + 0.06 * n, 0.19 + 0.03 * n, 1.0));
            if view.zoom() >= 26.0 {
                draw_tufts(x, y, rect);
            }
            draw_shore(terrain, x, y, rect);
            if let Ground::Ore(item) = ground {
                draw_ore(item, terrain.amount(x, y), x, y, rect);
            }
        }
    }

    if view.zoom() >= 30.0 {
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, Color::new(0.0, 0.0, 0.0, 0.05));
    }
}

fn draw_tufts(x: i32, y: i32, rect: Rect) {
    let dark = Color::new(0.10, 0.25, 0.12, 0.55);
    for k in 0..2u32 {
        let px = rect.x + rect.w * (0.15 + 0.7 * tile_noise(x, y, 60 + k));
        let py = rect.y + rect.h * (0.25 + 0.6 * tile_noise(x, y, 70 + k));
        let s = rect.w * 0.08;
        draw_line(px, py, px - s * 0.6, py - s * 1.6, 1.5, dark);
        draw_line(px, py, px + s * 0.6, py - s * 1.8, 1.5, dark);
    }
}

/// Bande de sable le long des côtes.
fn draw_shore(terrain: &Terrain, x: i32, y: i32, rect: Rect) {
    let t = rect.w * 0.14;
    let sand = Color::new(0.76, 0.70, 0.48, 1.0);
    for dir in Dir::ALL {
        let (dx, dy) = dir.delta();
        if terrain.get(x + dx, y + dy) != Some(Ground::Water) {
            continue;
        }
        let strip = match dir {
            Dir::Up => Rect::new(rect.x, rect.y, rect.w, t),
            Dir::Down => Rect::new(rect.x, rect.y + rect.h - t, rect.w, t),
            Dir::Left => Rect::new(rect.x, rect.y, t, rect.h),
            Dir::Right => Rect::new(rect.x + rect.w - t, rect.y, t, rect.h),
        };
        gfx::fill(strip, sand);
    }
}

/// Des rochers dont le nombre diminue à mesure que le gisement se vide.
fn draw_ore(item: Item, amount: u32, x: i32, y: i32, rect: Rect) {
    let rocks = ((amount / 70) + 1).min(5);
    for k in 0..rocks {
        let px = rect.x + rect.w * (0.2 + 0.6 * tile_noise(x, y, 10 + 2 * k));
        let py = rect.y + rect.h * (0.2 + 0.6 * tile_noise(x, y, 11 + 2 * k));
        let size = rect.w * (0.26 + 0.12 * tile_noise(x, y, 40 + k));
        gfx::item_icon(item, vec2(px, py), size);
    }
}
