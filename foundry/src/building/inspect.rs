//! Description d'un bâtiment pour l'interface, et actions que le joueur peut lui envoyer.
//! L'UI ne connaît que ces types : elle ignore tout des structs concrètes.

use crate::item::Item;
use crate::recipes::RecipeId;

#[derive(Clone, Copy, Debug)]
pub enum Action {
    /// Prendre dans le bâtiment vers l'inventaire du joueur.
    Take(Item, u32),
    /// Déposer depuis l'inventaire du joueur.
    Put(Item, u32),
    SetFilter(Option<Item>),
    SetRecipe(RecipeId),
    ToggleOutput,
}

pub struct FilterPick {
    pub label: &'static str,
    pub current: Option<Item>,
    pub choices: Vec<Item>,
}

pub struct RecipePick {
    pub current: Option<RecipeId>,
    pub choices: Vec<RecipeId>,
}

pub struct Inspect {
    pub title: &'static str,
    pub lines: Vec<String>,
    pub progress: Option<f32>,
    /// Items qu'on peut récupérer.
    pub contents: Vec<(Item, u32)>,
    /// Items qu'on peut déposer.
    pub accepts: Vec<Item>,
    pub filter: Option<FilterPick>,
    pub recipe: Option<RecipePick>,
    pub toggle: Option<(&'static str, bool)>,
}

impl Inspect {
    pub fn new(title: &'static str) -> Self {
        Self {
            title,
            lines: Vec::new(),
            progress: None,
            contents: Vec::new(),
            accepts: Vec::new(),
            filter: None,
            recipe: None,
            toggle: None,
        }
    }
}
