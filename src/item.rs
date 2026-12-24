use macroquad::prelude::Color;

pub const ITEM_COUNT: usize = 22;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    // Gisements
    IronOre,
    CopperOre,
    Stone,
    Coal,
    Sand,
    Oil,
    // Matériaux
    IronPlate,
    CopperPlate,
    Steel,
    Brick,
    Glass,
    Silicon,
    Plastic,
    Fuel,
    // Composants
    Gear,
    Circuit,
    Battery,
    Processor,
    RocketPart,
    // Science
    RedPack,
    BluePack,
    PurplePack,
}

impl Item {
    pub const ALL: [Item; ITEM_COUNT] = [
        Item::IronOre,
        Item::CopperOre,
        Item::Stone,
        Item::Coal,
        Item::Sand,
        Item::Oil,
        Item::IronPlate,
        Item::CopperPlate,
        Item::Steel,
        Item::Brick,
        Item::Glass,
        Item::Silicon,
        Item::Plastic,
        Item::Fuel,
        Item::Gear,
        Item::Circuit,
        Item::Battery,
        Item::Processor,
        Item::RocketPart,
        Item::RedPack,
        Item::BluePack,
        Item::PurplePack,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Ressources qui se trouvent dans le sol.
    pub fn is_deposit(self) -> bool {
        matches!(
            self,
            Item::IronOre | Item::CopperOre | Item::Stone | Item::Coal | Item::Sand | Item::Oil
        )
    }

    /// Le pétrole ne se récupère pas à la pioche : il faut une foreuse.
    pub fn hand_minable(self) -> bool {
        self.is_deposit() && self != Item::Oil
    }

    pub fn label(self) -> &'static str {
        match self {
            Item::IronOre => "Minerai de fer",
            Item::CopperOre => "Minerai de cuivre",
            Item::Stone => "Pierre",
            Item::Coal => "Charbon",
            Item::Sand => "Sable",
            Item::Oil => "Pétrole brut",
            Item::IronPlate => "Plaque de fer",
            Item::CopperPlate => "Plaque de cuivre",
            Item::Steel => "Acier",
            Item::Brick => "Brique",
            Item::Glass => "Verre",
            Item::Silicon => "Silicium",
            Item::Plastic => "Plastique",
            Item::Fuel => "Carburant",
            Item::Gear => "Engrenage",
            Item::Circuit => "Circuit",
            Item::Battery => "Batterie",
            Item::Processor => "Processeur",
            Item::RocketPart => "Pièce de fusée",
            Item::RedPack => "Pack rouge",
            Item::BluePack => "Pack bleu",
            Item::PurplePack => "Pack violet",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Item::IronOre => Color::new(0.52, 0.60, 0.72, 1.0),
            Item::CopperOre => Color::new(0.82, 0.48, 0.28, 1.0),
            Item::Stone => Color::new(0.64, 0.62, 0.57, 1.0),
            Item::Coal => Color::new(0.16, 0.16, 0.19, 1.0),
            Item::Sand => Color::new(0.90, 0.82, 0.55, 1.0),
            Item::Oil => Color::new(0.10, 0.08, 0.13, 1.0),
            Item::IronPlate => Color::new(0.80, 0.83, 0.88, 1.0),
            Item::CopperPlate => Color::new(0.96, 0.64, 0.42, 1.0),
            Item::Steel => Color::new(0.50, 0.56, 0.66, 1.0),
            Item::Brick => Color::new(0.70, 0.32, 0.25, 1.0),
            Item::Glass => Color::new(0.65, 0.85, 0.95, 1.0),
            Item::Silicon => Color::new(0.35, 0.38, 0.47, 1.0),
            Item::Plastic => Color::new(0.95, 0.95, 0.92, 1.0),
            Item::Fuel => Color::new(0.95, 0.60, 0.15, 1.0),
            Item::Gear => Color::new(0.92, 0.84, 0.30, 1.0),
            Item::Circuit => Color::new(0.20, 0.72, 0.40, 1.0),
            Item::Battery => Color::new(0.20, 0.75, 0.75, 1.0),
            Item::Processor => Color::new(0.28, 0.28, 0.40, 1.0),
            Item::RocketPart => Color::new(0.80, 0.82, 0.88, 1.0),
            Item::RedPack => Color::new(0.92, 0.28, 0.28, 1.0),
            Item::BluePack => Color::new(0.28, 0.52, 0.96, 1.0),
            Item::PurplePack => Color::new(0.65, 0.35, 0.90, 1.0),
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

    /// Met chaque objet à `amount` (mode créatif).
    pub fn fill(&mut self, amount: u32) {
        for count in self.counts.iter_mut() {
            *count = amount;
        }
    }

    pub fn add_all(&mut self, list: &[(Item, u32)]) {
        for &(item, n) in list {
            self.add(item, n);
        }
    }

    /// Retire jusqu'à `amount` items et renvoie la quantité réellement retirée.
    pub fn remove(&mut self, item: Item, amount: u32) -> u32 {
        let removed = amount.min(self.get(item));
        self.counts[item.index()] -= removed;
        removed
    }

    pub fn total(&self) -> u32 {
        self.counts.iter().sum()
    }

    /// Nombre de types d'objets présents.
    pub fn distinct(&self) -> usize {
        self.counts.iter().filter(|&&n| n > 0).count()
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

    /// Déplace jusqu'à `n` items vers `to`, sans dépasser `to_limit` pour ce type.
    pub fn move_to(&mut self, to: &mut Inventory, item: Item, n: u32, to_limit: u32) -> u32 {
        let room = to_limit.saturating_sub(to.get(item));
        let amount = n.min(self.get(item)).min(room);
        self.counts[item.index()] -= amount;
        to.add(item, amount);
        amount
    }
}
