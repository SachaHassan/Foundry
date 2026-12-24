//! Livre de craft : se remplit au fil des recherches. Toute la logique est dans `craftbook`.

use super::widgets::{self, Click};
use super::{BookSel, BookTab, UiEvent, UiState, UiView};
use crate::building::BuildingKind;
use crate::craftbook;
use crate::direction::Dir;
use crate::gfx;
use crate::item::{Inventory, Item};
use macroquad::prelude::*;

pub fn book(state: &UiState, view: &UiView, events: &mut Vec<UiEvent>) {
    let r = super::book_rect();
    widgets::panel(r);
    draw_text("Livre de craft", r.x + 16.0, r.y + 32.0, 30.0, WHITE);
    if widgets::close_button(r) {
        events.push(UiEvent::CloseBook);
    }

    // Onglets
    for (i, (tab, label)) in [(BookTab::Items, "Objets"), (BookTab::Buildings, "Bâtiments")].iter().enumerate() {
        let rect = Rect::new(r.x + 12.0 + i as f32 * 128.0, r.y + 44.0, 122.0, 30.0);
        if widgets::button(rect, label, true, state.book_tab == *tab) == Click::Left {
            events.push(UiEvent::BookTab(*tab));
        }
    }

    // Liste défilante (molette) : il y a plus d'entrées que de lignes visibles.
    let list_top = r.y + 84.0;
    let row_h = 36.0;
    let visible = (((r.y + r.h - 12.0) - list_top) / row_h) as usize;
    let total = match state.book_tab {
        BookTab::Items => Item::ALL.len(),
        BookTab::Buildings => BuildingKind::ALL.len(),
    };
    let start = state.book_scroll.min(total.saturating_sub(visible));
    let list_rect = Rect::new(r.x + 12.0, list_top, 250.0, visible as f32 * row_h);
    if list_rect.contains(widgets::mouse()) {
        let (_, wheel) = mouse_wheel();
        if wheel != 0.0 {
            events.push(UiEvent::BookScroll(if wheel > 0.0 { -1 } else { 1 }));
        }
    }
    if total > visible {
        let text = format!("{}-{} / {}   (molette)", start + 1, (start + visible).min(total), total);
        draw_text(&text, r.x + 16.0, r.y + r.h - 4.0, 14.0, widgets::GREY);
    }

    let detail = Rect::new(r.x + 276.0, r.y + 44.0, r.w - 288.0, r.h - 56.0);
    gfx::fill(detail, Color::new(0.0, 0.0, 0.0, 0.25));

    match state.book_tab {
        BookTab::Items => {
            let selected = match state.book_sel {
                Some(BookSel::Item(item)) => item,
                _ => Item::ALL[0],
            };
            for (n, &item) in Item::ALL.iter().enumerate().skip(start).take(visible) {
                let known = craftbook::item_known(item, view.rules);
                let row = Rect::new(r.x + 12.0, list_top + (n - start) as f32 * row_h, 250.0, row_h - 4.0);
                let click = widgets::row(row, true, item == selected);
                if known {
                    gfx::item_icon(item, vec2(row.x + 20.0, row.y + 16.0), 22.0);
                    draw_text(item.label(), row.x + 42.0, row.y + 22.0, 19.0, WHITE);
                } else {
                    draw_circle(row.x + 20.0, row.y + 16.0, 9.0, Color::new(0.25, 0.25, 0.3, 1.0));
                    draw_text("???", row.x + 42.0, row.y + 22.0, 19.0, widgets::GREY);
                }
                if click == Click::Left {
                    events.push(UiEvent::BookSelect(BookSel::Item(item)));
                }
            }
            item_detail(selected, view, detail);
        }
        BookTab::Buildings => {
            let selected = match state.book_sel {
                Some(BookSel::Building(kind)) => kind,
                _ => BuildingKind::ALL[0],
            };
            for (n, &kind) in BuildingKind::ALL.iter().enumerate().skip(start).take(visible) {
                let known = view.rules.building_unlocked(kind);
                let row = Rect::new(r.x + 12.0, list_top + (n - start) as f32 * row_h, 250.0, row_h - 4.0);
                let click = widgets::row(row, true, kind == selected);
                if known {
                    if let Some(preview) = kind.create(Dir::Right, Some(Item::IronOre)) {
                        gfx::draw_preview(preview.as_ref(), Rect::new(row.x + 1.0, row.y + 1.0, 30.0, 30.0), view.time);
                    }
                    draw_text(kind.label(), row.x + 42.0, row.y + 22.0, 19.0, WHITE);
                } else {
                    draw_circle(row.x + 17.0, row.y + 16.0, 9.0, Color::new(0.25, 0.25, 0.3, 1.0));
                    draw_text("???", row.x + 42.0, row.y + 22.0, 19.0, widgets::GREY);
                }
                if click == Click::Left {
                    events.push(UiEvent::BookSelect(BookSel::Building(kind)));
                }
            }
            building_detail(selected, view, detail);
        }
    }
}

/// Dessine un paragraphe ; `y` est le haut du texte. Renvoie le y suivant.
fn para(text: &str, x: f32, y: f32, w: f32, size: u16, color: Color) -> f32 {
    let mut y = y;
    for line in widgets::wrap(text, size, w) {
        draw_text(&line, x, y + size as f32 * 0.85, size as f32, color);
        y += size as f32 + 4.0;
    }
    y
}

fn arrow(x: f32, y: f32) {
    draw_line(x, y, x + 22.0, y, 2.5, WHITE);
    draw_triangle(vec2(x + 28.0, y), vec2(x + 19.0, y - 6.0), vec2(x + 19.0, y + 6.0), WHITE);
}

fn item_detail(item: Item, view: &UiView, a: Rect) {
    let (x, w) = (a.x + 12.0, a.w - 24.0);
    let mut y = a.y + 10.0;

    if !craftbook::item_known(item, view.rules) {
        draw_text("???", x, y + 30.0, 34.0, widgets::GREY);
        y += 52.0;
        y = para("Cet objet n'a pas encore été découvert.", x, y, w, 19, widgets::LIGHT);
        if let Some(tech) = craftbook::recipe_for(item).and_then(craftbook::recipe_unlocked_by) {
            para(&format!("Indice : il se débloque avec la recherche \"{tech}\"."), x, y + 6.0, w, 18, widgets::GREY);
        }
        return;
    }

    gfx::item_icon(item, vec2(x + 18.0, y + 20.0), 34.0);
    draw_text(item.label(), x + 46.0, y + 30.0, 32.0, WHITE);
    y += 54.0;

    match craftbook::recipe_for(item) {
        None => {
            let text = if item.hand_minable() {
                "Ressource brute : on la récupère à la main (clic maintenu sur le gisement) ou automatiquement avec une Foreuse posée dessus."
            } else {
                "Ressource brute : uniquement avec une Foreuse posée sur le gisement (impossible à la pioche)."
            };
            y = para(text, x, y, w, 18, widgets::LIGHT);
        }
        Some(id) => {
            let data = id.data();
            draw_text(&format!("Recette : {}", data.name), x, y + 16.0, 20.0, WHITE);
            y += 28.0;
            let cost_w = widgets::draw_cost(x, y + 12.0, data.inputs, None);
            arrow(x + cost_w + 8.0, y + 12.0);
            gfx::item_icon(data.output, vec2(x + cost_w + 62.0, y + 12.0), 22.0);
            y += 32.0;
            y = para(&format!("Machine : {}", craftbook::machines(id)), x, y, w, 18, widgets::LIGHT);
            y = para(&format!("Durée : {:.1} s (à vitesse x1)", data.time), x, y, w, 18, widgets::LIGHT);
            if craftbook::by_hand(id) {
                y = para("Fabricable aussi à la main (touche E).", x, y, w, 18, Color::new(0.6, 1.0, 0.7, 1.0));
            }
        }
    }

    // Chaîne de production complète
    y += 8.0;
    draw_text("Chaîne de production", x, y + 16.0, 22.0, Color::new(1.0, 0.9, 0.5, 1.0));
    y += 28.0;
    for (i, step) in craftbook::chain(item).iter().enumerate() {
        gfx::item_icon(step.item, vec2(x + 12.0, y + 11.0), 18.0);
        let name = format!("{}. {}", i + 1, step.item.label());
        draw_text(&name, x + 30.0, y + 16.0, 18.0, WHITE);
        let how = match step.recipe {
            None => if step.item.hand_minable() {
                "miner (main ou Foreuse)".to_string()
            } else {
                "miner (Foreuse uniquement)".to_string()
            },
            Some(id) => {
                let needs: Vec<String> = id
                    .data()
                    .inputs
                    .iter()
                    .map(|&(it, n)| format!("{} {}", n, it.label()))
                    .collect();
                format!("{} : {}", craftbook::machines(id), needs.join(" + "))
            }
        };
        let dx = measure_text(&name, None, 18, 1.0).width + 40.0;
        draw_text(&how, x + dx, y + 16.0, 16.0, widgets::GREY);
        y += 26.0;
    }

    // Matières premières
    if craftbook::recipe_for(item).is_some() {
        let mut raw = Inventory::default();
        craftbook::raw_cost(item, 1, &mut raw);
        let list: Vec<(Item, u32)> = Item::ALL
            .iter()
            .map(|&i| (i, raw.get(i)))
            .filter(|&(_, n)| n > 0)
            .collect();
        y += 6.0;
        draw_text("Ressources brutes pour 1 :", x, y + 16.0, 18.0, widgets::LIGHT);
        widgets::draw_cost(x + 200.0, y + 11.0, &list, None);
        y += 28.0;
    }

    // Utilisations
    let items: Vec<&str> = craftbook::used_in(item)
        .into_iter()
        .filter(|&i| craftbook::item_known(i, view.rules))
        .map(|i| i.label())
        .collect();
    let buildings: Vec<&str> = craftbook::buildings_using(item, view.rules)
        .into_iter()
        .map(|k| k.label())
        .collect();
    if !items.is_empty() {
        y = para(&format!("Sert à fabriquer : {}", items.join(", ")), x, y, w, 17, widgets::LIGHT);
    }
    if !buildings.is_empty() {
        para(&format!("Entre dans : {}", buildings.join(", ")), x, y, w, 17, widgets::LIGHT);
    }
}

fn building_detail(kind: BuildingKind, view: &UiView, a: Rect) {
    let (x, w) = (a.x + 12.0, a.w - 24.0);
    let mut y = a.y + 10.0;

    if !view.rules.building_unlocked(kind) {
        draw_text("???", x, y + 30.0, 34.0, widgets::GREY);
        y += 52.0;
        y = para("Ce bâtiment n'est pas encore débloqué.", x, y, w, 19, widgets::LIGHT);
        if let Some(tech) = craftbook::building_unlocked_by(kind) {
            para(&format!("Indice : il se débloque avec la recherche \"{tech}\"."), x, y + 6.0, w, 18, widgets::GREY);
        }
        return;
    }

    let frame = Rect::new(x, y, 64.0, 64.0);
    gfx::fill(frame, Color::new(0.0, 0.0, 0.0, 0.4));
    if let Some(preview) = kind.create(Dir::Right, Some(Item::IronOre)) {
        gfx::draw_preview(preview.as_ref(), frame, view.time);
    }
    draw_text(kind.label(), x + 80.0, y + 28.0, 32.0, WHITE);
    if kind.rotatable() {
        draw_text("Pivotable avec R", x + 80.0, y + 52.0, 17.0, widgets::GREY);
    }
    y += 80.0;

    y = para(kind.blurb(), x, y, w, 19, widgets::LIGHT);
    y += 10.0;
    draw_text("Coût de construction", x, y + 16.0, 22.0, Color::new(1.0, 0.9, 0.5, 1.0));
    y += 32.0;
    widgets::draw_cost(x, y + 12.0, kind.cost(), Some(view.player));
}
