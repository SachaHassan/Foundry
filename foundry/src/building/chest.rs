use super::{Action, Building, BuildingKind, FilterPick, Inspect};
use crate::config::CHEST_CAPACITY;
use crate::direction::Dir;
use crate::gfx;
use crate::iso::Tile;
use crate::item::{Inventory, Item, ITEM_COUNT};
use crate::research::Rules;
use crate::save::{Out, Tokens};
use macroquad::prelude::*;

/// Coffre configurable : stocke tout, et peut éjecter son contenu vers l'avant
/// (tous les objets à tour de rôle, ou seulement celui du filtre).
pub struct Chest {
    dir: Dir,
    stock: Inventory,
    filter: Option<Item>,
    output_on: bool,
    cursor: usize,
}

impl Chest {
    pub fn new(dir: Dir) -> Self {
        Self { dir, stock: Inventory::default(), filter: None, output_on: false, cursor: 0 }
    }

    fn pick(&self) -> Option<Item> {
        if !self.output_on {
            return None;
        }
        match self.filter {
            Some(item) => (self.stock.get(item) > 0).then_some(item),
            None => (0..ITEM_COUNT)
                .map(|k| Item::ALL[(self.cursor + k) % ITEM_COUNT])
                .find(|&item| self.stock.get(item) > 0),
        }
    }
}

impl Building for Chest {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Chest
    }

    fn dir(&self) -> Dir {
        self.dir
    }

    fn set_dir(&mut self, dir: Dir) {
        self.dir = dir;
    }

    fn update(&mut self, _dt: f32, _rules: &Rules) {}

    fn peek_output(&self) -> Option<(Item, Dir)> {
        self.pick().map(|item| (item, self.dir))
    }

    fn pop_output(&mut self) -> Option<Item> {
        let item = self.pick()?;
        self.stock.remove(item, 1);
        self.cursor = (item.index() + 1) % ITEM_COUNT;
        Some(item)
    }

    fn output_refused(&mut self) {
        if self.filter.is_none() {
            if let Some(item) = self.pick() {
                self.cursor = (item.index() + 1) % ITEM_COUNT;
            }
        }
    }

    fn try_input(&mut self, item: Item, _from: Dir, _rules: &Rules) -> bool {
        if self.stock.total() >= CHEST_CAPACITY {
            return false;
        }
        self.stock.add(item, 1);
        true
    }

    fn inspect(&self, _rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new("Coffre");
        info.lines.push(format!("Contenu : {} / {}", self.stock.total(), CHEST_CAPACITY));
        for item in Item::ALL {
            let n = self.stock.get(item);
            if n > 0 {
                info.contents.push((item, n));
            }
        }
        info.accepts = Item::ALL.to_vec();
        info.filter = Some(FilterPick {
            label: "Filtre de sortie",
            current: self.filter,
            choices: Item::ALL.to_vec(),
        });
        info.toggle = Some(("Sortie vers l'avant", self.output_on));
        Some(info)
    }

    fn apply(&mut self, action: Action, player: &mut Inventory, rules: &Rules) {
        match action {
            Action::Take(item, n) => {
                self.stock.move_to(player, item, n, rules.backpack);
            }
            Action::Put(item, n) => {
                let room = CHEST_CAPACITY.saturating_sub(self.stock.total());
                player.move_to(&mut self.stock, item, n.min(room), u32::MAX);
            }
            Action::SetFilter(filter) => self.filter = filter,
            Action::ToggleOutput => self.output_on = !self.output_on,
            Action::SetRecipe(_) => {}
        }
    }

    fn save_state(&self, out: &mut Out) {
        out.item_opt(self.filter).flag(self.output_on).num(self.cursor).inv(&self.stock);
    }

    fn load_state(&mut self, t: &mut Tokens<'_>) {
        self.filter = t.item_opt();
        self.output_on = t.flag();
        self.cursor = t.usize() % ITEM_COUNT;
        self.stock = t.inv();
    }

    fn drain(&mut self) -> Inventory {
        std::mem::take(&mut self.stock)
    }

    fn draw(&self, t: &Tile, _time: f32) {
        t.block(0.14, 0.18, 0.86, 0.82, 0.0, 0.30, Color::new(0.52, 0.34, 0.19, 1.0));
        t.block(0.12, 0.16, 0.88, 0.84, 0.30, 0.40, Color::new(0.64, 0.44, 0.25, 1.0));
        // Ferrures et serrure sur la face avant
        let iron = Color::new(0.25, 0.22, 0.2, 1.0);
        t.face_v(0.84, 0.2, 0.26, 0.0, 0.40, iron);
        t.face_v(0.84, 0.74, 0.80, 0.0, 0.40, iron);
        t.face_v(0.84, 0.45, 0.55, 0.24, 0.36, Color::new(0.95, 0.80, 0.25, 1.0));

        if let Some(item) = self.filter {
            gfx::item_icon(item, t.pt(0.5, 0.5, 0.5), t.hw * 0.4);
        }
        if self.output_on {
            t.marker(self.dir, 0.40, Color::new(1.0, 1.0, 1.0, 0.9));
        }
        t.bar(self.stock.total() as f32 / CHEST_CAPACITY as f32, Color::new(0.4, 0.8, 1.0, 0.9));
    }
}
