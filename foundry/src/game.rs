//! Orchestration : lit les entrées, fait avancer la simulation, dessine.

use crate::building::BuildingKind;
use crate::config::*;
use crate::direction::Dir;
use crate::viewport::Viewport;
use crate::world::World;
use crate::{render, ui};
use macroquad::prelude::*;

const SLOT_KEYS: [KeyCode; 6] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
];

pub struct Game {
    world: World,
    view: Viewport,
    selected: usize,
    dir: Dir,
    accumulator: f32,
    last_mouse: Vec2,
}

impl Game {
    pub fn new() -> Self {
        let center = vec2(MAP_WIDTH as f32 / 2.0, MAP_HEIGHT as f32 / 2.0);
        Self {
            world: World::generate(MAP_WIDTH, MAP_HEIGHT, MAP_SEED),
            view: Viewport::new(center, DEFAULT_ZOOM),
            selected: 0,
            dir: Dir::Right,
            accumulator: 0.0,
            last_mouse: Vec2::ZERO,
        }
    }

    pub fn update(&mut self, dt: f32) {
        let mouse: Vec2 = mouse_position().into();
        self.handle_camera(dt, mouse);
        self.handle_selection(mouse);
        self.handle_build(mouse);
        self.last_mouse = mouse;
        self.step_simulation(dt);
    }

    pub fn draw(&self) {
        clear_background(Color::new(0.05, 0.06, 0.07, 1.0));
        let time = get_time() as f32;
        render::draw_world(&self.world, &self.view, time);
        self.draw_ghost(time);
        ui::draw(&self.world.totals(), self.selected, self.dir, time);
    }

    fn selected_kind(&self) -> BuildingKind {
        BuildingKind::HOTBAR[self.selected]
    }

    fn handle_camera(&mut self, dt: f32, mouse: Vec2) {
        let mut pan = Vec2::ZERO;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Z) || is_key_down(KeyCode::Up) {
            pan.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            pan.y += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Q) || is_key_down(KeyCode::Left) {
            pan.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            pan.x += 1.0;
        }
        if pan != Vec2::ZERO {
            let boost = if is_key_down(KeyCode::LeftShift) { 2.0 } else { 1.0 };
            self.view.pan(pan.normalize() * PAN_SPEED * boost * dt);
        }

        if is_mouse_button_down(MouseButton::Middle) {
            self.view.pan(self.last_mouse - mouse);
        }

        let (_, wheel) = mouse_wheel();
        if wheel != 0.0 {
            self.view.zoom_at(mouse, 1.12_f32.powf(wheel.signum()));
        }
    }

    fn handle_selection(&mut self, mouse: Vec2) {
        for (i, key) in SLOT_KEYS.iter().enumerate() {
            if is_key_pressed(*key) {
                self.selected = i;
            }
        }
        if is_key_pressed(KeyCode::R) {
            self.dir = self.dir.cw();
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(i) = ui::slot_at(mouse) {
                self.selected = i;
            }
        }
    }

    fn handle_build(&mut self, mouse: Vec2) {
        if ui::is_over_hud(mouse) {
            return;
        }
        let (x, y) = self.view.tile_at(mouse);
        if is_mouse_button_down(MouseButton::Left) {
            self.world.place(self.selected_kind(), self.dir, x, y);
        }
        if is_mouse_button_down(MouseButton::Right) {
            self.world.remove(x, y);
        }
    }

    /// Simulation à pas fixe : indépendante du framerate.
    fn step_simulation(&mut self, dt: f32) {
        self.accumulator += dt.min(0.1);
        while self.accumulator >= SIM_STEP {
            self.world.update(SIM_STEP);
            self.accumulator -= SIM_STEP;
        }
    }

    /// Aperçu du bâtiment sous le curseur, contour vert (ok) ou rouge (impossible).
    fn draw_ghost(&self, time: f32) {
        let mouse: Vec2 = mouse_position().into();
        if ui::is_over_hud(mouse) {
            return;
        }
        let (x, y) = self.view.tile_at(mouse);
        let Some(ground) = self.world.terrain().get(x, y) else {
            return;
        };
        let kind = self.selected_kind();
        let rect = self.view.tile_rect(x, y);

        if self.world.building(x, y).is_none() {
            if let Some(ghost) = kind.create(self.dir, ground.ore()) {
                ghost.draw(rect, time);
            }
        }
        let color = if self.world.can_place(kind, self.dir, x, y) {
            Color::new(0.3, 1.0, 0.4, 0.9)
        } else {
            Color::new(1.0, 0.3, 0.3, 0.9)
        };
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 3.0, color);
    }
}
