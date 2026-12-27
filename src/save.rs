//! Format de sauvegarde texte, sans dépendance : une ligne par entité, valeurs séparées par des espaces.
//! `Out` écrit une ligne, `Tokens` la relit (tolérant : valeur manquante ou invalide = 0).

use crate::direction::Dir;
use crate::item::{Inventory, Item};
use std::fmt::Display;
use std::str::SplitWhitespace;

pub struct Out {
    buf: String,
}

impl Out {
    pub fn new(tag: &str) -> Self {
        Self { buf: tag.to_string() }
    }

    pub fn num<T: Display>(&mut self, value: T) -> &mut Self {
        self.buf.push(' ');
        self.buf.push_str(&value.to_string());
        self
    }

    pub fn flag(&mut self, value: bool) -> &mut Self {
        self.num(value as u8)
    }

    /// 0 = aucun, sinon index + 1.
    pub fn item_opt(&mut self, item: Option<Item>) -> &mut Self {
        self.num(item.map_or(0, |i| i.index() + 1))
    }

    pub fn dir(&mut self, dir: Dir) -> &mut Self {
        self.num(dir.index())
    }

    pub fn inv(&mut self, inv: &Inventory) -> &mut Self {
        for item in Item::ALL {
            self.num(inv.get(item));
        }
        self
    }

    pub fn finish(self) -> String {
        self.buf
    }
}

pub struct Tokens<'a> {
    it: SplitWhitespace<'a>,
}

impl<'a> Tokens<'a> {
    pub fn new(line: &'a str) -> Self {
        Self { it: line.split_whitespace() }
    }

    pub fn word(&mut self) -> Option<&'a str> {
        self.it.next()
    }

    /// Tous les mots restants, séparés par une espace (nom d'un repère).
    pub fn rest(&mut self) -> String {
        self.it.by_ref().collect::<Vec<_>>().join(" ")
    }

    pub fn u32(&mut self) -> u32 {
        self.it.next().and_then(|t| t.parse::<u32>().ok()).unwrap_or(0)
    }

    pub fn i32(&mut self) -> i32 {
        self.it.next().and_then(|t| t.parse::<i32>().ok()).unwrap_or(0)
    }

    pub fn f32(&mut self) -> f32 {
        self.it.next().and_then(|t| t.parse::<f32>().ok()).unwrap_or(0.0)
    }

    pub fn usize(&mut self) -> usize {
        self.it.next().and_then(|t| t.parse::<usize>().ok()).unwrap_or(0)
    }

    pub fn flag(&mut self) -> bool {
        self.u32() != 0
    }

    pub fn item_opt(&mut self) -> Option<Item> {
        let n = self.usize();
        if n == 0 {
            None
        } else {
            Item::ALL.get(n - 1).copied()
        }
    }

    pub fn dir(&mut self) -> Dir {
        Dir::ALL.get(self.usize()).copied().unwrap_or(Dir::Up)
    }

    pub fn inv(&mut self) -> Inventory {
        let mut inv = Inventory::default();
        for item in Item::ALL {
            inv.add(item, self.u32());
        }
        inv
    }
}
