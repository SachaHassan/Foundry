//! Terrain infini, généré par morceaux (chunks de 16x16) autour du joueur.
//!
//! La génération est entièrement déterministe (graine + coordonnées) : un morceau libéré puis recréé
//! est identique. On ne sauvegarde donc que les quantités de minerai modifiées.
//! Les gisements sont des filons de 3 à 10 tuiles : chaque cellule de 11x11 tuiles porte au plus un filon,
//! dont la forme est une petite croissance aléatoire contenue dans la cellule.

use super::structures::{cell_structure, Material, Site, STRUCT_CELL};
use crate::config::{VEIN_AMOUNT_MAX, VEIN_AMOUNT_MIN, VEIN_CHANCE};
use crate::item::Item;
use macroquad::math::{vec2, Vec2};
use std::collections::HashMap;

pub const CHUNK: i32 = 16;
const CHUNK_TILES: usize = (CHUNK * CHUNK) as usize;
/// Côté d'une cellule de filon.
const CELL: i32 = 11;
/// Pas de lac autour du point de départ (les filons de départ s'y trouvent).
const NO_WATER_RADIUS: f32 = 26.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Grass,
    Water,
    Ore(Item),
    /// Sol d'une ruine (praticable, on peut construire dessus).
    Floor(Material),
    /// Mur d'une ruine (infranchissable).
    Wall(Material),
    /// Caisse, épave ou armoire à fouiller (quantité 1 = pleine, 0 = déjà fouillée).
    Container(Site),
}

impl Ground {
    pub fn ore(self) -> Option<Item> {
        match self {
            Ground::Ore(item) => Some(item),
            _ => None,
        }
    }

    /// Bloque le passage et la construction.
    pub fn is_solid(self) -> bool {
        matches!(self, Ground::Wall(_) | Ground::Container(_))
    }
}

/// Forêt ? (même critère que le décor et la carte)
pub fn is_forest(x: i32, y: i32) -> bool {
    field(x as f32 / 8.0, y as f32 / 8.0, 501) > 0.58
}

struct Chunk {
    cells: Vec<Ground>,
    /// Quantité restante par tuile (significatif seulement pour les gisements).
    amounts: Vec<u32>,
    /// Vrai dès qu'un gisement a été entamé : le morceau n'est alors plus libéré.
    modified: bool,
}

type Vein = (Item, Vec<(i32, i32)>);

pub struct Terrain {
    seed: u32,
    chunks: HashMap<(i32, i32), Chunk>,
    starters: Vec<Vein>,
    last_center: Option<(i32, i32)>,
}

impl Terrain {
    pub fn new(seed: u32) -> Self {
        Self { seed, chunks: HashMap::new(), starters: starter_veins(seed), last_center: None }
    }

    /// Génère les morceaux dans `radius` tuiles autour de `center` et libère les morceaux
    /// inchangés au-delà de `keep_radius`. Ne fait rien tant que le joueur reste dans le même morceau.
    pub fn update_area(&mut self, center: Vec2, radius: f32, keep_radius: f32) {
        let here = chunk_of(center.x.floor() as i32, center.y.floor() as i32);
        if self.last_center == Some(here) {
            return;
        }
        self.last_center = Some(here);

        let span = (radius / CHUNK as f32).ceil() as i32 + 1;
        for cy in here.1 - span..=here.1 + span {
            for cx in here.0 - span..=here.0 + span {
                if self.chunks.contains_key(&(cx, cy)) {
                    continue;
                }
                if chunk_center(cx, cy).distance(center) <= radius + CHUNK as f32 {
                    let chunk = generate_chunk(self.seed, &self.starters, cx, cy);
                    self.chunks.insert((cx, cy), chunk);
                }
            }
        }
        self.chunks
            .retain(|&(cx, cy), chunk| chunk.modified || chunk_center(cx, cy).distance(center) <= keep_radius);
    }

    /// `None` si le morceau n'est pas généré (trop loin du joueur).
    pub fn get(&self, x: i32, y: i32) -> Option<Ground> {
        let chunk = self.chunks.get(&chunk_of(x, y))?;
        Some(chunk.cells[local_index(x, y)])
    }

    pub fn amount(&self, x: i32, y: i32) -> u32 {
        self.chunks.get(&chunk_of(x, y)).map_or(0, |c| c.amounts[local_index(x, y)])
    }

    fn chunk_mut(&mut self, x: i32, y: i32) -> &mut Chunk {
        let key = chunk_of(x, y);
        let (seed, starters) = (self.seed, &self.starters);
        self.chunks.entry(key).or_insert_with(|| generate_chunk(seed, starters, key.0, key.1))
    }

    /// Prélève une unité sur le gisement. La tuile redevient de l'herbe une fois vide.
    pub fn extract(&mut self, x: i32, y: i32) -> Option<Item> {
        let idx = local_index(x, y);
        let chunk = self.chunk_mut(x, y);
        let Ground::Ore(item) = chunk.cells[idx] else {
            return None;
        };
        chunk.amounts[idx] = chunk.amounts[idx].saturating_sub(1);
        if chunk.amounts[idx] == 0 {
            chunk.cells[idx] = Ground::Grass;
        }
        chunk.modified = true;
        Some(item)
    }

    pub fn set_amount(&mut self, x: i32, y: i32, amount: u32) {
        let idx = local_index(x, y);
        let chunk = self.chunk_mut(x, y);
        chunk.amounts[idx] = amount;
        if amount == 0 && matches!(chunk.cells[idx], Ground::Ore(_)) {
            chunk.cells[idx] = Ground::Grass;
        }
        chunk.modified = true;
    }

    /// Tuiles dont la quantité diffère d'un terrain neuf (pour la sauvegarde).
    pub fn changes(&self) -> Vec<(i32, i32, u32)> {
        let mut out = Vec::new();
        for (&(cx, cy), chunk) in &self.chunks {
            if !chunk.modified {
                continue;
            }
            let fresh = generate_chunk(self.seed, &self.starters, cx, cy);
            for i in 0..CHUNK_TILES {
                if chunk.amounts[i] != fresh.amounts[i] {
                    let (lx, ly) = (i as i32 % CHUNK, i as i32 / CHUNK);
                    out.push((cx * CHUNK + lx, cy * CHUNK + ly, chunk.amounts[i]));
                }
            }
        }
        out.sort();
        out
    }
}

fn chunk_of(x: i32, y: i32) -> (i32, i32) {
    (x.div_euclid(CHUNK), y.div_euclid(CHUNK))
}

fn local_index(x: i32, y: i32) -> usize {
    (y.rem_euclid(CHUNK) * CHUNK + x.rem_euclid(CHUNK)) as usize
}

fn chunk_center(cx: i32, cy: i32) -> Vec2 {
    vec2((cx * CHUNK + CHUNK / 2) as f32, (cy * CHUNK + CHUNK / 2) as f32)
}

// ------------------------------------------------------------- Génération

fn generate_chunk(seed: u32, starters: &[Vein], cx: i32, cy: i32) -> Chunk {
    let (x0, y0) = (cx * CHUNK, cy * CHUNK);
    let mut cells = vec![Ground::Grass; CHUNK_TILES];
    let mut amounts = vec![0u32; CHUNK_TILES];

    for ly in 0..CHUNK {
        for lx in 0..CHUNK {
            if is_water(seed, x0 + lx, y0 + ly) {
                cells[(ly * CHUNK + lx) as usize] = Ground::Water;
            }
        }
    }

    let mut place = |item: Item, tiles: &[(i32, i32)], boost: u32| {
        for &(x, y) in tiles {
            if x < x0 || y < y0 || x >= x0 + CHUNK || y >= y0 + CHUNK {
                continue;
            }
            let idx = ((y - y0) * CHUNK + (x - x0)) as usize;
            if cells[idx] == Ground::Water {
                continue;
            }
            cells[idx] = Ground::Ore(item);
            amounts[idx] = vein_amount(seed, x, y) * boost;
        }
    };
    // Filons des cellules qui recouvrent ce morceau
    for cell_y in y0.div_euclid(CELL)..=(y0 + CHUNK - 1).div_euclid(CELL) {
        for cell_x in x0.div_euclid(CELL)..=(x0 + CHUNK - 1).div_euclid(CELL) {
            if let Some((item, tiles)) = cell_vein(seed, cell_x, cell_y) {
                place(item, &tiles, 1);
            }
        }
    }
    // Filons garantis près du départ, plus riches
    for (item, tiles) in starters {
        place(*item, tiles, 2);
    }

    // Structures à explorer (par-dessus le reste)
    let water = |x: i32, y: i32| is_water(seed, x, y);
    for sy in y0.div_euclid(STRUCT_CELL)..=(y0 + CHUNK - 1).div_euclid(STRUCT_CELL) {
        for sx in x0.div_euclid(STRUCT_CELL)..=(x0 + CHUNK - 1).div_euclid(STRUCT_CELL) {
            if let Some(placed) = cell_structure(seed, sx, sy, &water) {
                for ((x, y), ground) in placed.tiles() {
                    if x < x0 || y < y0 || x >= x0 + CHUNK || y >= y0 + CHUNK {
                        continue;
                    }
                    let idx = ((y - y0) * CHUNK + (x - x0)) as usize;
                    cells[idx] = ground;
                    amounts[idx] = if matches!(ground, Ground::Container(_)) { 1 } else { 0 };
                }
            }
        }
    }

    Chunk { cells, amounts, modified: false }
}

fn is_water(seed: u32, x: i32, y: i32) -> bool {
    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
    if vec2(fx, fy).length() < NO_WATER_RADIUS {
        return false;
    }
    value_noise(fx / 14.0, fy / 14.0, seed) > 0.68
}

fn vein_amount(seed: u32, x: i32, y: i32) -> u32 {
    let span = (VEIN_AMOUNT_MAX - VEIN_AMOUNT_MIN) as f32;
    VEIN_AMOUNT_MIN + (tile_noise(x, y, seed.wrapping_add(77)) * span) as u32
}

/// Le filon éventuel d'une cellule : type, taille (3 à 10 tuiles) et forme.
fn cell_vein(seed: u32, cx: i32, cy: i32) -> Option<Vein> {
    let s = seed.wrapping_mul(31).wrapping_add(7);
    if tile_noise(cx, cy, s) > VEIN_CHANCE {
        return None;
    }
    let r = tile_noise(cx, cy, s.wrapping_add(1));
    let item = if r < 0.30 {
        Item::IronOre
    } else if r < 0.54 {
        Item::CopperOre
    } else if r < 0.66 {
        Item::Stone
    } else if r < 0.80 {
        Item::Coal
    } else if r < 0.94 {
        Item::Sand
    } else {
        Item::Oil
    };
    let size = 3 + ((tile_noise(cx, cy, s.wrapping_add(2)) * 8.0) as usize).min(7);
    let ox = 3 + ((tile_noise(cx, cy, s.wrapping_add(3)) * 5.0) as i32).min(4);
    let oy = 3 + ((tile_noise(cx, cy, s.wrapping_add(4)) * 5.0) as i32).min(4);
    let (bx, by) = (cx * CELL, cy * CELL);
    let tiles = grow_vein(s.wrapping_add(10), (bx + ox, by + oy), size, (bx, by, bx + CELL - 1, by + CELL - 1));
    Some((item, tiles))
}

/// Un de chaque ressource à proximité du départ (sable et pétrole un peu plus loin : explorer).
fn starter_veins(seed: u32) -> Vec<Vein> {
    const SPOTS: [(Item, (i32, i32)); 6] = [
        (Item::IronOre, (-9, -3)),
        (Item::CopperOre, (9, 4)),
        (Item::Stone, (-3, 9)),
        (Item::Coal, (4, -10)),
        (Item::Sand, (13, -11)),
        (Item::Oil, (-19, 13)),
    ];
    SPOTS
        .iter()
        .map(|&(item, (x, y))| {
            let salt = seed.wrapping_add(900 + item.index() as u32);
            (item, grow_vein(salt, (x, y), 10, (x - 3, y - 3, x + 3, y + 3)))
        })
        .collect()
}

/// Petit amas organique : on ajoute une tuile voisine d'une tuile existante, au hasard
/// (déterministe), sans sortir des bornes `(x_min, y_min, x_max, y_max)`.
fn grow_vein(salt: u32, start: (i32, i32), size: usize, bounds: (i32, i32, i32, i32)) -> Vec<(i32, i32)> {
    const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut tiles = vec![start];
    let mut attempt: u32 = 0;
    while tiles.len() < size && attempt < 80 {
        let pick = ((tile_noise(start.0 + attempt as i32, start.1, salt) * tiles.len() as f32) as usize).min(tiles.len() - 1);
        let dir = DIRS[((tile_noise(start.0, start.1 + attempt as i32, salt.wrapping_add(1)) * 4.0) as usize).min(3)];
        attempt += 1;
        let next = (tiles[pick].0 + dir.0, tiles[pick].1 + dir.1);
        let inside = next.0 >= bounds.0 && next.1 >= bounds.1 && next.0 <= bounds.2 && next.1 <= bounds.3;
        if inside && !tiles.contains(&next) {
            tiles.push(next);
        }
    }
    tiles
}

// ------------------------------------------------------------------ Bruit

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
