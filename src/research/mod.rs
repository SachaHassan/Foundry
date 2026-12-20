//! État de la recherche : technologies terminées, progression, règles dérivées.

mod rules;
mod tech;

pub use rules::Rules;
pub use tech::{TechId, TECHS, TECH_COUNT};

use crate::item::{Inventory, Item};

pub struct Research {
    done: [bool; TECH_COUNT],
    progress: [Inventory; TECH_COUNT],
    current: Option<TechId>,
    rules: Rules,
}

impl Research {
    pub fn new() -> Self {
        Self {
            done: [false; TECH_COUNT],
            progress: Default::default(),
            current: None,
            rules: Rules::base(),
        }
    }

    pub fn rules(&self) -> &Rules {
        &self.rules
    }

    pub fn current(&self) -> Option<TechId> {
        self.current
    }

    pub fn is_done(&self, id: TechId) -> bool {
        self.done[id as usize]
    }

    pub fn is_available(&self, id: TechId) -> bool {
        !self.is_done(id) && id.def().requires.iter().all(|&r| self.is_done(r))
    }

    pub fn victory(&self) -> bool {
        self.is_done(TechId::Rocket)
    }

    pub fn select(&mut self, id: TechId) -> bool {
        if self.is_available(id) {
            self.current = Some(id);
            true
        } else {
            false
        }
    }

    pub fn progress_of(&self, id: TechId) -> &Inventory {
        &self.progress[id as usize]
    }

    /// Fraction (0..1) de la recherche `id` déjà financée en packs.
    pub fn progress_fraction(&self, id: TechId) -> f32 {
        let def = id.def();
        let total: u32 = def.cost.iter().map(|&(_, n)| n).sum();
        let got: u32 = def
            .cost
            .iter()
            .map(|&(item, n)| self.progress[id as usize].get(item).min(n))
            .sum();
        got as f32 / total.max(1) as f32
    }

    /// Packs encore nécessaires pour la recherche en cours.
    pub fn remaining(&self) -> Inventory {
        let mut left = Inventory::default();
        if let Some(id) = self.current {
            for &(item, n) in id.def().cost {
                left.add(item, n.saturating_sub(self.progress[id as usize].get(item)));
            }
        }
        left
    }

    /// Un laboratoire livre un pack. Renvoie la techno si elle vient de se terminer.
    pub fn contribute(&mut self, item: Item) -> Option<TechId> {
        let id = self.current?;
        let def = id.def();
        let needed = def.cost.iter().find(|&&(i, _)| i == item).map_or(0, |&(_, n)| n);
        if self.progress[id as usize].get(item) < needed {
            self.progress[id as usize].add(item, 1);
        }
        if self.progress[id as usize].contains_all(def.cost) {
            self.done[id as usize] = true;
            self.current = None;
            for effect in def.effects {
                self.rules.apply(effect);
            }
            return Some(id);
        }
        None
    }
}
