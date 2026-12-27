//! L'arbre technologique : des données pures. Trois paliers selon les packs de science demandés.

use crate::building::BuildingKind;
use crate::item::Item;
use crate::recipes::RecipeId;

pub const TECH_COUNT: usize = 29;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TechId {
    // Palier 1 : science rouge
    Logistics,
    FastBelts,
    Sorting,
    Steelmaking,
    HandMining,
    Backpack,
    Boots,
    MiningI,
    SmeltingI,
    BlueScience,
    Electricity,
    Electronics,
    // Palier 2 : + science bleue
    ElectricFurnace,
    ElectricMining,
    MiningII,
    AssemblyII,
    Reach,
    Petrochemistry,
    SolarEnergy,
    Batteries,
    Microprocessors,
    PowerEfficiency,
    Backpack2,
    PurpleScience,
    // Palier 3 : + science violette
    MiningIII,
    AssemblyIII,
    Exoskeleton,
    SpaceIndustry,
    SpaceProgram,
}

pub enum Effect {
    UnlockBuilding(BuildingKind),
    UnlockRecipe(RecipeId),
    MinerSpeed(f32),
    CrafterSpeed(f32),
    HandMining(f32),
    PlayerSpeed(f32),
    Reach(f32),
    Backpack(u32),
    PowerOutput(f32),
}

pub struct TechDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub cost: &'static [(Item, u32)],
    pub requires: &'static [TechId],
    pub effects: &'static [Effect],
}

impl TechDef {
    /// 1 = science rouge seule, 2 = avec bleue, 3 = avec violette.
    pub fn tier(&self) -> usize {
        if self.cost.iter().any(|&(i, _)| i == Item::PurplePack) {
            3
        } else if self.cost.iter().any(|&(i, _)| i == Item::BluePack) {
            2
        } else {
            1
        }
    }
}

const R: Item = Item::RedPack;
const B: Item = Item::BluePack;
const P: Item = Item::PurplePack;

/// Indexé par `TechId as usize` : garder le même ordre que l'enum.
pub static TECHS: [TechDef; TECH_COUNT] = [
    // ------------------------------------------------------------ Palier 1
    TechDef {
        name: "Logistique",
        desc: "Débloque le routeur, le croisement et la passerelle (pour traverser l'eau).",
        cost: &[(R, 10)],
        requires: &[],
        effects: &[
            Effect::UnlockBuilding(BuildingKind::Router),
            Effect::UnlockBuilding(BuildingKind::Junction),
            Effect::UnlockBuilding(BuildingKind::Bridge),
        ],
    },
    TechDef {
        name: "Convoyeurs rapides",
        desc: "Débloque le convoyeur rapide (2x plus véloce).",
        cost: &[(R, 20)],
        requires: &[TechId::Logistics],
        effects: &[Effect::UnlockBuilding(BuildingKind::FastBelt)],
    },
    TechDef {
        name: "Tri sélectif",
        desc: "Débloque le trieur configurable.",
        cost: &[(R, 25)],
        requires: &[TechId::Logistics],
        effects: &[Effect::UnlockBuilding(BuildingKind::Sorter)],
    },
    TechDef {
        name: "Sidérurgie",
        desc: "Les fonderies produisent de l'acier (2 fer + 1 charbon).",
        cost: &[(R, 15)],
        requires: &[],
        effects: &[Effect::UnlockRecipe(RecipeId::MakeSteel)],
    },
    TechDef {
        name: "Pioche renforcée",
        desc: "+50% de vitesse de minage à la main.",
        cost: &[(R, 10)],
        requires: &[],
        effects: &[Effect::HandMining(0.5)],
    },
    TechDef {
        name: "Sac à dos",
        desc: "+100 de capacité par type d'objet.",
        cost: &[(R, 15)],
        requires: &[],
        effects: &[Effect::Backpack(100)],
    },
    TechDef {
        name: "Bottes de marche",
        desc: "+30% de vitesse de déplacement.",
        cost: &[(R, 20)],
        requires: &[],
        effects: &[Effect::PlayerSpeed(0.3)],
    },
    TechDef {
        name: "Foreuses optimisées",
        desc: "+50% de vitesse pour les foreuses.",
        cost: &[(R, 20)],
        requires: &[],
        effects: &[Effect::MinerSpeed(0.5)],
    },
    TechDef {
        name: "Machines optimisées",
        desc: "+50% de vitesse pour fonderies, assembleurs et labos.",
        cost: &[(R, 25)],
        requires: &[TechId::Steelmaking],
        effects: &[Effect::CrafterSpeed(0.5)],
    },
    TechDef {
        name: "Science bleue",
        desc: "Débloque l'assemblage des packs bleus.",
        cost: &[(R, 30)],
        requires: &[TechId::Steelmaking],
        effects: &[Effect::UnlockRecipe(RecipeId::BluePack)],
    },
    TechDef {
        name: "Électricité",
        desc: "Poteaux électriques et générateurs à charbon : de quoi alimenter les machines avancées.",
        cost: &[(R, 25)],
        requires: &[TechId::Steelmaking],
        effects: &[
            Effect::UnlockBuilding(BuildingKind::PowerPole),
            Effect::UnlockBuilding(BuildingKind::Generator),
        ],
    },
    TechDef {
        name: "Électronique",
        desc: "Verre et silicium dans les fonderies, et lampadaires pour la nuit.",
        cost: &[(R, 30)],
        requires: &[TechId::Electricity],
        effects: &[
            Effect::UnlockRecipe(RecipeId::SmeltGlass),
            Effect::UnlockRecipe(RecipeId::SmeltSilicon),
            Effect::UnlockBuilding(BuildingKind::Lamp),
        ],
    },
    // ------------------------------------------------------------ Palier 2
    TechDef {
        name: "Fonderie électrique",
        desc: "Fonderie 2x plus rapide, alimentée en électricité.",
        cost: &[(R, 40), (B, 20)],
        requires: &[TechId::BlueScience, TechId::Electricity],
        effects: &[Effect::UnlockBuilding(BuildingKind::ElectricFurnace)],
    },
    TechDef {
        name: "Forage électrique",
        desc: "Foreuse électrique : 3x plus rapide, alimentée en électricité.",
        cost: &[(R, 40), (B, 25)],
        requires: &[TechId::MiningI, TechId::Electricity],
        effects: &[Effect::UnlockBuilding(BuildingKind::ElectricMiner)],
    },
    TechDef {
        name: "Foreuses de précision",
        desc: "+100% de vitesse pour les foreuses.",
        cost: &[(R, 40), (B, 30)],
        requires: &[TechId::MiningI, TechId::BlueScience],
        effects: &[Effect::MinerSpeed(1.0)],
    },
    TechDef {
        name: "Assemblage avancé",
        desc: "+75% de vitesse pour les machines.",
        cost: &[(R, 40), (B, 40)],
        requires: &[TechId::SmeltingI, TechId::BlueScience],
        effects: &[Effect::CrafterSpeed(0.75)],
    },
    TechDef {
        name: "Bras télescopiques",
        desc: "+5 de portée pour construire et miner.",
        cost: &[(R, 30), (B, 10)],
        requires: &[TechId::BlueScience],
        effects: &[Effect::Reach(5.0)],
    },
    TechDef {
        name: "Pétrochimie",
        desc: "Raffinerie : le pétrole brut devient plastique et carburant.",
        cost: &[(R, 50), (B, 30)],
        requires: &[TechId::Electricity, TechId::BlueScience],
        effects: &[
            Effect::UnlockBuilding(BuildingKind::Refinery),
            Effect::UnlockRecipe(RecipeId::MakePlastic),
            Effect::UnlockRecipe(RecipeId::MakeFuel),
        ],
    },
    TechDef {
        name: "Énergie solaire",
        desc: "Panneaux solaires : gratuits, mais seulement de jour.",
        cost: &[(R, 50), (B, 40)],
        requires: &[TechId::Electronics, TechId::BlueScience],
        effects: &[Effect::UnlockBuilding(BuildingKind::SolarPanel)],
    },
    TechDef {
        name: "Batteries",
        desc: "Batterie et accumulateur : stockez l'électricité pour la nuit.",
        cost: &[(R, 40), (B, 40)],
        requires: &[TechId::Electronics, TechId::Petrochemistry],
        effects: &[
            Effect::UnlockBuilding(BuildingKind::Accumulator),
            Effect::UnlockRecipe(RecipeId::MakeBattery),
        ],
    },
    TechDef {
        name: "Microprocesseurs",
        desc: "Processeurs et assembleur avancé (2x plus rapide, électrique).",
        cost: &[(R, 60), (B, 50)],
        requires: &[TechId::Electronics, TechId::Petrochemistry],
        effects: &[
            Effect::UnlockBuilding(BuildingKind::AdvancedAssembler),
            Effect::UnlockRecipe(RecipeId::MakeProcessor),
        ],
    },
    TechDef {
        name: "Rendement électrique",
        desc: "+50% de production pour générateurs et panneaux solaires.",
        cost: &[(R, 60), (B, 40)],
        requires: &[TechId::Electricity, TechId::BlueScience],
        effects: &[Effect::PowerOutput(0.5)],
    },
    TechDef {
        name: "Sac à dos II",
        desc: "+200 de capacité par type d'objet.",
        cost: &[(R, 40), (B, 20)],
        requires: &[TechId::Backpack, TechId::BlueScience],
        effects: &[Effect::Backpack(200)],
    },
    TechDef {
        name: "Science violette",
        desc: "Débloque l'assemblage des packs violets.",
        cost: &[(R, 60), (B, 60)],
        requires: &[TechId::Microprocessors, TechId::Batteries],
        effects: &[Effect::UnlockRecipe(RecipeId::PurplePack)],
    },
    // ------------------------------------------------------------ Palier 3
    TechDef {
        name: "Forage industriel",
        desc: "+150% de vitesse pour les foreuses.",
        cost: &[(R, 80), (B, 60), (P, 40)],
        requires: &[TechId::MiningII, TechId::PurpleScience],
        effects: &[Effect::MinerSpeed(1.5)],
    },
    TechDef {
        name: "Production de masse",
        desc: "+100% de vitesse pour les machines.",
        cost: &[(R, 80), (B, 60), (P, 40)],
        requires: &[TechId::AssemblyII, TechId::PurpleScience],
        effects: &[Effect::CrafterSpeed(1.0)],
    },
    TechDef {
        name: "Exosquelette",
        desc: "+40% de vitesse de déplacement et +5 de portée.",
        cost: &[(R, 60), (B, 60), (P, 30)],
        requires: &[TechId::Boots, TechId::PurpleScience],
        effects: &[Effect::PlayerSpeed(0.4), Effect::Reach(5.0)],
    },
    TechDef {
        name: "Industrie spatiale",
        desc: "Débloque la fabrication de pièces de fusée.",
        cost: &[(R, 100), (B, 100), (P, 60)],
        requires: &[TechId::PurpleScience, TechId::Petrochemistry],
        effects: &[Effect::UnlockRecipe(RecipeId::RocketPart)],
    },
    TechDef {
        name: "Programme spatial",
        desc: "Débloque le pas de tir. Objectif final : lancer la fusée !",
        cost: &[(R, 150), (B, 150), (P, 100)],
        requires: &[TechId::SpaceIndustry, TechId::MiningIII, TechId::AssemblyIII],
        effects: &[Effect::UnlockBuilding(BuildingKind::LaunchPad)],
    },
];

impl TechId {
    pub fn def(self) -> &'static TechDef {
        &TECHS[self as usize]
    }

    pub const ALL: [TechId; TECH_COUNT] = [
        TechId::Logistics,
        TechId::FastBelts,
        TechId::Sorting,
        TechId::Steelmaking,
        TechId::HandMining,
        TechId::Backpack,
        TechId::Boots,
        TechId::MiningI,
        TechId::SmeltingI,
        TechId::BlueScience,
        TechId::Electricity,
        TechId::Electronics,
        TechId::ElectricFurnace,
        TechId::ElectricMining,
        TechId::MiningII,
        TechId::AssemblyII,
        TechId::Reach,
        TechId::Petrochemistry,
        TechId::SolarEnergy,
        TechId::Batteries,
        TechId::Microprocessors,
        TechId::PowerEfficiency,
        TechId::Backpack2,
        TechId::PurpleScience,
        TechId::MiningIII,
        TechId::AssemblyIII,
        TechId::Exoskeleton,
        TechId::SpaceIndustry,
        TechId::SpaceProgram,
    ];
}
