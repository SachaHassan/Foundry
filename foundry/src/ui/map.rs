//! Écran de carte (touche M) : zones explorées, bâtiments, position du joueur et repères.
//!
//! La carte est orientée comme la vue du jeu (pivotée de 45°) : le haut de l'écran est la direction de la
//! touche Z. Clic gauche + glisser : déplacer. Molette : zoom. Clic droit (ou N) : poser un repère.

use super::widgets;
use crate::mapdata::{self as md, MapData, CELL};
use macroquad::prelude::*;
use std::f32::consts::SQRT_2;

const PANEL_W: f32 = 270.0;
const HEADER_H: f32 = 48.0;
const LEGEND_H: f32 = 140.0;
const MAX_NAME: usize = 24;

const COLORS: [Color; 8] = [
    Color::new(0.95, 0.30, 0.30, 1.0),
    Color::new(0.97, 0.60, 0.20, 1.0),
    Color::new(0.97, 0.85, 0.25, 1.0),
    Color::new(0.35, 0.85, 0.40, 1.0),
    Color::new(0.30, 0.85, 0.85, 1.0),
    Color::new(0.35, 0.55, 0.97, 1.0),
    Color::new(0.75, 0.45, 0.95, 1.0),
    Color::new(0.95, 0.95, 0.95, 1.0),
];

fn code_color(code: u8) -> Color {
    match code {
        md::GRASS => Color::new(0.22, 0.42, 0.22, 1.0),
        md::FOREST => Color::new(0.12, 0.30, 0.16, 1.0),
        md::WATER => Color::new(0.15, 0.35, 0.62, 1.0),
        md::IRON => Color::new(0.60, 0.68, 0.85, 1.0),
        md::COPPER => Color::new(0.90, 0.55, 0.30, 1.0),
        md::STONE => Color::new(0.65, 0.64, 0.60, 1.0),
        md::COAL => Color::new(0.08, 0.08, 0.10, 1.0),
        md::SAND => Color::new(0.88, 0.80, 0.52, 1.0),
        md::OIL => Color::new(0.35, 0.18, 0.45, 1.0),
        md::RUIN_FLOOR => Color::new(0.45, 0.45, 0.48, 1.0),
        md::RUIN_WALL => Color::new(0.30, 0.30, 0.34, 1.0),
        md::LOOT => Color::new(1.0, 0.85, 0.2, 1.0),
        md::OPENED => Color::new(0.50, 0.45, 0.25, 1.0),
        md::BRIDGE => Color::new(0.55, 0.38, 0.22, 1.0),
        _ => Color::new(0.0, 0.0, 0.0, 0.0),
    }
}

/// Boîte de dialogue de création d'un repère.
struct Dialog {
    x: i32,
    y: i32,
    name: String,
    color: usize,
}

pub struct MapScreen {
    pub open: bool,
    center: Vec2,
    /// Pixels par tuile.
    scale: f32,
    dialog: Option<Dialog>,
    selected: Option<usize>,
    drag_last: Option<Vec2>,
}

/// Ce que la carte doit savoir du jeu pour se dessiner.
pub struct MapContext<'a> {
    pub player: Vec2,
    pub facing: Vec2,
    pub buildings: &'a [(i32, i32)],
    pub time: f32,
}

impl MapScreen {
    pub fn new() -> Self {
        Self { open: false, center: Vec2::ZERO, scale: 5.0, dialog: None, selected: None, drag_last: None }
    }

    pub fn open_at(&mut self, player: Vec2) {
        self.open = true;
        self.center = player;
        self.dialog = None;
        self.selected = None;
        self.drag_last = None;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.dialog = None;
    }

    /// Une saisie de texte est en cours : les touches ne doivent pas déclencher d'actions.
    pub fn typing(&self) -> bool {
        self.dialog.is_some()
    }

    // --------------------------------------------------------------- Géométrie

    fn area() -> Rect {
        Rect::new(0.0, HEADER_H, screen_width() - PANEL_W, screen_height() - HEADER_H)
    }

    fn panel() -> Rect {
        Rect::new(screen_width() - PANEL_W, HEADER_H, PANEL_W, screen_height() - HEADER_H)
    }

    fn row_rect(i: usize) -> Rect {
        let panel = Self::panel();
        Rect::new(panel.x + 10.0, panel.y + 44.0 + i as f32 * 30.0, panel.w - 20.0, 28.0)
    }

    fn max_rows() -> usize {
        ((Self::panel().h - 44.0 - LEGEND_H) / 30.0).max(0.0) as usize
    }

    fn k(&self) -> f32 {
        self.scale / SQRT_2
    }

    /// Monde -> écran : rotation de 45° pour suivre l'orientation de la vue du jeu.
    fn to_screen(&self, p: Vec2) -> Vec2 {
        let d = p - self.center;
        Self::area().center() + vec2(d.x - d.y, d.x + d.y) * self.k()
    }

    fn from_delta(&self, screen_delta: Vec2) -> Vec2 {
        let d = screen_delta / self.k();
        vec2((d.x + d.y) * 0.5, (d.y - d.x) * 0.5)
    }

    fn to_world(&self, s: Vec2) -> Vec2 {
        self.center + self.from_delta(s - Self::area().center())
    }

    fn marker_at(&self, data: &MapData, mouse: Vec2) -> Option<usize> {
        data.markers.iter().position(|m| {
            self.to_screen(vec2(m.x as f32 + 0.5, m.y as f32 + 0.5)).distance(mouse) < 12.0
        })
    }

    fn open_dialog(&mut self, x: i32, y: i32) {
        // On vide les caractères en attente : ceux tapés pendant le jeu ne doivent pas finir dans le nom.
        while get_char_pressed().is_some() {}
        self.dialog = Some(Dialog { x, y, name: String::new(), color: 0 });
    }

    // ------------------------------------------------------------------ Entrées

    pub fn update(&mut self, data: &mut MapData, player: Vec2) {
        let mouse: Vec2 = mouse_position().into();
        if self.dialog.is_some() {
            self.update_dialog(data, mouse);
            return;
        }

        if is_key_pressed(KeyCode::Escape) {
            self.close();
            return;
        }
        if is_key_pressed(KeyCode::N) {
            self.open_dialog(player.x.floor() as i32, player.y.floor() as i32);
            return;
        }
        if is_key_pressed(KeyCode::Delete) {
            if let Some(i) = self.selected.take() {
                if i < data.markers.len() {
                    data.markers.remove(i);
                }
            }
        }

        let area = Self::area();
        if area.contains(mouse) {
            let (_, wheel) = mouse_wheel();
            if wheel != 0.0 {
                let factor = if wheel > 0.0 { 1.2 } else { 1.0 / 1.2 };
                self.scale = (self.scale * factor).clamp(2.5, 18.0);
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                match self.marker_at(data, mouse) {
                    Some(i) => self.selected = Some(i),
                    None => {
                        self.selected = None;
                        self.drag_last = Some(mouse);
                    }
                }
            }
            if is_mouse_button_pressed(MouseButton::Right) {
                let w = self.to_world(mouse);
                self.open_dialog(w.x.floor() as i32, w.y.floor() as i32);
                return;
            }
        }
        if let Some(last) = self.drag_last {
            if is_mouse_button_down(MouseButton::Left) {
                self.center -= self.from_delta(mouse - last);
                self.drag_last = Some(mouse);
            } else {
                self.drag_last = None;
            }
        }
        self.update_list(data, mouse);
    }

    fn update_list(&mut self, data: &mut MapData, mouse: Vec2) {
        if !is_mouse_button_pressed(MouseButton::Left) || !Self::panel().contains(mouse) {
            return;
        }
        let mut remove = None;
        let mut goto = None;
        for i in 0..data.markers.len().min(Self::max_rows()) {
            let row = Self::row_rect(i);
            let delete = Rect::new(row.x + row.w - 28.0, row.y + 3.0, 24.0, row.h - 6.0);
            if delete.contains(mouse) {
                remove = Some(i);
                break;
            }
            if row.contains(mouse) {
                goto = Some(i);
                break;
            }
        }
        if let Some(i) = remove {
            data.markers.remove(i);
            self.selected = None;
        } else if let Some(i) = goto {
            let m = &data.markers[i];
            self.center = vec2(m.x as f32 + 0.5, m.y as f32 + 0.5);
            self.selected = Some(i);
        }
    }

    fn dialog_rect() -> Rect {
        let (sw, sh) = (screen_width(), screen_height());
        Rect::new((sw - 440.0) / 2.0, (sh - 250.0) / 2.0, 440.0, 250.0)
    }

    fn swatch(i: usize) -> Rect {
        let d = Self::dialog_rect();
        Rect::new(d.x + 20.0 + i as f32 * 50.0, d.y + 118.0, 40.0, 32.0)
    }

    fn ok_rect() -> Rect {
        let d = Self::dialog_rect();
        Rect::new(d.x + d.w - 250.0, d.y + 190.0, 110.0, 40.0)
    }

    fn cancel_rect() -> Rect {
        let d = Self::dialog_rect();
        Rect::new(d.x + d.w - 130.0, d.y + 190.0, 110.0, 40.0)
    }

    fn update_dialog(&mut self, data: &mut MapData, mouse: Vec2) {
        let Some(d) = self.dialog.as_mut() else {
            return;
        };
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && d.name.chars().count() < MAX_NAME {
                d.name.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            d.name.pop();
        }
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        if clicked {
            for i in 0..COLORS.len() {
                if Self::swatch(i).contains(mouse) {
                    d.color = i;
                }
            }
        }
        let confirm = is_key_pressed(KeyCode::Enter) || (clicked && Self::ok_rect().contains(mouse));
        let cancel = is_key_pressed(KeyCode::Escape) || (clicked && Self::cancel_rect().contains(mouse));
        let (x, y, color, name) = (d.x, d.y, d.color, d.name.trim().to_string());

        if confirm {
            let name = if name.is_empty() { format!("Repère {}", data.markers.len() + 1) } else { name };
            data.add_marker(x, y, color, name);
            self.dialog = None;
        } else if cancel {
            self.dialog = None;
        }
    }

    // ------------------------------------------------------------------- Dessin

    /// Case carrée du monde, dessinée en losange (la carte est pivotée).
    fn diamond(&self, x: f32, y: f32, size: f32, color: Color) {
        let p = [
            self.to_screen(vec2(x, y)),
            self.to_screen(vec2(x + size, y)),
            self.to_screen(vec2(x + size, y + size)),
            self.to_screen(vec2(x, y + size)),
        ];
        draw_triangle(p[0], p[1], p[2], color);
        draw_triangle(p[0], p[2], p[3], color);
    }

    pub fn draw(&self, data: &MapData, ctx: &MapContext) {
        let (sw, sh) = (screen_width(), screen_height());
        let mouse: Vec2 = mouse_position().into();
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.03, 0.04, 0.06, 0.97));
        let area = Self::area();

        // Cases explorées, morceau par morceau (on écarte ceux hors écran)
        let reach = 16.0 * self.scale * 1.2;
        let size = CELL as f32 + 0.15;
        for (chunk, cells) in data.chunks() {
            let middle = self.to_screen(vec2((chunk.0 * 16 + 8) as f32, (chunk.1 * 16 + 8) as f32));
            if middle.x < area.x - reach || middle.x > area.x + area.w + reach || middle.y < area.y - reach || middle.y > area.y + area.h + reach {
                continue;
            }
            for (i, &code) in cells.iter().enumerate() {
                if code == 0 {
                    continue;
                }
                let (cx, cy) = (chunk.0 * 4 + i as i32 % 4, chunk.1 * 4 + i as i32 / 4);
                self.diamond((cx * CELL) as f32, (cy * CELL) as f32, size, code_color(code));
            }
        }

        // Bâtiments du joueur
        for &(x, y) in ctx.buildings {
            let p = self.to_screen(vec2(x as f32 + 0.5, y as f32 + 0.5));
            if p.x < area.x - 10.0 || p.x > area.x + area.w + 10.0 || p.y < area.y - 10.0 || p.y > area.y + area.h + 10.0 {
                continue;
            }
            self.diamond(x as f32, y as f32, 1.15, Color::new(0.80, 0.85, 0.95, 1.0));
        }

        // Repères
        for (i, m) in data.markers.iter().enumerate() {
            let p = self.to_screen(vec2(m.x as f32 + 0.5, m.y as f32 + 0.5));
            let color = COLORS[m.color % COLORS.len()];
            if self.selected == Some(i) {
                draw_circle_lines(p.x, p.y, 13.0, 2.0, WHITE);
            }
            draw_circle(p.x, p.y, 8.0, Color::new(0.0, 0.0, 0.0, 0.8));
            draw_circle(p.x, p.y, 6.0, color);
            let w = measure_text(&m.name, None, 18, 1.0).width;
            draw_text(&m.name, p.x - w / 2.0 + 1.0, p.y - 13.0, 18.0, Color::new(0.0, 0.0, 0.0, 0.9));
            draw_text(&m.name, p.x - w / 2.0, p.y - 14.0, 18.0, WHITE);
        }

        // Joueur : flèche orientée + anneau qui pulse
        let p = self.to_screen(ctx.player);
        let mut f = vec2(ctx.facing.x - ctx.facing.y, ctx.facing.x + ctx.facing.y).normalize_or_zero();
        if f == Vec2::ZERO {
            f = vec2(0.0, 1.0);
        }
        let side = vec2(-f.y, f.x);
        draw_circle_lines(p.x, p.y, 12.0 + 3.0 * (ctx.time * 3.0).sin(), 1.5, Color::new(1.0, 0.9, 0.3, 0.7));
        draw_triangle(p + f * 12.0, p - f * 7.0 + side * 7.0, p - f * 7.0 - side * 7.0, Color::new(0.0, 0.0, 0.0, 0.9));
        draw_triangle(p + f * 10.0, p - f * 5.0 + side * 5.0, p - f * 5.0 - side * 5.0, Color::new(1.0, 0.85, 0.2, 1.0));

        // Coordonnées sous le curseur
        if area.contains(mouse) && self.dialog.is_none() {
            let w = self.to_world(mouse);
            draw_text(&format!("x {}   y {}", w.x.floor(), w.y.floor()), 14.0, sh - 12.0, 18.0, widgets::LIGHT);
        }

        self.draw_header();
        self.draw_panel(data);
        if let Some(d) = &self.dialog {
            self.draw_dialog(d);
        }
    }

    fn draw_header(&self) {
        let sw = screen_width();
        draw_rectangle(0.0, 0.0, sw, HEADER_H, Color::new(0.05, 0.06, 0.09, 1.0));
        draw_rectangle(0.0, HEADER_H - 2.0, sw, 2.0, Color::new(0.45, 0.65, 1.0, 0.5));
        draw_text("Carte", 16.0, 34.0, 30.0, WHITE);
        draw_text(
            "Glisser : déplacer   Molette : zoom   Clic droit : poser un repère   N : repère ici   Suppr : effacer   M / Échap : fermer",
            120.0,
            30.0,
            16.0,
            widgets::GREY,
        );
    }

    fn draw_panel(&self, data: &MapData) {
        let panel = Self::panel();
        draw_rectangle(panel.x, panel.y, panel.w, panel.h, Color::new(0.05, 0.06, 0.09, 1.0));
        draw_rectangle(panel.x, panel.y, 2.0, panel.h, Color::new(0.45, 0.65, 1.0, 0.35));
        draw_text(&format!("Repères ({})", data.markers.len()), panel.x + 12.0, panel.y + 30.0, 22.0, WHITE);

        let mouse: Vec2 = mouse_position().into();
        for (i, m) in data.markers.iter().enumerate().take(Self::max_rows()) {
            let row = Self::row_rect(i);
            let bg = if self.selected == Some(i) { Color::new(0.25, 0.35, 0.55, 0.95) } else { Color::new(0.14, 0.16, 0.20, 0.95) };
            draw_rectangle(row.x, row.y, row.w, row.h, bg);
            draw_circle(row.x + 14.0, row.y + row.h / 2.0, 6.0, COLORS[m.color % COLORS.len()]);
            draw_text(&m.name, row.x + 28.0, row.y + 20.0, 18.0, WHITE);
            let delete = Rect::new(row.x + row.w - 28.0, row.y + 3.0, 24.0, row.h - 6.0);
            let hot = delete.contains(mouse);
            draw_rectangle(delete.x, delete.y, delete.w, delete.h, if hot { Color::new(0.7, 0.2, 0.2, 1.0) } else { Color::new(0.3, 0.12, 0.12, 1.0) });
            draw_text("x", delete.x + 7.0, delete.y + 17.0, 18.0, WHITE);
        }
        if data.markers.len() > Self::max_rows() {
            draw_text("(liste tronquée)", panel.x + 12.0, panel.y + panel.h - LEGEND_H - 6.0, 14.0, widgets::GREY);
        }

        // Légende
        const LEGEND: [(u8, &str); 11] = [
            (md::WATER, "Eau"),
            (md::FOREST, "Forêt"),
            (md::IRON, "Fer"),
            (md::COPPER, "Cuivre"),
            (md::STONE, "Pierre"),
            (md::COAL, "Charbon"),
            (md::SAND, "Sable"),
            (md::OIL, "Pétrole"),
            (md::RUIN_FLOOR, "Ruines"),
            (md::LOOT, "Butin"),
            (md::BRIDGE, "Passerelle"),
        ];
        let top = panel.y + panel.h - LEGEND_H + 8.0;
        draw_text("Légende", panel.x + 12.0, top + 10.0, 18.0, widgets::LIGHT);
        for (i, (code, label)) in LEGEND.iter().enumerate() {
            let (col, row) = (i % 2, i / 2);
            let (x, y) = (panel.x + 12.0 + col as f32 * 125.0, top + 22.0 + row as f32 * 18.0);
            draw_rectangle(x, y, 12.0, 12.0, code_color(*code));
            draw_text(label, x + 18.0, y + 11.0, 15.0, widgets::LIGHT);
        }
    }

    fn draw_dialog(&self, d: &Dialog) {
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.55));
        let r = Self::dialog_rect();
        widgets::panel(r);
        draw_text(&format!("Nouveau repère  ({}, {})", d.x, d.y), r.x + 20.0, r.y + 36.0, 24.0, WHITE);

        // Champ de texte avec curseur clignotant
        let field = Rect::new(r.x + 20.0, r.y + 56.0, r.w - 40.0, 40.0);
        draw_rectangle(field.x, field.y, field.w, field.h, Color::new(0.08, 0.10, 0.14, 1.0));
        draw_rectangle_lines(field.x, field.y, field.w, field.h, 1.5, Color::new(0.45, 0.65, 1.0, 0.6));
        let cursor = if (get_time() * 2.0) as i64 % 2 == 0 { "|" } else { "" };
        let shown = if d.name.is_empty() { "Nom du repère...".to_string() } else { format!("{}{}", d.name, cursor) };
        let color = if d.name.is_empty() { widgets::GREY } else { WHITE };
        draw_text(&shown, field.x + 10.0, field.y + 28.0, 24.0, color);

        for (i, c) in COLORS.iter().enumerate() {
            let s = Self::swatch(i);
            draw_rectangle(s.x, s.y, s.w, s.h, *c);
            if i == d.color {
                draw_rectangle_lines(s.x - 3.0, s.y - 3.0, s.w + 6.0, s.h + 6.0, 3.0, WHITE);
            }
        }
        widgets::button(Self::ok_rect(), "Créer", true, true);
        widgets::button(Self::cancel_rect(), "Annuler", true, false);
        draw_text("Entrée : valider    Échap : annuler", r.x + 20.0, r.y + 178.0, 15.0, widgets::GREY);
    }
}
