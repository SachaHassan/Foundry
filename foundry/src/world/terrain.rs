//! Génération procédurale du terrain (bruit de valeur déterministe) et gisements finis.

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
    /// Quantité restante par tuile (significatif seulement pour les gisements).
    amounts: Vec<u32>,
}

impl Terrain {
    pub fn generate(width: usize, height: usize, seed: u32) -> Self {
        let spawn = vec2(width as f32 / 2.0, height as f32 / 2.0);
        // Un gisement de chaque type est garanti près du point de départ.
        let start_patches = [
            (spawn + vec2(-9.0, -3.0), Item::IronOre),
            (spawn + vec2(9.0, 4.0), Item::CopperOre),
            (spawn + vec2(-3.0, 9.0), Item::Stone),
            (spawn + vec2(4.0, -10.0), Item::Coal),
            // Sable et pétrole sont plus loin : il faut explorer.
            (spawn + vec2(13.0, -11.0), Item::Sand),
            (spawn + vec2(-19.0, 13.0), Item::Oil),
        ];

        let mut cells = Vec::with_capacity(width * height);
        let mut amounts = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let (ground, boosted) = classify(p, spawn, &start_patches, seed);
                let amount = if ground.ore().is_some() {
                    250 + (tile_noise(x as i32, y as i32, 77) * 350.0) as u32 + if boosted { 500 } else { 0 }
                } else {
                    0
                };
                cells.push(ground);
                amounts.push(amount);
            }
        }
        Self { width, height, cells, amounts }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            None
        } else {
            Some(y as usize * self.width + x as usize)
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Ground> {
        self.index(x, y).map(|i| self.cells[i])
    }

    pub fn amount(&self, x: i32, y: i32) -> u32 {
        self.index(x, y).map_or(0, |i| self.amounts[i])
    }

    /// Tuiles dont la quantité diffère d'un terrain neuf (pour la sauvegarde).
    pub fn changes_vs(&self, fresh: &Terrain) -> Vec<(i32, i32, u32)> {
        let mut out = Vec::new();
        for (idx, &amount) in self.amounts.iter().enumerate() {
            if amount != fresh.amounts[idx] {
                out.push(((idx % self.width) as i32, (idx / self.width) as i32, amount));
            }
        }
        out
    }

    pub fn set_amount(&mut self, x: i32, y: i32, amount: u32) {
        if let Some(idx) = self.index(x, y) {
            self.amounts[idx] = amount;
            if amount == 0 && matches!(self.cells[idx], Ground::Ore(_)) {
                self.cells[idx] = Ground::Grass;
            }
        }
    }

    /// Prélève une unité sur le gisement. La tuile redevient de l'herbe une fois vide.
    pub fn extract(&mut self, x: i32, y: i32) -> Option<Item> {
        let idx = self.index(x, y)?;
        let Ground::Ore(item) = self.cells[idx] else {
            return None;
        };
        self.amounts[idx] = self.amounts[idx].saturating_sub(1);
        if self.amounts[idx] == 0 {
            self.cells[idx] = Ground::Grass;
        }
        Some(item)
    }
}

fn classify(p: Vec2, spawn: Vec2, start_patches: &[(Vec2, Item)], seed: u32) -> (Ground, bool) {
    let near_spawn = p.distance(spawn) < 16.0;
    if !near_spawn && value_noise(p.x / 14.0, p.y / 14.0, seed) > 0.68 {
        return (Ground::Water, false);
    }
    for (i, &(center, item)) in start_patches.iter().enumerate() {
        if in_patch(p, center, 4.5, seed + 1 + i as u32) {
            return (Ground::Ore(item), true);
        }
    }
    const RANDOM_ORES: [(Item, f32); 6] = [
        (Item::IronOre, 0.80),
        (Item::CopperOre, 0.80),
        (Item::Stone, 0.81),
        (Item::Coal, 0.82),
        (Item::Sand, 0.82),
        (Item::Oil, 0.86),
    ];
    for (k, &(item, threshold)) in RANDOM_ORES.iter().enumerate() {
        if value_noise(p.x / 6.0, p.y / 6.0, seed + 10 + k as u32) > threshold {
            return (Ground::Ore(item), false);
        }
    }
    (Ground::Grass, false)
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

/// Bruit continu [0, 1] : grandes zones (prairies, forêts, plaques de terre sèche).
pub fn field(x: f32, y: f32, seed: u32) -> f32 {
    value_noise(x, y, seed)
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
