//! Bâtiments : un trait commun, une struct par type, une fabrique centrale.

mod belt;
mod chest;
mod crafter;
mod inspect;
mod lab;
mod logistics;
mod miner;

pub use inspect::{Action, FilterPick, Inspect, RecipePick};

use crate::direction::Dir;
use crate::item::{Inventory, Item};
use crate::research::Rules;
use crate::save::{Out, Tokens};
use belt::Belt;
use chest::Chest;
use crafter::Crafter;
use lab::Lab;
use logistics::{Junction, Router, Sorter};
use crate::iso::Tile;
use miner::Miner;

/// Comportement commun à tous les bâtiments (1 bâtiment = 1 tuile).
pub trait Building {
    fn kind(&self) -> BuildingKind;
    fn dir(&self) -> Dir;
    fn set_dir(&mut self, _dir: Dir) {}

    /// Avance la simulation de `dt` secondes.
    fn update(&mut self, dt: f32, rules: &Rules);

    /// Item prêt à sortir et direction de sortie souhaitée, sans le retirer.
    fn peek_output(&self) -> Option<(Item, Dir)> {
        None
    }
    /// Retire l'item prêt à sortir (appelé après un transfert réussi).
    fn pop_output(&mut self) -> Option<Item> {
        None
    }
    /// Appelé quand la cible a refusé l'item (permet de tourner vers une autre sortie).
    fn output_refused(&mut self) {}
    /// Tente d'insérer un item ; `from` = direction (vue d'ici) de la source.
    fn try_input(&mut self, _item: Item, _from: Dir, _rules: &Rules) -> bool {
        false
    }

    /// Laboratoires : renvoie un pack consommé, à créditer à la recherche en cours.
    fn research_tick(&mut self, _dt: f32, _wanted: &Inventory, _rules: &Rules) -> Option<Item> {
        None
    }
    /// Foreuses : appelé quand le gisement est épuisé.
    fn set_active(&mut self, _active: bool) {}

    /// Description pour la fenêtre d'inspection (None = non inspectable).
    fn inspect(&self, _rules: &Rules) -> Option<Inspect> {
        None
    }
    fn apply(&mut self, _action: Action, _player: &mut Inventory, _rules: &Rules) {}
    /// Vide le contenu du bâtiment (pour le rendre au joueur quand on le démonte).
    fn drain(&mut self) -> Inventory {
        Inventory::default()
    }

    /// Consommateurs (machines, labos) : aspirent activement dans les convoyeurs voisins.
    fn can_pull(&self) -> bool {
        false
    }
    /// Items qu'on peut aspirer de ce bâtiment par un voisin qui lui fait face (`toward`).
    fn pullable(&self, _toward: Dir) -> Vec<Item> {
        Vec::new()
    }
    /// Retire un item aspiré (appelé après une insertion réussie chez le voisin).
    fn take_item(&mut self, _item: Item) {}

    /// Sauvegarde : écrit l'état propre au bâtiment (après x, y, type, direction).
    fn save_state(&self, _out: &mut Out) {}
    /// Chargement : relit exactement ce que `save_state` a écrit.
    fn load_state(&mut self, _t: &mut Tokens<'_>) {}

    /// Dessin isométrique : uniquement via les primitives de `Tile` (aucune notion de caméra).
    fn draw(&self, t: &Tile, time: f32);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildingKind {
    Belt,
    FastBelt,
    Router,
    Sorter,
    Junction,
    Miner,
    Furnace,
    SteelFurnace,
    Assembler,
    Chest,
    Lab,
}

impl BuildingKind {
    pub const COUNT: usize = 11;
    pub const ALL: [BuildingKind; 11] = [
        BuildingKind::Belt,
        BuildingKind::FastBelt,
        BuildingKind::Router,
        BuildingKind::Sorter,
        BuildingKind::Junction,
        BuildingKind::Miner,
        BuildingKind::Furnace,
        BuildingKind::SteelFurnace,
        BuildingKind::Assembler,
        BuildingKind::Chest,
        BuildingKind::Lab,
    ];

    pub fn label(self) -> &'static str {
        match self {
            BuildingKind::Belt => "Convoyeur",
            BuildingKind::FastBelt => "Convoyeur rapide",
            BuildingKind::Router => "Routeur",
            BuildingKind::Sorter => "Trieur",
            BuildingKind::Junction => "Pont",
            BuildingKind::Miner => "Foreuse",
            BuildingKind::Furnace => "Fonderie",
            BuildingKind::SteelFurnace => "Fonderie d'acier",
            BuildingKind::Assembler => "Assembleur",
            BuildingKind::Chest => "Coffre",
            BuildingKind::Lab => "Laboratoire",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            BuildingKind::Belt => "Transporte les objets. Reçoit par l'arrière et les côtés.",
            BuildingKind::FastBelt => "Convoyeur plus de 2 fois plus rapide.",
            BuildingKind::Router => "Répartit les objets vers les 3 autres côtés, à tour de rôle.",
            BuildingKind::Sorter => "L'objet du filtre va tout droit, les autres partent sur les côtés.",
            BuildingKind::Junction => "Croise deux convoyeurs sans mélanger les flux.",
            BuildingKind::Miner => "Extrait du minerai sans fin. À poser sur un gisement.",
            BuildingKind::Furnace => "Fond les minerais en plaques. Accepte par toutes les faces.",
            BuildingKind::SteelFurnace => "Fonderie 2 fois plus rapide.",
            BuildingKind::Assembler => "Fabrique la recette choisie. Cliquez dessus pour la régler.",
            BuildingKind::Chest => "Stocke des objets. Peut les expulser vers l'avant (réglable).",
            BuildingKind::Lab => "Consomme des packs de science pour la recherche (touche T).",
        }
    }

    pub fn cost(self) -> &'static [(Item, u32)] {
        match self {
            BuildingKind::Belt => &[(Item::IronPlate, 1)],
            BuildingKind::FastBelt => &[(Item::IronPlate, 2), (Item::Gear, 1)],
            BuildingKind::Router => &[(Item::IronPlate, 3), (Item::Gear, 1)],
            BuildingKind::Sorter => &[(Item::IronPlate, 2), (Item::Circuit, 2)],
            BuildingKind::Junction => &[(Item::IronPlate, 3)],
            BuildingKind::Miner => &[(Item::IronPlate, 4), (Item::Gear, 2)],
            BuildingKind::Furnace => &[(Item::Stone, 5)],
            BuildingKind::SteelFurnace => &[(Item::Steel, 6), (Item::Stone, 10)],
            BuildingKind::Assembler => &[(Item::IronPlate, 5), (Item::Gear, 3), (Item::Circuit, 3)],
            BuildingKind::Chest => &[(Item::IronPlate, 4)],
            BuildingKind::Lab => &[(Item::IronPlate, 6), (Item::Gear, 4), (Item::Circuit, 4)],
        }
    }

    /// Faut-il une direction (et peut-on pivoter le bâtiment une fois posé) ?
    pub fn rotatable(self) -> bool {
        !matches!(self, BuildingKind::Router | BuildingKind::Junction | BuildingKind::Lab)
    }

    pub fn casts_shadow(self) -> bool {
        !matches!(self, BuildingKind::Belt | BuildingKind::FastBelt)
    }

    /// Fabrique le bâtiment. `ore` = minerai présent sous la tuile (pour la foreuse).
    /// Renvoie `None` si les conditions de construction ne sont pas remplies.
    pub fn create(self, dir: Dir, ore: Option<Item>) -> Option<Box<dyn Building>> {
        let building: Box<dyn Building> = match self {
            BuildingKind::Belt | BuildingKind::FastBelt => Box::new(Belt::new(self, dir)),
            BuildingKind::Router => Box::new(Router::new()),
            BuildingKind::Sorter => Box::new(Sorter::new(dir)),
            BuildingKind::Junction => Box::new(Junction::new()),
            BuildingKind::Miner => Box::new(Miner::new(dir, ore?)),
            BuildingKind::Furnace => Box::new(Crafter::furnace(self, dir, 1.0)),
            BuildingKind::SteelFurnace => Box::new(Crafter::furnace(self, dir, 2.0)),
            BuildingKind::Assembler => Box::new(Crafter::assembler(dir)),
            BuildingKind::Chest => Box::new(Chest::new(dir)),
            BuildingKind::Lab => Box::new(Lab::new()),
        };
        Some(building)
    }
}
