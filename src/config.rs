//! Constantes d'équilibrage et de rendu, regroupées au même endroit.

/// Graine du décor de l'écran titre.
pub const MAP_SEED: u32 = 1337;

// --- Monde infini généré autour du joueur ---
/// Rayon (en tuiles) dans lequel le terrain et les gisements sont générés.
pub const GENERATION_RADIUS: f32 = 100.0;
/// Au-delà de ce rayon, les morceaux de terrain inchangés sont libérés (ils se régénèrent à l'identique).
pub const KEEP_RADIUS: f32 = 150.0;
/// Probabilité qu'une cellule de 11x11 tuiles contienne un filon.
pub const VEIN_CHANCE: f32 = 0.40;
/// Quantité de minerai par tuile de filon (un filon = 3 à 10 tuiles).
pub const VEIN_AMOUNT_MIN: u32 = 80;
pub const VEIN_AMOUNT_MAX: u32 = 200;

/// Pas fixe de la simulation (secondes).
pub const SIM_STEP: f32 = 1.0 / 60.0;

/// Vitesse des convoyeurs, en tuiles par seconde.
pub const BELT_SPEED: f32 = 1.6;
pub const FAST_BELT_SPEED: f32 = 3.4;
/// Écart minimal entre deux items sur un convoyeur (fraction de tuile).
pub const BELT_SPACING: f32 = 0.28;
/// Position minimale (sur la dernière tuile) à partir de laquelle une machine peut aspirer un objet.
pub const BELT_PULL_MIN: f32 = 0.35;

/// Temps entre deux minerais extraits par une foreuse.
pub const MINER_PERIOD: f32 = 1.2;

pub const CRAFTER_INPUT_CAP: u32 = 10;
pub const CRAFTER_OUTPUT_CAP: usize = 6;
pub const LAB_INPUT_CAP: u32 = 10;
/// Temps de travail du laboratoire pour consommer un pack de science.
pub const LAB_PACK_TIME: f32 = 6.0;
pub const CHEST_CAPACITY: u32 = 600;

pub const PLAYER_SPEED: f32 = 6.0; // tuiles par seconde
pub const BASE_REACH: f32 = 7.0; // tuiles
pub const BASE_BACKPACK: u32 = 100; // par type d'objet
pub const HAND_MINE_TIME: f32 = 0.9; // secondes par unité

pub const DEFAULT_ZOOM: f32 = 38.0; // la demi-largeur d'un losange vaut 0.8 x zoom (pixels)
pub const MIN_ZOOM: f32 = 24.0; // limite la distance de vue : ~35 tuiles autour du joueur
pub const MAX_ZOOM: f32 = 90.0;

// --- Électricité (puissances en kW, énergie en kW·s) ---
/// Portée d'un poteau vers un autre poteau, et vers un bâtiment (en tuiles, centre à centre).
pub const POLE_LINK_RANGE: f32 = 7.5;
pub const POLE_SUPPLY_RANGE: f32 = 4.5;
pub const GENERATOR_KW: f32 = 120.0;
pub const SOLAR_KW: f32 = 40.0;
pub const ACCUMULATOR_CAPACITY: f32 = 2400.0;
pub const LAMP_KW: f32 = 6.0;
pub const LAMP_RADIUS: f32 = 5.5;
/// Durée de combustion d'une unité de combustible à pleine charge (secondes).
pub const COAL_BURN_TIME: f32 = 12.0;
pub const FUEL_BURN_TIME: f32 = 30.0;
pub const GENERATOR_FUEL_CAP: u32 = 10;

// --- Cycle jour/nuit ---
pub const DAY_LENGTH: f32 = 480.0; // secondes réelles pour un jour complet

// --- Pas de tir ---
pub const LAUNCH_KW: f32 = 300.0;
pub const LAUNCH_TIME: f32 = 20.0;
pub const LAUNCH_PARTS: u32 = 20;
pub const LAUNCH_FUEL: u32 = 20;
