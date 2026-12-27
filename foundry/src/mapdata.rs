//! Données de la carte : zones explorées (une case = 4x4 tuiles) et repères posés par le joueur.
//! Les cases explorées gardent leur couleur : elles restent affichées même quand le terrain est libéré.

use crate::building::Surface;
use crate::item::Item;
use crate::save::{Out, Tokens};
use crate::world::{is_forest, Ground, World};
use macroquad::math::{vec2, Vec2};
use std::collections::HashMap;

/// Côté d'une case de carte, en tuiles.
pub const CELL: i32 = 4;
/// Cases de carte par côté d'un morceau de terrain (16 / 4).
const PER_CHUNK: i32 = 4;

// Codes de couleur d'une case (0 = inexploré).
pub const GRASS: u8 = 1;
pub const FOREST: u8 = 2;
pub const WATER: u8 = 3;
pub const IRON: u8 = 4;
pub const COPPER: u8 = 5;
pub const STONE: u8 = 6;
pub const COAL: u8 = 7;
pub const SAND: u8 = 8;
pub const OIL: u8 = 9;
pub const RUIN_FLOOR: u8 = 10;
pub const RUIN_WALL: u8 = 11;
pub const LOOT: u8 = 12;
pub const OPENED: u8 = 13;
pub const BRIDGE: u8 = 14;

fn ore_code(item: Item) -> u8 {
    match item {
        Item::IronOre => IRON,
        Item::CopperOre => COPPER,
        Item::Stone => STONE,
        Item::Coal => COAL,
        Item::Sand => SAND,
        _ => OIL,
    }
}

pub struct Marker {
    pub x: i32,
    pub y: i32,
    pub color: usize,
    pub name: String,
}

#[derive(Default)]
pub struct MapData {
    /// Par morceau de terrain : 16 cases (4x4).
    cells: HashMap<(i32, i32), [u8; 16]>,
    pub markers: Vec<Marker>,
}

impl MapData {
    pub fn new() -> Self {
        Self::default()
    }

    fn locate(cell: (i32, i32)) -> ((i32, i32), usize) {
        let chunk = (cell.0.div_euclid(PER_CHUNK), cell.1.div_euclid(PER_CHUNK));
        let index = (cell.1.rem_euclid(PER_CHUNK) * PER_CHUNK + cell.0.rem_euclid(PER_CHUNK)) as usize;
        (chunk, index)
    }

    pub fn code(&self, cell: (i32, i32)) -> u8 {
        let (chunk, index) = Self::locate(cell);
        self.cells.get(&chunk).map_or(0, |cells| cells[index])
    }

    fn set(&mut self, cell: (i32, i32), code: u8) {
        let (chunk, index) = Self::locate(cell);
        self.cells.entry(chunk).or_insert([0; 16])[index] = code;
    }

    /// Les morceaux explorés (pour le dessin).
    pub fn chunks(&self) -> &HashMap<(i32, i32), [u8; 16]> {
        &self.cells
    }

    /// Révèle les cases dans `vision` tuiles autour de `center`, et remet à jour celles
    /// à moins de `refresh` tuiles (minerai épuisé, caisse fouillée...).
    pub fn reveal(&mut self, world: &World, center: Vec2, vision: f32, refresh: f32) {
        let (cx, cy) = ((center.x / CELL as f32).floor() as i32, (center.y / CELL as f32).floor() as i32);
        let span = (vision / CELL as f32).ceil() as i32;
        for dy in -span..=span {
            for dx in -span..=span {
                let cell = (cx + dx, cy + dy);
                let middle = vec2((cell.0 * CELL + CELL / 2) as f32, (cell.1 * CELL + CELL / 2) as f32);
                let distance = middle.distance(center);
                if distance > vision || (distance > refresh && self.code(cell) != 0) {
                    continue;
                }
                if let Some(code) = cell_code(world, cell) {
                    self.set(cell, code);
                }
            }
        }
    }

    pub fn add_marker(&mut self, x: i32, y: i32, color: usize, name: String) {
        self.markers.push(Marker { x, y, color, name });
    }

    // ------------------------------------------------------------ Sauvegarde

    pub fn save_lines(&self, out: &mut Vec<String>) {
        let mut keys: Vec<(i32, i32)> = self.cells.keys().copied().collect();
        keys.sort();
        for key in keys {
            let mut line = Out::new("E");
            line.num(key.0).num(key.1);
            for code in self.cells[&key] {
                line.num(code);
            }
            out.push(line.finish());
        }
        for marker in &self.markers {
            let mut line = Out::new("K");
            line.num(marker.x).num(marker.y).num(marker.color).num(&marker.name);
            out.push(line.finish());
        }
    }

    pub fn load_line(&mut self, line: &str) {
        let mut t = Tokens::new(line);
        match t.word() {
            Some("E") => {
                let (cx, cy) = (t.i32(), t.i32());
                let mut cells = [0u8; 16];
                for cell in cells.iter_mut() {
                    *cell = t.u32().min(255) as u8;
                }
                self.cells.insert((cx, cy), cells);
            }
            Some("K") => {
                let (x, y) = (t.i32(), t.i32());
                let color = t.usize();
                let name = t.rest();
                self.markers.push(Marker { x, y, color, name });
            }
            _ => {}
        }
    }
}

/// Couleur dominante d'une case (None si le terrain n'est pas encore généré).
fn cell_code(world: &World, cell: (i32, i32)) -> Option<u8> {
    let terrain = world.terrain();
    let (x0, y0) = (cell.0 * CELL, cell.1 * CELL);
    let (mut water, mut forest) = (0, 0);
    let (mut loot, mut opened, mut wall, mut floor, mut bridge) = (false, false, false, false, false);
    let mut ore: Option<u8> = None;
    for ty in 0..CELL {
        for tx in 0..CELL {
            let (x, y) = (x0 + tx, y0 + ty);
            match terrain.get(x, y)? {
                Ground::Water => {
                    if world.surface(x, y) == Some(Surface::Bridge) {
                        bridge = true;
                    } else {
                        water += 1;
                    }
                }
                Ground::Container(_) => {
                    if terrain.amount(x, y) > 0 {
                        loot = true;
                    } else {
                        opened = true;
                    }
                }
                Ground::Wall(_) => wall = true,
                Ground::Floor(_) => floor = true,
                Ground::Ore(item) => ore = Some(ore_code(item)),
                Ground::Grass => {
                    if is_forest(x, y) {
                        forest += 1;
                    }
                }
            }
        }
    }
    Some(if loot {
        LOOT
    } else if opened {
        OPENED
    } else if wall {
        RUIN_WALL
    } else if floor {
        RUIN_FLOOR
    } else if bridge {
        BRIDGE
    } else if let Some(code) = ore {
        code
    } else if water >= 8 {
        WATER
    } else if forest >= 6 {
        FOREST
    } else {
        GRASS
    })
}
