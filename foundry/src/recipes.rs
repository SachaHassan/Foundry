//! Recettes : des données pures, sans logique.

use crate::item::Item;

pub const RECIPE_COUNT: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecipeId {
    SmeltIron,
    SmeltCopper,
    SmeltBrick,
    SmeltGlass,
    SmeltSilicon,
    MakeSteel,
    MakePlastic,
    MakeFuel,
    Gear,
    Circuit,
    MakeBattery,
    MakeProcessor,
    RedPack,
    BluePack,
    PurplePack,
    RocketPart,
}

pub struct Recipe {
    pub name: &'static str,
    pub inputs: &'static [(Item, u32)],
    pub output: Item,
    pub time: f32,
}

/// Indexé par `RecipeId as usize` : garder le même ordre que l'enum.
pub static RECIPES: [Recipe; RECIPE_COUNT] = [
    Recipe { name: "Fonte du fer", inputs: &[(Item::IronOre, 1)], output: Item::IronPlate, time: 2.5 },
    Recipe { name: "Fonte du cuivre", inputs: &[(Item::CopperOre, 1)], output: Item::CopperPlate, time: 2.5 },
    Recipe { name: "Cuisson de briques", inputs: &[(Item::Stone, 2)], output: Item::Brick, time: 3.0 },
    Recipe { name: "Fonte du verre", inputs: &[(Item::Sand, 2)], output: Item::Glass, time: 3.0 },
    Recipe { name: "Raffinage du silicium", inputs: &[(Item::Sand, 2), (Item::Coal, 1)], output: Item::Silicon, time: 4.0 },
    Recipe { name: "Acier", inputs: &[(Item::IronPlate, 2), (Item::Coal, 1)], output: Item::Steel, time: 4.0 },
    Recipe { name: "Plastique", inputs: &[(Item::Oil, 1), (Item::Coal, 1)], output: Item::Plastic, time: 3.0 },
    Recipe { name: "Carburant", inputs: &[(Item::Oil, 2)], output: Item::Fuel, time: 4.0 },
    Recipe { name: "Engrenage", inputs: &[(Item::IronPlate, 2)], output: Item::Gear, time: 1.0 },
    Recipe { name: "Circuit", inputs: &[(Item::IronPlate, 1), (Item::CopperPlate, 3)], output: Item::Circuit, time: 2.0 },
    Recipe {
        name: "Batterie",
        inputs: &[(Item::IronPlate, 2), (Item::CopperPlate, 2), (Item::Plastic, 1)],
        output: Item::Battery,
        time: 4.0,
    },
    Recipe {
        name: "Processeur",
        inputs: &[(Item::Circuit, 2), (Item::Silicon, 1), (Item::Plastic, 1)],
        output: Item::Processor,
        time: 5.0,
    },
    Recipe { name: "Pack rouge", inputs: &[(Item::CopperPlate, 1), (Item::Gear, 1)], output: Item::RedPack, time: 4.0 },
    Recipe { name: "Pack bleu", inputs: &[(Item::Circuit, 2), (Item::Steel, 1)], output: Item::BluePack, time: 6.0 },
    Recipe {
        name: "Pack violet",
        inputs: &[(Item::Processor, 1), (Item::Battery, 1), (Item::Steel, 1)],
        output: Item::PurplePack,
        time: 8.0,
    },
    Recipe {
        name: "Pièce de fusée",
        inputs: &[(Item::Processor, 2), (Item::Steel, 4), (Item::Fuel, 2)],
        output: Item::RocketPart,
        time: 20.0,
    },
];

impl RecipeId {
    pub const ALL: [RecipeId; RECIPE_COUNT] = [
        RecipeId::SmeltIron,
        RecipeId::SmeltCopper,
        RecipeId::SmeltBrick,
        RecipeId::SmeltGlass,
        RecipeId::SmeltSilicon,
        RecipeId::MakeSteel,
        RecipeId::MakePlastic,
        RecipeId::MakeFuel,
        RecipeId::Gear,
        RecipeId::Circuit,
        RecipeId::MakeBattery,
        RecipeId::MakeProcessor,
        RecipeId::RedPack,
        RecipeId::BluePack,
        RecipeId::PurplePack,
        RecipeId::RocketPart,
    ];

    pub fn data(self) -> &'static Recipe {
        &RECIPES[self as usize]
    }
}

/// Recettes que les fonderies savent traiter (choix automatique).
pub const FURNACE_POOL: &[RecipeId] = &[
    RecipeId::SmeltIron,
    RecipeId::SmeltCopper,
    RecipeId::SmeltBrick,
    RecipeId::SmeltGlass,
    RecipeId::SmeltSilicon,
    RecipeId::MakeSteel,
];
/// Recettes de la raffinerie (choix automatique).
pub const REFINERY_POOL: &[RecipeId] = &[RecipeId::MakePlastic, RecipeId::MakeFuel];
/// Recettes sélectionnables dans un assembleur.
pub const ASSEMBLER_POOL: &[RecipeId] = &[
    RecipeId::Gear,
    RecipeId::Circuit,
    RecipeId::RedPack,
    RecipeId::BluePack,
    RecipeId::MakeBattery,
    RecipeId::MakeProcessor,
];
/// L'assembleur avancé sait tout faire, y compris les recettes les plus lourdes.
pub const ADVANCED_POOL: &[RecipeId] = &[
    RecipeId::Gear,
    RecipeId::Circuit,
    RecipeId::RedPack,
    RecipeId::BluePack,
    RecipeId::MakeBattery,
    RecipeId::MakeProcessor,
    RecipeId::PurplePack,
    RecipeId::RocketPart,
];
/// Recettes fabricables à la main par le joueur.
pub const HAND_POOL: &[RecipeId] = &[RecipeId::Gear, RecipeId::Circuit];
