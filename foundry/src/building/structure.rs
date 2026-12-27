//! Constructions du joueur : mur, et surfaces (sol, passerelle) posées sous les autres bâtiments.

use super::{Building, BuildingKind, Surface};
use crate::direction::Dir;
use crate::gfx;
use crate::iso::Tile;
use crate::research::Rules;
use crate::world::tile_noise;
use macroquad::prelude::*;

/// Mur : bloque le passage du joueur. Devient transparent quand le joueur se tient derrière.
pub struct Wall;

impl Wall {
    pub fn new() -> Self {
        Self
    }
}

impl Building for Wall {
    fn kind(&self) -> BuildingKind {
        BuildingKind::Wall
    }

    fn dir(&self) -> Dir {
        Dir::Up
    }

    fn update(&mut self, _dt: f32, _rules: &Rules) {}

    fn draw(&self, t: &Tile, _time: f32) {
        let base = Color::new(0.55, 0.58, 0.63, 1.0);
        t.block(0.0, 0.0, 1.0, 1.0, 0.0, 0.95, base);
        let seam = Color::new(0.0, 0.0, 0.0, 0.22);
        for z in [0.32_f32, 0.64] {
            t.line((0.0, 1.0, z), (1.0, 1.0, z), 1.0, seam);
            t.line((1.0, 0.0, z), (1.0, 1.0, z), 1.0, seam);
        }
        // Chaperon légèrement débordant
        t.block(-0.02, -0.02, 1.02, 1.02, 0.95, 1.03, gfx::lighten(base, 0.08));
    }
}

/// Dessin d'une surface (sol ou passerelle). Variation légère selon la position.
pub fn draw_surface(surface: Surface, t: &Tile, x: i32, y: i32) {
    match surface {
        Surface::Floor => {
            let plate = Color::new(0.46, 0.48, 0.53, 1.0);
            t.block(0.0, 0.0, 1.0, 1.0, 0.0, 0.03, plate);
            let seam = Color::new(0.0, 0.0, 0.0, 0.3);
            t.line((0.0, 0.5, 0.031), (1.0, 0.5, 0.031), 1.0, seam);
            t.line((0.5, 0.0, 0.031), (0.5, 1.0, 0.031), 1.0, seam);
            for (u, v) in [(0.1_f32, 0.1_f32), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9)] {
                t.disc(u, v, 0.032, 0.025, Color::new(0.8, 0.82, 0.86, 0.5));
            }
        }
        Surface::Bridge => {
            // Ombre sur l'eau, pilotis, tablier de planches
            t.quad(0.05, 0.05, 1.1, 1.1, -0.11, Color::new(0.0, 0.0, 0.1, 0.3));
            let post = Color::new(0.32, 0.22, 0.14, 1.0);
            for (u, v) in [(0.08_f32, 0.08_f32), (0.82, 0.08), (0.08, 0.82), (0.82, 0.82)] {
                t.block(u, v, u + 0.10, v + 0.10, -0.12, 0.02, post);
            }
            let wood = Color::new(0.55, 0.40, 0.24, 1.0);
            t.block(0.0, 0.0, 1.0, 1.0, 0.0, 0.06, wood);
            for k in 0..5u32 {
                let (a, b) = (k as f32 * 0.2, (k + 1) as f32 * 0.2);
                let tone = 0.85 + 0.25 * tile_noise(x, y, 500 + k);
                t.quad(a, 0.0, b, 1.0, 0.061, Color::new(wood.r * tone, wood.g * tone, wood.b * tone, 1.0));
                t.line((a, 0.0, 0.062), (a, 1.0, 0.062), 1.0, Color::new(0.0, 0.0, 0.0, 0.3));
            }
        }
    }
}
