//! Dessin du monde : terrain puis bâtiments (uniquement les tuiles visibles).

use crate::viewport::Viewport;
use crate::world::{tile_noise, Ground, World};
use macroquad::prelude::*;

pub fn draw_world(world: &World, view: &Viewport, time: f32) {
    let terrain = world.terrain();
    let (x0, y0, x1, y1) = view.visible_tiles(terrain.width() as i32, terrain.height() as i32);

    for y in y0..=y1 {
        for x in x0..=x1 {
            if let Some(ground) = terrain.get(x, y) {
                draw_ground(ground, x, y, view, time);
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

fn draw_ground(ground: Ground, x: i32, y: i32, view: &Viewport, time: f32) {
    let rect = view.tile_rect(x, y);
    let n = tile_noise(x, y, 0);
    // Légèrement plus grand pour éviter les coutures entre tuiles.
    let (w, h) = (rect.w + 1.0, rect.h + 1.0);

    match ground {
        Ground::Water => {
            let shimmer = (time * 1.5 + x as f32 * 0.7 + y as f32 * 0.4).sin() * 0.03;
            draw_rectangle(rect.x, rect.y, w, h, Color::new(0.10, 0.28 + shimmer, 0.52 + shimmer, 1.0));
        }
        Ground::Grass | Ground::Ore(_) => {
            draw_rectangle(rect.x, rect.y, w, h, Color::new(0.17 + 0.04 * n, 0.35 + 0.06 * n, 0.19 + 0.03 * n, 1.0));
            if let Ground::Ore(item) = ground {
                draw_ore_dots(item.color(), x, y, rect);
            }
        }
    }

    if view.zoom() >= 28.0 {
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, Color::new(0.0, 0.0, 0.0, 0.06));
    }
}

fn draw_ore_dots(color: Color, x: i32, y: i32, rect: Rect) {
    for k in 0..5u32 {
        let px = rect.x + rect.w * (0.12 + 0.76 * tile_noise(x, y, 10 + 2 * k));
        let py = rect.y + rect.h * (0.12 + 0.76 * tile_noise(x, y, 11 + 2 * k));
        let size = rect.w * (0.10 + 0.09 * tile_noise(x, y, 40 + k));
        draw_rectangle(px - 1.0, py - 1.0, size + 2.0, size + 2.0, Color::new(0.0, 0.0, 0.0, 0.35));
        draw_rectangle(px, py, size, size, color);
    }
}
