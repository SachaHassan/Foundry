//! Bâtiments : un trait commun, une struct par type, une fabrique centrale.

mod belt;
mod chest;
mod crafter;
mod inspect;
mod lab;
mod launchpad;
mod logistics;
mod miner;
mod power;
mod structure;

pub use inspect::{Action, FilterPick, Inspect, RecipePick};

use crate::direction::Dir;
use crate::item::{Inventory, Item};
use crate::research::Rules;
use crate::save::{Out, Tokens};
use belt::Belt;
use chest::Chest;
use crafter::Crafter;
use lab::Lab;
use launchpad::LaunchPad;
use logistics::{Junction, Router, Sorter};
use crate::iso::Tile;
use miner::Miner;
use power::{Accumulator, Generator, Lamp, PowerPole, SolarPanel};
use structure::Wall;

pub use structure::draw_surface;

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

    // --- Électricité (voir `world/power.rs` pour le calcul des réseaux) ---

    /// Consommateur : puissance demandée en ce moment (kW).
    fn power_demand(&self) -> f32 {
        0.0
    }
    /// Producteur : puissance disponible en ce moment (kW).
    fn power_capacity(&self, _rules: &Rules) -> f32 {
        0.0
    }
    /// Consommateur : taux d'alimentation reçu (0 = rien, 1 = pleine puissance).
    fn set_power(&mut self, _satisfaction: f32) {}
    /// Producteur : part de sa capacité réellement utilisée (sert à consommer le combustible).
    fn set_load(&mut self, _load: f32, _dt: f32) {}
    /// Accumulateur : (énergie stockée, capacité) en kW·s.
    fn energy(&self) -> (f32, f32) {
        (0.0, 0.0)
    }
    fn add_energy(&mut self, _delta: f32) {}
    /// Rayon lumineux en tuiles (visible la nuit).
    fn light_radius(&self) -> f32 {
        0.0
    }
    /// Pas de tir : la fusée est-elle partie ?
    fn launched(&self) -> bool {
        false
    }

    /// Sauvegarde : écrit l'état propre au bâtiment (après x, y, type, direction).
    fn save_state(&self, _out: &mut Out) {}
    /// Chargement : relit exactement ce que `save_state` a écrit.
    fn load_state(&mut self, _t: &mut Tokens<'_>) {}

    /// Dessin isométrique : uniquement via les primitives de `Tile` (aucune notion de caméra).
    fn draw(&self, t: &Tile, time: f32);
}

/// Rôle d'un bâtiment dans un réseau électrique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerRole {
    None,
    Pole,
    Consumer,
    Producer,
    Storage,
}

/// Surfaces posées au sol, sous les autres bâtiments : elles ne sont pas des `Building`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Floor,
    Bridge,
}

impl Surface {
    pub fn kind(self) -> BuildingKind {
        match self {
            Surface::Floor => BuildingKind::Floor,
            Surface::Bridge => BuildingKind::Bridge,
        }
    }
}

/// Onglets de la barre de construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Logistics,
    Production,
    Power,
    Facilities,
    Construction,
}

impl Category {
    pub const ALL: [Category; 5] = [
        Category::Logistics,
        Category::Production,
        Category::Power,
        Category::Facilities,
        Category::Construction,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::Logistics => "Logistique",
            Category::Production => "Production",
            Category::Power => "Énergie",
            Category::Facilities => "Installations",
            Category::Construction => "Construction",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildingKind {
    // Logistique
    Belt,
    FastBelt,
    Router,
    Sorter,
    Junction,
    Chest,
    // Production
    Miner,
    ElectricMiner,
    Furnace,
    ElectricFurnace,
    Assembler,
    AdvancedAssembler,
    Refinery,
    // Énergie
    PowerPole,
    Generator,
    SolarPanel,
    Accumulator,
    Lamp,
    // Installations
    Lab,
    LaunchPad,
    // Construction
    Wall,
    Floor,
    Bridge,
}

impl BuildingKind {
    pub const COUNT: usize = 23;
    pub const ALL: [BuildingKind; 23] = [
        BuildingKind::Belt,
        BuildingKind::FastBelt,
        BuildingKind::Router,
        BuildingKind::Sorter,
        BuildingKind::Junction,
        BuildingKind::Chest,
        BuildingKind::Miner,
        BuildingKind::ElectricMiner,
        BuildingKind::Furnace,
        BuildingKind::ElectricFurnace,
        BuildingKind::Assembler,
        BuildingKind::AdvancedAssembler,
        BuildingKind::Refinery,
        BuildingKind::PowerPole,
        BuildingKind::Generator,
        BuildingKind::SolarPanel,
        BuildingKind::Accumulator,
        BuildingKind::Lamp,
        BuildingKind::Lab,
        BuildingKind::LaunchPad,
        BuildingKind::Wall,
        BuildingKind::Floor,
        BuildingKind::Bridge,
    ];

    pub fn category(self) -> Category {
        match self {
            BuildingKind::Belt
            | BuildingKind::FastBelt
            | BuildingKind::Router
            | BuildingKind::Sorter
            | BuildingKind::Junction
            | BuildingKind::Chest => Category::Logistics,
            BuildingKind::Miner
            | BuildingKind::ElectricMiner
            | BuildingKind::Furnace
            | BuildingKind::ElectricFurnace
            | BuildingKind::Assembler
            | BuildingKind::AdvancedAssembler
            | BuildingKind::Refinery => Category::Production,
            BuildingKind::PowerPole
            | BuildingKind::Generator
            | BuildingKind::SolarPanel
            | BuildingKind::Accumulator
            | BuildingKind::Lamp => Category::Power,
            BuildingKind::Lab | BuildingKind::LaunchPad => Category::Facilities,
            BuildingKind::Wall | BuildingKind::Floor | BuildingKind::Bridge => Category::Construction,
        }
    }

    pub fn power_role(self) -> PowerRole {
        match self {
            BuildingKind::PowerPole => PowerRole::Pole,
            BuildingKind::Generator | BuildingKind::SolarPanel => PowerRole::Producer,
            BuildingKind::Accumulator => PowerRole::Storage,
            BuildingKind::ElectricMiner
            | BuildingKind::ElectricFurnace
            | BuildingKind::AdvancedAssembler
            | BuildingKind::Refinery
            | BuildingKind::Lamp
            | BuildingKind::LaunchPad => PowerRole::Consumer,
            _ => PowerRole::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            BuildingKind::Belt => "Convoyeur",
            BuildingKind::FastBelt => "Convoyeur rapide",
            BuildingKind::Router => "Routeur",
            BuildingKind::Sorter => "Trieur",
            BuildingKind::Junction => "Croisement",
            BuildingKind::Chest => "Coffre",
            BuildingKind::Miner => "Foreuse",
            BuildingKind::ElectricMiner => "Foreuse électrique",
            BuildingKind::Furnace => "Fonderie",
            BuildingKind::ElectricFurnace => "Fonderie électrique",
            BuildingKind::Assembler => "Assembleur",
            BuildingKind::AdvancedAssembler => "Assembleur avancé",
            BuildingKind::Refinery => "Raffinerie",
            BuildingKind::PowerPole => "Poteau électrique",
            BuildingKind::Generator => "Générateur",
            BuildingKind::SolarPanel => "Panneau solaire",
            BuildingKind::Accumulator => "Accumulateur",
            BuildingKind::Lamp => "Lampadaire",
            BuildingKind::Lab => "Laboratoire",
            BuildingKind::LaunchPad => "Pas de tir",
            BuildingKind::Wall => "Mur",
            BuildingKind::Floor => "Sol (dalle)",
            BuildingKind::Bridge => "Passerelle",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            BuildingKind::Belt => "Transporte les objets. Reçoit par l'arrière et les côtés.",
            BuildingKind::FastBelt => "Convoyeur plus de 2 fois plus rapide.",
            BuildingKind::Router => "Répartit les objets vers les 3 autres côtés, à tour de rôle.",
            BuildingKind::Sorter => "L'objet du filtre va tout droit, les autres partent sur les côtés.",
            BuildingKind::Junction => "Croise deux convoyeurs sans mélanger les flux.",
            BuildingKind::Chest => "Stocke des objets. Peut les expulser vers l'avant (réglable).",
            BuildingKind::Miner => "Extrait du minerai sans fin. À poser sur un gisement.",
            BuildingKind::ElectricMiner => "Foreuse 3 fois plus rapide. Demande de l'électricité (90 kW).",
            BuildingKind::Furnace => "Fond minerais, sable et pierre. Accepte par toutes les faces.",
            BuildingKind::ElectricFurnace => "Fonderie 2 fois plus rapide. Demande de l'électricité (90 kW).",
            BuildingKind::Assembler => "Fabrique la recette choisie. Cliquez dessus pour la régler.",
            BuildingKind::AdvancedAssembler => "2 fois plus rapide et sait tout fabriquer. Électricité : 150 kW.",
            BuildingKind::Refinery => "Transforme le pétrole en plastique et carburant. Électricité : 120 kW.",
            BuildingKind::PowerPole => "Relie les machines au réseau : bâtiments à 4,5 tuiles, autres poteaux à 7,5.",
            BuildingKind::Generator => "Brûle du charbon ou du carburant pour produire 120 kW. Alimentez-le par convoyeur.",
            BuildingKind::SolarPanel => "Produit 40 kW, mais seulement de jour. Sans combustible.",
            BuildingKind::Accumulator => "Stocke l'excédent d'électricité et le restitue en cas de manque (nuit, pic).",
            BuildingKind::Lamp => "Éclaire les alentours la nuit. Électricité : 6 kW.",
            BuildingKind::Lab => "Consomme des packs de science pour la recherche (touche T).",
            BuildingKind::LaunchPad => "Livrez-lui des pièces de fusée et du carburant : le lancement est l'objectif final.",
            BuildingKind::Wall => "Bloque le passage. Devient transparent quand vous êtes derrière.",
            BuildingKind::Floor => "Dalle posée au sol : on peut construire dessus. Pas sur un gisement.",
            BuildingKind::Bridge => "Se pose sur l'eau : on peut y marcher et y construire.",
        }
    }

    pub fn cost(self) -> &'static [(Item, u32)] {
        match self {
            BuildingKind::Belt => &[(Item::IronPlate, 1)],
            BuildingKind::FastBelt => &[(Item::IronPlate, 2), (Item::Gear, 1)],
            BuildingKind::Router => &[(Item::IronPlate, 3), (Item::Gear, 1)],
            BuildingKind::Sorter => &[(Item::IronPlate, 2), (Item::Circuit, 2)],
            BuildingKind::Junction => &[(Item::IronPlate, 3)],
            BuildingKind::Chest => &[(Item::IronPlate, 4)],
            BuildingKind::Miner => &[(Item::IronPlate, 4), (Item::Gear, 2)],
            BuildingKind::ElectricMiner => &[(Item::IronPlate, 10), (Item::Gear, 6), (Item::Circuit, 6), (Item::Steel, 4)],
            BuildingKind::Furnace => &[(Item::Stone, 5)],
            BuildingKind::ElectricFurnace => &[(Item::Steel, 8), (Item::Brick, 10), (Item::Circuit, 4)],
            BuildingKind::Assembler => &[(Item::IronPlate, 5), (Item::Gear, 3), (Item::Circuit, 3)],
            BuildingKind::AdvancedAssembler => &[(Item::Steel, 10), (Item::Circuit, 10), (Item::Processor, 4), (Item::Gear, 10)],
            BuildingKind::Refinery => &[(Item::Steel, 10), (Item::Brick, 10), (Item::Circuit, 5), (Item::Gear, 10)],
            BuildingKind::PowerPole => &[(Item::IronPlate, 1), (Item::CopperPlate, 2)],
            BuildingKind::Generator => &[(Item::IronPlate, 10), (Item::Gear, 5), (Item::Brick, 10)],
            BuildingKind::SolarPanel => &[(Item::Silicon, 6), (Item::Glass, 6), (Item::Circuit, 6), (Item::Steel, 5)],
            BuildingKind::Accumulator => &[(Item::Battery, 5), (Item::IronPlate, 5), (Item::CopperPlate, 5)],
            BuildingKind::Lamp => &[(Item::IronPlate, 2), (Item::Glass, 2), (Item::CopperPlate, 1)],
            BuildingKind::Lab => &[(Item::IronPlate, 6), (Item::Gear, 4), (Item::Circuit, 4)],
            BuildingKind::LaunchPad => &[(Item::Steel, 40), (Item::Processor, 20), (Item::Plastic, 20), (Item::Brick, 30)],
            BuildingKind::Wall => &[(Item::Stone, 4)],
            BuildingKind::Floor => &[(Item::Stone, 1)],
            BuildingKind::Bridge => &[(Item::IronPlate, 2)],
        }
    }

    /// Faut-il une direction (et peut-on pivoter le bâtiment une fois posé) ?
    pub fn rotatable(self) -> bool {
        matches!(
            self,
            BuildingKind::Belt
                | BuildingKind::FastBelt
                | BuildingKind::Sorter
                | BuildingKind::Chest
                | BuildingKind::Miner
                | BuildingKind::ElectricMiner
                | BuildingKind::Furnace
                | BuildingKind::ElectricFurnace
                | BuildingKind::Assembler
                | BuildingKind::AdvancedAssembler
                | BuildingKind::Refinery
        )
    }

    pub fn casts_shadow(self) -> bool {
        !matches!(self, BuildingKind::Belt | BuildingKind::FastBelt | BuildingKind::Floor | BuildingKind::Bridge)
    }

    /// Surfaces (sol, passerelle) : posées dans une table à part, sous les autres bâtiments.
    pub fn surface(self) -> Option<Surface> {
        match self {
            BuildingKind::Floor => Some(Surface::Floor),
            BuildingKind::Bridge => Some(Surface::Bridge),
            _ => None,
        }
    }

    /// Infranchissable pour le joueur.
    pub fn blocks_movement(self) -> bool {
        matches!(self, BuildingKind::Wall)
    }

    /// Fabrique le bâtiment. `ore` = minerai présent sous la tuile (pour les foreuses).
    /// Renvoie `None` si les conditions de construction ne sont pas remplies.
    pub fn create(self, dir: Dir, ore: Option<Item>) -> Option<Box<dyn Building>> {
        let building: Box<dyn Building> = match self {
            BuildingKind::Belt | BuildingKind::FastBelt => Box::new(Belt::new(self, dir)),
            BuildingKind::Router => Box::new(Router::new()),
            BuildingKind::Sorter => Box::new(Sorter::new(dir)),
            BuildingKind::Junction => Box::new(Junction::new()),
            BuildingKind::Chest => Box::new(Chest::new(dir)),
            BuildingKind::Miner | BuildingKind::ElectricMiner => Box::new(Miner::new(self, dir, ore?)),
            BuildingKind::Furnace => Box::new(Crafter::furnace(self, dir, 1.0)),
            BuildingKind::ElectricFurnace => Box::new(Crafter::furnace(self, dir, 2.0)),
            BuildingKind::Assembler => Box::new(Crafter::assembler(dir)),
            BuildingKind::AdvancedAssembler => Box::new(Crafter::advanced_assembler(dir)),
            BuildingKind::Refinery => Box::new(Crafter::refinery(dir)),
            BuildingKind::PowerPole => Box::new(PowerPole::new()),
            BuildingKind::Generator => Box::new(Generator::new()),
            BuildingKind::SolarPanel => Box::new(SolarPanel::new()),
            BuildingKind::Accumulator => Box::new(Accumulator::new()),
            BuildingKind::Lamp => Box::new(Lamp::new()),
            BuildingKind::Lab => Box::new(Lab::new()),
            BuildingKind::LaunchPad => Box::new(LaunchPad::new()),
            BuildingKind::Wall => Box::new(Wall::new()),
            // Surfaces : pas d'objet `Building`, voir `World::place`.
            BuildingKind::Floor | BuildingKind::Bridge => return None,
        };
        Some(building)
    }
}
