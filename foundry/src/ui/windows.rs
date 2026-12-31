//! Fenêtres : inventaire + fabrication manuelle, arbre de recherche, inspection de machine.

use super::widgets::{self, Click};
use super::{UiEvent, UiState, UiView};
use crate::building::{Action, Inspect};
use crate::gfx;
use crate::item::{Item, ITEM_COUNT};
use crate::recipes;
use crate::research::TechId;
use macroquad::prelude::*;

// -------------------------------------------------------------- Inventaire

pub fn inventory(view: &UiView, events: &mut Vec<UiEvent>) {
    let r = super::inventory_rect();
    widgets::panel(r);
    draw_text("Inventaire", r.x + 14.0, r.y + 30.0, 28.0, WHITE);
    if widgets::close_button(r) {
        events.push(UiEvent::CloseInventory);
    }
    draw_text(
        &format!("Capacité : {} par type d'objet", view.rules.backpack),
        r.x + 14.0,
        r.y + 52.0,
        16.0,
        widgets::GREY,
    );

    let (cols, gap) = (4, 6.0);
    let slot_w = (r.w - 28.0 - gap * (cols as f32 - 1.0)) / cols as f32;
    let slot_h = 34.0;
    let top = r.y + 64.0;
    for (i, &item) in Item::ALL.iter().enumerate() {
        let slot = Rect::new(
            r.x + 14.0 + (i % cols) as f32 * (slot_w + gap),
            top + (i / cols) as f32 * (slot_h + gap),
            slot_w,
            slot_h,
        );
        widgets::item_slot(slot, item, view.player.get(item), false);
    }

    let rows = (ITEM_COUNT + cols - 1) / cols;
    let mut y = top + rows as f32 * (slot_h + gap) + 12.0;
    draw_text("Fabrication manuelle", r.x + 14.0, y + 14.0, 22.0, WHITE);
    draw_text("clic g. : x1    clic d. : x5", r.x + 14.0, y + 34.0, 16.0, widgets::GREY);
    y += 46.0;

    for &id in recipes::HAND_POOL {
        let data = id.data();
        let can = view.player.contains_all(data.inputs) && view.player.get(data.output) < view.rules.backpack;
        let row = Rect::new(r.x + 14.0, y, r.w - 28.0, 50.0);
        let click = widgets::row(row, can, false);
        gfx::item_icon(data.output, vec2(row.x + 24.0, row.y + 25.0), 26.0);
        draw_text(data.name, row.x + 50.0, row.y + 22.0, 20.0, if can { WHITE } else { widgets::GREY });
        widgets::draw_cost(row.x + 50.0, row.y + 38.0, data.inputs, Some(view.player));
        match click {
            Click::Left => events.push(UiEvent::HandCraft(id, 1)),
            Click::Right => events.push(UiEvent::HandCraft(id, 5)),
            Click::None => {}
        }
        y += 56.0;
    }
}

// --------------------------------------------------------------- Recherche

pub fn research(state: &UiState, view: &UiView, events: &mut Vec<UiEvent>) {
    let r = super::research_rect();
    widgets::panel(r);
    draw_text("Recherche", r.x + 16.0, r.y + 32.0, 30.0, WHITE);
    if widgets::close_button(r) {
        events.push(UiEvent::CloseResearch);
    }
    draw_text(
        "Fabriquez des packs de science et livrez-les à un laboratoire. Les paliers supérieurs demandent plus de packs.",
        r.x + 16.0,
        r.y + 56.0,
        17.0,
        widgets::GREY,
    );

    // Onglets de palier, avec le nombre de technologies terminées
    const TABS: [&str; 3] = ["Palier 1 : rouge", "Palier 2 : bleu", "Palier 3 : violet"];
    for (i, label) in TABS.iter().enumerate() {
        let total = TechId::ALL.iter().filter(|id| id.def().tier() == i + 1).count();
        let done = TechId::ALL
            .iter()
            .filter(|&&id| id.def().tier() == i + 1 && view.research.is_done(id))
            .count();
        let text = format!("{label}  ({done}/{total})");
        let tab = Rect::new(r.x + 16.0 + i as f32 * 214.0, r.y + 66.0, 208.0, 30.0);
        if widgets::button(tab, &text, true, state.research_tier == i) == Click::Left {
            events.push(UiEvent::ResearchTier(i));
        }
    }

    let ids: Vec<TechId> = TechId::ALL
        .iter()
        .copied()
        .filter(|id| id.def().tier() == state.research_tier + 1)
        .collect();
    let (cols, rows, gap) = (3, 4, 10.0);
    let top = r.y + 106.0;
    let card_w = (r.w - 24.0 - gap * (cols as f32 - 1.0)) / cols as f32;
    let card_h = ((r.y + r.h - 14.0 - top) - gap * (rows as f32 - 1.0)) / rows as f32;
    for (i, &id) in ids.iter().enumerate() {
        let card = Rect::new(
            r.x + 12.0 + (i % cols) as f32 * (card_w + gap),
            top + (i / cols) as f32 * (card_h + gap),
            card_w,
            card_h,
        );
        tech_card(view, id, card, events);
    }
}

fn tech_card(view: &UiView, id: TechId, r: Rect, events: &mut Vec<UiEvent>) {
    let def = id.def();
    let done = view.research.is_done(id);
    let available = view.research.is_available(id);
    let current = view.research.current() == Some(id);

    let bg = if done {
        Color::new(0.10, 0.22, 0.14, 0.95)
    } else if current {
        Color::new(0.24, 0.22, 0.08, 0.95)
    } else if available {
        Color::new(0.12, 0.15, 0.20, 0.95)
    } else {
        Color::new(0.08, 0.08, 0.10, 0.95)
    };
    let border = if done {
        Color::new(0.4, 0.9, 0.5, 1.0)
    } else if current {
        YELLOW
    } else if available {
        Color::new(1.0, 1.0, 1.0, 0.5)
    } else {
        Color::new(0.4, 0.4, 0.45, 1.0)
    };
    gfx::fill(r, bg);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, border);

    let text_color = if done || available { WHITE } else { widgets::GREY };
    draw_text(def.name, r.x + 8.0, r.y + 20.0, 19.0, text_color);
    let status = if done {
        "Terminée"
    } else if current {
        "En cours"
    } else if available {
        "Cliquer"
    } else {
        "Verrouillée"
    };
    let dims = measure_text(status, None, 15, 1.0);
    draw_text(status, r.x + r.w - dims.width - 8.0, r.y + 20.0, 15.0, border);

    let mut y = r.y + 38.0;
    for line in widgets::wrap(def.desc, 15, r.w - 16.0) {
        draw_text(&line, r.x + 8.0, y + 8.0, 15.0, widgets::LIGHT);
        y += 16.0;
    }
    if !done && !available {
        let missing: Vec<&str> = def
            .requires
            .iter()
            .filter(|&&req| !view.research.is_done(req))
            .map(|req| req.def().name)
            .collect();
        draw_text(&format!("Requiert : {}", missing.join(", ")), r.x + 8.0, y + 8.0, 14.0, Color::new(1.0, 0.6, 0.5, 1.0));
    }

    let cy = r.y + r.h - 16.0;
    let mut cx = r.x + 8.0;
    for &(item, n) in def.cost {
        gfx::item_icon(item, vec2(cx + 8.0, cy), 16.0);
        let have = view.research.progress_of(id).get(item);
        let s = if done { n.to_string() } else { format!("{have}/{n}") };
        draw_text(&s, cx + 20.0, cy + 5.0, 17.0, WHITE);
        cx += 28.0 + measure_text(&s, None, 17, 1.0).width + 8.0;
    }
    if current {
        widgets::progress_bar(
            Rect::new(r.x + 4.0, r.y + r.h - 6.0, r.w - 8.0, 3.0),
            view.research.progress_fraction(id),
            YELLOW,
        );
    }

    if available && !current && widgets::click_in(r) == Click::Left {
        events.push(UiEvent::SelectResearch(id));
    }
}

// -------------------------------------------------------------- Inspection

pub fn inspect(info: &Inspect, view: &UiView, events: &mut Vec<UiEvent>) {
    let r = super::inspect_rect();
    widgets::panel(r);
    draw_text(info.title, r.x + 14.0, r.y + 30.0, 26.0, WHITE);
    if widgets::close_button(r) {
        events.push(UiEvent::CloseInspect);
    }

    let mut y = r.y + 44.0;
    for line in &info.lines {
        draw_text(line, r.x + 14.0, y + 12.0, 17.0, widgets::LIGHT);
        y += 20.0;
    }
    if let Some(p) = info.progress {
        widgets::progress_bar(Rect::new(r.x + 14.0, y + 2.0, r.w - 28.0, 10.0), p, Color::new(0.4, 0.9, 0.5, 1.0));
        y += 20.0;
    }

    let gap = 6.0;
    let cols = 4;
    let slot_w = (r.w - 28.0 - gap * (cols as f32 - 1.0)) / cols as f32;
    let slot_h = 34.0;
    let grid_rect = |i: usize, top: f32| {
        Rect::new(
            r.x + 14.0 + (i % cols) as f32 * (slot_w + gap),
            top + (i / cols) as f32 * (slot_h + gap),
            slot_w,
            slot_h,
        )
    };
    let rows_of = |n: usize| (n + cols - 1) / cols;

    if !info.contents.is_empty() {
        draw_text("Contenu  (g : tout, d : 1)", r.x + 14.0, y + 14.0, 18.0, WHITE);
        y += 22.0;
        for (i, &(item, n)) in info.contents.iter().enumerate() {
            match widgets::item_slot(grid_rect(i, y), item, n, true) {
                Click::Left => events.push(UiEvent::Machine(Action::Take(item, u32::MAX))),
                Click::Right => events.push(UiEvent::Machine(Action::Take(item, 1))),
                Click::None => {}
            }
        }
        y += rows_of(info.contents.len()) as f32 * (slot_h + gap) + 6.0;
    }

    let puts: Vec<Item> = info
        .accepts
        .iter()
        .copied()
        .filter(|&item| view.player.get(item) > 0)
        .collect();
    if !puts.is_empty() {
        draw_text("Déposer  (g : 10, d : 1)", r.x + 14.0, y + 14.0, 18.0, WHITE);
        y += 22.0;
        for (i, &item) in puts.iter().enumerate() {
            match widgets::item_slot(grid_rect(i, y), item, view.player.get(item), true) {
                Click::Left => events.push(UiEvent::Machine(Action::Put(item, 10))),
                Click::Right => events.push(UiEvent::Machine(Action::Put(item, 1))),
                Click::None => {}
            }
        }
        y += rows_of(puts.len()) as f32 * (slot_h + gap) + 6.0;
    }

    if let Some(pick) = &info.recipe {
        draw_text("Recette", r.x + 14.0, y + 14.0, 18.0, WHITE);
        y += 22.0;
        for &id in &pick.choices {
            let row = Rect::new(r.x + 14.0, y, r.w - 28.0, 28.0);
            if widgets::button(row, id.data().name, true, pick.current == Some(id)) == Click::Left {
                events.push(UiEvent::Machine(Action::SetRecipe(id)));
            }
            y += 32.0;
        }
        y += 4.0;
    }

    if let Some(filter) = &info.filter {
        let current = filter.current.map_or("aucun", |item| item.label());
        draw_text(&format!("{} : {}", filter.label, current), r.x + 14.0, y + 14.0, 18.0, WHITE);
        y += 22.0;
        let none = Rect::new(r.x + 14.0, y, 62.0, 30.0);
        if widgets::button(none, "Aucun", true, filter.current.is_none()) == Click::Left {
            events.push(UiEvent::Machine(Action::SetFilter(None)));
        }
        let per_row = ((r.w - 28.0 - 68.0) / 34.0) as usize;
        for (i, &item) in filter.choices.iter().enumerate() {
            let (col, row) = if i < per_row { (i, 0) } else { ((i - per_row) % 10, 1 + (i - per_row) / 10) };
            let x = if row == 0 { r.x + 14.0 + 68.0 + col as f32 * 34.0 } else { r.x + 14.0 + col as f32 * 34.0 };
            let slot = Rect::new(x, y + row as f32 * 34.0, 30.0, 30.0);
            let click = widgets::row(slot, true, filter.current == Some(item));
            gfx::item_icon(item, slot.center(), 18.0);
            if click == Click::Left {
                events.push(UiEvent::Machine(Action::SetFilter(Some(item))));
            }
        }
        let extra_rows = if filter.choices.len() > per_row { 1 + (filter.choices.len() - per_row - 1) / 10 } else { 0 };
        y += 34.0 * (1 + extra_rows) as f32 + 8.0;
    }

    if let Some((label, on)) = info.toggle {
        let row = Rect::new(r.x + 14.0, y, r.w - 28.0, 32.0);
        let text = format!("{} : {}", label, if on { "OUI" } else { "NON" });
        if widgets::button(row, &text, true, on) == Click::Left {
            events.push(UiEvent::Machine(Action::ToggleOutput));
        }
    }
}
