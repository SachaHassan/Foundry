use super::{Action, Building, BuildingKind, Inspect, RecipePick};
use crate::config::{CRAFTER_INPUT_CAP, CRAFTER_OUTPUT_CAP};
use crate::direction::Dir;
use crate::gfx;
use crate::iso::{self, Tile};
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

/// Machine générique : fonderies, raffinerie et assembleurs ne diffèrent que par leur réglage.
/// - fonderie, raffinerie : choisissent seules parmi les recettes débloquées de leur `pool`
/// - assembleurs (`manual`) : n'exécutent que la recette sélectionnée par le joueur
/// - versions électriques (`powered`) : la vitesse est proportionnelle au courant reçu
pub struct Crafter {
    kind: BuildingKind,
    dir: Dir,
    pool: &'static [RecipeId],
    manual: bool,
    selected: Option<RecipeId>,
    base_speed: f32,
    powered: bool,
    rated_kw: f32,
    /// Taux d'alimentation reçu (toujours 1 pour une machine sans électricité).
    power: f32,
    input: Inventory,
    output: Vec<Item>,
    active: Option<ActiveCraft>,
}

impl Crafter {
    pub fn furnace(kind: BuildingKind, dir: Dir, speed: f32) -> Self {
        Self::build(kind, dir, recipes::FURNACE_POOL, false, speed)
    }

    pub fn refinery(dir: Dir) -> Self {
        Self::build(BuildingKind::Refinery, dir, recipes::REFINERY_POOL, false, 1.0)
    }

    pub fn assembler(dir: Dir) -> Self {
        Self::build(BuildingKind::Assembler, dir, recipes::ASSEMBLER_POOL, true, 1.0)
    }

    pub fn advanced_assembler(dir: Dir) -> Self {
        Self::build(BuildingKind::AdvancedAssembler, dir, recipes::ADVANCED_POOL, true, 2.0)
    }

    fn build(kind: BuildingKind, dir: Dir, pool: &'static [RecipeId], manual: bool, base_speed: f32) -> Self {
        let (powered, rated_kw) = match kind {
            BuildingKind::ElectricFurnace => (true, 90.0),
            BuildingKind::Refinery => (true, 120.0),
            BuildingKind::AdvancedAssembler => (true, 150.0),
            _ => (false, 0.0),
        };
        Self {
            kind,
            dir,
            pool,
            manual,
            selected: if manual { pool.first().copied() } else { None },
            base_speed,
            powered,
            rated_kw,
            power: if powered { 0.0 } else { 1.0 },
            input: Inventory::default(),
            output: Vec::new(),
            active: None,
        }
    }

    fn speed(&self, rules: &Rules) -> f32 {
        self.base_speed * rules.crafter_speed * self.power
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

    /// En train de travailler (et alimenté s'il le faut).
    fn working(&self) -> bool {
        self.active.is_some() && self.power > 0.05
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

    fn can_pull(&self) -> bool {
        true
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

    fn power_demand(&self) -> f32 {
        if self.powered && self.active.is_some() {
            self.rated_kw
        } else {
            0.0
        }
    }

    fn set_power(&mut self, satisfaction: f32) {
        if self.powered {
            self.power = satisfaction;
        }
    }

    fn light_radius(&self) -> f32 {
        if self.working() && matches!(self.kind, BuildingKind::Furnace | BuildingKind::ElectricFurnace | BuildingKind::Refinery) {
            2.2
        } else {
            0.0
        }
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
        info.lines.push(format!("Vitesse : x{:.2}", self.base_speed * rules.crafter_speed));
        if self.powered {
            info.lines.push(format!("Électricité : {:.0} kW", self.rated_kw));
        }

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
                    player.move_to(&mut self.input, item, n, CRAFTER_INPUT_CAP);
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

    fn draw(&self, t: &Tile, time: f32) {
        let top = match self.kind {
            BuildingKind::Furnace | BuildingKind::ElectricFurnace => self.draw_furnace(t, time),
            BuildingKind::Refinery => self.draw_refinery(t, time),
            _ => self.draw_assembler(t, time),
        };
        if let Some(active) = &self.active {
            t.bar(active.elapsed / active.recipe.data().time, Color::new(1.0, 1.0, 1.0, 0.9));
        }
        if self.powered && self.power < 0.05 {
            t.bolt(top + 0.4, Color::new(1.0, 0.25, 0.2, 1.0));
        }
        t.marker(self.dir, top.min(0.6), Color::new(1.0, 1.0, 1.0, 0.85));
    }
}

// Les dessins renvoient la hauteur du dessus de la machine.
impl Crafter {
    fn draw_furnace(&self, t: &Tile, time: f32) -> f32 {
        let electric = self.kind == BuildingKind::ElectricFurnace;
        let working = self.working();
        let flicker = if working { 0.75 + 0.25 * (time * 9.0).sin() } else { 0.12 };
        let (body, glow) = if electric {
            (Color::new(0.34, 0.38, 0.47, 1.0), (0.40, 0.75, 1.0))
        } else {
            (Color::new(0.45, 0.31, 0.27, 1.0), (1.0, 0.45, 0.10))
        };
        let height = if electric { 0.62 } else { 0.55 };
        t.block(0.08, 0.08, 0.92, 0.92, 0.0, height, body);
        // Joints de briques sur la face avant
        for z in [0.14_f32, 0.28, 0.42] {
            t.line((0.08, 0.92, z), (0.92, 0.92, z), 1.0, Color::new(0.0, 0.0, 0.0, 0.25));
        }
        // Porte de foyer : lueur
        t.face_v(0.92, 0.28, 0.72, 0.07, 0.33, Color::new(0.05, 0.05, 0.06, 1.0));
        t.face_v(0.92, 0.32, 0.68, 0.10, 0.30, Color::new(glow.0 * flicker, glow.1 * flicker, glow.2 * flicker, 1.0));

        if electric {
            // Bobines de chauffe sur le dessus, pas de fumée
            for k in 0..3 {
                let u = 0.25 + 0.25 * k as f32;
                t.line((u, 0.2, height + 0.004), (u, 0.8, height + 0.004), t.hw * 0.05, Color::new(glow.0 * flicker, glow.1 * flicker, glow.2 * flicker, 1.0));
            }
        } else {
            t.block(0.62, 0.14, 0.82, 0.34, height, height + 0.34, gfx::darken(body, 0.25));
            t.disc(0.72, 0.24, height + 0.345, 0.06, Color::new(0.05, 0.05, 0.05, 1.0));
            if working {
                let top = t.pt(0.72, 0.24, height + 0.36);
                for k in 0..3 {
                    let ph = (time * 0.6 + k as f32 / 3.0 + t.origin.x * 0.013).fract();
                    let x = top.x + (ph * 6.0 + k as f32).sin() * t.hw * 0.08;
                    let y = top.y - ph * t.hw * 0.9;
                    draw_circle(x, y, t.hw * (0.06 + 0.12 * ph), Color::new(0.85, 0.85, 0.85, 0.4 * (1.0 - ph)));
                }
            }
        }
        height
    }

    fn draw_refinery(&self, t: &Tile, time: f32) -> f32 {
        let working = self.working();
        t.block(0.06, 0.06, 0.94, 0.94, 0.0, 0.14, Color::new(0.46, 0.46, 0.48, 1.0));
        t.block(0.12, 0.14, 0.48, 0.50, 0.14, 0.85, Color::new(0.62, 0.34, 0.22, 1.0)); // grand réservoir
        t.block(0.54, 0.16, 0.88, 0.46, 0.14, 0.60, Color::new(0.45, 0.48, 0.56, 1.0));
        t.block(0.14, 0.58, 0.46, 0.88, 0.14, 0.45, Color::new(0.50, 0.53, 0.60, 1.0));
        // Tuyauterie
        let pipe = Color::new(0.75, 0.77, 0.82, 1.0);
        t.line((0.48, 0.32, 0.5), (0.54, 0.32, 0.5), t.hw * 0.07, pipe);
        t.line((0.30, 0.50, 0.40), (0.30, 0.58, 0.40), t.hw * 0.07, pipe);
        t.line((0.70, 0.46, 0.35), (0.70, 0.66, 0.35), t.hw * 0.07, pipe);
        // Torchère
        t.line((0.78, 0.74, 0.14), (0.78, 0.74, 0.95), t.hw * 0.05, Color::new(0.5, 0.5, 0.55, 1.0));
        if working {
            let flame = 0.7 + 0.3 * (time * 14.0).sin();
            let tip = t.pt(0.78, 0.74, 1.0);
            iso::ellipse(vec2(tip.x, tip.y - t.hw * 0.08 * flame), t.hw * 0.07, t.hw * 0.14 * flame, Color::new(1.0, 0.55, 0.1, 0.95));
            iso::ellipse(vec2(tip.x, tip.y - t.hw * 0.04 * flame), t.hw * 0.04, t.hw * 0.08 * flame, Color::new(1.0, 0.95, 0.6, 0.95));
        }
        0.85
    }

    fn draw_assembler(&self, t: &Tile, time: f32) -> f32 {
        let adv = self.kind == BuildingKind::AdvancedAssembler;
        let working = self.working();
        let (body, height, accent) = if adv {
            (Color::new(0.20, 0.27, 0.36, 1.0), 0.58, Color::new(0.3, 0.9, 1.0, 1.0))
        } else {
            (Color::new(0.28, 0.33, 0.42, 1.0), 0.45, Color::new(0.3, 1.0, 0.5, 1.0))
        };
        t.block(0.06, 0.06, 0.94, 0.94, 0.0, height, body);
        if adv {
            let glow = if working { 0.6 + 0.4 * (time * 6.0).sin() } else { 0.25 };
            t.face_v(0.94, 0.12, 0.88, 0.10, 0.14, Color::new(accent.r * glow, accent.g * glow, accent.b * glow, 1.0));
        }
        t.quad(0.18, 0.18, 0.82, 0.82, height + 0.002, Color::new(0.06, 0.09, 0.14, 1.0));
        if let Some(id) = self.selected {
            gfx::item_icon(id.data().output, t.pt(0.5, 0.5, height + 0.06), t.hw * 0.5);
        }

        // Bras articulé (deux bras sur la version avancée)
        let metal = Color::new(0.75, 0.78, 0.85, 1.0);
        let base_a = if working { time * if adv { 3.2 } else { 2.2 } } else { 0.7 };
        let arms = if adv { 2 } else { 1 };
        for k in 0..arms {
            let a = base_a + k as f32 * std::f32::consts::PI;
            let elbow = (0.5 + a.cos() * 0.2, 0.5 + a.sin() * 0.2, height + 0.33);
            let hand = (0.5 + (a + 1.0).cos() * 0.32, 0.5 + (a + 1.0).sin() * 0.32, height + 0.10);
            t.line((0.5, 0.5, height), elbow, t.hw * 0.08, metal);
            t.line(elbow, hand, t.hw * 0.06, metal);
        }
        t.disc(0.5, 0.5, height + 0.01, 0.06, Color::new(0.2, 0.22, 0.28, 1.0));
        // Voyant d'état
        let lamp = if working { Color::new(0.3, 1.0, 0.5, 1.0) } else { Color::new(1.0, 0.7, 0.2, 1.0) };
        t.disc(0.86, 0.86, height + 0.01, 0.04, lamp);
        height
    }
}
