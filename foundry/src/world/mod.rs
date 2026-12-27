//! Le monde : terrain infini (généré autour du joueur) + bâtiments + transferts d'items.

mod power;
mod structures;
mod terrain;

pub use power::{Link, NetStats};
pub use structures::{Material, Site};
pub use terrain::{field, is_forest, tile_noise, Ground, Terrain};

use crate::building::{Building, BuildingKind, Surface};
use crate::config::{GENERATION_RADIUS, KEEP_RADIUS};
use crate::direction::Dir;
use crate::item::{Inventory, Item};
use crate::research::{Research, Rules, TechId};
use crate::save::{Out, Tokens};
use macroquad::math::Vec2;
use power::Grid;
use structures::roll_loot;
use std::collections::BTreeMap;

pub struct World {
    seed: u32,
    terrain: Terrain,
    /// Bâtiments par coordonnées de tuile (ordre trié : simulation déterministe).
    buildings: BTreeMap<(i32, i32), Box<dyn Building>>,
    /// Sols et passerelles construits : sous les autres bâtiments.
    surfaces: BTreeMap<(i32, i32), Surface>,
    power: Grid,
    tick: u64,
    launched: bool,
}

impl World {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            terrain: Terrain::new(seed),
            buildings: BTreeMap::new(),
            surfaces: BTreeMap::new(),
            power: Grid::new(),
            tick: 0,
            launched: false,
        }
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

    /// Génère le terrain autour de `center` (appelé à chaque image : très bon marché tant
    /// que le joueur reste dans le même morceau).
    pub fn load_area(&mut self, center: Vec2) {
        self.terrain.update_area(center, GENERATION_RADIUS, KEEP_RADIUS);
    }

    pub fn building(&self, x: i32, y: i32) -> Option<&dyn Building> {
        self.buildings.get(&(x, y)).map(|b| b.as_ref())
    }

    pub fn building_mut(&mut self, x: i32, y: i32) -> Option<&mut dyn Building> {
        match self.buildings.get_mut(&(x, y)) {
            Some(b) => Some(&mut **b),
            None => None,
        }
    }

    pub fn surface(&self, x: i32, y: i32) -> Option<Surface> {
        self.surfaces.get(&(x, y)).copied()
    }

    /// Positions de tous les bâtiments (pour la carte).
    pub fn building_positions(&self) -> Vec<(i32, i32)> {
        self.buildings.keys().copied().collect()
    }

    /// Le joueur peut-il se tenir sur cette tuile ? Ni murs de ruines, ni caisses, ni murs construits,
    /// ni eau (sauf passerelle).
    pub fn walkable(&self, x: i32, y: i32) -> bool {
        let Some(ground) = self.terrain.get(x, y) else {
            return false;
        };
        if ground.is_solid() {
            return false;
        }
        if ground == Ground::Water && self.surface(x, y) != Some(Surface::Bridge) {
            return false;
        }
        !self.buildings.get(&(x, y)).is_some_and(|b| b.kind().blocks_movement())
    }

    pub fn can_place(&self, kind: BuildingKind, dir: Dir, x: i32, y: i32) -> bool {
        let Some(ground) = self.terrain.get(x, y) else {
            return false;
        };
        if ground.is_solid() {
            return false;
        }
        let surface = self.surface(x, y);
        match kind {
            BuildingKind::Floor => return ground != Ground::Water && ground.ore().is_none() && surface.is_none(),
            BuildingKind::Bridge => return ground == Ground::Water && surface.is_none(),
            _ => {}
        }
        if ground == Ground::Water && surface != Some(Surface::Bridge) {
            return false;
        }
        if matches!(kind, BuildingKind::Miner | BuildingKind::ElectricMiner) && ground.ore().is_none() {
            return false;
        }
        match self.buildings.get(&(x, y)) {
            None => true,
            // Reposer le même bâtiment dans une autre direction = le pivoter.
            Some(existing) => existing.kind() == kind && kind.rotatable() && existing.dir() != dir,
        }
    }

    /// Pose un bâtiment ou une surface, ou pivote le bâtiment qui existe déjà (sans perdre son contenu).
    pub fn place(&mut self, kind: BuildingKind, dir: Dir, x: i32, y: i32) -> bool {
        if !self.can_place(kind, dir, x, y) {
            return false;
        }
        if let Some(surface) = kind.surface() {
            self.surfaces.insert((x, y), surface);
            return true;
        }
        if let Some(existing) = self.buildings.get_mut(&(x, y)) {
            existing.set_dir(dir);
            return true;
        }
        let ore = self.terrain.get(x, y).and_then(Ground::ore);
        match kind.create(dir, ore) {
            Some(building) => {
                self.buildings.insert((x, y), building);
                self.power.mark_dirty();
                true
            }
            None => false,
        }
    }

    /// Démonte le bâtiment de la tuile, ou à défaut sa surface : renvoie son type et son contenu.
    pub fn remove(&mut self, x: i32, y: i32) -> Option<(BuildingKind, Inventory)> {
        if let Some(mut building) = self.buildings.remove(&(x, y)) {
            let contents = building.drain();
            self.power.mark_dirty();
            return Some((building.kind(), contents));
        }
        let surface = self.surfaces.remove(&(x, y))?;
        Some((surface.kind(), Inventory::default()))
    }

    /// Fouille une caisse de ruine : renvoie le lieu et le butin, une seule fois.
    pub fn open_container(&mut self, x: i32, y: i32) -> Option<(Site, Vec<(Item, u32)>)> {
        let Some(Ground::Container(site)) = self.terrain.get(x, y) else {
            return None;
        };
        if self.terrain.amount(x, y) == 0 {
            return None;
        }
        let loot = roll_loot(self.seed, site, x, y);
        self.terrain.set_amount(x, y, 0);
        Some((site, loot))
    }

    /// Minage manuel d'une unité.
    pub fn extract(&mut self, x: i32, y: i32) -> Option<Item> {
        self.terrain.extract(x, y)
    }

    /// Écrit le terrain modifié et tous les bâtiments, une ligne par élément.
    pub fn save_lines(&self, out: &mut Vec<String>) {
        for (x, y, amount) in self.terrain.changes() {
            out.push(format!("T {x} {y} {amount}"));
        }
        for (&(x, y), surface) in &self.surfaces {
            out.push(format!("F {x} {y} {}", *surface as usize));
        }
        for (&(x, y), building) in &self.buildings {
            let mut line = Out::new("B");
            line.num(x).num(y).num(building.kind() as usize).dir(building.dir());
            building.save_state(&mut line);
            out.push(line.finish());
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
            Some("F") => {
                let (x, y) = (t.i32(), t.i32());
                let surface = if t.usize() == 1 { Surface::Bridge } else { Surface::Floor };
                self.surfaces.insert((x, y), surface);
            }
            Some("B") => {
                let (x, y) = (t.i32(), t.i32());
                let kind = BuildingKind::ALL.get(t.usize()).copied();
                let dir = t.dir();
                if let Some(kind) = kind {
                    // Minerai factice pour les foreuses : leur vrai minerai est relu ensuite.
                    if let Some(mut building) = kind.create(dir, Some(Item::IronOre)) {
                        building.load_state(&mut t);
                        self.buildings.insert((x, y), building);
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
        for building in self.buildings.values_mut() {
            building.update(dt, &rules);
        }

        let wanted = research.remaining();
        let mut completed = Vec::new();
        for building in self.buildings.values_mut() {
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
            self.launched = self.buildings.values().any(|b| b.launched());
        }
        completed
    }

    /// Les consommateurs (machines, labos) aspirent dans les convoyeurs voisins qui pointent vers eux
    /// les objets dont ils ont besoin, même hors de la tête de file : un objet inutile en tête
    /// ne bloque plus l'arrivée des autres ingrédients.
    fn pull_items(&mut self, rules: &Rules) {
        let consumers: Vec<(i32, i32)> = self
            .buildings
            .iter()
            .filter(|(_, b)| b.can_pull())
            .map(|(&key, _)| key)
            .collect();
        for key in consumers {
            for dir in Dir::ALL {
                let (dx, dy) = dir.delta();
                let neighbor = (key.0 + dx, key.1 + dy);
                let candidates = match self.buildings.get(&neighbor) {
                    Some(n) => n.pullable(dir.opposite()),
                    None => continue,
                };
                for item in candidates {
                    let accepted = self.buildings.get_mut(&key).is_some_and(|b| b.try_input(item, dir, rules));
                    if accepted {
                        if let Some(n) = self.buildings.get_mut(&neighbor) {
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
        let keys: Vec<(i32, i32)> = self.buildings.keys().copied().collect();
        for key in keys {
            let Some((item, dir)) = self.buildings.get(&key).and_then(|b| b.peek_output()) else {
                continue;
            };
            let (dx, dy) = dir.delta();
            let target = (key.0 + dx, key.1 + dy);
            let accepted = self
                .buildings
                .get_mut(&target)
                .is_some_and(|t| t.try_input(item, dir.opposite(), rules));

            if accepted {
                let mut mined = false;
                if let Some(source) = self.buildings.get_mut(&key) {
                    source.pop_output();
                    mined = matches!(source.kind(), BuildingKind::Miner | BuildingKind::ElectricMiner);
                }
                if mined {
                    self.terrain.extract(key.0, key.1);
                    if self.terrain.get(key.0, key.1).and_then(Ground::ore).is_none() {
                        if let Some(source) = self.buildings.get_mut(&key) {
                            source.set_active(false); // gisement épuisé
                        }
                    }
                }
            } else if let Some(source) = self.buildings.get_mut(&key) {
                source.output_refused();
            }
        }
    }
}
