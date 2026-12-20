//! Constantes d'équilibrage et de rendu, regroupées au même endroit.

pub const MAP_WIDTH: usize = 128;
pub const MAP_HEIGHT: usize = 128;
pub const MAP_SEED: u32 = 1337;

/// Pas fixe de la simulation (secondes).
pub const SIM_STEP: f32 = 1.0 / 60.0;

/// Vitesse d'un convoyeur, en tuiles par seconde.
pub const BELT_SPEED: f32 = 1.6;
/// Écart minimal entre deux items sur un convoyeur (fraction de tuile).
pub const BELT_SPACING: f32 = 0.28;

/// Temps entre deux minerais extraits par une foreuse.
pub const MINER_PERIOD: f32 = 1.0;

/// Capacité du tampon d'entrée (par type d'item) d'une machine de craft.
pub const CRAFTER_INPUT_CAP: u32 = 8;
/// Capacité du tampon de sortie d'une machine de craft.
pub const CRAFTER_OUTPUT_CAP: usize = 4;

pub const DEFAULT_ZOOM: f32 = 44.0; // pixels par tuile
pub const MIN_ZOOM: f32 = 14.0;
pub const MAX_ZOOM: f32 = 96.0;
pub const PAN_SPEED: f32 = 700.0; // pixels écran par seconde
