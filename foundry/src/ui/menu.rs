//! Écrans de menu : titre, pause, paramètres. Fonctions de dessin en mode immédiat
//! qui renvoient le choix de l'utilisateur ; l'application décide de la suite.

use super::widgets::{self, Click};
use crate::gfx;
use crate::item::{Item, ITEM_COUNT};
use crate::persist::Settings;
use macroquad::prelude::*;

pub enum TitleChoice {
    Continue { creative: bool },
    NewGame { creative: bool },
    Settings,
    Quit,
}

pub enum PauseChoice {
    Resume,
    Save,
    Load,
    Settings,
    Title,
}

pub struct SettingsOutcome {
    pub changed: bool,
    pub back: bool,
}

const BUTTON_W: f32 = 340.0;
const BUTTON_H: f32 = 46.0;
const GOLD: Color = Color::new(1.0, 0.78, 0.25, 1.0);

fn menu_button(y: f32, label: &str, enabled: bool) -> bool {
    let rect = Rect::new((screen_width() - BUTTON_W) / 2.0, y, BUTTON_W, BUTTON_H);
    widgets::button(rect, label, enabled, false) == Click::Left
}

fn dim_screen(alpha: f32) {
    gfx::fill(Rect::new(0.0, 0.0, screen_width(), screen_height()), Color::new(0.02, 0.03, 0.05, alpha));
}

fn centered_text(text: &str, y: f32, size: u16, color: Color) {
    let dims = measure_text(text, None, size, 1.0);
    draw_text(text, (screen_width() - dims.width) / 2.0, y, size as f32, color);
}

fn format_playtime(seconds: f32) -> String {
    let minutes = (seconds / 60.0) as u32;
    if minutes < 60 {
        format!("{minutes} min")
    } else {
        format!("{} h {:02}", minutes / 60, minutes % 60)
    }
}

/// Bande de convoyeur décorative : des objets défilent en bas de l'écran titre.
fn draw_conveyor(time: f32) {
    let (sw, sh) = (screen_width(), screen_height());
    let (y, h) = (sh - 84.0, 56.0);
    gfx::fill(Rect::new(0.0, y, sw, h), Color::new(0.12, 0.13, 0.15, 0.95));
    let rail = Color::new(0.35, 0.36, 0.40, 1.0);
    draw_rectangle(0.0, y, sw, 4.0, rail);
    draw_rectangle(0.0, y + h - 4.0, sw, 4.0, rail);

    let chevron = Color::new(1.0, 0.85, 0.3, 0.35);
    let spacing = 48.0;
    let mut x = -spacing + (time * 70.0) % spacing;
    while x < sw {
        draw_line(x, y + h * 0.2, x + 10.0, y + h * 0.5, 3.0, chevron);
        draw_line(x + 10.0, y + h * 0.5, x, y + h * 0.8, 3.0, chevron);
        x += spacing;
    }

    let gap = 150.0;
    let count = (sw / gap) as usize + 2;
    let total = count as f32 * gap;
    for k in 0..count {
        let px = ((time * 70.0 + k as f32 * gap) % total) - gap;
        gfx::item_icon(Item::ALL[(k * 3) % ITEM_COUNT], vec2(px, y + h / 2.0), 30.0);
    }
}

/// `saves` : temps de jeu des sauvegardes existantes, [survie, créatif].
pub fn title(saves: [Option<f32>; 2], time: f32) -> Option<TitleChoice> {
    let (sw, sh) = (screen_width(), screen_height());
    dim_screen(0.55);
    draw_conveyor(time);

    let size = 120u16;
    let dims = measure_text("FOUNDRY", None, size, 1.0);
    let (x, y) = ((sw - dims.width) / 2.0, sh * 0.22);
    draw_text("FOUNDRY", x + 5.0, y + 6.0, size as f32, Color::new(0.0, 0.0, 0.0, 0.6));
    draw_text("FOUNDRY", x, y, size as f32, GOLD);
    centered_text("Usine - science - fusée", y + 42.0, 28, widgets::LIGHT);

    let mut choice = None;
    let mut by = sh * 0.36;
    let step = 54.0;
    for (creative, label) in [(false, "Continuer"), (true, "Continuer (créatif)")] {
        if let Some(playtime) = saves[creative as usize] {
            let text = format!("{label}  ({})", format_playtime(playtime));
            if menu_button(by, &text, true) {
                choice = Some(TitleChoice::Continue { creative });
            }
            by += step;
        }
    }
    if menu_button(by, "Nouvelle partie", true) {
        choice = Some(TitleChoice::NewGame { creative: false });
    }
    by += step;
    if menu_button(by, "Mode créatif (nouvelle partie)", true) {
        choice = Some(TitleChoice::NewGame { creative: true });
    }
    by += step;
    if menu_button(by, "Paramètres", true) {
        choice = Some(TitleChoice::Settings);
    }
    by += step;
    if menu_button(by, "Quitter", true) {
        choice = Some(TitleChoice::Quit);
    }

    draw_text("Foundry - jeu d'usine en Rust", 14.0, sh - 14.0, 16.0, widgets::GREY);
    choice
}

pub fn pause(has_save: bool) -> Option<PauseChoice> {
    let (sw, sh) = (screen_width(), screen_height());
    dim_screen(0.6);
    let panel = Rect::new((sw - 420.0) / 2.0, sh * 0.2, 420.0, 440.0);
    widgets::panel(panel);
    centered_text("Pause", panel.y + 56.0, 48, WHITE);

    let mut choice = None;
    let mut by = panel.y + 90.0;
    if menu_button(by, "Reprendre", true) {
        choice = Some(PauseChoice::Resume);
    }
    by += 62.0;
    if menu_button(by, "Sauvegarder", true) {
        choice = Some(PauseChoice::Save);
    }
    by += 62.0;
    if menu_button(by, "Charger la sauvegarde", has_save) {
        choice = Some(PauseChoice::Load);
    }
    by += 62.0;
    if menu_button(by, "Paramètres", true) {
        choice = Some(PauseChoice::Settings);
    }
    by += 62.0;
    if menu_button(by, "Menu principal", true) {
        choice = Some(PauseChoice::Title);
    }
    choice
}

pub fn settings(s: &mut Settings) -> SettingsOutcome {
    let (sw, sh) = (screen_width(), screen_height());
    let before = s.clone();
    dim_screen(0.6);

    let r = Rect::new((sw - 600.0) / 2.0, (sh - 470.0) / 2.0, 600.0, 470.0);
    widgets::panel(r);
    draw_text("Paramètres", r.x + 28.0, r.y + 52.0, 40.0, WHITE);

    let label_x = r.x + 30.0;
    let ctrl_x = r.x + 290.0;
    let mut y = r.y + 100.0;

    draw_text("Musique", label_x, y + 20.0, 26.0, widgets::LIGHT);
    s.music = widgets::slider(Rect::new(ctrl_x, y + 8.0, 200.0, 10.0), s.music);
    draw_text(&format!("{}%", (s.music * 100.0).round() as u32), ctrl_x + 216.0, y + 20.0, 22.0, WHITE);
    y += 58.0;

    draw_text("Effets sonores", label_x, y + 20.0, 26.0, widgets::LIGHT);
    s.sfx = widgets::slider(Rect::new(ctrl_x, y + 8.0, 200.0, 10.0), s.sfx);
    draw_text(&format!("{}%", (s.sfx * 100.0).round() as u32), ctrl_x + 216.0, y + 20.0, 22.0, WHITE);
    y += 58.0;

    draw_text("Plein écran", label_x, y + 20.0, 26.0, widgets::LIGHT);
    let toggle = Rect::new(ctrl_x, y, 120.0, 32.0);
    if widgets::button(toggle, if s.fullscreen { "OUI" } else { "NON" }, true, s.fullscreen) == Click::Left {
        s.fullscreen = !s.fullscreen;
    }
    y += 58.0;

    draw_text("Aide à l'écran", label_x, y + 20.0, 26.0, widgets::LIGHT);
    let toggle = Rect::new(ctrl_x, y, 120.0, 32.0);
    if widgets::button(toggle, if s.show_help { "OUI" } else { "NON" }, true, s.show_help) == Click::Left {
        s.show_help = !s.show_help;
    }
    y += 58.0;

    draw_text("Sauvegarde auto", label_x, y + 20.0, 26.0, widgets::LIGHT);
    const STEPS: [u32; 5] = [0, 1, 3, 5, 10];
    let label = if s.autosave_minutes == 0 { "Désactivée".to_string() } else { format!("{} min", s.autosave_minutes) };
    let cycle = Rect::new(ctrl_x, y, 160.0, 32.0);
    if widgets::button(cycle, &label, true, false) == Click::Left {
        let pos = STEPS.iter().position(|&m| m == s.autosave_minutes).unwrap_or(2);
        s.autosave_minutes = STEPS[(pos + 1) % STEPS.len()];
    }

    let back_rect = Rect::new(r.x + (r.w - 220.0) / 2.0, r.y + r.h - 72.0, 220.0, 46.0);
    let back = widgets::button(back_rect, "Retour", true, false) == Click::Left;

    SettingsOutcome { changed: *s != before, back }
}
