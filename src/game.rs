//! Une partie en cours : entrées, événements d'interface, simulation à pas fixe, rendu,
//! sauvegarde/chargement. Les écrans (titre, pause) sont gérés par `App`.

use crate::audio::Sfx;
use crate::building::{draw_surface, BuildingKind, Category, Inspect, PowerRole};
use crate::config::*;
use crate::craftbook;
use crate::direction::Dir;
use crate::item::Item;
use crate::mapdata::{self, MapData};
use crate::persist::Settings;
use crate::player::Player;
use crate::recipes::RecipeId;
use crate::render;
use crate::research::{Research, TechId};
use crate::save::{Out, Tokens};
use crate::ui::map::{MapContext, MapScreen};
use crate::ui::{self, Toast, UiEvent, UiState, UiView};
use crate::viewport::Viewport;
use crate::world::{Ground, World};
use macroquad::prelude::*;

const SLOT_KEYS: [KeyCode; 11] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
    KeyCode::Key9,
    KeyCode::Key0,
    KeyCode::Minus,
];

const SAVE_HEADER: &str = "FOUNDRY 4";

/// Ce que `Game::update` demande à l'application.
pub struct Flow {
    pub pause: bool,
    pub autosave: bool,
}

pub struct Game {
    world: World,
    research: Research,
    player: Player,
    view: Viewport,
    ui: UiState,
    inspected: Option<(i32, i32)>,
    selected: Option<BuildingKind>,
    unlocked: Vec<BuildingKind>,
    /// Bâtiments de l'onglet courant (barre de construction).
    hotbar: Vec<BuildingKind>,
    category: Category,
    known_items: Vec<Item>,
    dir: Dir,
    accumulator: f32,
    toasts: Vec<Toast>,
    playtime: f32,
    autosave_timer: f32,
    show_help: bool,
    sfx: Vec<Sfx>,
    pause_requested: bool,
    /// Mode créatif : stock infini, tout débloqué, construction gratuite.
    creative: bool,
    /// Carte : zones explorées et repères (touche M).
    map: MapData,
    map_screen: MapScreen,
    last_cell: (i32, i32),
}

impl Game {
    pub fn new(seed: u32, creative: bool) -> Self {
        let spawn = vec2(0.5, 0.5); // l'origine du monde
        let mut game = Self {
            world: World::new(seed),
            research: Research::new(),
            player: Player::new(spawn),
            view: Viewport::new(spawn, DEFAULT_ZOOM),
            ui: UiState::default(),
            inspected: None,
            selected: None,
            unlocked: Vec::new(),
            hotbar: Vec::new(),
            category: Category::Logistics,
            known_items: Vec::new(),
            dir: Dir::Right,
            accumulator: 0.0,
            toasts: Vec::new(),
            playtime: 0.0,
            autosave_timer: 0.0,
            show_help: true,
            sfx: Vec::new(),
            pause_requested: false,
            creative,
            map: MapData::new(),
            map_screen: MapScreen::new(),
            last_cell: (i32::MIN, i32::MIN),
        };
        game.world.load_area(spawn);
        if creative {
            game.research.complete_all();
        }
        game.refresh_unlocks();
        game
    }

    pub fn new_game(seed: u32, creative: bool) -> Self {
        let mut game = Self::new(seed, creative);
        if creative {
            game.toast("Mode créatif : stock infini, tout est débloqué");
        } else {
            game.toast("Maintenez le clic gauche sur un gisement pour miner à la main");
        }
        game
    }

    pub fn creative(&self) -> bool {
        self.creative
    }

    pub fn playtime(&self) -> f32 {
        self.playtime
    }

    /// Effets sonores à jouer (vidés à chaque appel).
    pub fn take_sfx(&mut self) -> Vec<Sfx> {
        std::mem::take(&mut self.sfx)
    }

    // -------------------------------------------------------------- Sauvegarde

    pub fn to_save_string(&self) -> String {
        let mut lines = vec![SAVE_HEADER.to_string()];
        let mut meta = Out::new("M");
        meta.num(self.world.seed()).num(self.playtime).flag(self.creative);
        lines.push(meta.finish());
        lines.push(self.player.save_line());
        lines.push(self.research.save_line());
        self.world.save_lines(&mut lines);
        self.map.save_lines(&mut lines);
        lines.join("\n")
    }

    pub fn from_save(text: &str) -> Option<Game> {
        let mut lines = text.lines();
        if lines.next()?.trim() != SAVE_HEADER {
            return None;
        }
        let mut meta = Tokens::new(lines.next()?);
        if meta.word() != Some("M") {
            return None;
        }
        let seed = meta.u32();
        let playtime = meta.f32();
        let creative = meta.flag();

        let mut game = Game::new(seed, creative);
        game.playtime = playtime;
        for line in lines {
            let mut t = Tokens::new(line);
            match t.word() {
                Some("P") => game.player.load(&mut t),
                Some("R") => game.research.load(&mut t),
                Some("E") | Some("K") => game.map.load_line(line),
                _ => game.world.load_line(line),
            }
        }
        game.world.load_area(game.player.pos());
        game.refresh_unlocks();
        game.view.set_center(game.player.pos());
        Some(game)
    }

    fn refresh_unlocks(&mut self) {
        self.unlocked = self.research.rules().unlocked_buildings();
        self.known_items = craftbook::known_items(self.research.rules());
        self.refresh_hotbar();
    }

    fn refresh_hotbar(&mut self) {
        if !self.unlocked.iter().any(|k| k.category() == self.category) {
            if let Some(kind) = self.unlocked.first() {
                self.category = kind.category();
            }
        }
        self.hotbar = self.unlocked.iter().copied().filter(|k| k.category() == self.category).collect();
    }

    fn next_category(&mut self) {
        let available: Vec<Category> = Category::ALL
            .iter()
            .copied()
            .filter(|&c| self.unlocked.iter().any(|k| k.category() == c))
            .collect();
        if available.is_empty() {
            return;
        }
        let pos = available.iter().position(|&c| c == self.category).unwrap_or(0);
        self.category = available[(pos + 1) % available.len()];
        self.refresh_hotbar();
        self.sfx.push(Sfx::Click);
    }

    /// Ensoleillement : 0 la nuit, 1 en plein jour. Une journée dure `DAY_LENGTH` secondes ;
    /// la partie démarre le matin.
    fn daylight(&self) -> f32 {
        let phase = (self.playtime / DAY_LENGTH + 0.30).fract();
        (0.5 + (std::f32::consts::TAU * (phase - 0.25)).sin() * 0.75).clamp(0.0, 1.0)
    }

    // ------------------------------------------------------------- Mise à jour

    pub fn update(&mut self, dt: f32, settings: &Settings) -> Flow {
        self.show_help = settings.show_help;
        self.playtime += dt;
        self.world.load_area(self.player.pos());
        if self.creative {
            // Stock infini : on remet chaque objet au maximum (un cran sous la limite du sac,
            // pour que le minage et la fabrication à la main restent possibles).
            let amount = self.research.rules().backpack.saturating_sub(1).max(1);
            self.player.inventory.fill(amount);
        }
        self.explore();

        if is_key_pressed(KeyCode::M) {
            if self.map_screen.open {
                if !self.map_screen.typing() {
                    self.map_screen.close();
                }
            } else {
                self.close_windows();
                self.inspected = None;
                self.player.stop_mining();
                self.map_screen.open_at(self.player.pos());
                self.sfx.push(Sfx::Open);
            }
        }
        if self.map_screen.open {
            // La carte est modale : pas de contrôles de jeu, mais l'usine continue de tourner.
            self.map_screen.update(&mut self.map, self.player.pos());
            self.step_simulation(dt);
            self.tick_toasts(dt);
            return self.make_flow(dt, settings);
        }

        let mouse: Vec2 = mouse_position().into();
        let over_ui = self.over_ui(mouse);

        self.handle_keys();
        self.handle_movement(dt);
        if !over_ui {
            let (_, wheel) = mouse_wheel();
            if wheel != 0.0 {
                self.view.zoom_at(mouse, 1.12_f32.powf(wheel.signum()));
            }
        }
        self.handle_mouse(dt, mouse, over_ui);
        self.step_simulation(dt);
        self.view.follow(self.player.pos(), dt);
        self.tick_toasts(dt);

        if let Some((x, y)) = self.inspected {
            if self.world.building(x, y).is_none() {
                self.inspected = None;
            }
        }
        self.make_flow(dt, settings)
    }

    fn make_flow(&mut self, dt: f32, settings: &Settings) -> Flow {
        let mut flow = Flow { pause: std::mem::take(&mut self.pause_requested), autosave: false };
        if settings.autosave_minutes > 0 {
            self.autosave_timer += dt;
            if self.autosave_timer >= settings.autosave_minutes as f32 * 60.0 {
                self.autosave_timer = 0.0;
                flow.autosave = true;
            }
        }
        flow
    }

    /// Révèle la carte autour du joueur dès qu'il change de case (4x4 tuiles).
    fn explore(&mut self) {
        let pos = self.player.pos();
        let size = mapdata::CELL as f32;
        let cell = ((pos.x / size).floor() as i32, (pos.y / size).floor() as i32);
        if cell != self.last_cell {
            self.last_cell = cell;
            self.map.reveal(&self.world, pos, 22.0, 8.0);
        }
    }

    fn over_ui(&self, mouse: Vec2) -> bool {
        ui::is_over_ui(
            &self.ui,
            self.inspected.is_some(),
            self.hotbar.len(),
            self.show_help,
            self.player.inventory.distinct(),
            mouse,
        )
    }

    fn close_windows(&mut self) {
        self.ui.inventory_open = false;
        self.ui.research_open = false;
        self.ui.book_open = false;
    }

    fn any_window_open(&self) -> bool {
        self.ui.inventory_open || self.ui.research_open || self.ui.book_open
    }

    fn handle_keys(&mut self) {
        if is_key_pressed(KeyCode::E) {
            let open = !self.ui.inventory_open;
            self.close_windows();
            self.ui.inventory_open = open;
            self.sfx.push(Sfx::Open);
        }
        if is_key_pressed(KeyCode::T) {
            let open = !self.ui.research_open;
            self.close_windows();
            self.ui.research_open = open;
            self.sfx.push(Sfx::Open);
        }
        if is_key_pressed(KeyCode::B) {
            let open = !self.ui.book_open;
            self.close_windows();
            self.ui.book_open = open;
            self.sfx.push(Sfx::Open);
        }
        if is_key_pressed(KeyCode::R) {
            self.dir = self.dir.cw();
        }
        if is_key_pressed(KeyCode::Tab) {
            self.next_category();
        }
        if is_key_pressed(KeyCode::X) {
            self.selected = None;
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.inspected.is_some() {
                self.inspected = None;
            } else if self.any_window_open() {
                self.close_windows();
            } else if self.selected.is_some() {
                self.selected = None;
            } else {
                self.pause_requested = true;
            }
        }
        for (i, key) in SLOT_KEYS.iter().enumerate() {
            if is_key_pressed(*key) {
                if let Some(&kind) = self.hotbar.get(i) {
                    self.toggle_selection(kind);
                }
            }
        }
    }

    fn toggle_selection(&mut self, kind: BuildingKind) {
        self.selected = if self.selected == Some(kind) { None } else { Some(kind) };
        self.sfx.push(Sfx::Click);
    }

    fn handle_movement(&mut self, dt: f32) {
        let mut input = Vec2::ZERO;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Z) || is_key_down(KeyCode::Up) {
            input.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            input.y += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Q) || is_key_down(KeyCode::Left) {
            input.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            input.x += 1.0;
        }
        self.player.walk(input, dt, &self.world, self.research.rules());
    }

    fn handle_mouse(&mut self, dt: f32, mouse: Vec2, over_ui: bool) {
        if over_ui {
            self.player.stop_mining();
            return;
        }
        // Sol pour construire et miner ; volume des bâtiments pour les ouvrir ou les démonter.
        let (gx, gy) = self.view.tile_at(mouse);
        let (bx, by) = self.pick_building(mouse);
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);

        if is_mouse_button_down(MouseButton::Right) {
            self.try_remove(bx, by, is_mouse_button_pressed(MouseButton::Right));
        }

        // Fouiller une caisse de ruine (rien de sélectionné)
        if is_mouse_button_pressed(MouseButton::Left) && self.selected.is_none() && !shift && self.try_loot(bx, by) {
            return;
        }

        let has_building = self.world.building(bx, by).is_some();
        if is_mouse_button_pressed(MouseButton::Left) && has_building && (self.selected.is_none() || shift) {
            self.inspected = Some((bx, by));
            self.sfx.push(Sfx::Open);
            self.player.stop_mining();
            return;
        }

        match self.selected {
            Some(kind) => {
                self.player.stop_mining();
                if is_mouse_button_down(MouseButton::Left) && !shift {
                    self.try_place(kind, gx, gy);
                }
            }
            None => {
                if is_mouse_button_down(MouseButton::Left) {
                    if self.player.mine((gx, gy), dt, &mut self.world, self.research.rules()) {
                        self.sfx.push(Sfx::Mine);
                    }
                } else {
                    self.player.stop_mining();
                }
            }
        }
    }

    /// Tuile visée en privilégiant les bâtiments : en isométrique ils dépassent vers le haut
    /// de l'écran, donc on teste d'abord les tuiles situées devant la tuile du sol.
    fn pick_building(&self, mouse: Vec2) -> (i32, i32) {
        let (x, y) = self.view.tile_at(mouse);
        for (dx, dy) in [(1, 1), (1, 0), (0, 1)] {
            let (tx, ty) = (x + dx, y + dy);
            let tall = self.world.building(tx, ty).is_some() || self.world.terrain().get(tx, ty).is_some_and(|g| g.is_solid());
            if tall && self.view.hits_tile(tx, ty, 0.3, mouse) {
                return (tx, ty);
            }
        }
        (x, y)
    }

    /// Fouille la caisse visée si elle est pleine. Renvoie vrai si le clic a été consommé.
    fn try_loot(&mut self, x: i32, y: i32) -> bool {
        let full = matches!(self.world.terrain().get(x, y), Some(Ground::Container(_))) && self.world.terrain().amount(x, y) > 0;
        if !full {
            return false;
        }
        if !self.player.can_reach(x, y, self.research.rules()) {
            self.warn("Trop loin !");
            return true;
        }
        if let Some((site, loot)) = self.world.open_container(x, y) {
            let mut parts = Vec::new();
            for (item, n) in loot {
                self.player.inventory.add(item, n);
                parts.push(format!("+{} {}", n, item.label()));
            }
            self.toast(&format!("{} : {}", site.container_label(), parts.join(", ")));
            self.sfx.push(Sfx::Craft);
        }
        true
    }

    fn try_place(&mut self, kind: BuildingKind, x: i32, y: i32) {
        if !self.world.can_place(kind, self.dir, x, y) {
            return;
        }
        if !self.player.can_reach(x, y, self.research.rules()) {
            self.warn("Trop loin !");
            return;
        }
        let (px, py) = (self.player.pos().x.floor() as i32, self.player.pos().y.floor() as i32);
        if kind.blocks_movement() && (px, py) == (x, y) {
            self.warn("Vous êtes sur cette case");
            return;
        }
        // Poser un sol ou une passerelle n'est jamais une rotation, même sous un bâtiment.
        let rotating = kind.surface().is_none() && self.world.building(x, y).is_some();
        let cost = kind.cost();
        if !rotating && !self.creative && !self.player.inventory.contains_all(cost) {
            self.warn("Ressources insuffisantes");
            return;
        }
        if self.world.place(kind, self.dir, x, y) {
            if rotating {
                self.sfx.push(Sfx::Click);
            } else {
                if !self.creative {
                    self.player.inventory.take(cost);
                }
                self.sfx.push(Sfx::Place);
            }
        }
    }

    /// Démonte le bâtiment visé ; un sol ou une passerelle seulement sur un clic (pas en maintenant).
    fn try_remove(&mut self, x: i32, y: i32, fresh_click: bool) {
        let has_building = self.world.building(x, y).is_some();
        if !has_building && !(fresh_click && self.world.surface(x, y).is_some()) {
            return;
        }
        if !self.player.can_reach(x, y, self.research.rules()) {
            self.warn("Trop loin !");
            return;
        }
        if let Some((kind, contents)) = self.world.remove(x, y) {
            if !self.creative {
                self.player.inventory.add_all(kind.cost());
                self.player.inventory.merge(&contents);
            }
            self.sfx.push(Sfx::Remove);
            if self.inspected == Some((x, y)) {
                self.inspected = None;
            }
        }
    }

    /// Simulation à pas fixe : indépendante du framerate.
    fn step_simulation(&mut self, dt: f32) {
        self.accumulator += dt.min(0.1);
        let daylight = self.daylight();
        while self.accumulator >= SIM_STEP {
            let completed = self.world.update(SIM_STEP, &mut self.research, daylight);
            self.accumulator -= SIM_STEP;
            for id in completed {
                self.on_tech_completed(id);
            }
        }
    }

    fn on_tech_completed(&mut self, id: TechId) {
        let old_buildings = std::mem::take(&mut self.unlocked);
        let old_items = std::mem::take(&mut self.known_items);
        self.refresh_unlocks();
        self.sfx.push(Sfx::Research);
        self.toast(&format!("Recherche terminée : {}", id.def().name));

        let new_buildings: Vec<BuildingKind> = self
            .unlocked
            .iter()
            .copied()
            .filter(|k| !old_buildings.contains(k))
            .collect();
        let new_items: Vec<Item> = self
            .known_items
            .iter()
            .copied()
            .filter(|i| !old_items.contains(i))
            .collect();
        for kind in new_buildings {
            self.toast(&format!("Nouveau bâtiment : {}", kind.label()));
        }
        for item in new_items {
            self.toast(&format!("Livre de craft (B) : {}", item.label()));
        }
    }

    /// Affiche un message. Renvoie faux s'il était déjà affiché.
    fn toast(&mut self, text: &str) -> bool {
        if self.toasts.iter().any(|t| t.text == text && t.ttl > 1.0) {
            return false;
        }
        self.toasts.push(Toast { text: text.to_string(), ttl: 3.5 });
        if self.toasts.len() > 5 {
            self.toasts.remove(0);
        }
        true
    }

    /// Message d'erreur + son (une seule fois tant que le message est visible).
    fn warn(&mut self, text: &str) {
        if self.toast(text) {
            self.sfx.push(Sfx::Error);
        }
    }

    fn tick_toasts(&mut self, dt: f32) {
        for toast in &mut self.toasts {
            toast.ttl -= dt;
        }
        self.toasts.retain(|t| t.ttl > 0.0);
    }

    // -------------------------------------------------- Événements d'interface

    fn apply_events(&mut self, events: Vec<UiEvent>) {
        for event in events {
            match event {
                UiEvent::SelectBuilding(kind) => self.toggle_selection(kind),
                UiEvent::HandCraft(id, n) => self.hand_craft(id, n),
                UiEvent::SelectResearch(id) => {
                    if self.research.select(id) {
                        self.sfx.push(Sfx::Click);
                        self.toast(&format!("Recherche lancée : {}", id.def().name));
                    }
                }
                UiEvent::Machine(action) => {
                    self.sfx.push(Sfx::Click);
                    if let Some((x, y)) = self.inspected {
                        let rules = self.research.rules();
                        if let Some(building) = self.world.building_mut(x, y) {
                            building.apply(action, &mut self.player.inventory, rules);
                        }
                    }
                }
                UiEvent::BookTab(tab) => {
                    self.ui.book_tab = tab;
                    self.ui.book_sel = None;
                    self.ui.book_scroll = 0;
                    self.sfx.push(Sfx::Click);
                }
                UiEvent::BookSelect(sel) => {
                    self.ui.book_sel = Some(sel);
                    self.sfx.push(Sfx::Click);
                }
                UiEvent::SelectCategory(category) => {
                    self.category = category;
                    self.refresh_hotbar();
                    self.sfx.push(Sfx::Click);
                }
                UiEvent::ResearchTier(tier) => {
                    self.ui.research_tier = tier;
                    self.sfx.push(Sfx::Click);
                }
                UiEvent::BookScroll(delta) => {
                    self.ui.book_scroll = (self.ui.book_scroll as i32 + delta).clamp(0, 40) as usize;
                }
                UiEvent::CloseInventory => self.ui.inventory_open = false,
                UiEvent::CloseResearch => self.ui.research_open = false,
                UiEvent::CloseBook => self.ui.book_open = false,
                UiEvent::CloseInspect => self.inspected = None,
            }
        }
    }

    fn hand_craft(&mut self, id: RecipeId, n: u32) {
        let data = id.data();
        let cap = self.research.rules().backpack;
        let mut crafted = false;
        for _ in 0..n {
            let inv = &mut self.player.inventory;
            if !inv.contains_all(data.inputs) || inv.get(data.output) >= cap {
                break;
            }
            inv.take(data.inputs);
            inv.add(data.output, 1);
            crafted = true;
        }
        if crafted {
            self.sfx.push(Sfx::Craft);
        }
    }

    // ------------------------------------------------------------------ Rendu

    /// Monde + joueur. `interactive` ajoute l'aperçu de construction sous le curseur.
    pub fn draw_scene(&self, time: f32, interactive: bool) {
        clear_background(Color::new(0.05, 0.06, 0.07, 1.0));
        let player = || self.player.draw(&self.view, time);
        let actor: &dyn Fn() = &player;
        render::draw_world(&self.world, &self.view, time, 1.0 - self.daylight(), Some((self.player.pos(), actor)));
        if interactive {
            let mouse: Vec2 = mouse_position().into();
            self.draw_ghost(mouse, time);
        }
    }

    /// Interface par-dessus la scène ; applique les événements qu'elle produit.
    pub fn draw_hud(&mut self, time: f32) {
        if self.map_screen.open {
            let positions = self.world.building_positions();
            let ctx = MapContext { player: self.player.pos(), facing: self.player.facing(), buildings: &positions, time };
            self.map_screen.draw(&self.map, &ctx);
            return;
        }
        let mouse: Vec2 = mouse_position().into();
        let events = self.build_ui(mouse, time);
        self.apply_events(events);
    }

    fn build_ui(&self, mouse: Vec2, time: f32) -> Vec<UiEvent> {
        // Les règles de la recherche + l'ensoleillement du moment (panneaux solaires).
        let mut rules = self.research.rules().clone();
        rules.daylight = self.daylight();

        let inspect = self.inspected.and_then(|(x, y)| {
            let building = self.world.building(x, y)?;
            let mut info = building.inspect(&rules)?;
            self.add_power_lines(&mut info, building.kind(), x, y);
            Some(info)
        });
        let tooltip = if self.over_ui(mouse) { None } else { self.hover_text(mouse) };
        let view = UiView {
            player: &self.player.inventory,
            research: &self.research,
            rules: &rules,
            unlocked: &self.hotbar,
            category: self.category,
            selected: self.selected,
            dir: self.dir,
            inspect: inspect.as_ref(),
            toasts: &self.toasts,
            tooltip,
            show_help: self.show_help,
            creative: self.creative,
            daylight: self.daylight(),
            launched: self.world.launched(),
            time,
        };
        ui::draw(&self.ui, &view)
    }

    /// Ajoute à la fenêtre d'un bâtiment électrique l'état de son réseau.
    fn add_power_lines(&self, info: &mut Inspect, kind: BuildingKind, x: i32, y: i32) {
        if kind.power_role() == PowerRole::None {
            return;
        }
        match self.world.net_stats_at(x, y) {
            Some(net) => {
                info.lines.push(format!("Réseau : {:.0} kW produits, {:.0} kW demandés", net.supply, net.demand));
                if net.capacity > 0.0 {
                    info.lines.push(format!("Accumulateurs : {:.0} / {:.0} kW·s", net.stored, net.capacity));
                }
                if net.satisfaction < 0.99 {
                    info.lines.push(format!("Manque de courant : alimentation à {:.0}%", net.satisfaction * 100.0));
                }
            }
            None => info.lines.push("Non raccordé : posez un poteau électrique à proximité.".to_string()),
        }
    }

    fn hover_text(&self, mouse: Vec2) -> Option<String> {
        let (bx, by) = self.pick_building(mouse);
        if let Some(building) = self.world.building(bx, by) {
            return Some(building.kind().label().to_string());
        }
        let (x, y) = self.view.tile_at(mouse);
        match self.world.terrain().get(x, y)? {
            Ground::Ore(item) => Some(format!("{} : {} restants", item.label(), self.world.terrain().amount(x, y))),
            Ground::Water => Some("Eau".to_string()),
            Ground::Container(site) => {
                let state = if self.world.terrain().amount(x, y) > 0 { "clic : fouiller" } else { "vide" };
                Some(format!("{} ({})", site.container_label(), state))
            }
            Ground::Wall(_) => Some("Mur en ruine".to_string()),
            Ground::Floor(_) | Ground::Grass => None,
        }
    }

    /// Aperçu sous le curseur : contour vert (ok), orange (trop cher), rouge (impossible).
    fn draw_ghost(&self, mouse: Vec2, time: f32) {
        if self.over_ui(mouse) {
            return;
        }
        let (x, y) = self.view.tile_at(mouse);
        let Some(ground) = self.world.terrain().get(x, y) else {
            return;
        };
        let tile = self.view.tile(x, y);
        let rules = self.research.rules();
        let existing = self.world.building(x, y).is_some();

        let Some(kind) = self.selected else {
            let (bx, by) = self.pick_building(mouse);
            let target = if self.world.building(bx, by).is_some() {
                Some((bx, by))
            } else if ground.ore().is_some() || matches!(ground, Ground::Container(_)) {
                Some((x, y))
            } else {
                None
            };
            if let Some((tx, ty)) = target {
                self.view.tile(tx, ty).outline(2.0, Color::new(1.0, 1.0, 1.0, 0.6));
            }
            return;
        };

        // Portée du joueur : un cercle au sol, projeté en isométrique (donc une ellipse).
        let reach = rules.reach;
        let mut prev: Option<Vec2> = None;
        for i in 0..=64 {
            let a = i as f32 / 64.0 * std::f32::consts::TAU;
            let p = self.view.world_to_screen(self.player.pos() + vec2(a.cos(), a.sin()) * reach);
            if let Some(q) = prev {
                draw_line(q.x, q.y, p.x, p.y, 1.5, Color::new(1.0, 1.0, 1.0, 0.18));
            }
            prev = Some(p);
        }

        let placeable = self.world.can_place(kind, self.dir, x, y) && self.player.can_reach(x, y, rules);
        let affordable = existing || self.creative || self.player.inventory.contains_all(kind.cost());
        let color = if !placeable {
            Color::new(1.0, 0.3, 0.3, 0.9)
        } else if !affordable {
            Color::new(1.0, 0.65, 0.2, 0.9)
        } else {
            Color::new(0.3, 1.0, 0.4, 0.9)
        };
        tile.quad(0.0, 0.0, 1.0, 1.0, 0.0, Color::new(color.r, color.g, color.b, 0.28));
        if let Some(surface) = kind.surface() {
            draw_surface(surface, &tile, x, y);
        } else if !existing {
            if let Some(ghost) = kind.create(self.dir, ground.ore()) {
                ghost.draw(&tile, time);
            }
        }
        tile.outline(3.0, color);
    }
}
