//! Génération procédurale du terrain (bruit de valeur déterministe).

use crate::item::Item;
use macroquad::math::{vec2, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Grass,
    Water,
    Ore(Item),
}

impl Ground {
    pub fn ore(self) -> Option<Item> {
        match self {
            Ground::Ore(item) => Some(item),
            _ => None,
        }
    }
}

pub struct Terrain {
    width: usize,
    height: usize,
    cells: Vec<Ground>,
}

impl Terrain {
    pub fn generate(width: usize, height: usize, seed: u32) -> Self {
        let spawn = vec2(width as f32 / 2.0, height as f32 / 2.0);
        // Deux gisements garantis près du point de départ.
        let iron_patch = spawn + vec2(-9.0, -3.0);
        let copper_patch = spawn + vec2(9.0, 4.0);

        let mut cells = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                cells.push(classify(p, spawn, iron_patch, copper_patch, seed));
            }
        }
        Self { width, height, cells }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Ground> {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return None;
        }
        Some(self.cells[y as usize * self.width + x as usize])
    }
}

fn classify(p: Vec2, spawn: Vec2, iron: Vec2, copper: Vec2, seed: u32) -> Ground {
    let near_spawn = p.distance(spawn) < 16.0;
    if !near_spawn && value_noise(p.x / 14.0, p.y / 14.0, seed) > 0.68 {
        return Ground::Water;
    }
    if in_patch(p, iron, 4.5, seed + 1) {
        return Ground::Ore(Item::IronOre);
    }
    if in_patch(p, copper, 4.5, seed + 2) {
        return Ground::Ore(Item::CopperOre);
    }
    if value_noise(p.x / 6.0, p.y / 6.0, seed + 3) > 0.80 {
        return Ground::Ore(Item::IronOre);
    }
    if value_noise(p.x / 6.0, p.y / 6.0, seed + 4) > 0.80 {
        return Ground::Ore(Item::CopperOre);
    }
    Ground::Grass
}

fn in_patch(p: Vec2, center: Vec2, radius: f32, seed: u32) -> bool {
    p.distance(center) < radius * (0.75 + 0.5 * value_noise(p.x * 0.6, p.y * 0.6, seed))
}

/// Hash entier -> [0, 1]. Public : sert aussi aux variations visuelles par tuile.
pub fn tile_noise(x: i32, y: i32, salt: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ salt.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0xFFFF) as f32 / 65_535.0
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (sx, sy) = (smooth(x - x0), smooth(y - y0));
    let (xi, yi) = (x0 as i32, y0 as i32);
    let a = tile_noise(xi, yi, seed);
    let b = tile_noise(xi + 1, yi, seed);
    let c = tile_noise(xi, yi + 1, seed);
    let d = tile_noise(xi + 1, yi + 1, seed);
    lerp(lerp(a, b, sx), lerp(c, d, sx), sy)
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
