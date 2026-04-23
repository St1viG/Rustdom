use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum StatKind {
    Health,
    Attack,
    Defense,
    Magic,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Stats {
    pub max_health: i32,
    pub attack: i32,
    pub defense: i32,
    pub magic: i32,
}

impl Stats {
    pub fn new(max_health: i32, attack: i32, defense: i32, magic: i32) -> Self {
        Self {
            max_health,
            attack,
            defense,
            magic,
        }
    }

    pub fn apply_boost(&mut self, stat: StatKind, amount: i32) {
        match stat {
            StatKind::Health => self.max_health += amount,
            StatKind::Attack => self.attack += amount,
            StatKind::Defense => self.defense += amount,
            StatKind::Magic => self.magic += amount,
        }
    }

    pub fn get(&self, stat: StatKind) -> i32 {
        match stat {
            StatKind::Health => self.max_health,
            StatKind::Attack => self.attack,
            StatKind::Defense => self.defense,
            StatKind::Magic => self.magic,
        }
    }
}
