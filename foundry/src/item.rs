use macroquad::prelude::Color;

pub const ITEM_COUNT: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    IronOre,
    CopperOre,
    IronPlate,
    CopperPlate,
    Gear,
    Circuit,
}

impl Item {
    pub const ALL: [Item; ITEM_COUNT] = [
        Item::IronOre,
        Item::CopperOre,
        Item::IronPlate,
        Item::CopperPlate,
        Item::Gear,
        Item::Circuit,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            Item::IronOre => "Minerai de fer",
            Item::CopperOre => "Minerai de cuivre",
            Item::IronPlate => "Plaque de fer",
            Item::CopperPlate => "Plaque de cuivre",
            Item::Gear => "Engrenage",
            Item::Circuit => "Circuit",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Item::IronOre => Color::new(0.52, 0.60, 0.72, 1.0),
            Item::CopperOre => Color::new(0.82, 0.48, 0.28, 1.0),
            Item::IronPlate => Color::new(0.80, 0.83, 0.88, 1.0),
            Item::CopperPlate => Color::new(0.96, 0.64, 0.42, 1.0),
            Item::Gear => Color::new(0.92, 0.84, 0.30, 1.0),
            Item::Circuit => Color::new(0.20, 0.82, 0.42, 1.0),
        }
    }
}

/// Stock d'items (un compteur par type).
#[derive(Clone, Default)]
pub struct Inventory {
    counts: [u32; ITEM_COUNT],
}

impl Inventory {
    pub fn get(&self, item: Item) -> u32 {
        self.counts[item.index()]
    }

    pub fn add(&mut self, item: Item, amount: u32) {
        self.counts[item.index()] += amount;
    }

    pub fn merge(&mut self, other: &Inventory) {
        for item in Item::ALL {
            self.add(item, other.get(item));
        }
    }

    pub fn contains_all(&self, cost: &[(Item, u32)]) -> bool {
        cost.iter().all(|&(item, n)| self.get(item) >= n)
    }

    /// Retire `cost` du stock. À appeler seulement après `contains_all`.
    pub fn take(&mut self, cost: &[(Item, u32)]) {
        for &(item, n) in cost {
            self.counts[item.index()] -= n;
        }
    }
}
