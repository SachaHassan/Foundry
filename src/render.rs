//! Dessin du monde en isométrique, par passes pour respecter la profondeur :
//! 1. eau (en contrebas)  2. terre (prairies, falaises, sable)  3. ombres des bâtiments
//! 4. objets du fond vers l'avant (gisements, arbres, bâtiments, joueur)  5. fils, ambiance, nuit.

use crate::building::{draw_surface, BuildingKind};
use crate::direction::Dir;
use crate::gfx::{self, mix};
use crate::iso::{self, Tile};
use crate::item::Item;
use crate::viewport::Viewport;
use crate::world::{field, tile_noise, Ground, Material, Site, Terrain, World};
use macroquad::prelude::*;
use std::f32::consts::PI;

/// Profondeur dont l'eau est abaissée par rapport à la terre.
const WATER_DROP: f32 = 0.12;
/// Distance au point de départ en dessous de laquelle il n'y a pas d'arbres.
const CLEARING_RADIUS: f32 = 15.0;

/// `actor` : position du joueur et fonction qui le dessine. Il est dessiné à son rang de profondeur,
/// juste après la tuile qu'il occupe, pour passer correctement derrière ou devant les objets.
pub fn draw_world(world: &World, view: &Viewport, time: f32, darkness: f32, actor: Option<(Vec2, &dyn Fn())>) {
    let terrain = world.terrain();
    let (x0, y0, x1, y1) = view.visible_tiles();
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
                    if let Ground::Floor(material) = ground {
                        draw_ruin_floor(material, x, y, &tile);
                    }
                }
                // Sols et passerelles construits par le joueur
                if let Some(surface) = world.surface(x, y) {
                    draw_surface(surface, &tile, x, y);
                }
            }
        }
    }
    // 3. Ombres des bâtiments
    for y in y0..=y1 {
        for x in x0..=x1 {
            let solid = terrain.get(x, y).is_some_and(|g| g.is_solid());
            let casts = solid || world.building(x, y).is_some_and(|b| b.kind().casts_shadow());
            if casts {
                let tile = view.tile(x, y);
                if on_screen(&tile) {
                    tile.shadow();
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
                        // Les murs deviennent transparents quand le joueur est derrière.
                        let drawn = if building.kind() == BuildingKind::Wall {
                            tile.faded(wall_alpha(x, y, actor_tile))
                        } else {
                            tile
                        };
                        building.draw(&drawn, time);
                        let radius = building.light_radius();
                        if radius > 0.0 {
                            lights.push((tile, radius));
                        }
                    }
                    None => match terrain.get(x, y) {
                        Some(Ground::Ore(item)) => draw_deposit(item, terrain.amount(x, y), x, y, &tile, time),
                        Some(Ground::Grass) if world.surface(x, y).is_none() => draw_decor(x, y, &tile, time),
                        Some(Ground::Wall(material)) => draw_ruin_wall(material, x, y, &tile.faded(wall_alpha(x, y, actor_tile))),
                        Some(Ground::Container(site)) => draw_container(site, terrain.amount(x, y) > 0, x, y, &tile, time),
                        _ => {}
                    },
                }
            }
            if actor_tile == Some((x, y)) {
                if let Some((_, draw)) = actor {
                    draw();
                }
            }
        }
    }
    // Lampe frontale du joueur (utile la nuit)
    if let Some((_, tx, ty)) = actor.map(|(p, _)| (p, p.x.floor() as i32, p.y.floor() as i32)) {
        lights.push((view.tile(tx, ty), 3.2));
    }

    draw_wires(world, view, &on_screen);
    draw_ambience(time, darkness);
    draw_night(&lights, darkness);
}

// ------------------------------------------------------------------- Eau

fn draw_water(terrain: &Terrain, x: i32, y: i32, tile: &Tile, time: f32) {
    let mut t = *tile;
    t.origin.y += t.zh * WATER_DROP;
    let n = tile_noise(x, y, 0);

    // Profondeur : plus on est loin des berges, plus l'eau est sombre.
    let mut land = 0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) && matches!(terrain.get(x + dx, y + dy), Some(g) if g != Ground::Water) {
                land += 1;
            }
        }
    }
    let shallow = (land as f32 / 3.0).min(1.0);
    let shimmer = (time * 1.2 + x as f32 * 0.6 + y as f32 * 0.4).sin() * 0.03;
    let base = mix(Color::new(0.05, 0.19, 0.40, 1.0), Color::new(0.14, 0.46, 0.62, 1.0), shallow);
    t.ground(Color::new(base.r + 0.02 * n, base.g + shimmer + 0.03 * n, base.b + shimmer, 1.0));

    // Vaguelettes qui glissent (deux couches à vitesses différentes)
    for k in 0..3u32 {
        let phase = (time * (0.25 + 0.1 * k as f32) + n * 5.0 + k as f32 * 0.33).fract();
        let v = 0.1 + 0.8 * phase;
        let u0 = 0.05 + 0.5 * tile_noise(x, y, 20 + k);
        t.line((u0, v, 0.0), (u0 + 0.28, v, 0.0), 1.3, Color::new(1.0, 1.0, 1.0, 0.16 * (PI * phase).sin()));
    }
    // Éclats de lumière
    let glint = (time * 0.9 + n * 13.0).fract();
    if glint < 0.12 {
        let (u, v) = (0.2 + 0.6 * tile_noise(x, y, 31), 0.2 + 0.6 * tile_noise(x, y, 32));
        t.line((u, v, 0.0), (u + 0.12, v, 0.0), 2.0, Color::new(1.0, 1.0, 1.0, 0.75 * (PI * glint / 0.12).sin()));
    }
    // Nénuphars près des berges
    if shallow > 0.0 && tile_noise(x, y, 310) > 0.965 {
        t.disc(0.5, 0.5, 0.0, 0.15, Color::new(0.16, 0.48, 0.24, 1.0));
        t.disc(0.46, 0.5, 0.002, 0.15, Color::new(0.10, 0.34, 0.18, 0.7));
        t.disc(0.55, 0.45, 0.01, 0.05, Color::new(0.97, 0.65, 0.78, 1.0));
        t.disc(0.55, 0.45, 0.012, 0.02, Color::new(1.0, 0.9, 0.4, 1.0));
    }

    // Écume le long des berges
    for dir in Dir::ALL {
        let (dx, dy) = dir.delta();
        let land_side = matches!(terrain.get(x + dx, y + dy), Some(g) if g != Ground::Water);
        if land_side {
            let (a, b) = edge(dir);
            t.line((a.0, a.1, 0.0), (b.0, b.1, 0.0), 2.2, Color::new(0.88, 0.96, 1.0, 0.5));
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

// ------------------------------------------------------------------ Terre

fn draw_land(terrain: &Terrain, x: i32, y: i32, tile: &Tile) {
    let n = tile_noise(x, y, 0);
    // Grandes prairies (clair/foncé) et plaques de terre sèche, en bruit continu.
    let meadow = field(x as f32 / 9.0, y as f32 / 9.0, 601);
    let patch = field(x as f32 / 4.0, y as f32 / 4.0, 602);
    let dry = ((patch - 0.64) * 4.0).clamp(0.0, 1.0);
    let grass = mix(Color::new(0.13, 0.36, 0.17, 1.0), Color::new(0.31, 0.47, 0.17, 1.0), meadow);
    let soil = Color::new(0.44, 0.37, 0.22, 1.0);
    let base = mix(grass, soil, dry * 0.75);
    let jitter = (n - 0.5) * 0.05 + if (x + y) % 2 == 0 { 0.0 } else { -0.012 };
    tile.ground(Color::new((base.r + jitter).max(0.0), (base.g + jitter).max(0.0), (base.b + jitter * 0.5).max(0.0), 1.0));

    if tile.hw >= 12.0 && terrain.get(x, y) == Some(Ground::Grass) {
        draw_details(x, y, tile, dry);
    }

    for dir in Dir::ALL {
        let (dx, dy) = dir.delta();
        if terrain.get(x + dx, y + dy) != Some(Ground::Water) {
            continue;
        }
        // Falaise sur les côtés visibles (avant-gauche et avant-droit), avec strates
        let dirt = Color::new(0.42, 0.31, 0.21, 1.0);
        match dir {
            Dir::Down => {
                tile.face_v(1.0, 0.0, 1.0, -0.15, 0.0, gfx::darken(dirt, 0.15));
                for z in [-0.05_f32, -0.10] {
                    tile.line((0.0, 1.0, z), (1.0, 1.0, z), 1.0, Color::new(0.0, 0.0, 0.0, 0.22));
                }
            }
            Dir::Right => {
                tile.face_u(1.0, 0.0, 1.0, -0.15, 0.0, gfx::darken(dirt, 0.4));
                for z in [-0.05_f32, -0.10] {
                    tile.line((1.0, 0.0, z), (1.0, 1.0, z), 1.0, Color::new(0.0, 0.0, 0.0, 0.25));
                }
            }
            _ => {}
        }
        // Bande de sable humide le long de la berge
        let w = 0.17;
        let sand = Color::new(0.78, 0.72, 0.50, 1.0);
        match dir {
            Dir::Up => tile.quad(0.0, 0.0, 1.0, w, 0.0, sand),
            Dir::Down => tile.quad(0.0, 1.0 - w, 1.0, 1.0, 0.0, sand),
            Dir::Left => tile.quad(0.0, 0.0, w, 1.0, 0.0, sand),
            Dir::Right => tile.quad(1.0 - w, 0.0, 1.0, 1.0, 0.0, sand),
        }
        let (a, b) = edge(dir);
        let inward = |p: (f32, f32)| match dir {
            Dir::Up => (p.0, p.1 + w),
            Dir::Down => (p.0, p.1 - w),
            Dir::Left => (p.0 + w, p.1),
            Dir::Right => (p.0 - w, p.1),
        };
        let (ia, ib) = (inward(a), inward(b));
        tile.line((ia.0, ia.1, 0.0), (ib.0, ib.1, 0.0), 1.0, Color::new(0.55, 0.50, 0.32, 0.6));
    }
}

/// Brins d'herbe (secs sur la terre dure), fleurs en massifs, cailloux.
fn draw_details(x: i32, y: i32, tile: &Tile, dry: f32) {
    let blade_dark = Color::new(0.09, 0.26, 0.11, 0.75);
    let blade_light = Color::new(0.35, 0.58, 0.22, 0.85);
    let straw = Color::new(0.55, 0.48, 0.25, 0.85);
    for k in 0..5u32 {
        let u = 0.1 + 0.8 * tile_noise(x, y, 60 + k);
        let v = 0.1 + 0.8 * tile_noise(x, y, 70 + k);
        let h = 0.05 + 0.05 * tile_noise(x, y, 80 + k);
        let col = if tile_noise(x, y, 85 + k) > 0.5 { blade_dark } else { blade_light };
        let col = mix(col, straw, dry);
        tile.line((u, v, 0.0), (u - 0.025, v, h * 1.7), 1.5, col);
        tile.line((u, v, 0.0), (u + 0.03, v, h * 2.0), 1.5, col);
        tile.line((u, v, 0.0), (u, v + 0.025, h * 1.4), 1.5, col);
    }

    const PETALS: [Color; 4] = [
        Color::new(0.97, 0.85, 0.25, 1.0),
        Color::new(0.93, 0.50, 0.66, 1.0),
        Color::new(0.96, 0.96, 0.92, 1.0),
        Color::new(0.68, 0.55, 0.92, 1.0),
    ];
    let zone = field(x as f32 / 3.0, y as f32 / 3.0, 603) > 0.68;
    let roll = tile_noise(x, y, 90);
    let chance = if zone { 0.28 } else { 0.03 };
    if roll < chance {
        let count: u32 = if zone { 3 } else { 1 };
        for k in 0..count {
            let u = 0.15 + 0.7 * tile_noise(x, y, 91 + k);
            let v = 0.15 + 0.7 * tile_noise(x, y, 95 + k);
            let petal = PETALS[(tile_noise(x, y, 99 + k) * 4.0) as usize % 4];
            tile.line((u, v, 0.0), (u, v, 0.12), 1.5, Color::new(0.10, 0.32, 0.12, 1.0));
            tile.disc(u, v, 0.125, 0.042, petal);
            tile.disc(u, v, 0.132, 0.018, Color::new(1.0, 0.85, 0.2, 1.0));
        }
    } else if roll > 0.96 {
        let (u, v) = (0.2 + 0.6 * tile_noise(x, y, 94), 0.2 + 0.6 * tile_noise(x, y, 98));
        tile.block(u - 0.05, v - 0.04, u + 0.05, v + 0.04, 0.0, 0.05, Color::new(0.55, 0.55, 0.52, 1.0));
    }
}

// ------------------------------------------------------- Décor (végétation)

/// Taille d'un arbre sur cette tuile, s'il y en a un : forêts en bruit continu,
/// jamais près du point de départ (l'origine du monde). Les arbres disparaissent sous les bâtiments.
fn tree_size(x: i32, y: i32) -> Option<f32> {
    let d = ((x as f32 + 0.5).powi(2) + (y as f32 + 0.5).powi(2)).sqrt(); // distance au point de départ
    if d < CLEARING_RADIUS {
        return None;
    }
    let forest = field(x as f32 / 8.0, y as f32 / 8.0, 501);
    let density = if forest > 0.62 {
        0.55
    } else if forest > 0.55 {
        0.18
    } else {
        0.02
    };
    (tile_noise(x, y, 300) < density).then(|| 0.8 + 0.5 * tile_noise(x, y, 301))
}

fn draw_decor(x: i32, y: i32, tile: &Tile, time: f32) {
    if let Some(size) = tree_size(x, y) {
        draw_tree(x, y, tile, time, size);
        return;
    }
    let roll = tile_noise(x, y, 97);
    if roll > 0.97 {
        draw_bush(x, y, tile);
    } else if roll < 0.012 {
        let (u, v) = (0.3 + 0.4 * tile_noise(x, y, 320), 0.3 + 0.4 * tile_noise(x, y, 321));
        let rock = Color::new(0.52, 0.52, 0.50, 1.0);
        tile.quad(u - 0.1, v - 0.1, u + 0.22, v + 0.22, 0.0, Color::new(0.0, 0.0, 0.0, 0.2));
        tile.block(u - 0.12, v - 0.10, u + 0.12, v + 0.10, 0.0, 0.14, rock);
        tile.block(u - 0.07, v - 0.07, u + 0.08, v + 0.06, 0.14, 0.22, gfx::lighten(rock, 0.05));
    }
}

fn draw_tree(x: i32, y: i32, t: &Tile, time: f32, size: f32) {
    let u = 0.3 + 0.4 * tile_noise(x, y, 303);
    let v = 0.3 + 0.4 * tile_noise(x, y, 304);
    let ground = t.pt(u, v, 0.0);
    iso::ellipse(
        vec2(ground.x + t.hw * 0.12, ground.y + t.hh * 0.12),
        t.hw * 0.40 * size,
        t.hh * 0.40 * size,
        Color::new(0.0, 0.0, 0.0, 0.24),
    );
    let sway = (time * 1.3 + x as f32 * 0.7 + y as f32 * 0.4).sin() * t.hw * 0.025;
    t.block(u - 0.045, v - 0.045, u + 0.045, v + 0.045, 0.0, 0.36 * size, Color::new(0.40, 0.27, 0.16, 1.0));

    if tile_noise(x, y, 302) > 0.5 {
        // Sapin : trois étages de plus en plus étroits
        let dark = Color::new(0.07, 0.27, 0.14, 1.0);
        let light = Color::new(0.14, 0.42, 0.22, 1.0);
        for k in 0..3 {
            let kf = k as f32;
            let z_base = (0.26 + 0.24 * kf) * size;
            let z_top = z_base + (0.52 - 0.08 * kf) * size;
            let w = t.hw * (0.46 - 0.09 * kf) * size;
            let base = t.pt(u, v, z_base) + vec2(sway * 0.3 * kf, 0.0);
            let top = t.pt(u, v, z_top) + vec2(sway * (0.5 + 0.3 * kf), 0.0);
            draw_triangle(top, vec2(base.x - w, base.y), vec2(base.x, base.y + w * 0.40), dark);
            draw_triangle(top, vec2(base.x, base.y + w * 0.40), vec2(base.x + w, base.y), light);
        }
    } else {
        // Feuillu : amas de boules du plus sombre (bas) au plus clair (haut)
        let c = t.pt(u, v, 0.66 * size) + vec2(sway, 0.0);
        let r = t.hw * 0.40 * size;
        draw_circle(c.x + r * 0.1, c.y + r * 0.15, r, Color::new(0.10, 0.30, 0.12, 1.0));
        draw_circle(c.x - r * 0.35, c.y - r * 0.1, r * 0.75, Color::new(0.16, 0.42, 0.17, 1.0));
        draw_circle(c.x + r * 0.35, c.y - r * 0.2, r * 0.7, Color::new(0.18, 0.46, 0.18, 1.0));
        draw_circle(c.x - r * 0.05, c.y - r * 0.45, r * 0.6, Color::new(0.28, 0.56, 0.24, 1.0));
        draw_circle(c.x - r * 0.25, c.y - r * 0.6, r * 0.22, Color::new(0.50, 0.72, 0.35, 0.9));
    }
}

fn draw_bush(x: i32, y: i32, t: &Tile) {
    let u = 0.3 + 0.4 * tile_noise(x, y, 330);
    let v = 0.3 + 0.4 * tile_noise(x, y, 331);
    let c = t.pt(u, v, 0.09);
    let r = t.hw * 0.17;
    iso::ellipse(vec2(c.x + r * 0.3, c.y + r * 0.7), r * 1.3, r * 0.6, Color::new(0.0, 0.0, 0.0, 0.2));
    draw_circle(c.x, c.y, r, Color::new(0.10, 0.30, 0.13, 1.0));
    draw_circle(c.x - r * 0.6, c.y + r * 0.1, r * 0.75, Color::new(0.15, 0.40, 0.17, 1.0));
    draw_circle(c.x + r * 0.55, c.y + r * 0.05, r * 0.7, Color::new(0.17, 0.43, 0.18, 1.0));
    draw_circle(c.x - r * 0.1, c.y - r * 0.4, r * 0.55, Color::new(0.27, 0.54, 0.24, 1.0));
    if tile_noise(x, y, 332) > 0.5 {
        for (dx, dy) in [(-0.4_f32, -0.2_f32), (0.3, -0.1), (0.0, 0.3)] {
            draw_circle(c.x + dx * r, c.y + dy * r, r * 0.12, Color::new(0.85, 0.15, 0.2, 1.0));
        }
    }
}

// ----------------------------------------------------------- Gisements

fn draw_deposit(item: Item, amount: u32, x: i32, y: i32, t: &Tile, time: f32) {
    // Tache au sol qui ancre le gisement dans le terrain
    let stain = match item {
        Item::IronOre => Color::new(0.10, 0.12, 0.16, 0.30),
        Item::CopperOre => Color::new(0.15, 0.28, 0.22, 0.28),
        Item::Stone => Color::new(0.30, 0.28, 0.25, 0.28),
        Item::Coal => Color::new(0.03, 0.03, 0.04, 0.40),
        Item::Sand => Color::new(0.85, 0.76, 0.50, 0.55),
        _ => Color::new(0.02, 0.02, 0.04, 0.45),
    };
    t.disc(0.5, 0.5, 0.0, 0.46, stain);
    match item {
        Item::Sand => draw_sand(amount, x, y, t),
        Item::Oil => draw_oil(x, y, t, time),
        _ => draw_rocks(item, amount, x, y, t),
    }
}

/// Rochers anguleux (deux blocs superposés), veines propres à chaque minerai.
/// Un gros rocher central, plus des petits autour tant qu'il reste du minerai.
fn draw_rocks(item: Item, amount: u32, x: i32, y: i32, t: &Tile) {
    let (base, vein, vein2) = match item {
        Item::IronOre => (Color::new(0.34, 0.38, 0.46, 1.0), Color::new(0.62, 0.70, 0.85, 1.0), Color::new(0.55, 0.30, 0.20, 1.0)),
        Item::CopperOre => (Color::new(0.42, 0.33, 0.28, 1.0), Color::new(0.95, 0.55, 0.25, 1.0), Color::new(0.30, 0.65, 0.55, 1.0)),
        Item::Coal => (Color::new(0.11, 0.11, 0.13, 1.0), Color::new(0.45, 0.47, 0.58, 1.0), Color::new(0.30, 0.30, 0.36, 1.0)),
        _ => (Color::new(0.58, 0.56, 0.52, 1.0), Color::new(0.75, 0.73, 0.68, 1.0), Color::new(0.35, 0.34, 0.32, 1.0)),
    };
    let rocks = ((amount / 70) + 1).min(5);
    for k in 0..rocks {
        let main = k == 0;
        let (u, v) = if main {
            (0.5 + 0.1 * (tile_noise(x, y, 9) - 0.5), 0.5 + 0.1 * (tile_noise(x, y, 8) - 0.5))
        } else {
            (0.2 + 0.6 * tile_noise(x, y, 10 + 2 * k), 0.2 + 0.6 * tile_noise(x, y, 11 + 2 * k))
        };
        let s = if main { 0.15 + 0.04 * tile_noise(x, y, 41) } else { 0.07 + 0.05 * tile_noise(x, y, 40 + k) };
        let h = if main { 0.22 + 0.10 * tile_noise(x, y, 51) } else { 0.09 + 0.10 * tile_noise(x, y, 50 + k) };
        let top = h * 1.55;

        t.quad(u - s * 0.8, v - s * 0.8, u + s * 1.7, v + s * 1.7, 0.0, Color::new(0.0, 0.0, 0.0, 0.22));
        t.block(u - s, v - s, u + s, v + s, 0.0, h, base);
        t.block(u - s * 0.6, v - s * 0.7, u + s * 0.55, v + s * 0.5, h, top, gfx::lighten(base, 0.03));
        // Veines sur le dessus, éclat sur la face avant
        t.quad(u - s * 0.3, v - s * 0.4, u, v - s * 0.1, top + 0.003, vein);
        if item != Item::Coal {
            t.quad(u + s * 0.05, v, u + s * 0.3, v + s * 0.2, top + 0.003, vein2);
        } else {
            let p = t.pt(u - s * 0.2, v - s * 0.2, top + 0.01);
            draw_circle(p.x, p.y, t.hw * 0.035, Color::new(0.8, 0.85, 1.0, 0.85));
        }
        t.face_v(v + s, u - s * 0.5, u - s * 0.1, h * 0.3, h * 0.55, gfx::lighten(base, 0.18));
    }
}

/// Dunes : monticules empilés avec des rides de vent.
fn draw_sand(amount: u32, x: i32, y: i32, t: &Tile) {
    let sand = Color::new(0.90, 0.82, 0.55, 1.0);
    let mounds = ((amount / 90) + 1).min(4);
    for k in 0..mounds {
        let u = 0.25 + 0.5 * tile_noise(x, y, 10 + 2 * k);
        let v = 0.25 + 0.5 * tile_noise(x, y, 11 + 2 * k);
        let r = 0.16 + 0.08 * tile_noise(x, y, 40 + k);
        t.disc(u + 0.03, v + 0.03, 0.0, r * 1.05, Color::new(0.0, 0.0, 0.0, 0.18));
        t.disc(u, v, 0.0, r, gfx::darken(sand, 0.12));
        t.disc(u - 0.02, v - 0.02, 0.05, r * 0.78, sand);
        t.disc(u - 0.04, v - 0.04, 0.09, r * 0.42, gfx::lighten(sand, 0.1));
        t.line((u - r * 0.6, v + r * 0.15, 0.052), (u + r * 0.3, v + r * 0.15, 0.052), 1.0, gfx::darken(sand, 0.22));
        t.line((u - r * 0.4, v + r * 0.4, 0.03), (u + r * 0.5, v + r * 0.4, 0.03), 1.0, gfx::darken(sand, 0.22));
    }
}

/// Flaque de pétrole : reflets irisés qui dérivent, bulles qui remontent.
fn draw_oil(x: i32, y: i32, t: &Tile, time: f32) {
    let black = Color::new(0.05, 0.04, 0.07, 1.0);
    t.disc(0.5, 0.5, 0.012, 0.40, black);
    t.disc(0.35, 0.62, 0.012, 0.22, black);
    t.disc(0.66, 0.40, 0.012, 0.20, black);
    for k in 0..3 {
        let ph = time * 0.5 + k as f32 * 2.1 + tile_noise(x, y, 5) * 6.0;
        let (u, v) = (0.5 + 0.18 * ph.cos(), 0.5 + 0.14 * ph.sin());
        let col = Color::new(0.4 + 0.3 * ph.sin(), 0.35 + 0.3 * (ph + 2.0).sin(), 0.7 + 0.25 * (ph + 4.0).sin(), 0.55);
        t.disc(u, v, 0.02, 0.07, col);
    }
    for k in 0..2u32 {
        let ph = (time * 0.4 + tile_noise(x, y, 20 + k) * 3.0 + k as f32 * 0.5).fract();
        let p = t.pt(0.35 + 0.3 * tile_noise(x, y, 22 + k), 0.4 + 0.2 * tile_noise(x, y, 24 + k), 0.03 + ph * 0.25);
        draw_circle(p.x, p.y, t.hw * 0.04 * (1.0 - ph * 0.5), Color::new(0.6, 0.5, 0.8, 0.7 * (1.0 - ph)));
    }
}

// ------------------------------------------------------ Fils et ambiance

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

/// Ombres de nuages qui dérivent (de jour) et vignettage léger des bords de l'écran.
fn draw_ambience(time: f32, darkness: f32) {
    let (sw, sh) = (screen_width(), screen_height());
    let day = 1.0 - darkness;
    if day > 0.05 {
        let span = sw + 900.0;
        for k in 0..5 {
            let kf = k as f32;
            let x = ((time * 9.0 + kf * 430.0) % span) - 450.0;
            let y = (kf * 211.0 + 90.0) % sh;
            iso::ellipse(vec2(x, y), 240.0 + kf * 28.0, 95.0 + kf * 12.0, Color::new(0.0, 0.0, 0.05, 0.055 * day));
        }
    }
    for i in 0..12 {
        let alpha = 0.06 * (1.0 - i as f32 / 12.0);
        let (c, d) = (Color::new(0.0, 0.0, 0.0, alpha), i as f32 * 9.0);
        draw_rectangle(0.0, d, sw, 9.0, c);
        draw_rectangle(0.0, sh - d - 9.0, sw, 9.0, c);
        draw_rectangle(d, 0.0, 9.0, sh, c);
        draw_rectangle(sw - d - 9.0, 0.0, 9.0, sh, c);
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
            iso::ellipse(
                c,
                radius * tile.hw * 1.41 * f,
                radius * tile.hh * 1.41 * f,
                Color::new(1.0, 0.85, 0.5, 0.07 * darkness),
            );
        }
    }
}

// ------------------------------------------------------ Ruines et structures

/// Opacité d'un mur : les murs situés devant le joueur (qui le masqueraient à l'écran)
/// deviennent presque transparents, que le joueur soit dans la structure ou juste derrière.
fn wall_alpha(x: i32, y: i32, actor: Option<(i32, i32)>) -> f32 {
    let Some((px, py)) = actor else {
        return 1.0;
    };
    let (dx, dy) = (x - px, y - py);
    if (0..=2).contains(&dx) && (0..=2).contains(&dy) && (dx, dy) != (0, 0) {
        0.28
    } else {
        1.0
    }
}

/// (couleur du mur, couleur d'accent) selon le matériau.
fn material_colors(m: Material) -> (Color, Color) {
    match m {
        Material::Concrete => (Color::new(0.56, 0.55, 0.52, 1.0), Color::new(0.32, 0.31, 0.29, 1.0)),
        Material::Metal => (Color::new(0.50, 0.42, 0.36, 1.0), Color::new(0.62, 0.32, 0.18, 1.0)),
        Material::Wood => (Color::new(0.50, 0.36, 0.22, 1.0), Color::new(0.30, 0.20, 0.12, 1.0)),
        Material::Brick => (Color::new(0.62, 0.34, 0.27, 1.0), Color::new(0.80, 0.74, 0.62, 1.0)),
    }
}

/// Sol de ruine : dalle craquelée, parfois couverte de mousse ou tachée.
fn draw_ruin_floor(m: Material, x: i32, y: i32, t: &Tile) {
    let (base, _) = material_colors(m);
    let floor = mix(base, Color::new(0.33, 0.33, 0.34, 1.0), 0.45);
    let n = (tile_noise(x, y, 410) - 0.5) * 0.06;
    t.ground(Color::new(floor.r + n, floor.g + n, floor.b + n, 1.0));
    let joint = Color::new(0.0, 0.0, 0.0, 0.28);
    match m {
        Material::Wood => {
            for k in 1..4 {
                let f = k as f32 * 0.25;
                t.line((f, 0.0, 0.0), (f, 1.0, 0.0), 1.2, joint);
            }
        }
        Material::Metal => {
            t.line((0.0, 0.5, 0.0), (1.0, 0.5, 0.0), 1.2, joint);
            t.line((0.5, 0.0, 0.0), (0.5, 1.0, 0.0), 1.2, joint);
            for (u, v) in [(0.1_f32, 0.1_f32), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9)] {
                t.disc(u, v, 0.0, 0.025, Color::new(0.8, 0.8, 0.8, 0.3));
            }
        }
        _ => {
            t.line((0.0, 1.0, 0.0), (1.0, 1.0, 0.0), 1.2, joint);
            t.line((1.0, 0.0, 0.0), (1.0, 1.0, 0.0), 1.2, joint);
        }
    }
    if tile_noise(x, y, 411) > 0.6 {
        let crack = Color::new(0.0, 0.0, 0.0, 0.45);
        t.line((0.2, 0.3, 0.0), (0.5, 0.55, 0.0), 1.3, crack);
        t.line((0.5, 0.55, 0.0), (0.45, 0.85, 0.0), 1.3, crack);
    }
    if tile_noise(x, y, 412) > 0.55 {
        t.disc(0.3 + 0.4 * tile_noise(x, y, 413), 0.3 + 0.4 * tile_noise(x, y, 414), 0.0, 0.14, Color::new(0.2, 0.42, 0.18, 0.45));
    }
    if tile_noise(x, y, 415) > 0.82 {
        t.disc(0.25 + 0.5 * tile_noise(x, y, 416), 0.25 + 0.5 * tile_noise(x, y, 417), 0.0, 0.10, Color::new(0.08, 0.06, 0.04, 0.4));
    }
}

/// Mur de ruine : plus ou moins effondré, avec fenêtres, mousse et gravats.
fn draw_ruin_wall(m: Material, x: i32, y: i32, t: &Tile) {
    let (wall, accent) = material_colors(m);
    let var = (tile_noise(x, y, 400) - 0.5) * 0.08;
    let base = Color::new(wall.r + var, wall.g + var, wall.b + var, 1.0);
    let wear = tile_noise(x, y, 401);
    let h = if wear > 0.86 {
        0.40 + 0.30 * tile_noise(x, y, 402)
    } else if wear > 0.62 {
        0.72
    } else {
        0.95
    };
    t.block(0.0, 0.0, 1.0, 1.0, 0.0, h, base);

    // Détails de matériau sur les deux faces visibles
    let dark = Color::new(0.0, 0.0, 0.0, 0.28);
    match m {
        Material::Brick => {
            let mortar = Color::new(accent.r, accent.g, accent.b, 0.55);
            for z in [0.12_f32, 0.26, 0.40, 0.54, 0.68, 0.82] {
                if z < h {
                    t.line((0.0, 1.0, z), (1.0, 1.0, z), 1.0, mortar);
                    t.line((1.0, 0.0, z), (1.0, 1.0, z), 1.0, mortar);
                }
            }
        }
        Material::Wood => {
            for k in 1..4 {
                let f = k as f32 * 0.25;
                t.line((f, 1.0, 0.0), (f, 1.0, h), 1.0, dark);
                t.line((1.0, f, 0.0), (1.0, f, h), 1.0, dark);
            }
        }
        Material::Metal => {
            for k in 1..8 {
                let f = k as f32 * 0.125;
                t.line((f, 1.0, 0.0), (f, 1.0, h), 1.0, dark);
                t.line((1.0, f, 0.0), (1.0, f, h), 1.0, dark);
            }
            // coulures de rouille
            t.line((0.3, 1.0, h), (0.3, 1.0, h * 0.45), 2.0, Color::new(accent.r, accent.g, accent.b, 0.6));
            t.line((1.0, 0.65, h), (1.0, 0.65, h * 0.3), 2.0, Color::new(accent.r, accent.g, accent.b, 0.6));
        }
        Material::Concrete => {
            t.line((0.0, 1.0, 0.33), (1.0, 1.0, 0.33), 1.0, dark);
            t.line((1.0, 0.0, 0.33), (1.0, 1.0, 0.33), 1.0, dark);
            t.line((0.5, 1.0, 0.1), (0.62, 1.0, h * 0.7), 1.2, Color::new(0.0, 0.0, 0.0, 0.4));
        }
    }
    // Fenêtres sombres
    if h > 0.8 {
        if tile_noise(x, y, 403) > 0.7 {
            t.face_v(1.0, 0.28, 0.72, h * 0.38, h * 0.78, Color::new(0.05, 0.06, 0.08, 0.9));
        }
        if tile_noise(x, y, 404) > 0.7 {
            t.face_u(1.0, 0.28, 0.72, h * 0.38, h * 0.78, Color::new(0.04, 0.05, 0.07, 0.9));
        }
    }
    // Mousse au pied et gravats au sommet des murs effondrés
    if tile_noise(x, y, 405) > 0.5 {
        t.face_v(1.0, 0.1, 0.6, 0.0, 0.12, Color::new(0.2, 0.4, 0.17, 0.7));
    }
    if h < 0.95 {
        t.block(0.15, 0.2, 0.4, 0.55, h, h + 0.10, gfx::darken(base, 0.10));
        t.block(0.60, 0.5, 0.85, 0.8, h, h + 0.06, gfx::darken(base, 0.20));
    }
}

/// Caisse, épave ou armoire à fouiller. Pleine : étincelle qui attire l'œil ; vide : ouverte et ternie.
fn draw_container(site: Site, full: bool, x: i32, y: i32, t: &Tile, time: f32) {
    let dim = if full { 1.0 } else { 0.62 };
    let c = |r: f32, g: f32, b: f32| Color::new(r * dim, g * dim, b * dim, 1.0);
    match site {
        Site::Factory => {
            t.block(0.2, 0.2, 0.8, 0.8, 0.0, 0.40, c(0.46, 0.40, 0.24));
            t.face_v(0.8, 0.2, 0.8, 0.12, 0.18, c(0.15, 0.13, 0.10));
            t.face_u(0.8, 0.2, 0.8, 0.12, 0.18, c(0.12, 0.10, 0.08));
            if full {
                t.block(0.18, 0.18, 0.82, 0.82, 0.40, 0.46, c(0.52, 0.45, 0.28));
            } else {
                t.quad(0.26, 0.26, 0.74, 0.74, 0.401, Color::new(0.04, 0.04, 0.05, 1.0));
            }
        }
        Site::Car => {
            let rust = c(0.55, 0.28, 0.20);
            for (u, v) in [(0.22_f32, 0.22_f32), (0.78, 0.22), (0.22, 0.78), (0.78, 0.78)] {
                t.block(u - 0.07, v - 0.07, u + 0.07, v + 0.07, 0.0, 0.12, Color::new(0.07, 0.07, 0.08, 1.0));
            }
            t.block(0.10, 0.25, 0.90, 0.75, 0.08, 0.26, rust);
            t.block(0.28, 0.30, 0.70, 0.70, 0.26, 0.44, gfx::darken(rust, 0.10));
            t.face_v(0.70, 0.32, 0.66, 0.29, 0.41, Color::new(0.14, 0.20, 0.25, 0.9));
            if !full {
                t.quad(0.12, 0.28, 0.40, 0.72, 0.261, Color::new(0.04, 0.04, 0.05, 1.0)); // capot ouvert
            }
        }
        Site::Laboratory => {
            t.block(0.22, 0.22, 0.78, 0.78, 0.0, 0.72, c(0.80, 0.83, 0.86));
            t.face_v(0.78, 0.28, 0.72, 0.1, 0.62, c(0.60, 0.64, 0.70));
            t.line((0.5, 0.78, 0.1), (0.5, 0.78, 0.62), 1.2, Color::new(0.0, 0.0, 0.0, 0.4));
            let lamp = if !full {
                Color::new(0.8, 0.2, 0.2, 1.0)
            } else if (time * 2.0).sin() > 0.0 {
                Color::new(0.3, 1.0, 0.5, 1.0)
            } else {
                Color::new(0.1, 0.4, 0.2, 1.0)
            };
            t.disc(0.7, 0.7, 0.73, 0.035, lamp);
        }
        Site::Hut => {
            t.block(0.2, 0.25, 0.8, 0.75, 0.0, 0.28, c(0.50, 0.34, 0.20));
            t.block(0.18, 0.23, 0.82, 0.77, 0.28, 0.38, c(0.58, 0.40, 0.24));
            let band = c(0.18, 0.15, 0.13);
            t.face_v(0.77, 0.28, 0.34, 0.0, 0.38, band);
            t.face_v(0.77, 0.66, 0.72, 0.0, 0.38, band);
            t.face_v(0.77, 0.46, 0.54, 0.22, 0.34, c(0.9, 0.75, 0.25));
        }
        Site::Station => {
            t.block(0.30, 0.30, 0.70, 0.70, 0.0, 0.55, c(0.78, 0.18, 0.15));
            t.block(0.28, 0.28, 0.72, 0.72, 0.55, 0.62, c(0.90, 0.90, 0.90));
            t.face_v(0.70, 0.36, 0.64, 0.30, 0.50, Color::new(0.10, 0.12, 0.15, 1.0));
            t.line((0.7, 0.5, 0.45), (0.85, 0.62, 0.12), 2.0, Color::new(0.05, 0.05, 0.05, 1.0));
        }
    }
    if full {
        let tw = (time * 3.0 + x as f32 * 1.7 + y as f32 * 0.9).sin() * 0.5 + 0.5;
        let p = t.pt(0.5, 0.5, 0.95);
        let r = t.hw * 0.07 * (0.6 + 0.8 * tw);
        let col = Color::new(1.0, 0.95, 0.6, 0.5 + 0.5 * tw);
        draw_circle(p.x, p.y, r * 0.5, col);
        draw_line(p.x - r, p.y, p.x + r, p.y, 1.5, col);
        draw_line(p.x, p.y - r, p.x, p.y + r, 1.5, col);
    }
}
