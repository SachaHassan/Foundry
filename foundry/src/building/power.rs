//! Bâtiments d'énergie et d'infrastructure : poteau, générateur, panneau solaire,
//! accumulateur, lampadaire. Le calcul des réseaux se trouve dans `world/power.rs`.

use super::{Action, Building, BuildingKind, Inspect};
use crate::config::*;
use crate::direction::Dir;
use crate::gfx;
use crate::iso::Tile;
use crate::item::{Inventory, Item};
use crate::research::Rules;
use crate::save::{Out, Tokens};
use macroquad::prelude::*;

const FUELS: [Item; 2] = [Item::Coal, Item::Fuel];

fn burn_time(item: Item) -> f32 {
    if item == Item::Fuel {
        FUEL_BURN_TIME
    } else {
        COAL_BURN_TIME
    }
}

// ------------------------------------------------------------------- Poteau

pub struct PowerPole;

impl PowerPole {
    pub fn new() -> Self {
        Self
    }
}

impl Building for PowerPole {
    fn kind(&self) -> BuildingKind {
        BuildingKind::PowerPole
    }

    fn dir(&self) -> Dir {
        Dir::Up
    }

    fn update(&mut self, _dt: f32, _rules: &Rules) {}

    fn inspect(&self, _rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new("Poteau électrique");
        info.lines.push("Relie les bâtiments proches au réseau".to_string());
        info.lines.push("et se connecte aux autres poteaux.".to_string());
        Some(info)
    }

    fn draw(&self, t: &Tile, _time: f32) {
        let wood = Color::new(0.45, 0.32, 0.20, 1.0);
        t.block(0.42, 0.42, 0.58, 0.58, 0.0, 0.95, wood);
        t.block(0.20, 0.44, 0.80, 0.56, 0.78, 0.86, gfx::darken(wood, 0.1));
        for u in [0.22_f32, 0.78] {
            t.disc(u, 0.5, 0.88, 0.035, Color::new(0.8, 0.85, 0.9, 1.0));
        }
        t.disc(0.5, 0.5, 0.97, 0.045, Color::new(1.0, 0.85, 0.2, 1.0));
    }
}

// --------------------------------------------------------------- Générateur

/// Brûle du charbon ou du carburant (alimenté par convoyeur) pour produire de l'électricité.
pub struct Generator {
    fuel: Inventory,
    burning: Option<Item>,
    burn_left: f32,
    load: f32,
}

impl Generator {
    pub fn new() -> Self {
        Self { fuel: Inventory::default(), burning: None, burn_left: 0.0, load: 0.0 }
    }

    fn fuel_count(&self) -> u32 {
        FUELS.iter().map(|&i| self.fuel.get(i)).sum()
    }

    fn is_burning(&self) -> bool {
        self.load > 0.0 && self.burn_left > 0.0
    }
}

impl Building for Generator {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Generator
    }

    fn dir(&self) -> Dir {
        Dir::Up
    }

    fn update(&mut self, _dt: f32, _rules: &Rules) {}

    fn can_pull(&self) -> bool {
        true
    }

    fn try_input(&mut self, item: Item, _from: Dir, _rules: &Rules) -> bool {
        if !FUELS.contains(&item) || self.fuel.get(item) >= GENERATOR_FUEL_CAP {
            return false;
        }
        self.fuel.add(item, 1);
        true
    }

    fn power_capacity(&self, rules: &Rules) -> f32 {
        if self.burn_left > 0.0 || self.fuel_count() > 0 {
            GENERATOR_KW * rules.power_output
        } else {
            0.0
        }
    }

    fn set_load(&mut self, load: f32, dt: f32) {
        self.load = load;
        if load <= 0.0 {
            return;
        }
        if self.burn_left <= 0.0 {
            self.burning = None;
            for item in FUELS {
                if self.fuel.get(item) > 0 {
                    self.fuel.remove(item, 1);
                    self.burning = Some(item);
                    self.burn_left = burn_time(item);
                    break;
                }
            }
        }
        if self.burn_left > 0.0 {
            self.burn_left -= dt * load;
        }
    }

    fn light_radius(&self) -> f32 {
        if self.is_burning() {
            2.5
        } else {
            0.0
        }
    }

    fn inspect(&self, rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new("Générateur");
        info.lines.push(format!("Puissance max : {:.0} kW", GENERATOR_KW * rules.power_output));
        info.lines.push(format!("Charge : {:.0}%", self.load * 100.0));
        if self.burn_left > 0.0 {
            info.lines.push(format!("Combustion en cours ({:.0} s)", self.burn_left));
        } else if self.fuel_count() == 0 {
            info.lines.push("Sans combustible !".to_string());
        }
        for item in FUELS {
            if self.fuel.get(item) > 0 {
                info.contents.push((item, self.fuel.get(item)));
            }
        }
        info.accepts = FUELS.to_vec();
        Some(info)
    }

    fn apply(&mut self, action: Action, player: &mut Inventory, rules: &Rules) {
        match action {
            Action::Take(item, n) => {
                self.fuel.move_to(player, item, n, rules.backpack);
            }
            Action::Put(item, n) => {
                if FUELS.contains(&item) {
                    player.move_to(&mut self.fuel, item, n, GENERATOR_FUEL_CAP);
                }
            }
            _ => {}
        }
    }

    fn drain(&mut self) -> Inventory {
        std::mem::take(&mut self.fuel)
    }

    fn save_state(&self, out: &mut Out) {
        out.inv(&self.fuel).item_opt(self.burning).num(self.burn_left);
    }

    fn load_state(&mut self, t: &mut Tokens<'_>) {
        self.fuel = t.inv();
        self.burning = t.item_opt();
        self.burn_left = t.f32();
    }

    fn draw(&self, t: &Tile, time: f32) {
        let burning = self.is_burning();
        t.block(0.08, 0.08, 0.92, 0.92, 0.0, 0.18, Color::new(0.28, 0.28, 0.32, 1.0));
        t.block(0.14, 0.16, 0.60, 0.84, 0.18, 0.62, Color::new(0.55, 0.35, 0.22, 1.0));
        t.block(0.62, 0.18, 0.86, 0.42, 0.18, 0.52, Color::new(0.40, 0.43, 0.50, 1.0));
        // Porte du foyer
        let flicker = if burning { 0.75 + 0.25 * (time * 10.0).sin() } else { 0.1 };
        t.face_v(0.84, 0.22, 0.52, 0.24, 0.44, Color::new(1.0 * flicker, 0.5 * flicker, 0.12 * flicker, 1.0));
        // Cheminée et fumée
        t.block(0.68, 0.24, 0.80, 0.36, 0.52, 0.98, Color::new(0.22, 0.22, 0.25, 1.0));
        if burning {
            let top = t.pt(0.74, 0.30, 1.0);
            for k in 0..3 {
                let ph = (time * 0.7 + k as f32 / 3.0).fract();
                let x = top.x + (ph * 6.0 + k as f32).sin() * t.hw * 0.08;
                let y = top.y - ph * t.hw;
                draw_circle(x, y, t.hw * (0.07 + 0.13 * ph), Color::new(0.25, 0.25, 0.25, 0.5 * (1.0 - ph)));
            }
        }
        t.bar(self.fuel_count() as f32 / (2 * GENERATOR_FUEL_CAP) as f32, Color::new(0.95, 0.6, 0.2, 0.9));
    }
}

// ----------------------------------------------------------- Panneau solaire

pub struct SolarPanel;

impl SolarPanel {
    pub fn new() -> Self {
        Self
    }
}

impl Building for SolarPanel {
    fn kind(&self) -> BuildingKind {
        BuildingKind::SolarPanel
    }

    fn dir(&self) -> Dir {
        Dir::Up
    }

    fn update(&mut self, _dt: f32, _rules: &Rules) {}

    fn power_capacity(&self, rules: &Rules) -> f32 {
        SOLAR_KW * rules.daylight * rules.power_output
    }

    fn inspect(&self, rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new("Panneau solaire");
        info.lines.push(format!("Production actuelle : {:.0} kW", self.power_capacity(rules)));
        info.lines.push(format!("Ensoleillement : {:.0}%", rules.daylight * 100.0));
        Some(info)
    }

    fn draw(&self, t: &Tile, _time: f32) {
        t.block(0.44, 0.44, 0.56, 0.56, 0.0, 0.30, Color::new(0.35, 0.36, 0.40, 1.0));
        t.block(0.06, 0.06, 0.94, 0.94, 0.30, 0.36, Color::new(0.10, 0.18, 0.38, 1.0));
        let grid = Color::new(0.5, 0.65, 0.9, 0.5);
        for k in 1..4 {
            let f = 0.06 + 0.88 * k as f32 * 0.25;
            t.line((f, 0.06, 0.362), (f, 0.94, 0.362), 1.0, grid);
            t.line((0.06, f, 0.362), (0.94, f, 0.362), 1.0, grid);
        }
        t.quad(0.14, 0.14, 0.42, 0.30, 0.364, Color::new(1.0, 1.0, 1.0, 0.14));
    }
}

// ------------------------------------------------------------- Accumulateur

pub struct Accumulator {
    stored: f32,
}

impl Accumulator {
    pub fn new() -> Self {
        Self { stored: 0.0 }
    }
}

impl Building for Accumulator {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Accumulator
    }

    fn dir(&self) -> Dir {
        Dir::Up
    }

    fn update(&mut self, _dt: f32, _rules: &Rules) {}

    fn energy(&self) -> (f32, f32) {
        (self.stored, ACCUMULATOR_CAPACITY)
    }

    fn add_energy(&mut self, delta: f32) {
        self.stored = (self.stored + delta).clamp(0.0, ACCUMULATOR_CAPACITY);
    }

    fn inspect(&self, _rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new("Accumulateur");
        info.lines.push(format!("Énergie : {:.0} / {:.0} kW·s", self.stored, ACCUMULATOR_CAPACITY));
        info.progress = Some(self.stored / ACCUMULATOR_CAPACITY);
        Some(info)
    }

    fn save_state(&self, out: &mut Out) {
        out.num(self.stored);
    }

    fn load_state(&mut self, t: &mut Tokens<'_>) {
        self.stored = t.f32().clamp(0.0, ACCUMULATOR_CAPACITY);
    }

    fn draw(&self, t: &Tile, time: f32) {
        let level = self.stored / ACCUMULATOR_CAPACITY;
        let body = Color::new(0.22, 0.46, 0.50, 1.0);
        t.block(0.10, 0.15, 0.46, 0.85, 0.0, 0.55, body);
        t.block(0.54, 0.15, 0.90, 0.85, 0.0, 0.55, body);
        for u in [0.28_f32, 0.72] {
            t.block(u - 0.08, 0.40, u + 0.08, 0.60, 0.55, 0.64, Color::new(0.7, 0.72, 0.78, 1.0));
        }
        // Voyants de charge sur la face avant
        for k in 0..4 {
            let lit = (k as f32 + 0.5) / 4.0 <= level;
            let c = if lit { Color::new(0.4, 1.0, 0.6, 1.0) } else { Color::new(0.05, 0.12, 0.12, 1.0) };
            let z0 = 0.08 + k as f32 * 0.11;
            t.face_v(0.85, 0.16, 0.40, z0, z0 + 0.07, c);
            t.face_v(0.85, 0.60, 0.84, z0, z0 + 0.07, c);
        }
        if level > 0.02 {
            let pulse = 0.5 + 0.5 * (time * 3.0).sin();
            t.disc(0.28, 0.5, 0.65, 0.04, Color::new(0.5, 1.0, 0.7, 0.4 + 0.6 * pulse));
        }
    }
}

// -------------------------------------------------------------- Lampadaire

pub struct Lamp {
    power: f32,
}

impl Lamp {
    pub fn new() -> Self {
        Self { power: 0.0 }
    }

    fn lit(&self) -> bool {
        self.power > 0.3
    }
}

impl Building for Lamp {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Lamp
    }

    fn dir(&self) -> Dir {
        Dir::Up
    }

    fn update(&mut self, _dt: f32, _rules: &Rules) {}

    fn power_demand(&self) -> f32 {
        LAMP_KW
    }

    fn set_power(&mut self, satisfaction: f32) {
        self.power = satisfaction;
    }

    fn light_radius(&self) -> f32 {
        if self.lit() {
            LAMP_RADIUS
        } else {
            0.0
        }
    }

    fn inspect(&self, _rules: &Rules) -> Option<Inspect> {
        let mut info = Inspect::new("Lampadaire");
        info.lines.push(format!("Consommation : {:.0} kW", LAMP_KW));
        info.lines.push(if self.lit() { "Allumé".to_string() } else { "Éteint (pas de courant)".to_string() });
        Some(info)
    }

    fn draw(&self, t: &Tile, _time: f32) {
        t.block(0.46, 0.46, 0.54, 0.54, 0.0, 0.85, Color::new(0.25, 0.26, 0.30, 1.0));
        let head = if self.lit() { Color::new(1.0, 0.93, 0.6, 1.0) } else { Color::new(0.42, 0.42, 0.38, 1.0) };
        t.disc(0.5, 0.5, 0.88, 0.10, head);
        if self.lit() {
            t.ring(0.5, 0.5, 0.88, 0.14, 1.5, Color::new(1.0, 0.95, 0.7, 0.5));
        }
    }
}
