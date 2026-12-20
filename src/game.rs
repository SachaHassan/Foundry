//! Orchestration : lit les entrées, applique les événements d'interface,
//! fait avancer la simulation et dessine.

use crate::building::BuildingKind;
use crate::config::*;
use crate::direction::Dir;
use crate::player::Player;
use crate::recipes::RecipeId;
use crate::research::{Research, TechId};
use crate::ui::{self, Toast, UiEvent, UiState, UiView};
use crate::viewport::Viewport;
use crate::world::{Ground, World};
use crate::render;
use macroquad::prelude::*;

const SLOT_KEYS: [KeyCode; 11] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
    KeyCode::Key9,
    KeyCode::Key0,
    KeyCode::Minus,
];

pub struct Game {
    world: World,
    research: Research,
    player: Player,
    view: Viewport,
    ui: UiState,
    inspected: Option<(i32, i32)>,
    selected: Option<BuildingKind>,
    unlocked: Vec<BuildingKind>,
    dir: Dir,
    accumulator: f32,
    toasts: Vec<Toast>,
}

impl Game {
    pub fn new() -> Self {
        let spawn = vec2(MAP_WIDTH as f32 / 2.0 + 0.5, MAP_HEIGHT as f32 / 2.0 + 0.5);
        let research = Research::new();
        let unlocked = research.rules().unlocked_buildings();
        let mut game = Self {
            world: World::generate(MAP_WIDTH, MAP_HEIGHT, MAP_SEED),
            research,
            player: Player::new(spawn),
            view: Viewport::new(spawn, DEFAULT_ZOOM),
            ui: UiState::default(),
            inspected: None,
            selected: None,
            unlocked,
            dir: Dir::Right,
            accumulator: 0.0,
            toasts: Vec::new(),
        };
        game.toast("Maintenez le clic gauche sur un gisement pour miner à la main");
        game
    }

    // ------------------------------------------------------------- Mise à jour

    pub fn update(&mut self, dt: f32) {
        let mouse: Vec2 = mouse_position().into();
        let over_ui = self.over_ui(mouse);

        self.handle_keys();
        self.handle_movement(dt);
        if !over_ui {
            let (_, wheel) = mouse_wheel();
            if wheel != 0.0 {
                self.view.zoom_at(mouse, 1.12_f32.powf(wheel.signum()));
            }
        }
        self.handle_mouse(dt, mouse, over_ui);
        self.step_simulation(dt);
        self.view.follow(self.player.pos(), dt);
        self.tick_toasts(dt);

        if let Some((x, y)) = self.inspected {
            if self.world.building(x, y).is_none() {
                self.inspected = None;
            }
        }
    }

    fn over_ui(&self, mouse: Vec2) -> bool {
        ui::is_over_ui(&self.ui, self.inspected.is_some(), self.unlocked.len(), mouse)
    }

    fn handle_keys(&mut self) {
        if is_key_pressed(KeyCode::E) {
            self.ui.inventory_open = !self.ui.inventory_open;
        }
        if is_key_pressed(KeyCode::T) {
            self.ui.research_open = !self.ui.research_open;
        }
        if is_key_pressed(KeyCode::R) {
            self.dir = self.dir.cw();
        }
        if is_key_pressed(KeyCode::X) {
            self.selected = None;
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.inspected.is_some() {
                self.inspected = None;
            } else if self.ui.inventory_open || self.ui.research_open {
                self.ui.inventory_open = false;
                self.ui.research_open = false;
            } else {
                self.selected = None;
            }
        }
        for (i, key) in SLOT_KEYS.iter().enumerate() {
            if is_key_pressed(*key) {
                if let Some(&kind) = self.unlocked.get(i) {
                    self.toggle_selection(kind);
                }
            }
        }
    }

    fn toggle_selection(&mut self, kind: BuildingKind) {
        self.selected = if self.selected == Some(kind) { None } else { Some(kind) };
    }

    fn handle_movement(&mut self, dt: f32) {
        let mut input = Vec2::ZERO;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Z) || is_key_down(KeyCode::Up) {
            input.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            input.y += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Q) || is_key_down(KeyCode::Left) {
            input.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            input.x += 1.0;
        }
        self.player.walk(input, dt, &self.world, self.research.rules());
    }

    fn handle_mouse(&mut self, dt: f32, mouse: Vec2, over_ui: bool) {
        if over_ui {
            self.player.stop_mining();
            return;
        }
        let (x, y) = self.view.tile_at(mouse);
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);

        if is_mouse_button_down(MouseButton::Right) {
            self.try_remove(x, y);
        }

        let has_building = self.world.building(x, y).is_some();
        if is_mouse_button_pressed(MouseButton::Left) && has_building && (self.selected.is_none() || shift) {
            self.inspected = Some((x, y));
            self.player.stop_mining();
            return;
        }

        match self.selected {
            Some(kind) => {
                self.player.stop_mining();
                if is_mouse_button_down(MouseButton::Left) && !shift {
                    self.try_place(kind, x, y);
                }
            }
            None => {
                if is_mouse_button_down(MouseButton::Left) {
                    self.player.mine((x, y), dt, &mut self.world, self.research.rules());
                } else {
                    self.player.stop_mining();
                }
            }
        }
    }

    fn try_place(&mut self, kind: BuildingKind, x: i32, y: i32) {
        if !self.world.can_place(kind, self.dir, x, y) {
            return;
        }
        if !self.player.can_reach(x, y, self.research.rules()) {
            self.toast("Trop loin !");
            return;
        }
        let rotating = self.world.building(x, y).is_some();
        let cost = kind.cost();
        if !rotating && !self.player.inventory.contains_all(cost) {
            self.toast("Ressources insuffisantes");
            return;
        }
        if self.world.place(kind, self.dir, x, y) && !rotating {
            self.player.inventory.take(cost);
        }
    }

    fn try_remove(&mut self, x: i32, y: i32) {
        if self.world.building(x, y).is_none() {
            return;
        }
        if !self.player.can_reach(x, y, self.research.rules()) {
            self.toast("Trop loin !");
            return;
        }
        if let Some((kind, contents)) = self.world.remove(x, y) {
            self.player.inventory.add_all(kind.cost());
            self.player.inventory.merge(&contents);
            if self.inspected == Some((x, y)) {
                self.inspected = None;
            }
        }
    }

    /// Simulation à pas fixe : indépendante du framerate.
    fn step_simulation(&mut self, dt: f32) {
        self.accumulator += dt.min(0.1);
        while self.accumulator >= SIM_STEP {
            let completed = self.world.update(SIM_STEP, &mut self.research);
            self.accumulator -= SIM_STEP;
            for id in completed {
                self.on_tech_completed(id);
            }
        }
    }

    fn on_tech_completed(&mut self, id: TechId) {
        self.unlocked = self.research.rules().unlocked_buildings();
        self.toast(&format!("Recherche terminée : {}", id.def().name));
    }

    fn toast(&mut self, text: &str) {
        if self.toasts.iter().any(|t| t.text == text && t.ttl > 1.0) {
            return;
        }
        self.toasts.push(Toast { text: text.to_string(), ttl: 3.5 });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    fn tick_toasts(&mut self, dt: f32) {
        for toast in &mut self.toasts {
            toast.ttl -= dt;
        }
        self.toasts.retain(|t| t.ttl > 0.0);
    }

    // -------------------------------------------------- Événements d'interface

    fn apply_events(&mut self, events: Vec<UiEvent>) {
        for event in events {
            match event {
                UiEvent::SelectBuilding(kind) => self.toggle_selection(kind),
                UiEvent::HandCraft(id, n) => self.hand_craft(id, n),
                UiEvent::SelectResearch(id) => {
                    if self.research.select(id) {
                        self.toast(&format!("Recherche lancée : {}", id.def().name));
                    }
                }
                UiEvent::Machine(action) => {
                    if let Some((x, y)) = self.inspected {
                        let rules = self.research.rules();
                        if let Some(building) = self.world.building_mut(x, y) {
                            building.apply(action, &mut self.player.inventory, rules);
                        }
                    }
                }
                UiEvent::CloseInventory => self.ui.inventory_open = false,
                UiEvent::CloseResearch => self.ui.research_open = false,
                UiEvent::CloseInspect => self.inspected = None,
            }
        }
    }

    fn hand_craft(&mut self, id: RecipeId, n: u32) {
        let data = id.data();
        let cap = self.research.rules().backpack;
        for _ in 0..n {
            let inv = &mut self.player.inventory;
            if !inv.contains_all(data.inputs) || inv.get(data.output) >= cap {
                break;
            }
            inv.take(data.inputs);
            inv.add(data.output, 1);
        }
    }

    // ------------------------------------------------------------------ Rendu

    pub fn draw(&mut self) {
        clear_background(Color::new(0.05, 0.06, 0.07, 1.0));
        let time = get_time() as f32;
        let mouse: Vec2 = mouse_position().into();

        render::draw_world(&self.world, &self.view, time);
        self.draw_ghost(mouse, time);
        self.player.draw(&self.view, time);

        let events = self.build_ui(mouse, time);
        self.apply_events(events);
    }

    fn build_ui(&self, mouse: Vec2, time: f32) -> Vec<UiEvent> {
        let rules = self.research.rules();
        let inspect = self
            .inspected
            .and_then(|(x, y)| self.world.building(x, y))
            .and_then(|b| b.inspect(rules));
        let tooltip = if self.over_ui(mouse) { None } else { self.hover_text(mouse) };
        let view = UiView {
            player: &self.player.inventory,
            research: &self.research,
            rules,
            unlocked: &self.unlocked,
            selected: self.selected,
            dir: self.dir,
            inspect: inspect.as_ref(),
            toasts: &self.toasts,
            tooltip,
            time,
        };
        ui::draw(&self.ui, &view)
    }

    fn hover_text(&self, mouse: Vec2) -> Option<String> {
        let (x, y) = self.view.tile_at(mouse);
        if let Some(building) = self.world.building(x, y) {
            return Some(building.kind().label().to_string());
        }
        match self.world.terrain().get(x, y)? {
            Ground::Ore(item) => Some(format!("{} : {} restants", item.label(), self.world.terrain().amount(x, y))),
            Ground::Water => Some("Eau".to_string()),
            Ground::Grass => None,
        }
    }

    /// Aperçu sous le curseur : contour vert (ok), orange (trop cher), rouge (impossible).
    fn draw_ghost(&self, mouse: Vec2, time: f32) {
        if self.over_ui(mouse) {
            return;
        }
        let (x, y) = self.view.tile_at(mouse);
        let Some(ground) = self.world.terrain().get(x, y) else {
            return;
        };
        let rect = self.view.tile_rect(x, y);
        let rules = self.research.rules();
        let existing = self.world.building(x, y).is_some();

        let Some(kind) = self.selected else {
            if existing || ground.ore().is_some() {
                draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, Color::new(1.0, 1.0, 1.0, 0.5));
            }
            return;
        };

        // Cercle de portée autour du joueur
        let pc = self.view.world_to_screen(self.player.pos());
        draw_circle_lines(pc.x, pc.y, rules.reach * self.view.zoom(), 1.5, Color::new(1.0, 1.0, 1.0, 0.15));

        if !existing {
            if let Some(ghost) = kind.create(self.dir, ground.ore()) {
                ghost.draw(rect, time);
            }
        }
        let placeable = self.world.can_place(kind, self.dir, x, y)
            && self.player.can_reach(x, y, rules);
        let affordable = existing || self.player.inventory.contains_all(kind.cost());
        let color = if !placeable {
            Color::new(1.0, 0.3, 0.3, 0.9)
        } else if !affordable {
            Color::new(1.0, 0.65, 0.2, 0.9)
        } else {
            Color::new(0.3, 1.0, 0.4, 0.9)
        };
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 3.0, color);
    }
}
