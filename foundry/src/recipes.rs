//! Recettes : des données pures, sans logique.

use crate::item::Item;

pub struct Recipe {
    pub inputs: &'static [(Item, u32)],
    pub output: Item,
    pub time: f32,
}

pub const SMELTING: &[Recipe] = &[
    Recipe { inputs: &[(Item::IronOre, 1)], output: Item::IronPlate, time: 2.0 },
    Recipe { inputs: &[(Item::CopperOre, 1)], output: Item::CopperPlate, time: 2.0 },
];

pub const GEAR: &[Recipe] = &[Recipe {
    inputs: &[(Item::IronPlate, 2)],
    output: Item::Gear,
    time: 1.5,
}];

pub const CIRCUIT: &[Recipe] = &[Recipe {
    inputs: &[(Item::IronPlate, 1), (Item::CopperPlate, 3)],
    output: Item::Circuit,
    time: 2.5,
}];
