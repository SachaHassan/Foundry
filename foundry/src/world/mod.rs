//! Le monde : terrain + grille de bâtiments + règles de transfert d'items.

mod terrain;

pub use terrain::{tile_noise, Ground, Terrain};

use crate::building::{Building, BuildingKind};
use crate::direction::Dir;
use crate::item::Inventory;

pub struct World {
    terrain: Terrain,
    tiles: Vec<Option<Box<dyn Building>>>,
}

impl World {
    pub fn generate(width: usize, height: usize, seed: u32) -> Self {
        let terrain = Terrain::generate(width, height, seed);
        let tiles = (0..width * height).map(|_| None).collect();
        Self { terrain, tiles }
    }

    pub fn terrain(&self) -> &Terrain {
        &self.terrain
    }

    pub fn building(&self, x: i32, y: i32) -> Option<&dyn Building> {
        let idx = self.index(x, y)?;
        self.tiles[idx].as_deref()
    }

    pub fn can_place(&self, kind: BuildingKind, dir: Dir, x: i32, y: i32) -> bool {
        let (Some(idx), Some(ground)) = (self.index(x, y), self.terrain.get(x, y)) else {
            return false;
        };
        if ground == Ground::Water {
            return false;
        }
        if kind == BuildingKind::Miner && ground.ore().is_none() {
            return false;
        }
        match &self.tiles[idx] {
            None => true,
            // Reposer le même bâtiment dans une autre direction = le pivoter.
            Some(existing) => existing.kind() == kind && existing.dir() != dir,
        }
    }

    pub fn place(&mut self, kind: BuildingKind, dir: Dir, x: i32, y: i32) -> bool {
        if !self.can_place(kind, dir, x, y) {
            return false;
        }
        let ore = self.terrain.get(x, y).and_then(Ground::ore);
        let (Some(idx), Some(building)) = (self.index(x, y), kind.create(dir, ore)) else {
            return false;
        };
        self.tiles[idx] = Some(building);
        true
    }

    pub fn remove(&mut self, x: i32, y: i32) -> bool {
        match self.index(x, y) {
            Some(idx) => self.tiles[idx].take().is_some(),
            None => false,
        }
    }

    pub fn update(&mut self, dt: f32) {
        for building in self.tiles.iter_mut().flatten() {
            building.update(dt);
        }
        self.transfer_items();
    }

    /// Cumul du contenu de tous les coffres.
    pub fn totals(&self) -> Inventory {
        let mut total = Inventory::default();
        for building in self.tiles.iter().flatten() {
            if let Some(store) = building.store() {
                total.merge(store);
            }
        }
        total
    }

    /// Chaque bâtiment qui a un item prêt tente de le passer à la tuile devant lui.
    fn transfer_items(&mut self) {
        let width = self.terrain.width();
        for idx in 0..self.tiles.len() {
            let Some((item, dir)) = self.tiles[idx]
                .as_ref()
                .and_then(|b| b.peek_output().map(|item| (item, b.dir())))
            else {
                continue;
            };

            let (x, y) = ((idx % width) as i32, (idx / width) as i32);
            let (dx, dy) = dir.delta();
            let Some(target) = self.index(x + dx, y + dy) else {
                continue;
            };

            let accepted = self.tiles[target]
                .as_mut()
                .is_some_and(|t| t.try_input(item, dir.opposite()));
            if accepted {
                if let Some(source) = self.tiles[idx].as_mut() {
                    source.pop_output();
                }
            }
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (w, h) = (self.terrain.width() as i32, self.terrain.height() as i32);
        if x < 0 || y < 0 || x >= w || y >= h {
            None
        } else {
            Some((y * w + x) as usize)
        }
    }
}
