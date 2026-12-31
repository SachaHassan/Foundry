#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod building;
mod config;
mod craftbook;
mod direction;
mod game;
mod gfx;
mod iso;
mod item;
mod mapdata;
mod persist;
mod player;
mod recipes;
mod render;
mod research;
mod save;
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
    // Un premier écran pendant la synthèse de la musique (quelques instants).
    clear_background(Color::new(0.05, 0.06, 0.07, 1.0));
    draw_text("Chargement...", 30.0, 60.0, 36.0, WHITE);
    next_frame().await;

    let audio = audio::Audio::load().await;
    let mut app = app::App::new(audio);
    loop {
        app.update(get_frame_time());
        app.draw();
        if app.should_quit() {
            break;
        }
        next_frame().await;
    }
}
