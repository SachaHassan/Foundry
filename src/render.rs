//! Dessin du monde en isométrique, par passes pour respecter la profondeur :
//! 1. eau (légèrement en contrebas)  2. terre (falaises, sable, herbe)
//! 3. ombres  4. objets (rochers, bâtiments, joueur) du fond vers l'avant.

use crate::direction::Dir;
use crate::gfx;
use crate::iso::Tile;
use crate::item::Item;
use crate::viewport::Viewport;
use crate::world::{tile_noise, Ground, Terrain, World};
use macroquad::prelude::*;
use std::f32::consts::PI;

/// Profondeur dont l'eau est abaissée par rapport à la terre.
const WATER_DROP: f32 = 0.12;

/// `actor` : position du joueur et fonction qui le dessine. Il est dessiné à son rang de profondeur,
/// juste après la tuile qu'il occupe, pour passer correctement derrière ou devant les bâtiments.
pub fn draw_world(world: &World, view: &Viewport, time: f32, darkness: f32, actor: Option<(Vec2, &dyn Fn())>) {
    let terrain = world.terrain();
    let (x0, y0, x1, y1) = view.visible_tiles(terrain.width() as i32, terrain.height() as i32);
    let on_screen = |t: &Tile| {
        t.origin.x > -t.hw * 2.0
            && t.origin.x < screen_width() + t.hw * 2.0
            && t.origin.y > -t.hh * 4.0
            && t.origin.y < screen_height() + t.hh * 3.0
    };

    // 1. Eau
    for y in y0..=y1 {
        for x in x0..=x1 {
            let tile = view.tile(x, y);
            if on_screen(&tile) && terrain.get(x, y) == Some(Ground::Water) {
                draw_water(terrain, x, y, &tile, time);
            }
        }
    }
    // 2. Terre
    for y in y0..=y1 {
        for x in x0..=x1 {
            let tile = view.tile(x, y);
            if !on_screen(&tile) {
                continue;
            }
            if let Some(ground) = terrain.get(x, y) {
                if ground != Ground::Water {
                    draw_land(terrain, x, y, &tile);
                }
            }
        }
    }
    // 3. Ombres des bâtiments
    for y in y0..=y1 {
        for x in x0..=x1 {
            if let Some(building) = world.building(x, y) {
                if building.kind().casts_shadow() {
                    let tile = view.tile(x, y);
                    if on_screen(&tile) {
                        tile.shadow();
                    }
                }
            }
        }
    }
    // 4. Objets, du fond vers l'avant
    let actor_tile = actor.map(|(p, _)| (p.x.floor() as i32, p.y.floor() as i32));
    let mut lights: Vec<(Tile, f32)> = Vec::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            let tile = view.tile(x, y);
            if on_screen(&tile) {
                match world.building(x, y) {
                    Some(building) => {
                        building.draw(&tile, time);
                        let radius = building.light_radius();
                        if radius > 0.0 {
                            lights.push((tile, radius));
                        }
                    }
                    None => {
                        if let Some(Ground::Ore(item)) = terrain.get(x, y) {
                            draw_ore(item, terrain.amount(x, y), x, y, &tile);
                        }
                    }
                }
            }
            if actor_tile == Some((x, y)) {
                if let Some((_, draw)) = actor {
                    draw();
                }
            }
        }
    }
    draw_wires(world, view, &on_screen);
    draw_night(&lights, darkness);
}

/// Fils entre poteaux, et entre poteaux et machines, avec un léger affaissement.
fn draw_wires(world: &World, view: &Viewport, on_screen: &dyn Fn(&Tile) -> bool) {
    let color = Color::new(0.07, 0.07, 0.09, 0.85);
    for link in world.power_links() {
        let (ta, tb) = (view.tile(link.a.0, link.a.1), view.tile(link.b.0, link.b.1));
        if !on_screen(&ta) && !on_screen(&tb) {
            continue;
        }
        let zb = if link.pole_to_pole { 0.92 } else { 0.45 };
        let (p, q) = (ta.pt(0.5, 0.5, 0.92), tb.pt(0.5, 0.5, zb));
        let mid = (p + q) * 0.5 + vec2(0.0, p.distance(q) * 0.06);
        draw_line(p.x, p.y, mid.x, mid.y, 1.5, color);
        draw_line(mid.x, mid.y, q.x, q.y, 1.5, color);
    }
}

/// Voile sombre la nuit, puis halos chauds autour des sources de lumière.
fn draw_night(lights: &[(Tile, f32)], darkness: f32) {
    if darkness < 0.02 {
        return;
    }
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.02, 0.04, 0.14, darkness * 0.62));
    for (tile, radius) in lights {
        let c = tile.pt(0.5, 0.5, 0.0);
        for k in 0..5 {
            let f = 1.0 - k as f32 * 0.18;
            crate::iso::ellipse(
                c,
                radius * tile.hw * 1.41 * f,
                radius * tile.hh * 1.41 * f,
                Color::new(1.0, 0.85, 0.5, 0.07 * darkness),
            );
        }
    }
}

fn draw_water(terrain: &Terrain, x: i32, y: i32, tile: &Tile, time: f32) {
    let mut t = *tile;
    t.origin.y += t.zh * WATER_DROP;
    let n = tile_noise(x, y, 0);
    let shimmer = (time * 1.2 + x as f32 * 0.6 + y as f32 * 0.4).sin() * 0.03;
    t.ground(Color::new(0.09 + 0.02 * n, 0.27 + shimmer + 0.03 * n, 0.50 + shimmer, 1.0));

    // Reflets qui glissent
    for k in 0..2u32 {
        let phase = (time * 0.3 + n * 5.0 + k as f32 * 0.5).fract();
        let v = 0.15 + 0.7 * phase;
        let u0 = 0.1 + 0.5 * tile_noise(x, y, 20 + k);
        t.line((u0, v, 0.0), (u0 + 0.3, v, 0.0), 1.5, Color::new(1.0, 1.0, 1.0, 0.18 * (PI * phase).sin()));
    }

    // Écume le long des berges
    for dir in Dir::ALL {
        let (dx, dy) = dir.delta();
        let land = matches!(terrain.get(x + dx, y + dy), Some(g) if g != Ground::Water);
        if land {
            let (a, b) = edge(dir);
            t.line((a.0, a.1, 0.0), (b.0, b.1, 0.0), 2.0, Color::new(0.85, 0.95, 1.0, 0.45));
        }
    }
}

/// Extrémités (u, v) de l'arête d'une tuile du côté `dir`.
fn edge(dir: Dir) -> ((f32, f32), (f32, f32)) {
    match dir {
        Dir::Up => ((0.0, 0.0), (1.0, 0.0)),
        Dir::Right => ((1.0, 0.0), (1.0, 1.0)),
        Dir::Down => ((0.0, 1.0), (1.0, 1.0)),
        Dir::Left => ((0.0, 0.0), (0.0, 1.0)),
    }
}

fn draw_land(terrain: &Terrain, x: i32, y: i32, tile: &Tile) {
    let n = tile_noise(x, y, 0);
    let checker = if (x + y) % 2 == 0 { 0.0 } else { 0.016 };
    tile.ground(Color::new(0.20 + 0.04 * n - checker, 0.40 + 0.06 * n - checker, 0.20 + 0.03 * n - checker, 1.0));

    if tile.hw >= 14.0 && terrain.get(x, y) == Some(Ground::Grass) {
        draw_details(x, y, tile);
    }

    for dir in Dir::ALL {
        let (dx, dy) = dir.delta();
        if terrain.get(x + dx, y + dy) != Some(Ground::Water) {
            continue;
        }
        // Falaise sur les côtés visibles (avant-gauche et avant-droit)
        let dirt = Color::new(0.42, 0.31, 0.21, 1.0);
        match dir {
            Dir::Down => tile.face_v(1.0, 0.0, 1.0, -0.15, 0.0, gfx::darken(dirt, 0.15)),
            Dir::Right => tile.face_u(1.0, 0.0, 1.0, -0.15, 0.0, gfx::darken(dirt, 0.4)),
            _ => {}
        }
        // Bande de sable le long de la berge
        let t = 0.17;
        let sand = Color::new(0.78, 0.72, 0.50, 1.0);
        match dir {
            Dir::Up => tile.quad(0.0, 0.0, 1.0, t, 0.0, sand),
            Dir::Down => tile.quad(0.0, 1.0 - t, 1.0, 1.0, 0.0, sand),
            Dir::Left => tile.quad(0.0, 0.0, t, 1.0, 0.0, sand),
            Dir::Right => tile.quad(1.0 - t, 0.0, 1.0, 1.0, 0.0, sand),
        }
        let (a, b) = edge(dir);
        let inward = |p: (f32, f32)| match dir {
            Dir::Up => (p.0, p.1 + t),
            Dir::Down => (p.0, p.1 - t),
            Dir::Left => (p.0 + t, p.1),
            Dir::Right => (p.0 - t, p.1),
        };
        let (ia, ib) = (inward(a), inward(b));
        tile.line((ia.0, ia.1, 0.0), (ib.0, ib.1, 0.0), 1.0, Color::new(0.55, 0.50, 0.32, 0.6));
    }
}

/// Brins d'herbe, fleurs et cailloux répartis de façon déterministe.
fn draw_details(x: i32, y: i32, tile: &Tile) {
    let blade = Color::new(0.11, 0.27, 0.12, 0.7);
    for k in 0..3u32 {
        let u = 0.12 + 0.76 * tile_noise(x, y, 60 + k);
        let v = 0.12 + 0.76 * tile_noise(x, y, 70 + k);
        let s = 0.05 + 0.03 * tile_noise(x, y, 80 + k);
        tile.line((u, v, 0.0), (u - 0.02, v, s * 1.8), 1.5, blade);
        tile.line((u, v, 0.0), (u + 0.03, v, s * 2.1), 1.5, blade);
        tile.line((u, v, 0.0), (u, v + 0.03, s * 1.6), 1.5, blade);
    }
    let roll = tile_noise(x, y, 90);
    if roll > 0.93 {
        let (u, v) = (0.2 + 0.6 * tile_noise(x, y, 91), 0.2 + 0.6 * tile_noise(x, y, 92));
        let petal = if tile_noise(x, y, 93) > 0.5 {
            Color::new(0.95, 0.85, 0.3, 1.0)
        } else {
            Color::new(0.92, 0.5, 0.65, 1.0)
        };
        tile.line((u, v, 0.0), (u, v, 0.13), 1.5, Color::new(0.1, 0.3, 0.1, 1.0));
        tile.disc(u, v, 0.14, 0.045, petal);
    } else if roll < 0.07 {
        let (u, v) = (0.2 + 0.6 * tile_noise(x, y, 94), 0.2 + 0.6 * tile_noise(x, y, 95));
        tile.block(u - 0.05, v - 0.04, u + 0.05, v + 0.04, 0.0, 0.05, Color::new(0.55, 0.55, 0.52, 1.0));
    }
}

/// Amas de rochers dont le nombre diminue à mesure que le gisement se vide.
fn draw_ore(item: Item, amount: u32, x: i32, y: i32, tile: &Tile) {
    let col = item.color();
    let rocks = ((amount / 70) + 1).min(5);
    for k in 0..rocks {
        let u = 0.22 + 0.56 * tile_noise(x, y, 10 + 2 * k);
        let v = 0.22 + 0.56 * tile_noise(x, y, 11 + 2 * k);
        let s = 0.09 + 0.07 * tile_noise(x, y, 40 + k);
        let h = 0.10 + 0.14 * tile_noise(x, y, 50 + k);
        tile.quad(u - s, v - s, u + s * 1.5, v + s * 1.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.2));
        tile.block(u - s, v - s, u + s, v + s, 0.0, h, col);
        // Éclat sur la face supérieure
        tile.quad(u - s * 0.4, v - s * 0.4, u + s * 0.1, v + s * 0.1, h + 0.003, gfx::lighten(col, 0.3));
    }
}
