use macroquad::math::{vec2, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Right, Dir::Down, Dir::Left];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Décalage en tuiles (l'axe Y de l'écran pointe vers le bas).
    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Right => (1, 0),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
        }
    }

    pub fn vec(self) -> Vec2 {
        let (dx, dy) = self.delta();
        vec2(dx as f32, dy as f32)
    }

    /// Rotation horaire.
    pub fn cw(self) -> Dir {
        match self {
            Dir::Up => Dir::Right,
            Dir::Right => Dir::Down,
            Dir::Down => Dir::Left,
            Dir::Left => Dir::Up,
        }
    }

    pub fn opposite(self) -> Dir {
        self.cw().cw()
    }
}
