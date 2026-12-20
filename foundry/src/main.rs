mod building;
mod config;
mod direction;
mod game;
mod gfx;
mod item;
mod recipes;
mod render;
mod ui;
mod viewport;
mod world;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Foundry".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = game::Game::new();
    loop {
        game.update(get_frame_time());
        game.draw();
        next_frame().await;
    }
}
