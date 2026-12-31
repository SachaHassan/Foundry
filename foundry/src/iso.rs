//! Projection isométrique 2:1 et primitives de dessin "3D" (losanges, blocs, disques).
//!
//! Une `Tile` est une tuile projetée à l'écran. Ses coordonnées locales sont `(u, v)` dans [0, 1]²
//! (u suit l'axe X du monde, v l'axe Y) plus une hauteur `z` (1.0 ~ la moitié d'une largeur de tuile).
//! Les bâtiments se dessinent uniquement avec ces primitives : ils ignorent le zoom et la caméra.
//! `alpha` permet de rendre n'importe quel objet translucide (murs qui masquent le joueur).

use crate::direction::Dir;
use crate::gfx::{darken, lighten};
use macroquad::prelude::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub struct Tile {
    /// Sommet haut du losange (coordonnée locale (0, 0) au sol).
    pub origin: Vec2,
    /// Demi-largeur du losange ; la demi-hauteur vaut la moitié (projection 2:1).
    pub hw: f32,
    pub hh: f32,
    /// Pixels par unité de hauteur.
    pub zh: f32,
    /// Opacité appliquée à tout ce qui est dessiné avec cette tuile (1 = opaque).
    pub alpha: f32,
}

fn tri_quad(a: Vec2, b: Vec2, c: Vec2, d: Vec2, color: Color) {
    draw_triangle(a, b, c, color);
    draw_triangle(a, c, d, color);
}

/// Ellipse pleine (éventail de triangles) : ombres, bouffées de fumée, personnage.
pub fn ellipse(c: Vec2, rx: f32, ry: f32, color: Color) {
    const N: usize = 20;
    let mut prev = vec2(c.x + rx, c.y);
    for i in 1..=N {
        let a = i as f32 / N as f32 * TAU;
        let p = vec2(c.x + a.cos() * rx, c.y + a.sin() * ry);
        draw_triangle(c, prev, p, color);
        prev = p;
    }
}

impl Tile {
    pub fn new(origin: Vec2, hw: f32) -> Self {
        Self { origin, hw, hh: hw * 0.5, zh: hw * 0.95, alpha: 1.0 }
    }

    /// Tuile réduite pour dessiner un bâtiment dans une case d'interface.
    pub fn preview(area: Rect) -> Self {
        let hw = area.w.min(area.h) * 0.40;
        let c = area.center();
        Self::new(vec2(c.x, c.y - hw * 0.5 + area.h * 0.14), hw)
    }

    /// Même tuile, rendue avec une opacité donnée.
    pub fn faded(&self, alpha: f32) -> Self {
        Self { alpha, ..*self }
    }

    fn tint(&self, c: Color) -> Color {
        Color::new(c.r, c.g, c.b, c.a * self.alpha)
    }

    pub fn pt(&self, u: f32, v: f32, z: f32) -> Vec2 {
        vec2(
            self.origin.x + (u - v) * self.hw,
            self.origin.y + (u + v) * self.hh - z * self.zh,
        )
    }

    /// Point repéré par rapport à une direction : `a` le long de `dir` (0 arrière -> 1 avant),
    /// `b` en travers (-0.5..0.5).
    pub fn dir_pt(&self, dir: Dir, a: f32, b: f32, z: f32) -> Vec2 {
        let f = dir.vec();
        let r = vec2(-f.y, f.x);
        let p = vec2(0.5, 0.5) + f * (a - 0.5) + r * b;
        self.pt(p.x, p.y, z)
    }

    /// Losange du sol, légèrement débordant pour éviter les coutures entre tuiles.
    pub fn ground(&self, color: Color) {
        let o = self.origin;
        tri_quad(
            vec2(o.x, o.y - 0.7),
            vec2(o.x + self.hw + 0.9, o.y + self.hh),
            vec2(o.x, o.y + 2.0 * self.hh + 0.7),
            vec2(o.x - self.hw - 0.9, o.y + self.hh),
            self.tint(color),
        );
    }

    /// Rectangle horizontal à la hauteur `z`.
    pub fn quad(&self, u0: f32, v0: f32, u1: f32, v1: f32, z: f32, color: Color) {
        tri_quad(self.pt(u0, v0, z), self.pt(u1, v0, z), self.pt(u1, v1, z), self.pt(u0, v1, z), self.tint(color));
    }

    /// Face verticale dans le plan v = const (face avant-gauche).
    pub fn face_v(&self, v: f32, u0: f32, u1: f32, z0: f32, z1: f32, color: Color) {
        tri_quad(self.pt(u0, v, z1), self.pt(u1, v, z1), self.pt(u1, v, z0), self.pt(u0, v, z0), self.tint(color));
    }

    /// Face verticale dans le plan u = const (face avant-droite).
    pub fn face_u(&self, u: f32, v0: f32, v1: f32, z0: f32, z1: f32, color: Color) {
        tri_quad(self.pt(u, v0, z1), self.pt(u, v1, z1), self.pt(u, v1, z0), self.pt(u, v0, z0), self.tint(color));
    }

    /// Pavé plein : dessus clair, face gauche moyenne, face droite sombre, arêtes soulignées.
    pub fn block(&self, u0: f32, v0: f32, u1: f32, v1: f32, z0: f32, z1: f32, base: Color) {
        self.face_v(v1, u0, u1, z0, z1, darken(base, 0.22));
        self.face_u(u1, v0, v1, z0, z1, darken(base, 0.42));
        self.quad(u0, v0, u1, v1, z1, lighten(base, 0.04));
        let (a, b, c) = (self.pt(u0, v1, z1), self.pt(u1, v1, z1), self.pt(u1, v0, z1));
        let (edge, th) = (self.tint(lighten(base, 0.22)), (self.hw * 0.03).max(1.0));
        draw_line(a.x, a.y, b.x, b.y, th, edge);
        draw_line(b.x, b.y, c.x, c.y, th, edge);
    }

    /// Disque horizontal.
    pub fn disc(&self, u: f32, v: f32, z: f32, r: f32, color: Color) {
        const N: usize = 18;
        let color = self.tint(color);
        let c = self.pt(u, v, z);
        let mut prev = self.pt(u + r, v, z);
        for i in 1..=N {
            let a = i as f32 / N as f32 * TAU;
            let p = self.pt(u + a.cos() * r, v + a.sin() * r, z);
            draw_triangle(c, prev, p, color);
            prev = p;
        }
    }

    pub fn ring(&self, u: f32, v: f32, z: f32, r: f32, thickness: f32, color: Color) {
        const N: usize = 24;
        let color = self.tint(color);
        let mut prev = self.pt(u + r, v, z);
        for i in 1..=N {
            let a = i as f32 / N as f32 * TAU;
            let p = self.pt(u + a.cos() * r, v + a.sin() * r, z);
            draw_line(prev.x, prev.y, p.x, p.y, thickness, color);
            prev = p;
        }
    }

    pub fn line(&self, a: (f32, f32, f32), b: (f32, f32, f32), thickness: f32, color: Color) {
        let (p, q) = (self.pt(a.0, a.1, a.2), self.pt(b.0, b.1, b.2));
        draw_line(p.x, p.y, q.x, q.y, thickness, self.tint(color));
    }

    /// Petit triangle indiquant la face de sortie.
    pub fn marker(&self, dir: Dir, z: f32, color: Color) {
        let tip = self.dir_pt(dir, 0.97, 0.0, z);
        let a = self.dir_pt(dir, 0.76, -0.17, z);
        let b = self.dir_pt(dir, 0.76, 0.17, z);
        draw_triangle(tip, a, b, self.tint(color));
    }

    /// Contour du losange au sol.
    pub fn outline(&self, thickness: f32, color: Color) {
        let (a, b, c, d) = (self.pt(0.0, 0.0, 0.0), self.pt(1.0, 0.0, 0.0), self.pt(1.0, 1.0, 0.0), self.pt(0.0, 1.0, 0.0));
        for (p, q) in [(a, b), (b, c), (c, d), (d, a)] {
            draw_line(p.x, p.y, q.x, q.y, thickness, color);
        }
    }

    /// Ombre portée vers l'avant-bas de l'écran.
    pub fn shadow(&self) {
        self.quad(0.08, 0.08, 1.22, 1.22, 0.0, Color::new(0.0, 0.0, 0.0, 0.24));
    }

    /// Éclair au-dessus de la tuile : signale une machine qui n'est pas alimentée.
    pub fn bolt(&self, z: f32, color: Color) {
        let c = self.pt(0.5, 0.5, z);
        let s = self.hw * 0.24;
        let pts = [
            vec2(c.x + 0.25 * s, c.y - s),
            vec2(c.x - 0.30 * s, c.y + 0.05 * s),
            vec2(c.x + 0.30 * s, c.y - 0.05 * s),
            vec2(c.x - 0.25 * s, c.y + s),
        ];
        let dark = Color::new(0.0, 0.0, 0.0, 0.8);
        for (thickness, col) in [(5.0_f32, dark), (2.5, color)] {
            for w in pts.windows(2) {
                draw_line(w[0].x, w[0].y, w[1].x, w[1].y, thickness, col);
            }
        }
    }

    /// Jauge de progression sous la tuile.
    pub fn bar(&self, fraction: f32, color: Color) {
        let c = self.pt(1.0, 1.0, 0.0);
        let (w, h) = (self.hw * 0.9, 4.0);
        let (x, y) = (c.x - w / 2.0, c.y + 2.0);
        draw_rectangle(x, y, w, h, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_rectangle(x, y, w * fraction.clamp(0.0, 1.0), h, color);
    }
}
