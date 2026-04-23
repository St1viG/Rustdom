use common::grid::GridPosition;
use common::protocol::{MonsterMoveRequest, MonsterMoveResponse, MonsterTargeting};

pub fn decide_move(request: &MonsterMoveRequest) -> MonsterMoveResponse {
    // TODO: implement weighted scoring AI
    let chosen_move = request.monster_state.definition.moveset[0].clone();

    MonsterMoveResponse {
        chosen_move,
        targeting: MonsterTargeting::Direct,
        new_monster_position: request.monster_state.position,
    }
}
