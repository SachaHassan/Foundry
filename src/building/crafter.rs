use super::{Action, Building, BuildingKind, Inspect, RecipePick};
use crate::config::{CRAFTER_INPUT_CAP, CRAFTER_OUTPUT_CAP};
use crate::direction::Dir;
use crate::gfx;
use crate::item::{Inventory, Item};
use crate::recipes::{self, RecipeId};
use crate::research::Rules;
use crate::save::{Out, Tokens};
use macroquad::prelude::*;

struct ActiveCraft {
    recipe: RecipeId,
    /// Travail accompli (en secondes "à vitesse 1").
    elapsed: f32,
}

/// Machine générique : fonderies et assembleurs ne diffèrent que par leur réglage.
/// - fonderie : choisit seule parmi les recettes débloquées de son `pool`
/// - assembleur (`manual`) : n'exécute que la recette sélectionnée par le joueur
pub struct Crafter {
    kind: BuildingKind,
    dir: Dir,
    pool: &'static [RecipeId],
    manual: bool,
    selected: Option<RecipeId>,
    base_speed: f32,
    input: Inventory,
    output: Vec<Item>,
    active: Option<ActiveCraft>,
}

impl Crafter {
    pub fn furnace(kind: BuildingKind, dir: Dir, speed: f32) -> Self {
        Self::build(kind, dir, recipes::FURNACE_POOL, false, speed)
    }

    pub fn assembler(dir: Dir) -> Self {
        Self::build(BuildingKind::Assembler, dir, recipes::ASSEMBLER_POOL, true, 1.0)
    }

    fn build(kind: BuildingKind, dir: Dir, pool: &'static [RecipeId], manual: bool, base_speed: f32) -> Self {
        Self {
            kind,
            dir,
            pool,
            manual,
            selected: if manual { pool.first().copied() } else { None },
            base_speed,
            input: Inventory::default(),
            output: Vec::new(),
            active: None,
        }
    }

    fn speed(&self, rules: &Rules) -> f32 {
        self.base_speed * rules.crafter_speed
    }

    fn usable(&self, id: RecipeId, rules: &Rules) -> bool {
        rules.recipe_unlocked(id)
            && if self.manual { self.selected == Some(id) } else { self.pool.contains(&id) }
    }

    fn accepts(&self, item: Item, rules: &Rules) -> bool {
        self.pool.iter().any(|&id| {
            self.usable(id, rules) && id.data().inputs.iter().any(|&(i, _)| i == item)
        })
    }

    fn try_start(&mut self, rules: &Rules) {
        let pool = self.pool;
        let found = pool
            .iter()
            .copied()
            .find(|&id| self.usable(id, rules) && self.input.contains_all(id.data().inputs));
        if let Some(id) = found {
            self.input.take(id.data().inputs);
            self.active = Some(ActiveCraft { recipe: id, elapsed: 0.0 });
        }
    }

    fn output_count(&self, item: Item) -> u32 {
        self.output.iter().filter(|&&o| o == item).count() as u32
    }
}

impl Building for Crafter {
    fn kind(&self) -> BuildingKind {
        self.kind
    }

    fn dir(&self) -> Dir {
        self.dir
    }

    fn set_dir(&mut self, dir: Dir) {
        self.dir = dir;
    }

    fn update(&mut self, dt: f32, rules: &Rules) {
        if self.active.is_none() && self.output.len() < CRAFTER_OUTPUT_CAP {
            self.try_start(rules);
        }
        let speed = self.speed(rules);
        if let Some(active) = &mut self.active {
            active.elapsed += dt * speed;
            let data = active.recipe.data();
            if active.elapsed >= data.time {
                self.output.push(data.output);
                self.active = None;
            }
        }
    }

    fn peek_output(&self) -> Option<(Item, Dir)> {
        self.output.first().map(|&item| (item, self.dir))
    }

    fn pop_output(&mut self) -> Option<Item> {
        if self.output.is_empty() {
            None
        } else {
            Some(self.output.remove(0))
        }
    }

    fn try_input(&mut self, item: Item, from: Dir, rules: &Rules) -> bool {
        if from == self.dir || !self.accepts(item, rules) || self.input.get(item) >= CRAFTER_INPUT_CAP {
            return false;
        }
        self.input.add(item, 1);
        true
    }

    fn inspect(&self, rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new(self.kind.label());
        let usable: Vec<RecipeId> = self.pool.iter().copied().filter(|&id| self.usable(id, rules)).collect();

        if self.manual {
            info.recipe = Some(RecipePick {
                current: self.selected,
                choices: self
                    .pool
                    .iter()
                    .copied()
                    .filter(|&id| rules.recipe_unlocked(id))
                    .collect(),
            });
        } else {
            let names: Vec<&str> = usable.iter().map(|id| id.data().name).collect();
            info.lines.push(format!("Recettes : {}", names.join(", ")));
        }
        info.lines.push(format!("Vitesse : x{:.2}", self.speed(rules)));

        if let Some(active) = &self.active {
            let data = active.recipe.data();
            info.lines.push(format!("En cours : {}", data.name));
            info.progress = Some(active.elapsed / data.time);
        } else if let Some(id) = self.selected {
            let needs: Vec<String> = id
                .data()
                .inputs
                .iter()
                .map(|&(item, n)| format!("{} {}", n, item.label()))
                .collect();
            info.lines.push(format!("Besoin : {}", needs.join(" + ")));
            for &(item, n) in id.data().inputs {
                let have = self.input.get(item);
                if have < n {
                    info.lines.push(format!("En attente : {} ({}/{})", item.label(), have, n));
                }
            }
        }

        for item in Item::ALL {
            let n = self.input.get(item) + self.output_count(item);
            if n > 0 {
                info.contents.push((item, n));
            }
            if self.accepts(item, rules) {
                info.accepts.push(item);
            }
        }
        Some(info)
    }

    fn apply(&mut self, action: Action, player: &mut Inventory, rules: &Rules) {
        match action {
            Action::Take(item, n) => {
                let mut left = n;
                left -= self.input.move_to(player, item, left, rules.backpack);
                while left > 0 && player.get(item) < rules.backpack {
                    match self.output.iter().position(|&o| o == item) {
                        Some(pos) => {
                            self.output.remove(pos);
                            player.add(item, 1);
                            left -= 1;
                        }
                        None => break,
                    }
                }
            }
            Action::Put(item, n) => {
                if self.accepts(item, rules) {
                    let limit = CRAFTER_INPUT_CAP;
                    player.move_to(&mut self.input, item, n, limit);
                }
            }
            Action::SetRecipe(id) => {
                if self.manual
                    && self.pool.contains(&id)
                    && rules.recipe_unlocked(id)
                    && self.selected != Some(id)
                {
                    // On rend au joueur ce qui était engagé dans l'ancienne recette.
                    let refund = self.drain();
                    player.merge(&refund);
                    self.selected = Some(id);
                }
            }
            _ => {}
        }
    }

    fn can_pull(&self) -> bool {
        true
    }

    fn save_state(&self, out: &mut Out) {
        out.num(self.selected.map_or(0, |id| id as usize + 1));
        out.inv(&self.input);
        out.num(self.output.len());
        for item in &self.output {
            out.num(item.index());
        }
        match &self.active {
            Some(a) => {
                out.flag(true).num(a.recipe as usize).num(a.elapsed);
            }
            None => {
                out.flag(false);
            }
        }
    }

    fn load_state(&mut self, t: &mut Tokens<'_>) {
        let sel = t.usize();
        let loaded = if sel == 0 { None } else { RecipeId::ALL.get(sel - 1).copied() };
        if self.manual {
            if let Some(id) = loaded {
                if self.pool.contains(&id) {
                    self.selected = Some(id);
                }
            }
        }
        self.input = t.inv();
        let n = t.usize().min(CRAFTER_OUTPUT_CAP + 2);
        self.output.clear();
        for _ in 0..n {
            if let Some(item) = Item::ALL.get(t.usize()).copied() {
                self.output.push(item);
            }
        }
        self.active = if t.flag() {
            let idx = t.usize();
            let elapsed = t.f32();
            RecipeId::ALL.get(idx).copied().map(|recipe| ActiveCraft { recipe, elapsed })
        } else {
            None
        };
    }

    fn drain(&mut self) -> Inventory {
        let mut inv = std::mem::take(&mut self.input);
        for item in self.output.drain(..) {
            inv.add(item, 1);
        }
        if let Some(active) = self.active.take() {
            inv.add_all(active.recipe.data().inputs);
        }
        inv
    }

    fn draw(&self, rect: Rect, time: f32) {
        let (body, accent) = match self.kind {
            BuildingKind::Furnace => (Color::new(0.45, 0.31, 0.27, 1.0), Color::new(1.0, 0.45, 0.10, 1.0)),
            BuildingKind::SteelFurnace => (Color::new(0.34, 0.38, 0.47, 1.0), Color::new(0.40, 0.75, 1.0, 1.0)),
            _ => (Color::new(0.28, 0.33, 0.42, 1.0), Color::new(0.40, 0.90, 0.60, 1.0)),
        };
        let working = self.active.is_some();
        gfx::fill(rect, Color::new(0.08, 0.08, 0.10, 1.0));
        gfx::bevel(gfx::inset(rect, 0.06), body);

        match self.kind {
            BuildingKind::Furnace | BuildingKind::SteelFurnace => {
                let door = gfx::inset(rect, 0.27);
                let flicker = if working { 0.75 + 0.25 * (time * 9.0).sin() } else { 0.15 };
                gfx::fill(gfx::inset(rect, 0.24), Color::new(0.05, 0.05, 0.06, 1.0));
                gfx::fill(door, Color::new(accent.r * flicker, accent.g * flicker, accent.b * flicker, 1.0));
                if working {
                    // Fumée : bouffées qui montent et s'estompent.
                    let phase = (rect.x * 0.013 + rect.y * 0.017).fract();
                    for k in 0..3 {
                        let t = (time * 0.6 + k as f32 / 3.0 + phase).fract();
                        let x = rect.x + rect.w * (0.5 + 0.14 * (t * 6.0 + k as f32).sin());
                        let y = rect.y - rect.h * 0.05 - rect.h * 0.6 * t;
                        draw_circle(x, y, rect.w * (0.06 + 0.12 * t), Color::new(0.85, 0.85, 0.85, 0.35 * (1.0 - t)));
                    }
                }
            }
            _ => {
                let screen = gfx::inset(rect, 0.2);
                gfx::fill(screen, Color::new(0.06, 0.09, 0.12, 1.0));
                if let Some(id) = self.selected {
                    gfx::item_icon(id.data().output, rect.center(), rect.w * 0.36);
                }
                if working {
                    let a = 0.5 + 0.5 * (time * 6.0).sin();
                    draw_rectangle_lines(screen.x, screen.y, screen.w, screen.h, 2.0, Color::new(accent.r, accent.g, accent.b, a));
                }
            }
        }

        if let Some(active) = &self.active {
            gfx::progress_bar(rect, active.elapsed / active.recipe.data().time, Color::new(1.0, 1.0, 1.0, 0.9));
        }
        gfx::output_marker(rect, self.dir, Color::new(1.0, 1.0, 1.0, 0.85));
    }
}
