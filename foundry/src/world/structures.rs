//! Structures à explorer : ruines générées de façon déterministe, avec leur butin.
//! Chaque structure est un petit plan en caractères, posé dans une cellule de 44x44 tuiles.
//!
//! Légende : `#` mur, `.` sol, `D` porte (sol), `C` caisse à fouiller, ` ` rien.

use super::terrain::{tile_noise, Ground};
use crate::item::Item;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Concrete,
    Metal,
    Wood,
    Brick,
}

/// Le type de lieu détermine l'aspect des caisses et leur butin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Factory,
    Car,
    Laboratory,
    Hut,
    Station,
}

impl Site {
    pub fn label(self) -> &'static str {
        match self {
            Site::Factory => "Vieille usine",
            Site::Car => "Épave de voiture",
            Site::Laboratory => "Laboratoire abandonné",
            Site::Hut => "Cabane de mineur",
            Site::Station => "Station-service",
        }
    }

    /// Nom de ce qu'on fouille.
    pub fn container_label(self) -> &'static str {
        match self {
            Site::Factory => "Caisse de matériel",
            Site::Car => "Épave de voiture",
            Site::Laboratory => "Armoire de laboratoire",
            Site::Hut => "Coffre de mineur",
            Site::Station => "Pompe à carburant",
        }
    }
}

pub struct Template {
    pub site: Site,
    pub wall: Material,
    pub floor: Material,
    rows: &'static [&'static str],
}

impl Template {
    pub fn size(&self) -> (i32, i32) {
        (self.rows[0].len() as i32, self.rows.len() as i32)
    }
}

static TEMPLATES: [Template; 5] = [
    Template {
        site: Site::Factory,
        wall: Material::Metal,
        floor: Material::Concrete,
        rows: &[
            "##########",
            "#....#...#",
            "#.C..#.C.#",
            "#........#",
            "#.C...C..#",
            "#....#...#",
            "####D#####",
        ],
    },
    Template { site: Site::Car, wall: Material::Metal, floor: Material::Concrete, rows: &["C"] },
    Template {
        site: Site::Laboratory,
        wall: Material::Concrete,
        floor: Material::Concrete,
        rows: &[
            "########",
            "#..C...#",
            "#......#",
            "#.##.C.#",
            "#..#...#",
            "###D####",
        ],
    },
    Template {
        site: Site::Hut,
        wall: Material::Wood,
        floor: Material::Wood,
        rows: &["#####", "#.C.#", "#...#", "##D##"],
    },
    Template {
        site: Site::Station,
        wall: Material::Brick,
        floor: Material::Concrete,
        rows: &[".C.C.C.", ".......", "##D####"],
    },
];

pub const STRUCT_CELL: i32 = 44;
const STRUCTURE_CHANCE: f32 = 0.35;
/// Pas de structure près du point de départ : elles sont là pour être explorées.
const SPAWN_CLEARANCE: f32 = 38.0;

pub struct Placed {
    template: &'static Template,
    origin: (i32, i32),
}

impl Placed {
    /// Toutes les tuiles de la structure avec leur nature.
    pub fn tiles(&self) -> Vec<((i32, i32), Ground)> {
        let t = self.template;
        let mut out = Vec::new();
        for (ty, row) in t.rows.iter().enumerate() {
            for (tx, ch) in row.chars().enumerate() {
                let ground = match ch {
                    '#' => Ground::Wall(t.wall),
                    '.' | 'D' => Ground::Floor(t.floor),
                    'C' => Ground::Container(t.site),
                    _ => continue,
                };
                out.push(((self.origin.0 + tx as i32, self.origin.1 + ty as i32), ground));
            }
        }
        out
    }
}

/// La structure éventuelle d'une cellule. `is_water` écarte les emplacements dans un lac.
pub fn cell_structure(seed: u32, sx: i32, sy: i32, is_water: &dyn Fn(i32, i32) -> bool) -> Option<Placed> {
    let s = seed.wrapping_mul(17).wrapping_add(0x51);
    if tile_noise(sx, sy, s) > STRUCTURE_CHANCE {
        return None;
    }
    let r = tile_noise(sx, sy, s.wrapping_add(1));
    let index = if r < 0.18 {
        0 // usine
    } else if r < 0.50 {
        1 // voiture
    } else if r < 0.63 {
        2 // laboratoire
    } else if r < 0.85 {
        3 // cabane
    } else {
        4 // station-service
    };
    let template = &TEMPLATES[index];
    let (w, h) = template.size();
    let ox = 2 + ((tile_noise(sx, sy, s.wrapping_add(2)) * (STRUCT_CELL - w - 4) as f32) as i32).min(STRUCT_CELL - w - 5);
    let oy = 2 + ((tile_noise(sx, sy, s.wrapping_add(3)) * (STRUCT_CELL - h - 4) as f32) as i32).min(STRUCT_CELL - h - 5);
    let origin = (sx * STRUCT_CELL + ox, sy * STRUCT_CELL + oy);

    let (cx, cy) = ((origin.0 + w / 2) as f32, (origin.1 + h / 2) as f32);
    if (cx * cx + cy * cy).sqrt() < SPAWN_CLEARANCE {
        return None;
    }
    for ty in 0..h {
        for tx in 0..w {
            if is_water(origin.0 + tx, origin.1 + ty) {
                return None;
            }
        }
    }
    Some(Placed { template, origin })
}

// ------------------------------------------------------------------ Butin

/// (objet, quantité min, quantité max, poids)
type Entry = (Item, u32, u32, u32);

const FACTORY: [Entry; 6] = [
    (Item::Gear, 3, 8, 5),
    (Item::IronPlate, 6, 16, 5),
    (Item::Battery, 1, 2, 2),
    (Item::Circuit, 2, 5, 3),
    (Item::Steel, 2, 5, 2),
    (Item::Brick, 4, 10, 2),
];
const CAR: [Entry; 6] = [
    (Item::CopperPlate, 5, 12, 5),
    (Item::Glass, 3, 8, 4),
    (Item::Plastic, 2, 5, 3),
    (Item::Fuel, 1, 3, 2),
    (Item::Battery, 1, 1, 1),
    (Item::IronPlate, 3, 8, 3),
];
const LABORATORY: [Entry; 7] = [
    (Item::Circuit, 3, 8, 4),
    (Item::Silicon, 2, 5, 3),
    (Item::Processor, 1, 2, 2),
    (Item::RedPack, 2, 6, 3),
    (Item::BluePack, 1, 4, 2),
    (Item::Glass, 2, 6, 2),
    (Item::Battery, 1, 2, 2),
];
const HUT: [Entry; 6] = [
    (Item::Coal, 5, 12, 4),
    (Item::Stone, 6, 16, 4),
    (Item::IronOre, 5, 12, 4),
    (Item::CopperOre, 4, 10, 3),
    (Item::Gear, 1, 4, 2),
    (Item::IronPlate, 3, 8, 2),
];
const STATION: [Entry; 6] = [
    (Item::Fuel, 2, 5, 5),
    (Item::Plastic, 2, 6, 3),
    (Item::Battery, 1, 2, 2),
    (Item::IronPlate, 4, 10, 3),
    (Item::Oil, 2, 5, 1),
    (Item::Steel, 1, 3, 1),
];

/// Butin d'une caisse : 2 à 3 tirages pondérés dans la table du lieu (déterministe).
pub fn roll_loot(seed: u32, site: Site, x: i32, y: i32) -> Vec<(Item, u32)> {
    let table: &[Entry] = match site {
        Site::Factory => &FACTORY,
        Site::Car => &CAR,
        Site::Laboratory => &LABORATORY,
        Site::Hut => &HUT,
        Site::Station => &STATION,
    };
    let total: u32 = table.iter().map(|e| e.3).sum();
    let picks = 2 + (tile_noise(x, y, seed.wrapping_add(201)) * 2.0) as u32;
    let mut out: Vec<(Item, u32)> = Vec::new();
    for k in 0..picks {
        let roll = tile_noise(x + k as i32 * 31, y, seed.wrapping_add(210 + k)) * total as f32;
        let mut acc = 0.0;
        let mut chosen = table[0];
        for &entry in table {
            acc += entry.3 as f32;
            if roll < acc {
                chosen = entry;
                break;
            }
        }
        let (item, min, max, _) = chosen;
        let qty = (min + (tile_noise(x, y + k as i32 * 17, seed.wrapping_add(230 + k)) * (max - min + 1) as f32) as u32).min(max);
        match out.iter_mut().find(|(i, _)| *i == item) {
            Some(entry) => entry.1 += qty,
            None => out.push((item, qty)),
        }
    }
    out
}
