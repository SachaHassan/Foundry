//! Bâtiments : un trait commun, une struct par type, une fabrique centrale.

mod belt;
mod chest;
mod crafter;
mod miner;

use crate::direction::Dir;
use crate::item::{Inventory, Item};
use crate::recipes;
use belt::Belt;
use chest::Chest;
use crafter::Crafter;
use macroquad::prelude::{Color, Rect};
use miner::Miner;

/// Comportement commun à tous les bâtiments (1 bâtiment = 1 tuile).
pub trait Building {
    fn kind(&self) -> BuildingKind;
    fn dir(&self) -> Dir;

    /// Avance la simulation de `dt` secondes.
    fn update(&mut self, dt: f32);

    /// Item prêt à sortir par la face avant, sans le retirer.
    fn peek_output(&self) -> Option<Item> {
        None
    }
    /// Retire l'item prêt à sortir (appelé après un transfert réussi).
    fn pop_output(&mut self) -> Option<Item> {
        None
    }
    /// Tente d'insérer un item ; `from` = direction (vue d'ici) de la source.
    fn try_input(&mut self, _item: Item, _from: Dir) -> bool {
        false
    }
    /// Stock accumulé (coffres), pour les statistiques.
    fn store(&self) -> Option<&Inventory> {
        None
    }

    fn draw(&self, rect: Rect, time: f32);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildingKind {
    Belt,
    Miner,
    Furnace,
    GearAssembler,
    CircuitAssembler,
    Chest,
}

impl BuildingKind {
    /// Ordre d'affichage dans la barre de construction.
    pub const HOTBAR: [BuildingKind; 6] = [
        BuildingKind::Belt,
        BuildingKind::Miner,
        BuildingKind::Furnace,
        BuildingKind::GearAssembler,
        BuildingKind::CircuitAssembler,
        BuildingKind::Chest,
    ];

    pub fn label(self) -> &'static str {
        match self {
            BuildingKind::Belt => "Convoyeur",
            BuildingKind::Miner => "Foreuse (sur minerai)",
            BuildingKind::Furnace => "Fonderie",
            BuildingKind::GearAssembler => "Assembleur d'engrenages",
            BuildingKind::CircuitAssembler => "Assembleur de circuits",
            BuildingKind::Chest => "Coffre",
        }
    }

    /// Fabrique le bâtiment. `ore` = minerai présent sous la tuile (pour la foreuse).
    /// Renvoie `None` si les conditions de construction ne sont pas remplies.
    pub fn create(self, dir: Dir, ore: Option<Item>) -> Option<Box<dyn Building>> {
        let building: Box<dyn Building> = match self {
            BuildingKind::Belt => Box::new(Belt::new(dir)),
            BuildingKind::Miner => Box::new(Miner::new(dir, ore?)),
            BuildingKind::Furnace => Box::new(Crafter::new(
                self,
                dir,
                recipes::SMELTING,
                Color::new(1.0, 0.45, 0.10, 1.0),
            )),
            BuildingKind::GearAssembler => Box::new(Crafter::new(
                self,
                dir,
                recipes::GEAR,
                Color::new(0.95, 0.85, 0.30, 1.0),
            )),
            BuildingKind::CircuitAssembler => Box::new(Crafter::new(
                self,
                dir,
                recipes::CIRCUIT,
                Color::new(0.25, 0.85, 0.45, 1.0),
            )),
            BuildingKind::Chest => Box::new(Chest::new()),
        };
        Some(building)
    }
}
