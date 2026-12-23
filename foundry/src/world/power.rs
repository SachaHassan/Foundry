//! Réseaux électriques : les poteaux relient producteurs, consommateurs et accumulateurs.
//! Le graphe est reconstruit quand un bâtiment est posé ou démonté ; chaque pas de simulation,
//! chaque réseau équilibre production, demande et stockage.

use super::World;
use crate::building::PowerRole;
use crate::config::{POLE_LINK_RANGE, POLE_SUPPLY_RANGE};
use crate::research::Rules;
use macroquad::prelude::{vec2, Vec2};
use std::collections::HashMap;

/// Un fil, pour le dessin : `a` est toujours un poteau.
pub struct Link {
    pub a: (i32, i32),
    pub b: (i32, i32),
    pub pole_to_pole: bool,
}

/// État d'un réseau au dernier pas de simulation.
#[derive(Clone, Copy, Default)]
pub struct NetStats {
    pub supply: f32,
    pub demand: f32,
    pub satisfaction: f32,
    pub stored: f32,
    pub capacity: f32,
}

pub struct Grid {
    dirty: bool,
    nets: Vec<Vec<usize>>,
    net_of: Vec<u32>,
    stats: Vec<NetStats>,
    consumers: Vec<usize>,
    links: Vec<Link>,
}

impl Grid {
    pub fn new() -> Self {
        Self { dirty: true, nets: Vec::new(), net_of: Vec::new(), stats: Vec::new(), consumers: Vec::new(), links: Vec::new() }
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }
}

fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        let grand = parent[parent[i]];
        parent[i] = grand;
        i = grand;
    }
    i
}

fn union(parent: &mut [usize], a: usize, b: usize) {
    let (ra, rb) = (find(parent, a), find(parent, b));
    if ra != rb {
        parent[ra] = rb;
    }
}

impl World {
    pub fn power_links(&self) -> &[Link] {
        &self.power.links
    }

    /// Statistiques du réseau auquel appartient la tuile (None = non raccordé).
    pub fn net_stats_at(&self, x: i32, y: i32) -> Option<NetStats> {
        let idx = self.index(x, y)?;
        match self.power.net_of.get(idx).copied().unwrap_or(0) {
            0 => None,
            id => self.power.stats.get(id as usize - 1).copied(),
        }
    }

    fn rebuild_power(&mut self) {
        let width = self.terrain.width();
        let n = self.tiles.len();
        let role_of = |tiles: &Vec<Option<Box<dyn crate::building::Building>>>, i: usize| {
            tiles[i].as_ref().map_or(PowerRole::None, |b| b.kind().power_role())
        };

        let mut nodes = Vec::new();
        let mut poles = Vec::new();
        let mut consumers = Vec::new();
        for idx in 0..n {
            match role_of(&self.tiles, idx) {
                PowerRole::None => {}
                PowerRole::Pole => {
                    poles.push(idx);
                    nodes.push(idx);
                }
                PowerRole::Consumer => {
                    consumers.push(idx);
                    nodes.push(idx);
                }
                _ => nodes.push(idx),
            }
        }

        let center = |i: usize| vec2((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
        let coords = |i: usize| ((i % width) as i32, (i / width) as i32);
        let mut parent: Vec<usize> = (0..n).collect();
        let mut links = Vec::new();

        for &p in &poles {
            let pc: Vec2 = center(p);
            for &q in &nodes {
                if q == p {
                    continue;
                }
                let q_is_pole = role_of(&self.tiles, q) == PowerRole::Pole;
                if q_is_pole && q < p {
                    continue; // paire déjà traitée
                }
                let reach = if q_is_pole { POLE_LINK_RANGE } else { POLE_SUPPLY_RANGE };
                if pc.distance(center(q)) <= reach {
                    union(&mut parent, p, q);
                    links.push(Link { a: coords(p), b: coords(q), pole_to_pole: q_is_pole });
                }
            }
        }

        // Un réseau n'existe que s'il contient au moins un poteau.
        let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
        for &i in &nodes {
            let root = find(&mut parent, i);
            groups.entry(root).or_default().push(i);
        }
        let mut nets: Vec<Vec<usize>> = groups
            .into_values()
            .filter(|g| g.iter().any(|&i| role_of(&self.tiles, i) == PowerRole::Pole))
            .collect();
        nets.sort_by_key(|g| g[0]);

        let mut net_of = vec![0u32; n];
        for (k, net) in nets.iter().enumerate() {
            for &i in net {
                net_of[i] = k as u32 + 1;
            }
        }

        self.power.stats = vec![NetStats::default(); nets.len()];
        self.power.nets = nets;
        self.power.net_of = net_of;
        self.power.consumers = consumers;
        self.power.links = links;
        self.power.dirty = false;
    }

    /// Équilibre chaque réseau : production, demande, charge/décharge des accumulateurs.
    pub(super) fn update_power(&mut self, dt: f32, rules: &Rules) {
        if self.power.dirty {
            self.rebuild_power();
        }

        // Les consommateurs hors réseau ne reçoivent rien.
        for k in 0..self.power.consumers.len() {
            let idx = self.power.consumers[k];
            if self.power.net_of[idx] == 0 {
                if let Some(b) = self.tiles[idx].as_mut() {
                    b.set_power(0.0);
                }
            }
        }

        for net_id in 0..self.power.nets.len() {
            let members = std::mem::take(&mut self.power.nets[net_id]);

            let (mut supply, mut demand, mut stored, mut capacity) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
            for &i in &members {
                if let Some(b) = self.tiles[i].as_ref() {
                    match b.kind().power_role() {
                        PowerRole::Producer => supply += b.power_capacity(rules),
                        PowerRole::Consumer => demand += b.power_demand(),
                        PowerRole::Storage => {
                            let (s, c) = b.energy();
                            stored += s;
                            capacity += c;
                        }
                        _ => {}
                    }
                }
            }

            let mut satisfaction = 1.0;
            let delta_energy;
            let used;
            if supply >= demand {
                // Surplus : on recharge les accumulateurs.
                let surplus = supply - demand;
                let charge_rate = if capacity > stored { surplus.min((capacity - stored) / dt) } else { 0.0 };
                delta_energy = charge_rate * dt;
                used = demand + charge_rate;
            } else {
                // Déficit : les accumulateurs complètent.
                let from_storage = (stored / dt).min(demand - supply);
                satisfaction = (supply + from_storage) / demand;
                delta_energy = -from_storage * dt;
                used = supply;
            }
            let load = if supply > 0.0 { (used / supply).min(1.0) } else { 0.0 };

            for &i in &members {
                if let Some(b) = self.tiles[i].as_mut() {
                    match b.kind().power_role() {
                        PowerRole::Producer => b.set_load(load, dt),
                        PowerRole::Consumer => b.set_power(satisfaction),
                        PowerRole::Storage => {
                            if capacity > 0.0 {
                                let (_, c) = b.energy();
                                b.add_energy(delta_energy * c / capacity);
                            }
                        }
                        _ => {}
                    }
                }
            }

            self.power.stats[net_id] = NetStats { supply, demand, satisfaction, stored, capacity };
            self.power.nets[net_id] = members;
        }
    }
}
