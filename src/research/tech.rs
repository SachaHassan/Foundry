//! L'arbre technologique : des données pures.

use crate::building::BuildingKind;
use crate::item::Item;
use crate::recipes::RecipeId;

pub const TECH_COUNT: usize = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TechId {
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
    SteelFurnace,
    MiningII,
    AssemblyII,
    Reach,
    Rocket,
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
    Victory,
}

pub struct TechDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub cost: &'static [(Item, u32)],
    pub requires: &'static [TechId],
    pub effects: &'static [Effect],
}

const R: Item = Item::RedPack;
const B: Item = Item::BluePack;

/// Indexé par `TechId as usize` : garder le même ordre que l'enum.
pub static TECHS: [TechDef; TECH_COUNT] = [
    TechDef {
        name: "Logistique",
        desc: "Débloque le routeur et le pont (jonction).",
        cost: &[(R, 10)],
        requires: &[],
        effects: &[Effect::UnlockBuilding(BuildingKind::Router), Effect::UnlockBuilding(BuildingKind::Junction)],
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
        name: "Fonderie d'acier",
        desc: "Débloque la fonderie d'acier (2x plus rapide).",
        cost: &[(R, 40), (B, 20)],
        requires: &[TechId::BlueScience],
        effects: &[Effect::UnlockBuilding(BuildingKind::SteelFurnace)],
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
        name: "Programme spatial",
        desc: "Objectif final : lancez la fusée pour gagner !",
        cost: &[(R, 100), (B, 100)],
        requires: &[TechId::MiningII, TechId::AssemblyII],
        effects: &[Effect::Victory],
    },
];

impl TechId {
    pub fn def(self) -> &'static TechDef {
        &TECHS[self as usize]
    }
}

impl TechId {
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
        TechId::SteelFurnace,
        TechId::MiningII,
        TechId::AssemblyII,
        TechId::Reach,
        TechId::Rocket,
    ];
}
