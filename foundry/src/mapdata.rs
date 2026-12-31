//! Données de la carte : zones explorées (une case = 4x4 tuiles) et repères posés par le joueur.
//! Les cases explorées gardent leur couleur : elles restent affichées même quand le terrain est libéré.

use crate::building::Surface;
use crate::save::{Out, Tokens};
use crate::world::{Ground, World};
use macroquad::math::{vec2, Vec2};
use std::collections::HashMap;

/// Côté d'une case de carte, en tuiles.
pub const CELL: i32 = 4;
/// Cases de carte par côté d'un morceau de terrain (16 / 4).
const PER_CHUNK: i32 = 4;

// Codes de couleur d'une case (0 = inexploré). La carte reste volontairement sobre :
// terre, eau, ruines. Les ressources, c'est au joueur de les noter avec des repères.
// Les valeurs sont celles de l'ancienne carte détaillée : les sauvegardes déjà écrites restent lisibles.
pub const LAND: u8 = 1;
pub const WATER: u8 = 3;
pub const RUIN: u8 = 11;

/// Ramène un code lu dans une sauvegarde aux trois catégories actuelles
/// (herbe, forêt, minerais, passerelle... = terre ; sols, murs et caisses de ruines = ruines).
fn simplify(code: u8) -> u8 {
    match code {
        0 => 0,
        WATER => WATER,
        10..=13 => RUIN,
        _ => LAND,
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
                    *cell = simplify(t.u32().min(255) as u8);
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

/// Catégorie d'une case : ruines si elle en contient un morceau, eau si elle est surtout couverte d'eau,
/// terre sinon (None si le terrain n'est pas encore généré).
fn cell_code(world: &World, cell: (i32, i32)) -> Option<u8> {
    let terrain = world.terrain();
    let (x0, y0) = (cell.0 * CELL, cell.1 * CELL);
    let mut water = 0;
    let mut ruin = false;
    for ty in 0..CELL {
        for tx in 0..CELL {
            let (x, y) = (x0 + tx, y0 + ty);
            match terrain.get(x, y)? {
                // Une passerelle compte comme de la terre : on voit où l'on peut traverser.
                Ground::Water => {
                    if world.surface(x, y) != Some(Surface::Bridge) {
                        water += 1;
                    }
                }
                Ground::Floor(_) | Ground::Wall(_) | Ground::Container(_) => ruin = true,
                Ground::Ore(_) | Ground::Grass => {}
            }
        }
    }
    Some(if ruin {
        RUIN
    } else if water >= 8 {
        WATER
    } else {
        LAND
    })
}
