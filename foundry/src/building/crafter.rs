use super::{Building, BuildingKind};
use crate::config::{CRAFTER_INPUT_CAP, CRAFTER_OUTPUT_CAP};
use crate::direction::Dir;
use crate::gfx;
use crate::item::{Inventory, Item};
use crate::recipes::Recipe;
use macroquad::prelude::*;

struct ActiveCraft {
    recipe: &'static Recipe,
    elapsed: f32,
}

/// Machine générique : fonderie et assembleurs ne diffèrent que par leurs recettes.
pub struct Crafter {
    kind: BuildingKind,
    dir: Dir,
    recipes: &'static [Recipe],
    accent: Color,
    input: Inventory,
    output: Vec<Item>,
    active: Option<ActiveCraft>,
}

impl Crafter {
    pub fn new(kind: BuildingKind, dir: Dir, recipes: &'static [Recipe], accent: Color) -> Self {
        Self {
            kind,
            dir,
            recipes,
            accent,
            input: Inventory::default(),
            output: Vec::new(),
            active: None,
        }
    }

    fn try_start(&mut self) {
        let recipes: &'static [Recipe] = self.recipes;
        let found = recipes.iter().find(|r| self.input.contains_all(r.inputs));
        if let Some(recipe) = found {
            self.input.take(recipe.inputs);
            self.active = Some(ActiveCraft { recipe, elapsed: 0.0 });
        }
    }

    fn uses(&self, item: Item) -> bool {
        self.recipes
            .iter()
            .any(|r| r.inputs.iter().any(|&(i, _)| i == item))
    }
}

impl Building for Crafter {
    fn kind(&self) -> BuildingKind {
        self.kind
    }

    fn dir(&self) -> Dir {
        self.dir
    }

    fn update(&mut self, dt: f32) {
        if self.active.is_none() && self.output.len() < CRAFTER_OUTPUT_CAP {
            self.try_start();
        }
        if let Some(active) = &mut self.active {
            active.elapsed += dt;
            if active.elapsed >= active.recipe.time {
                self.output.push(active.recipe.output);
                self.active = None;
            }
        }
    }

    fn peek_output(&self) -> Option<Item> {
        self.output.first().copied()
    }

    fn pop_output(&mut self) -> Option<Item> {
        if self.output.is_empty() {
            None
        } else {
            Some(self.output.remove(0))
        }
    }

    fn try_input(&mut self, item: Item, from: Dir) -> bool {
        if from == self.dir || !self.uses(item) || self.input.get(item) >= CRAFTER_INPUT_CAP {
            return false;
        }
        self.input.add(item, 1);
        true
    }

    fn draw(&self, rect: Rect, time: f32) {
        gfx::fill(rect, Color::new(0.10, 0.10, 0.12, 1.0));
        gfx::fill(gfx::inset(rect, 0.08), Color::new(0.30, 0.31, 0.35, 1.0));

        let glow = if self.active.is_some() { 0.75 + 0.25 * (time * 8.0).sin() } else { 0.25 };
        let core = Color::new(self.accent.r * glow, self.accent.g * glow, self.accent.b * glow, 1.0);
        gfx::fill(gfx::inset(rect, 0.24), core);

        if let Some(active) = &self.active {
            gfx::progress_bar(rect, active.elapsed / active.recipe.time, Color::new(1.0, 1.0, 1.0, 0.9));
        }
        gfx::output_marker(rect, self.dir, Color::new(1.0, 1.0, 1.0, 0.85));
    }
}
