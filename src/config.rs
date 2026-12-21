//! Constantes d'équilibrage et de rendu, regroupées au même endroit.

pub const MAP_WIDTH: usize = 160;
pub const MAP_HEIGHT: usize = 160;
pub const MAP_SEED: u32 = 1337;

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
pub const MIN_ZOOM: f32 = 14.0;
pub const MAX_ZOOM: f32 = 90.0;
