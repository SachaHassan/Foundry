//! Éléments d'interface toujours visibles : sac, barre de construction, aide, messages.

use super::{widgets, Toast, UiEvent, UiView};
use crate::building::{BuildingKind, Category};
use crate::direction::Dir;
use crate::gfx;
use crate::item::Item;
use macroquad::prelude::*;

const SLOT: f32 = 54.0;
const GAP: f32 = 6.0;
const MARGIN: f32 = 14.0;
const KEY_LABELS: [&str; 11] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-"];

pub fn slot_rect(i: usize, n: usize) -> Rect {
    let nf = n as f32;
    let total = nf * SLOT + (nf - 1.0).max(0.0) * GAP;
    let x = (screen_width() - total) / 2.0 + i as f32 * (SLOT + GAP);
    Rect::new(x, screen_height() - SLOT - MARGIN, SLOT, SLOT)
}

fn tabs_y() -> f32 {
    screen_height() - SLOT - MARGIN - 40.0
}

fn tab_rect(i: usize, count: usize) -> Rect {
    let (w, gap) = (128.0, 6.0);
    let total = count as f32 * w + (count as f32 - 1.0).max(0.0) * gap;
    Rect::new((screen_width() - total) / 2.0 + i as f32 * (w + gap), tabs_y(), w, 28.0)
}

/// Zone de la barre de construction : onglets + cases.
pub fn hotbar_bounds(n: usize) -> Rect {
    let half = (n as f32 * (SLOT + GAP)).max(540.0) / 2.0 + GAP;
    let top = tabs_y() - GAP;
    Rect::new(screen_width() / 2.0 - half, top, half * 2.0, screen_height() - top)
}

pub fn resources_rect(rows: usize) -> Rect {
    Rect::new(10.0, 10.0, 250.0, 46.0 + rows.max(1) as f32 * 22.0 + 50.0)
}

pub fn help_rect() -> Rect {
    Rect::new(10.0, screen_height() - 170.0, 290.0, 160.0)
}

pub fn draw_resources(view: &UiView) {
    let items: Vec<(Item, u32)> = Item::ALL
        .iter()
        .map(|&i| (i, view.player.get(i)))
        .filter(|&(_, n)| n > 0)
        .collect();
    let r = resources_rect(items.len());
    widgets::panel(r);
    let title = if view.creative { "Créatif : stock infini".to_string() } else { format!("Sac (max {} / type)", view.rules.backpack) };
    draw_text(&title, r.x + 12.0, r.y + 22.0, 18.0, widgets::LIGHT);
    let (clock, clock_color) = if view.daylight > 0.7 {
        ("Jour", Color::new(1.0, 0.9, 0.5, 1.0))
    } else if view.daylight < 0.3 {
        ("Nuit", Color::new(0.6, 0.7, 1.0, 1.0))
    } else {
        ("Crépuscule", Color::new(1.0, 0.7, 0.5, 1.0))
    };
    let clock_w = measure_text(clock, None, 18, 1.0).width;
    draw_text(clock, r.x + r.w - clock_w - 10.0, r.y + 22.0, 18.0, clock_color);
    if items.is_empty() {
        draw_text("(vide)", r.x + 12.0, r.y + 46.0, 18.0, widgets::GREY);
    }
    for (i, &(item, n)) in items.iter().enumerate() {
        let y = r.y + 46.0 + i as f32 * 22.0;
        gfx::item_icon(item, vec2(r.x + 20.0, y - 5.0), 16.0);
        draw_text(item.label(), r.x + 38.0, y, 18.0, widgets::LIGHT);
        draw_text(&n.to_string(), r.x + 190.0, y, 18.0, WHITE);
    }

    let y0 = r.y + 46.0 + items.len().max(1) as f32 * 22.0 + 8.0;
    match view.research.current() {
        Some(id) => {
            draw_text(&format!("Recherche : {}", id.def().name), r.x + 12.0, y0 + 14.0, 16.0, Color::new(1.0, 0.9, 0.5, 1.0));
            widgets::progress_bar(
                Rect::new(r.x + 12.0, y0 + 22.0, r.w - 24.0, 8.0),
                view.research.progress_fraction(id),
                Color::new(1.0, 0.85, 0.3, 1.0),
            );
        }
        None => {
            draw_text("Aucune recherche (T)", r.x + 12.0, y0 + 14.0, 16.0, widgets::GREY);
        }
    }
}

pub fn draw_help() {
    const LINES: [&str; 8] = [
        "ZQSD : se déplacer   Molette : zoom",
        "Clic g. : construire / miner / ouvrir",
        "Clic d. : démonter (remboursé)",
        "R : pivoter   X : désélectionner",
        "E : inventaire   T : recherche",
        "B : livre de craft   Échap : pause",
        "Tab : changer d'onglet de construction",
        "Maj + clic g. : ouvrir un bâtiment",
    ];
    let r = help_rect();
    widgets::panel(r);
    for (i, line) in LINES.iter().enumerate() {
        draw_text(line, r.x + 10.0, r.y + 22.0 + i as f32 * 18.0, 16.0, widgets::LIGHT);
    }
}

pub fn draw_hotbar(view: &UiView, events: &mut Vec<UiEvent>) {
    let n = view.unlocked.len();
    widgets::panel(hotbar_bounds(n));

    // Onglets : uniquement les catégories qui contiennent au moins un bâtiment débloqué.
    let categories: Vec<Category> = Category::ALL
        .iter()
        .copied()
        .filter(|&c| BuildingKind::ALL.iter().any(|&k| k.category() == c && view.rules.building_unlocked(k)))
        .collect();
    for (i, &category) in categories.iter().enumerate() {
        let tab = tab_rect(i, categories.len());
        if widgets::button(tab, category.label(), true, category == view.category) == widgets::Click::Left {
            events.push(UiEvent::SelectCategory(category));
        }
    }
    let mut hovered = None;

    for (i, &kind) in view.unlocked.iter().enumerate() {
        let r = slot_rect(i, n);
        let selected = view.selected == Some(kind);
        gfx::fill(r, Color::new(0.0, 0.0, 0.0, 0.45));

        let dir = if selected { view.dir } else { Dir::Right };
        if let Some(preview) = kind.create(dir, Some(Item::IronOre)) {
            gfx::draw_preview(preview.as_ref(), gfx::inset(r, 0.04), view.time);
        }
        if !view.player.contains_all(kind.cost()) {
            gfx::fill(r, Color::new(0.0, 0.0, 0.0, 0.5)); // trop cher pour l'instant
        }

        let (border, thickness) = if selected { (YELLOW, 3.0) } else { (Color::new(1.0, 1.0, 1.0, 0.25), 1.0) };
        draw_rectangle_lines(r.x, r.y, r.w, r.h, thickness, border);
        draw_text(KEY_LABELS.get(i).copied().unwrap_or(""), r.x + 4.0, r.y + 14.0, 16.0, WHITE);

        if r.contains(widgets::mouse()) {
            hovered = Some((kind, r));
        }
        if widgets::click_in(r) == widgets::Click::Left {
            events.push(UiEvent::SelectBuilding(kind));
        }
    }

    let bounds = hotbar_bounds(n);
    if let Some((kind, r)) = hovered {
        let lines = widgets::wrap(kind.blurb(), 16, 250.0);
        let (w, h) = (274.0, 22.0 + 26.0 + lines.len() as f32 * 18.0 + 32.0);
        let x = (r.x + r.w / 2.0 - w / 2.0).clamp(8.0, screen_width() - w - 8.0);
        let tip = Rect::new(x, bounds.y - h - 8.0, w, h);
        widgets::panel(tip);
        draw_text(kind.label(), tip.x + 12.0, tip.y + 26.0, 22.0, WHITE);
        for (i, line) in lines.iter().enumerate() {
            draw_text(line, tip.x + 12.0, tip.y + 48.0 + i as f32 * 18.0, 16.0, widgets::LIGHT);
        }
        widgets::draw_cost(tip.x + 12.0, tip.y + h - 16.0, kind.cost(), Some(view.player));
    } else if let Some(kind) = view.selected {
        let text = if kind.rotatable() {
            format!("{}  -  [R] pivoter", kind.label())
        } else {
            kind.label().to_string()
        };
        let dims = measure_text(&text, None, 24, 1.0);
        draw_text(&text, (screen_width() - dims.width) / 2.0, bounds.y - 12.0, 24.0, WHITE);
    }
}

pub fn draw_toasts(toasts: &[Toast]) {
    for (i, toast) in toasts.iter().enumerate() {
        let alpha = toast.ttl.clamp(0.0, 1.0);
        let dims = measure_text(&toast.text, None, 24, 1.0);
        let (x, y) = ((screen_width() - dims.width) / 2.0, 60.0 + i as f32 * 34.0);
        gfx::fill(Rect::new(x - 12.0, y - 24.0, dims.width + 24.0, 34.0), Color::new(0.0, 0.0, 0.0, 0.6 * alpha));
        draw_text(&toast.text, x, y, 24.0, Color::new(1.0, 1.0, 1.0, alpha));
    }
}

pub fn draw_banner(view: &UiView) {
    if !view.launched {
        return;
    }
    let text = "VICTOIRE ! La fusée est lancée.";
    let dims = measure_text(text, None, 40, 1.0);
    let r = Rect::new((screen_width() - dims.width) / 2.0 - 24.0, 10.0, dims.width + 48.0, 56.0);
    gfx::fill(r, Color::new(0.05, 0.25, 0.10, 0.9));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.5, 1.0, 0.6, 1.0));
    draw_text(text, r.x + 24.0, r.y + 40.0, 40.0, Color::new(0.8, 1.0, 0.85, 1.0));
}

pub fn draw_tooltip(text: Option<&str>) {
    let Some(text) = text else {
        return;
    };
    let m = widgets::mouse();
    let dims = measure_text(text, None, 18, 1.0);
    let r = Rect::new(m.x + 16.0, m.y + 16.0, dims.width + 16.0, 28.0);
    widgets::panel(r);
    draw_text(text, r.x + 8.0, r.y + 19.0, 18.0, WHITE);
}
