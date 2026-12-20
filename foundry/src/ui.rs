//! Interface : barre de construction, stock livré, aide.

use crate::building::BuildingKind;
use crate::direction::Dir;
use crate::gfx;
use crate::item::{Inventory, Item, ITEM_COUNT};
use macroquad::prelude::*;

const SLOT: f32 = 64.0;
const GAP: f32 = 8.0;
const MARGIN: f32 = 16.0;

fn slot_rect(i: usize) -> Rect {
    let n = BuildingKind::HOTBAR.len() as f32;
    let total = n * SLOT + (n - 1.0) * GAP;
    let x = (screen_width() - total) / 2.0 + i as f32 * (SLOT + GAP);
    Rect::new(x, screen_height() - SLOT - MARGIN, SLOT, SLOT)
}

fn hotbar_bounds() -> Rect {
    let first = slot_rect(0);
    let last = slot_rect(BuildingKind::HOTBAR.len() - 1);
    Rect::new(first.x - GAP, first.y - GAP, last.x + last.w - first.x + 2.0 * GAP, SLOT + 2.0 * GAP)
}

fn stock_rect() -> Rect {
    Rect::new(10.0, 10.0, 250.0, 64.0 + ITEM_COUNT as f32 * 24.0)
}

pub fn slot_at(p: Vec2) -> Option<usize> {
    (0..BuildingKind::HOTBAR.len()).find(|&i| slot_rect(i).contains(p))
}

/// Vrai si le curseur est sur un élément d'interface (on ne construit pas dessous).
pub fn is_over_hud(p: Vec2) -> bool {
    hotbar_bounds().contains(p) || stock_rect().contains(p)
}

pub fn draw(stock: &Inventory, selected: usize, dir: Dir, time: f32) {
    draw_hotbar(selected, dir, time);
    draw_stock(stock);
    draw_help();
}

fn panel(rect: Rect) {
    gfx::fill(rect, Color::new(0.04, 0.05, 0.07, 0.72));
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, Color::new(1.0, 1.0, 1.0, 0.15));
}

fn draw_hotbar(selected: usize, dir: Dir, time: f32) {
    panel(hotbar_bounds());

    for (i, kind) in BuildingKind::HOTBAR.iter().enumerate() {
        let r = slot_rect(i);
        let is_selected = i == selected;
        gfx::fill(r, Color::new(0.0, 0.0, 0.0, 0.45));

        let preview_dir = if is_selected { dir } else { Dir::Right };
        if let Some(preview) = kind.create(preview_dir, Some(Item::IronOre)) {
            preview.draw(gfx::inset(r, 0.14), time);
        }

        let (border, thickness) = if is_selected { (YELLOW, 3.0) } else { (Color::new(1.0, 1.0, 1.0, 0.25), 1.0) };
        draw_rectangle_lines(r.x, r.y, r.w, r.h, thickness, border);
        draw_text(&format!("{}", i + 1), r.x + 5.0, r.y + 16.0, 18.0, WHITE);
    }

    let label = format!("{}  -  [R] pivoter", BuildingKind::HOTBAR[selected].label());
    let dims = measure_text(&label, None, 24, 1.0);
    draw_text(&label, (screen_width() - dims.width) / 2.0, slot_rect(0).y - 18.0, 24.0, WHITE);
}

fn draw_stock(stock: &Inventory) {
    let r = stock_rect();
    panel(r);
    draw_text("Production livrée", r.x + 12.0, r.y + 26.0, 22.0, WHITE);
    for (row, item) in Item::ALL.iter().enumerate() {
        let y = r.y + 54.0 + row as f32 * 24.0;
        draw_rectangle(r.x + 12.0, y - 12.0, 14.0, 14.0, item.color());
        draw_text(item.label(), r.x + 34.0, y, 20.0, Color::new(0.9, 0.9, 0.9, 1.0));
        draw_text(&stock.get(*item).to_string(), r.x + 195.0, y, 20.0, WHITE);
    }
    draw_text(&format!("{} FPS", get_fps()), r.x + 12.0, r.y + r.h - 8.0, 16.0, Color::new(1.0, 1.0, 1.0, 0.5));
}

fn draw_help() {
    const LINES: [&str; 6] = [
        "ZQSD / flèches : déplacer",
        "Molette : zoom",
        "Clic gauche : construire",
        "Clic droit : détruire",
        "R : pivoter    1-6 : choisir",
        "Clic molette : glisser la carte",
    ];
    let r = Rect::new(screen_width() - 290.0, 10.0, 280.0, 20.0 + LINES.len() as f32 * 22.0);
    panel(r);
    for (i, line) in LINES.iter().enumerate() {
        draw_text(line, r.x + 12.0, r.y + 26.0 + i as f32 * 22.0, 19.0, Color::new(0.9, 0.9, 0.9, 1.0));
    }
}
