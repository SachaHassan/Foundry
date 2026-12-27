//! Interface : pure présentation. Elle lit l'état via `UiView` et renvoie des `UiEvent`
//! que `Game` applique ; elle ne modifie jamais le jeu directement.

mod book;
mod hud;
pub mod map;
pub mod menu;
mod widgets;
mod windows;

use crate::building::{Action, BuildingKind, Category, Inspect};
use crate::direction::Dir;
use crate::item::{Inventory, Item};
use crate::recipes::RecipeId;
use crate::research::{Research, Rules, TechId};
use macroquad::prelude::*;

pub struct Toast {
    pub text: String,
    pub ttl: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum BookTab {
    #[default]
    Items,
    Buildings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BookSel {
    Item(Item),
    Building(BuildingKind),
}

#[derive(Default)]
pub struct UiState {
    pub inventory_open: bool,
    pub research_open: bool,
    pub book_open: bool,
    pub book_tab: BookTab,
    pub book_sel: Option<BookSel>,
    pub book_scroll: usize,
    pub research_tier: usize,
}

pub enum UiEvent {
    SelectBuilding(BuildingKind),
    HandCraft(RecipeId, u32),
    SelectResearch(TechId),
    Machine(Action),
    BookTab(BookTab),
    BookSelect(BookSel),
    BookScroll(i32),
    SelectCategory(Category),
    ResearchTier(usize),
    CloseInventory,
    CloseResearch,
    CloseBook,
    CloseInspect,
}

/// Tout ce que l'UI a besoin de lire pour une frame.
pub struct UiView<'a> {
    pub player: &'a Inventory,
    pub research: &'a Research,
    pub rules: &'a Rules,
    /// Bâtiments de l'onglet de construction courant.
    pub unlocked: &'a [BuildingKind],
    pub category: Category,
    pub selected: Option<BuildingKind>,
    pub dir: Dir,
    pub inspect: Option<&'a Inspect>,
    pub toasts: &'a [Toast],
    pub tooltip: Option<String>,
    pub show_help: bool,
    /// Mode créatif : stock infini, tout est débloqué.
    pub creative: bool,
    /// Ensoleillement (0 nuit .. 1 jour).
    pub daylight: f32,
    /// La fusée a décollé.
    pub launched: bool,
    pub time: f32,
}

// ------------------------------------------------------------------ Layout

fn inventory_rect() -> Rect {
    Rect::new(290.0, 60.0, 430.0, 530.0)
}

fn research_rect() -> Rect {
    let w = 820.0_f32.min(screen_width() - 20.0);
    let h = 640.0_f32.min(screen_height() - 20.0);
    Rect::new((screen_width() - w) / 2.0, (screen_height() - h) / 2.0, w, h)
}

fn book_rect() -> Rect {
    let w = 860.0_f32.min(screen_width() - 20.0);
    let h = 580.0_f32.min(screen_height() - 20.0);
    Rect::new((screen_width() - w) / 2.0, (screen_height() - h) / 2.0, w, h)
}

fn inspect_rect() -> Rect {
    Rect::new(screen_width() - 370.0, 10.0, 360.0, (screen_height() - 110.0).min(560.0))
}

/// Vrai si le curseur est sur un élément d'interface (on ne construit pas dessous).
pub fn is_over_ui(
    state: &UiState,
    has_inspect: bool,
    hotbar_slots: usize,
    show_help: bool,
    resource_rows: usize,
    p: Vec2,
) -> bool {
    hud::hotbar_bounds(hotbar_slots).contains(p)
        || hud::resources_rect(resource_rows).contains(p)
        || (show_help && hud::help_rect().contains(p))
        || (state.inventory_open && inventory_rect().contains(p))
        || (state.research_open && research_rect().contains(p))
        || (state.book_open && book_rect().contains(p))
        || (has_inspect && inspect_rect().contains(p))
}

pub fn draw(state: &UiState, view: &UiView) -> Vec<UiEvent> {
    let mut events = Vec::new();
    hud::draw_resources(view);
    if view.show_help {
        hud::draw_help();
    }
    if state.inventory_open {
        windows::inventory(view, &mut events);
    }
    if state.research_open {
        windows::research(state, view, &mut events);
    }
    if state.book_open {
        book::book(state, view, &mut events);
    }
    if let Some(info) = view.inspect {
        windows::inspect(info, view, &mut events);
    }
    hud::draw_hotbar(view, &mut events);
    hud::draw_toasts(view.toasts);
    hud::draw_banner(view);
    hud::draw_tooltip(view.tooltip.as_deref());
    events
}
