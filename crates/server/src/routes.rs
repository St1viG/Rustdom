use axum::Json;
use common::protocol::*;

use crate::game_data;
use crate::monster_ai;

pub async fn get_run_config() -> Json<RunConfigResponse> {
    let config = game_data::generate_run_config();
    Json(config)
}

pub async fn get_monster_move(
    Json(request): Json<MonsterMoveRequest>,
) -> Json<MonsterMoveResponse> {
    let response = monster_ai::decide_move(&request);
    Json(response)
}
