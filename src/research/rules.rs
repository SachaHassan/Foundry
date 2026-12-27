//! Règles du jeu modifiées par la recherche (déblocages et bonus globaux).

use super::tech::Effect;
use crate::building::BuildingKind;
use crate::config::{BASE_BACKPACK, BASE_REACH};
use crate::recipes::{RecipeId, RECIPE_COUNT};

#[derive(Clone)]
pub struct Rules {
    buildings: [bool; BuildingKind::COUNT],
    recipes: [bool; RECIPE_COUNT],
    pub miner_speed: f32,
    pub crafter_speed: f32,
    pub hand_mining: f32,
    pub player_speed: f32,
    pub reach: f32,
    pub backpack: u32,
    /// Multiplicateur de production des générateurs et panneaux solaires.
    pub power_output: f32,
    /// Ensoleillement courant (0 nuit .. 1 plein jour) ; renseigné par la boucle de simulation.
    pub daylight: f32,
}

impl Rules {
    pub fn base() -> Self {
        let mut rules = Self {
            buildings: [false; BuildingKind::COUNT],
            recipes: [false; RECIPE_COUNT],
            miner_speed: 1.0,
            crafter_speed: 1.0,
            hand_mining: 1.0,
            player_speed: 1.0,
            reach: BASE_REACH,
            backpack: BASE_BACKPACK,
            power_output: 1.0,
            daylight: 1.0,
        };
        for kind in [
            BuildingKind::Belt,
            BuildingKind::Chest,
            BuildingKind::Miner,
            BuildingKind::Furnace,
            BuildingKind::Assembler,
            BuildingKind::Lab,
            BuildingKind::Wall,
            BuildingKind::Floor,
        ] {
            rules.buildings[kind as usize] = true;
        }
        for id in [
            RecipeId::SmeltIron,
            RecipeId::SmeltCopper,
            RecipeId::SmeltBrick,
            RecipeId::Gear,
            RecipeId::Circuit,
            RecipeId::RedPack,
        ] {
            rules.recipes[id as usize] = true;
        }
        rules
    }

    pub fn apply(&mut self, effect: &Effect) {
        match effect {
            Effect::UnlockBuilding(kind) => self.buildings[*kind as usize] = true,
            Effect::UnlockRecipe(id) => self.recipes[*id as usize] = true,
            Effect::MinerSpeed(v) => self.miner_speed += v,
            Effect::CrafterSpeed(v) => self.crafter_speed += v,
            Effect::HandMining(v) => self.hand_mining += v,
            Effect::PlayerSpeed(v) => self.player_speed += v,
            Effect::Reach(v) => self.reach += v,
            Effect::Backpack(v) => self.backpack += v,
            Effect::PowerOutput(v) => self.power_output += v,
        }
    }

    pub fn building_unlocked(&self, kind: BuildingKind) -> bool {
        self.buildings[kind as usize]
    }

    pub fn recipe_unlocked(&self, id: RecipeId) -> bool {
        self.recipes[id as usize]
    }

    pub fn unlocked_buildings(&self) -> Vec<BuildingKind> {
        BuildingKind::ALL
            .iter()
            .copied()
            .filter(|&kind| self.buildings[kind as usize])
            .collect()
    }
}
