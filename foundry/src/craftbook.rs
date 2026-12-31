//! Logique du livre de craft : comment obtenir chaque objet, chaînes de production complètes,
//! et ce qui est déjà découvert selon les recherches terminées. Aucun dessin ici.

use crate::building::BuildingKind;
use crate::item::{Inventory, Item};
use crate::recipes::{RecipeId, ADVANCED_POOL, ASSEMBLER_POOL, FURNACE_POOL, HAND_POOL, REFINERY_POOL};
use crate::research::{Effect, Rules, TECHS};

/// Une étape de la chaîne : un objet et la façon de l'obtenir (None = ressource brute).
pub struct Step {
    pub item: Item,
    pub recipe: Option<RecipeId>,
}

pub fn is_deposit(item: Item) -> bool {
    recipe_for(item).is_none()
}

pub fn recipe_for(item: Item) -> Option<RecipeId> {
    RecipeId::ALL.iter().copied().find(|id| id.data().output == item)
}

/// Une entrée est découverte si c'est une ressource brute ou si sa recette est débloquée.
pub fn item_known(item: Item, rules: &Rules) -> bool {
    recipe_for(item).map_or(true, |id| rules.recipe_unlocked(id))
}

pub fn known_items(rules: &Rules) -> Vec<Item> {
    Item::ALL.iter().copied().filter(|&i| item_known(i, rules)).collect()
}

pub fn machines(id: RecipeId) -> &'static str {
    if FURNACE_POOL.contains(&id) {
        "Fonderie (ou électrique)"
    } else if REFINERY_POOL.contains(&id) {
        "Raffinerie"
    } else if ASSEMBLER_POOL.contains(&id) {
        "Assembleur (ou avancé)"
    } else if ADVANCED_POOL.contains(&id) {
        "Assembleur avancé"
    } else {
        "?"
    }
}

pub fn by_hand(id: RecipeId) -> bool {
    HAND_POOL.contains(&id)
}

/// Objets dont la recette utilise `item`.
pub fn used_in(item: Item) -> Vec<Item> {
    Item::ALL
        .iter()
        .copied()
        .filter(|&out| {
            recipe_for(out).is_some_and(|id| id.data().inputs.iter().any(|&(i, _)| i == item))
        })
        .collect()
}

/// Chaîne complète dans l'ordre de fabrication, des ressources brutes jusqu'à `item`.
pub fn chain(item: Item) -> Vec<Step> {
    let mut steps = Vec::new();
    visit(item, &mut steps);
    steps
}

fn visit(item: Item, steps: &mut Vec<Step>) {
    if steps.iter().any(|s| s.item == item) {
        return;
    }
    let recipe = recipe_for(item);
    if let Some(id) = recipe {
        for &(input, _) in id.data().inputs {
            visit(input, steps);
        }
    }
    steps.push(Step { item, recipe });
}

/// Ressources brutes nécessaires pour fabriquer `amount` unités de `item`.
pub fn raw_cost(item: Item, amount: u32, out: &mut Inventory) {
    match recipe_for(item) {
        None => out.add(item, amount),
        Some(id) => {
            for &(input, n) in id.data().inputs {
                raw_cost(input, n * amount, out);
            }
        }
    }
}

/// Nom de la recherche qui débloque cette recette (None si disponible dès le départ).
pub fn recipe_unlocked_by(id: RecipeId) -> Option<&'static str> {
    TECHS
        .iter()
        .find(|def| def.effects.iter().any(|e| matches!(e, Effect::UnlockRecipe(r) if *r == id)))
        .map(|def| def.name)
}

pub fn building_unlocked_by(kind: BuildingKind) -> Option<&'static str> {
    TECHS
        .iter()
        .find(|def| def.effects.iter().any(|e| matches!(e, Effect::UnlockBuilding(k) if *k == kind)))
        .map(|def| def.name)
}

/// Bâtiments débloqués dont le coût contient `item`.
pub fn buildings_using(item: Item, rules: &Rules) -> Vec<BuildingKind> {
    BuildingKind::ALL
        .iter()
        .copied()
        .filter(|&k| rules.building_unlocked(k) && k.cost().iter().any(|&(i, _)| i == item))
        .collect()
}
