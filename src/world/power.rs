//! Réseaux électriques : les poteaux relient producteurs, consommateurs et accumulateurs.
//! Le graphe est reconstruit quand un bâtiment est posé ou démonté ; chaque pas de simulation,
//! chaque réseau équilibre production, demande et stockage.

use super::World;
use crate::building::PowerRole;
use crate::config::{POLE_LINK_RANGE, POLE_SUPPLY_RANGE};
use crate::research::Rules;
use macroquad::prelude::{vec2, Vec2};
use std::collections::HashMap;

type Pos = (i32, i32);

/// Un fil, pour le dessin : `a` est toujours un poteau.
pub struct Link {
    pub a: Pos,
    pub b: Pos,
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
    nets: Vec<Vec<Pos>>,
    net_of: HashMap<Pos, u32>,
    stats: Vec<NetStats>,
    consumers: Vec<Pos>,
    links: Vec<Link>,
}

impl Grid {
    pub fn new() -> Self {
        Self {
            dirty: true,
            nets: Vec::new(),
            net_of: HashMap::new(),
            stats: Vec::new(),
            consumers: Vec::new(),
            links: Vec::new(),
        }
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

fn center(p: Pos) -> Vec2 {
    vec2(p.0 as f32 + 0.5, p.1 as f32 + 0.5)
}

impl World {
    pub fn power_links(&self) -> &[Link] {
        &self.power.links
    }

    /// Statistiques du réseau auquel appartient la tuile (None = non raccordé).
    pub fn net_stats_at(&self, x: i32, y: i32) -> Option<NetStats> {
        let id = *self.power.net_of.get(&(x, y))?;
        self.power.stats.get(id as usize - 1).copied()
    }

    fn rebuild_power(&mut self) {
        // Nœuds : tous les bâtiments qui ont un rôle électrique.
        let nodes: Vec<(Pos, PowerRole)> = self
            .buildings
            .iter()
            .filter_map(|(&pos, b)| {
                let role = b.kind().power_role();
                (role != PowerRole::None).then_some((pos, role))
            })
            .collect();
        let n = nodes.len();
        let mut parent: Vec<usize> = (0..n).collect();
        let mut links = Vec::new();

        for p in 0..n {
            if nodes[p].1 != PowerRole::Pole {
                continue;
            }
            let pc = center(nodes[p].0);
            for q in 0..n {
                if q == p {
                    continue;
                }
                let q_is_pole = nodes[q].1 == PowerRole::Pole;
                if q_is_pole && q < p {
                    continue; // paire de poteaux déjà traitée
                }
                let reach = if q_is_pole { POLE_LINK_RANGE } else { POLE_SUPPLY_RANGE };
                if pc.distance(center(nodes[q].0)) <= reach {
                    union(&mut parent, p, q);
                    links.push(Link { a: nodes[p].0, b: nodes[q].0, pole_to_pole: q_is_pole });
                }
            }
        }

        // Un réseau n'existe que s'il contient au moins un poteau.
        let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
        for i in 0..n {
            let root = find(&mut parent, i);
            groups.entry(root).or_default().push(i);
        }
        let mut nets: Vec<Vec<Pos>> = groups
            .into_values()
            .filter(|g| g.iter().any(|&i| nodes[i].1 == PowerRole::Pole))
            .map(|g| g.into_iter().map(|i| nodes[i].0).collect())
            .collect();
        nets.sort_by_key(|g| g[0]);

        let mut net_of = HashMap::new();
        for (k, net) in nets.iter().enumerate() {
            for &pos in net {
                net_of.insert(pos, k as u32 + 1);
            }
        }

        self.power.stats = vec![NetStats::default(); nets.len()];
        self.power.nets = nets;
        self.power.net_of = net_of;
        self.power.consumers = nodes.iter().filter(|(_, r)| *r == PowerRole::Consumer).map(|(p, _)| *p).collect();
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
            let pos = self.power.consumers[k];
            if !self.power.net_of.contains_key(&pos) {
                if let Some(b) = self.buildings.get_mut(&pos) {
                    b.set_power(0.0);
                }
            }
        }

        for net_id in 0..self.power.nets.len() {
            let members = std::mem::take(&mut self.power.nets[net_id]);

            let (mut supply, mut demand, mut stored, mut capacity) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
            for pos in &members {
                if let Some(b) = self.buildings.get(pos) {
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

            for pos in &members {
                if let Some(b) = self.buildings.get_mut(pos) {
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
