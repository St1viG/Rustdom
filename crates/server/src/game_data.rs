use common::grid::GridPosition;
use common::protocol::{HeroStartConfig, RunConfigResponse};
use common::stats::Stats;

pub fn generate_run_config() -> RunConfigResponse {
    RunConfigResponse {
        hero: hero_default(),
        monsters: build_monster_roster(),
    }
}

fn hero_default() -> HeroStartConfig {
    HeroStartConfig {
        name: "Knight".to_string(),
        stats: Stats::new(50, 8, 6, 5),
        starting_moves: vec![],  // TODO: populate with knight moves
        starting_position: GridPosition::center(),
    }
}

fn build_monster_roster() -> Vec<common::character::MonsterDefinition> {
    vec![]  // TODO: populate with 5 monsters
}
