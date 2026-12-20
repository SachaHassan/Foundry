//! Recettes : des données pures, sans logique.

use crate::item::Item;

pub const RECIPE_COUNT: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecipeId {
    SmeltIron,
    SmeltCopper,
    MakeSteel,
    Gear,
    Circuit,
    RedPack,
    BluePack,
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
    Recipe { name: "Acier", inputs: &[(Item::IronPlate, 2), (Item::Coal, 1)], output: Item::Steel, time: 4.0 },
    Recipe { name: "Engrenage", inputs: &[(Item::IronPlate, 2)], output: Item::Gear, time: 1.0 },
    Recipe { name: "Circuit", inputs: &[(Item::IronPlate, 1), (Item::CopperPlate, 3)], output: Item::Circuit, time: 2.0 },
    Recipe { name: "Pack rouge", inputs: &[(Item::CopperPlate, 1), (Item::Gear, 1)], output: Item::RedPack, time: 4.0 },
    Recipe { name: "Pack bleu", inputs: &[(Item::Circuit, 2), (Item::Steel, 1)], output: Item::BluePack, time: 6.0 },
];

impl RecipeId {
    pub const ALL: [RecipeId; RECIPE_COUNT] = [
        RecipeId::SmeltIron,
        RecipeId::SmeltCopper,
        RecipeId::MakeSteel,
        RecipeId::Gear,
        RecipeId::Circuit,
        RecipeId::RedPack,
        RecipeId::BluePack,
    ];

    pub fn data(self) -> &'static Recipe {
        &RECIPES[self as usize]
    }
}

/// Recettes que les fonderies savent traiter (choix automatique).
pub const FURNACE_POOL: &[RecipeId] = &[RecipeId::SmeltIron, RecipeId::SmeltCopper, RecipeId::MakeSteel];
/// Recettes sélectionnables dans un assembleur.
pub const ASSEMBLER_POOL: &[RecipeId] = &[RecipeId::Gear, RecipeId::Circuit, RecipeId::RedPack, RecipeId::BluePack];
/// Recettes fabricables à la main par le joueur.
pub const HAND_POOL: &[RecipeId] = &[RecipeId::Gear, RecipeId::Circuit];
