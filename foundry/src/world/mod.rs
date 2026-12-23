//! Le monde : terrain + grille de bâtiments + règles de transfert d'items.

mod power;
mod terrain;

pub use power::{Link, NetStats};
pub use terrain::{field, tile_noise, Ground, Terrain};

use power::Grid;

use crate::building::{Building, BuildingKind};
use crate::direction::Dir;
use crate::item::{Inventory, Item};
use crate::research::{Research, Rules, TechId};
use crate::save::{Out, Tokens};

pub struct World {
    seed: u32,
    terrain: Terrain,
    tiles: Vec<Option<Box<dyn Building>>>,
    power: Grid,
    tick: u64,
    launched: bool,
}

impl World {
    pub fn generate(width: usize, height: usize, seed: u32) -> Self {
        let terrain = Terrain::generate(width, height, seed);
        let tiles = (0..width * height).map(|_| None).collect();
        Self { seed, terrain, tiles, power: Grid::new(), tick: 0, launched: false }
    }

    pub fn seed(&self) -> u32 {
        self.seed
    }

    /// La fusée a-t-elle décollé ? (condition de victoire)
    pub fn launched(&self) -> bool {
        self.launched
    }

    pub fn terrain(&self) -> &Terrain {
        &self.terrain
    }

    pub fn building(&self, x: i32, y: i32) -> Option<&dyn Building> {
        let idx = self.index(x, y)?;
        self.tiles[idx].as_deref()
    }

    pub fn building_mut(&mut self, x: i32, y: i32) -> Option<&mut dyn Building> {
        let idx = self.index(x, y)?;
        match self.tiles[idx].as_mut() {
            Some(b) => Some(&mut **b),
            None => None,
        }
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
            Some(existing) => existing.kind() == kind && kind.rotatable() && existing.dir() != dir,
        }
    }

    /// Pose un bâtiment, ou pivote celui qui existe déjà (sans perdre son contenu).
    pub fn place(&mut self, kind: BuildingKind, dir: Dir, x: i32, y: i32) -> bool {
        if !self.can_place(kind, dir, x, y) {
            return false;
        }
        let Some(idx) = self.index(x, y) else {
            return false;
        };
        if let Some(existing) = self.tiles[idx].as_mut() {
            existing.set_dir(dir);
            return true;
        }
        let ore = self.terrain.get(x, y).and_then(Ground::ore);
        match kind.create(dir, ore) {
            Some(building) => {
                self.tiles[idx] = Some(building);
                self.power.mark_dirty();
                true
            }
            None => false,
        }
    }

    /// Démonte un bâtiment : renvoie son type et son contenu.
    pub fn remove(&mut self, x: i32, y: i32) -> Option<(BuildingKind, Inventory)> {
        let idx = self.index(x, y)?;
        let mut building = self.tiles[idx].take()?;
        let contents = building.drain();
        self.power.mark_dirty();
        Some((building.kind(), contents))
    }

    /// Minage manuel d'une unité.
    pub fn extract(&mut self, x: i32, y: i32) -> Option<Item> {
        self.terrain.extract(x, y)
    }

    /// Écrit le terrain modifié et tous les bâtiments, une ligne par élément.
    pub fn save_lines(&self, out: &mut Vec<String>) {
        let fresh = Terrain::generate(self.terrain.width(), self.terrain.height(), self.seed);
        for (x, y, amount) in self.terrain.changes_vs(&fresh) {
            out.push(format!("T {x} {y} {amount}"));
        }
        let width = self.terrain.width();
        for (idx, tile) in self.tiles.iter().enumerate() {
            if let Some(building) = tile {
                let mut line = Out::new("B");
                line.num(idx % width).num(idx / width).num(building.kind() as usize).dir(building.dir());
                building.save_state(&mut line);
                out.push(line.finish());
            }
        }
    }

    /// Relit une ligne `T` (terrain) ou `B` (bâtiment) ; les autres sont ignorées.
    pub fn load_line(&mut self, line: &str) {
        let mut t = Tokens::new(line);
        match t.word() {
            Some("T") => {
                let (x, y, amount) = (t.i32(), t.i32(), t.u32());
                self.terrain.set_amount(x, y, amount);
            }
            Some("B") => {
                let (x, y) = (t.i32(), t.i32());
                let kind = BuildingKind::ALL.get(t.usize()).copied();
                let dir = t.dir();
                if let (Some(kind), Some(idx)) = (kind, self.index(x, y)) {
                    // Minerai factice pour la foreuse : son vrai minerai est relu ensuite.
                    if let Some(mut building) = kind.create(dir, Some(Item::IronOre)) {
                        building.load_state(&mut t);
                        self.tiles[idx] = Some(building);
                        self.power.mark_dirty();
                    }
                }
            }
            _ => {}
        }
    }

    /// Avance la simulation. Renvoie les technologies terminées pendant ce pas.
    pub fn update(&mut self, dt: f32, research: &mut Research, daylight: f32) -> Vec<TechId> {
        let mut rules = research.rules().clone();
        rules.daylight = daylight;
        self.update_power(dt, &rules);
        for building in self.tiles.iter_mut().flatten() {
            building.update(dt, &rules);
        }

        let wanted = research.remaining();
        let mut completed = Vec::new();
        for building in self.tiles.iter_mut().flatten() {
            if let Some(pack) = building.research_tick(dt, &wanted, &rules) {
                if let Some(id) = research.contribute(pack) {
                    completed.push(id);
                }
            }
        }

        self.pull_items(&rules);
        self.transfer_items(&rules);

        self.tick += 1;
        if self.tick % 30 == 0 {
            self.launched = self.tiles.iter().flatten().any(|b| b.launched());
        }
        completed
    }

    /// Les consommateurs (machines, labos) aspirent dans les convoyeurs voisins qui pointent vers eux
    /// les objets dont ils ont besoin, même hors de la tête de file : un objet inutile en tête
    /// ne bloque plus l'arrivée des autres ingrédients.
    fn pull_items(&mut self, rules: &Rules) {
        let width = self.terrain.width();
        for idx in 0..self.tiles.len() {
            if !self.tiles[idx].as_ref().is_some_and(|b| b.can_pull()) {
                continue;
            }
            let (x, y) = ((idx % width) as i32, (idx / width) as i32);
            for dir in Dir::ALL {
                let (dx, dy) = dir.delta();
                let Some(neighbor) = self.index(x + dx, y + dy) else {
                    continue;
                };
                let candidates = match self.tiles[neighbor].as_ref() {
                    Some(n) => n.pullable(dir.opposite()),
                    None => continue,
                };
                for item in candidates {
                    let accepted = self.tiles[idx].as_mut().is_some_and(|b| b.try_input(item, dir, rules));
                    if accepted {
                        if let Some(n) = self.tiles[neighbor].as_mut() {
                            n.take_item(item);
                        }
                        break;
                    }
                }
            }
        }
    }

    /// Chaque bâtiment qui a un item prêt tente de le passer à la tuile visée.
    fn transfer_items(&mut self, rules: &Rules) {
        let width = self.terrain.width();
        for idx in 0..self.tiles.len() {
            let Some((item, dir)) = self.tiles[idx].as_ref().and_then(|b| b.peek_output()) else {
                continue;
            };

            let (x, y) = ((idx % width) as i32, (idx / width) as i32);
            let (dx, dy) = dir.delta();
            let accepted = match self.index(x + dx, y + dy) {
                Some(target) => self.tiles[target]
                    .as_mut()
                    .is_some_and(|t| t.try_input(item, dir.opposite(), rules)),
                None => false,
            };

            if accepted {
                let mut mined = false;
                if let Some(source) = self.tiles[idx].as_mut() {
                    source.pop_output();
                    mined = source.kind() == BuildingKind::Miner;
                }
                if mined {
                    self.terrain.extract(x, y);
                    if self.terrain.get(x, y).and_then(Ground::ore).is_none() {
                        if let Some(source) = self.tiles[idx].as_mut() {
                            source.set_active(false); // gisement épuisé
                        }
                    }
                }
            } else if let Some(source) = self.tiles[idx].as_mut() {
                source.output_refused();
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
