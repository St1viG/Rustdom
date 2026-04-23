use serde::{Deserialize, Serialize};

use crate::effects::{buff_multiplier, StatusEffect};
use crate::grid::GridPosition;
use crate::moves::Move;
use crate::stats::{StatKind, Stats};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroState {
    pub name: String,
    pub level: u8,
    pub xp: u32,
    pub base_stats: Stats,
    pub current_hp: i32,
    pub position: GridPosition,
    pub equipped_moves: [Option<Move>; 4],
    pub learned_moves: Vec<Move>,
    pub active_effects: Vec<StatusEffect>,
}

impl HeroState {
    pub fn effective_stat(&self, stat: StatKind) -> i32 {
        let base = self.base_stats.get(stat);
        let mult = buff_multiplier(&self.active_effects, stat);
        (base as f64 * mult).round() as i32
    }

    pub fn is_dead(&self) -> bool {
        self.current_hp <= 0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonsterDefinition {
    pub id: String,
    pub name: String,
    pub base_stats: Stats,
    pub moveset: Vec<Move>,
    pub xp_reward: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonsterState {
    pub definition: MonsterDefinition,
    pub current_hp: i32,
    pub position: GridPosition,
    pub active_effects: Vec<StatusEffect>,
}

impl MonsterState {
    pub fn from_definition(def: MonsterDefinition) -> Self {
        let hp = def.base_stats.max_health;
        Self {
            definition: def,
            current_hp: hp,
            position: GridPosition::center(),
            active_effects: Vec::new(),
        }
    }

    pub fn effective_stat(&self, stat: StatKind) -> i32 {
        let base = self.definition.base_stats.get(stat);
        let mult = buff_multiplier(&self.active_effects, stat);
        (base as f64 * mult).round() as i32
    }

    pub fn is_dead(&self) -> bool {
        self.current_hp <= 0
    }
}
