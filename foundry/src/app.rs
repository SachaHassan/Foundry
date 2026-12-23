//! L'application : enchaîne écran titre, partie, pause et paramètres,
//! et possède l'audio, les réglages et le fichier de sauvegarde.

use crate::audio::{Audio, Sfx};
use crate::config::*;
use crate::game::Game;
use crate::persist::{self, Settings, SAVE_FILE};
use crate::render;
use crate::ui::menu::{self, PauseChoice, TitleChoice};
use crate::viewport::Viewport;
use crate::world::World;
use macroquad::prelude::*;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Title,
    Playing,
    Paused,
    Settings { from_pause: bool },
}

pub struct App {
    screen: Screen,
    game: Option<Game>,
    settings: Settings,
    audio: Audio,
    backdrop: World,
    backdrop_view: Viewport,
    has_save: bool,
    save_playtime: Option<f32>,
    message: Option<(String, f32)>,
    fullscreen_applied: bool,
    quit: bool,
}

impl App {
    pub fn new(mut audio: Audio) -> Self {
        let settings = Settings::load();
        audio.apply(&settings);
        if settings.fullscreen {
            set_fullscreen(true);
        }
        let save = persist::read(SAVE_FILE);
        let center = vec2(MAP_WIDTH as f32 / 2.0, MAP_HEIGHT as f32 / 2.0);
        Self {
            screen: Screen::Title,
            game: None,
            fullscreen_applied: settings.fullscreen,
            settings,
            audio,
            backdrop: World::generate(MAP_WIDTH, MAP_HEIGHT, MAP_SEED),
            backdrop_view: Viewport::new(center, 40.0),
            has_save: save.is_some(),
            save_playtime: save.as_deref().and_then(persist::peek_playtime),
            message: None,
            quit: false,
        }
    }

    pub fn should_quit(&self) -> bool {
        self.quit
    }

    // ------------------------------------------------------------ Mise à jour

    pub fn update(&mut self, dt: f32) {
        self.audio.start_music();
        if let Some((_, ttl)) = &mut self.message {
            *ttl -= dt;
        }
        if matches!(self.message, Some((_, ttl)) if ttl <= 0.0) {
            self.message = None;
        }

        let screen = self.screen;
        match screen {
            Screen::Playing => {
                let mut flow = None;
                if let Some(game) = self.game.as_mut() {
                    flow = Some(game.update(dt, &self.settings));
                    for sfx in game.take_sfx() {
                        self.audio.play(sfx);
                    }
                }
                if let Some(flow) = flow {
                    if flow.pause {
                        self.screen = Screen::Paused;
                    }
                    if flow.autosave {
                        self.save(true);
                    }
                }
            }
            Screen::Paused => {
                if is_key_pressed(KeyCode::Escape) {
                    self.screen = Screen::Playing;
                }
            }
            Screen::Settings { from_pause } => {
                if is_key_pressed(KeyCode::Escape) {
                    self.leave_settings(from_pause);
                }
            }
            Screen::Title => {}
        }
    }

    // ------------------------------------------------------------------ Rendu

    pub fn draw(&mut self) {
        let time = get_time() as f32;
        let screen = self.screen;
        match screen {
            Screen::Title => {
                self.draw_backdrop(time);
                if let Some(choice) = menu::title(self.has_save, self.save_playtime, time) {
                    self.audio.play(Sfx::Click);
                    self.on_title(choice);
                }
            }
            Screen::Playing => {
                if let Some(game) = self.game.as_mut() {
                    game.draw_scene(time, true);
                    game.draw_hud(time);
                    for sfx in game.take_sfx() {
                        self.audio.play(sfx);
                    }
                }
            }
            Screen::Paused => {
                if let Some(game) = &self.game {
                    game.draw_scene(time, false);
                }
                if let Some(choice) = menu::pause(self.has_save) {
                    self.audio.play(Sfx::Click);
                    self.on_pause(choice);
                }
            }
            Screen::Settings { from_pause } => {
                let behind_is_game = from_pause && self.game.is_some();
                if behind_is_game {
                    if let Some(game) = &self.game {
                        game.draw_scene(time, false);
                    }
                } else {
                    self.draw_backdrop(time);
                }
                let outcome = menu::settings(&mut self.settings);
                if outcome.changed {
                    self.apply_settings();
                }
                if outcome.back {
                    self.audio.play(Sfx::Click);
                    self.leave_settings(from_pause);
                }
            }
        }
        self.draw_message();
    }

    fn draw_backdrop(&mut self, time: f32) {
        let spawn = vec2(MAP_WIDTH as f32 / 2.0, MAP_HEIGHT as f32 / 2.0);
        let drift = vec2((time * 0.05).sin() * 18.0, (time * 0.04).cos() * 12.0);
        self.backdrop_view.set_center(spawn + drift);
        clear_background(Color::new(0.05, 0.06, 0.07, 1.0));
        render::draw_world(&self.backdrop, &self.backdrop_view, time, 0.0, None);
    }

    fn draw_message(&self) {
        let Some((text, ttl)) = &self.message else {
            return;
        };
        let alpha = ttl.clamp(0.0, 1.0);
        let dims = measure_text(text, None, 26, 1.0);
        let (x, y) = ((screen_width() - dims.width) / 2.0, screen_height() - 50.0);
        draw_rectangle(x - 14.0, y - 28.0, dims.width + 28.0, 40.0, Color::new(0.0, 0.0, 0.0, 0.7 * alpha));
        draw_text(text, x, y, 26.0, Color::new(1.0, 1.0, 1.0, alpha));
    }

    // ---------------------------------------------------------------- Actions

    fn on_title(&mut self, choice: TitleChoice) {
        match choice {
            TitleChoice::Continue => self.load_game(),
            TitleChoice::NewGame => self.new_game(),
            TitleChoice::Settings => self.screen = Screen::Settings { from_pause: false },
            TitleChoice::Quit => self.quit = true,
        }
    }

    fn on_pause(&mut self, choice: PauseChoice) {
        match choice {
            PauseChoice::Resume => self.screen = Screen::Playing,
            PauseChoice::Save => self.save(false),
            PauseChoice::Load => self.load_game(),
            PauseChoice::Settings => self.screen = Screen::Settings { from_pause: true },
            PauseChoice::Title => {
                self.save(true); // filet de sécurité avant de quitter la partie
                self.game = None;
                self.screen = Screen::Title;
            }
        }
    }

    fn leave_settings(&mut self, from_pause: bool) {
        self.settings.save();
        self.screen = if from_pause { Screen::Paused } else { Screen::Title };
    }

    fn apply_settings(&mut self) {
        self.audio.apply(&self.settings);
        if self.settings.fullscreen != self.fullscreen_applied {
            set_fullscreen(self.settings.fullscreen);
            self.fullscreen_applied = self.settings.fullscreen;
        }
    }

    fn new_game(&mut self) {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(1);
        let seed = (millis % 1_000_000) as u32 + 1;
        self.game = Some(Game::new_game(seed));
        self.screen = Screen::Playing;
    }

    fn load_game(&mut self) {
        match persist::read(SAVE_FILE) {
            Some(text) => match Game::from_save(&text) {
                Some(game) => {
                    self.game = Some(game);
                    self.screen = Screen::Playing;
                    self.say("Partie chargée");
                }
                None => self.say("Sauvegarde illisible"),
            },
            None => self.say("Aucune sauvegarde trouvée"),
        }
    }

    fn save(&mut self, auto: bool) {
        let Some(game) = &self.game else {
            return;
        };
        let result = persist::write(SAVE_FILE, &game.to_save_string());
        let playtime = game.playtime();
        match result {
            Ok(()) => {
                self.has_save = true;
                self.save_playtime = Some(playtime);
                self.say(if auto { "Sauvegarde automatique" } else { "Partie sauvegardée" });
            }
            Err(e) => self.say(&format!("Échec de la sauvegarde : {e}")),
        }
    }

    fn say(&mut self, text: &str) {
        self.message = Some((text.to_string(), 3.0));
    }
}
