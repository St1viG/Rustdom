use serde::{Deserialize, Serialize};

use crate::character::{HeroState, MonsterDefinition, MonsterState};
use crate::grid::GridPosition;
use crate::moves::Move;
use crate::stats::Stats;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunConfigResponse {
    pub hero: HeroStartConfig,
    pub monsters: Vec<MonsterDefinition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroStartConfig {
    pub name: String,
    pub stats: Stats,
    pub starting_moves: Vec<Move>,
    pub starting_position: GridPosition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonsterMoveRequest {
    pub hero_state: HeroState,
    pub monster_state: MonsterState,
    pub turn_number: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonsterMoveResponse {
    pub chosen_move: Move,
    pub targeting: MonsterTargeting,
    pub new_monster_position: GridPosition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MonsterTargeting {
    Direct,
    Skillshot {
        targeted_tiles: Vec<GridPosition>,
    },
}
