use serde::{Deserialize, Serialize};

use crate::grid::Pattern;
use crate::stats::StatKind;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum MoveCategory {
    Physical,
    Magical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Targeting {
    Direct,
    Skillshot { pattern: Pattern },
    SelfTarget,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Weight {
    Light,
    Moderate,
    Heavy,
}

impl Weight {
    pub fn max_movement(&self) -> u8 {
        match self {
            Weight::Light => 2,
            Weight::Moderate => 1,
            Weight::Heavy => 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Effect {
    Damage { base_value: i32, category: MoveCategory },
    Heal { base_value: i32 },
    Buff { stat: StatKind, duration: u8 },
    Debuff { stat: StatKind, duration: u8 },
    SelfDamage { amount: i32 },
    DrainLife { base_value: i32 },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Move {
    pub id: String,
    pub name: String,
    pub description: String,
    pub targeting: Targeting,
    pub weight: Weight,
    pub effects: Vec<Effect>,
}

impl Move {
    pub fn has_damage(&self) -> bool {
        self.effects.iter().any(|e| {
            matches!(
                e,
                Effect::Damage { .. } | Effect::DrainLife { .. }
            )
        })
    }

    pub fn has_heal(&self) -> bool {
        self.effects.iter().any(|e| {
            matches!(e, Effect::Heal { .. } | Effect::DrainLife { .. })
        })
    }

    pub fn is_skillshot(&self) -> bool {
        matches!(self.targeting, Targeting::Skillshot { .. })
    }
}
