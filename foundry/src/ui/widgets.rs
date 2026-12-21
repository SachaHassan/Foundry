//! Petits composants d'interface en mode immédiat (dessin + détection de clic).

use crate::gfx;
use crate::item::{Inventory, Item};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Click {
    None,
    Left,
    Right,
}

pub const LIGHT: Color = Color::new(0.90, 0.92, 0.96, 1.0);
pub const GREY: Color = Color::new(0.55, 0.58, 0.64, 1.0);

pub fn mouse() -> Vec2 {
    mouse_position().into()
}

pub fn panel(rect: Rect) {
    gfx::fill(rect, Color::new(0.05, 0.06, 0.09, 0.88));
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.5, Color::new(0.45, 0.55, 0.75, 0.35));
    draw_rectangle(rect.x, rect.y, rect.w, 2.0, Color::new(0.45, 0.65, 1.0, 0.5));
}

/// Clic (front montant) dans `rect`.
pub fn click_in(rect: Rect) -> Click {
    if !rect.contains(mouse()) {
        return Click::None;
    }
    if is_mouse_button_pressed(MouseButton::Left) {
        Click::Left
    } else if is_mouse_button_pressed(MouseButton::Right) {
        Click::Right
    } else {
        Click::None
    }
}

/// Fond de ligne cliquable (le contenu est dessiné par l'appelant).
pub fn row(rect: Rect, enabled: bool, highlight: bool) -> Click {
    let hover = enabled && rect.contains(mouse());
    let bg = if highlight {
        Color::new(0.25, 0.35, 0.55, 0.95)
    } else if !enabled {
        Color::new(0.10, 0.10, 0.12, 0.9)
    } else if hover {
        Color::new(0.22, 0.26, 0.32, 0.95)
    } else {
        Color::new(0.14, 0.16, 0.20, 0.95)
    };
    gfx::fill(rect, bg);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, Color::new(1.0, 1.0, 1.0, 0.12));
    if enabled {
        click_in(rect)
    } else {
        Click::None
    }
}

pub fn button(rect: Rect, label: &str, enabled: bool, highlight: bool) -> Click {
    let click = row(rect, enabled, highlight);
    let dims = measure_text(label, None, 18, 1.0);
    let color = if enabled { WHITE } else { GREY };
    draw_text(label, rect.x + (rect.w - dims.width) / 2.0, rect.y + rect.h / 2.0 + 6.0, 18.0, color);
    click
}

/// Case d'inventaire : icône + quantité.
pub fn item_slot(rect: Rect, item: Item, count: u32, enabled: bool) -> Click {
    let click = row(rect, enabled, false);
    let alpha = if count > 0 { 1.0 } else { 0.35 };
    gfx::item_icon(item, vec2(rect.x + rect.h * 0.5, rect.y + rect.h * 0.5), rect.h * 0.48);
    draw_text(&count.to_string(), rect.x + rect.h + 2.0, rect.y + rect.h * 0.5 + 6.0, 19.0, Color::new(1.0, 1.0, 1.0, alpha));
    click
}

pub fn progress_bar(rect: Rect, t: f32, color: Color) {
    gfx::fill(rect, Color::new(0.0, 0.0, 0.0, 0.6));
    draw_rectangle(rect.x, rect.y, rect.w * t.clamp(0.0, 1.0), rect.h, color);
}

pub fn close_button(window: Rect) -> bool {
    let r = Rect::new(window.x + window.w - 30.0, window.y + 6.0, 24.0, 24.0);
    button(r, "x", true, false) == Click::Left
}

/// Dessine une liste de coûts (icône + quantité), en rouge si `have` ne suffit pas.
/// Renvoie la largeur occupée.
pub fn draw_cost(x: f32, y: f32, cost: &[(Item, u32)], have: Option<&Inventory>) -> f32 {
    let mut cx = x;
    for &(item, n) in cost {
        gfx::item_icon(item, vec2(cx + 8.0, y), 16.0);
        let ok = have.map_or(true, |inv| inv.get(item) >= n);
        let color = if ok { WHITE } else { Color::new(1.0, 0.4, 0.4, 1.0) };
        let s = n.to_string();
        draw_text(&s, cx + 20.0, y + 5.0, 18.0, color);
        cx += 24.0 + measure_text(&s, None, 18, 1.0).width + 8.0;
    }
    cx - x
}

/// Découpe un texte en lignes qui tiennent dans `max_w` pixels.
pub fn wrap(text: &str, size: u16, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() { word.to_string() } else { format!("{current} {word}") };
        if measure_text(&candidate, None, size, 1.0).width > max_w && !current.is_empty() {
            lines.push(std::mem::take(&mut current));
            current = word.to_string();
        } else {
            current = candidate;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Curseur horizontal (0..1) : renvoie la nouvelle valeur.
pub fn slider(rect: Rect, value: f32) -> f32 {
    let m = mouse();
    let grab = Rect::new(rect.x - 8.0, rect.y - 10.0, rect.w + 16.0, rect.h + 20.0);
    let mut v = value;
    if is_mouse_button_down(MouseButton::Left) && grab.contains(m) {
        v = ((m.x - rect.x) / rect.w).clamp(0.0, 1.0);
    }
    gfx::fill(rect, Color::new(0.0, 0.0, 0.0, 0.6));
    draw_rectangle(rect.x, rect.y, rect.w * v, rect.h, Color::new(0.4, 0.7, 1.0, 0.9));
    draw_circle(rect.x + rect.w * v, rect.y + rect.h / 2.0, rect.h * 0.9, WHITE);
    v
}
