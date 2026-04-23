use common::protocol::*;

const BASE_URL: &str = "http://127.0.0.1:3000";

pub async fn fetch_run_config() -> Result<RunConfigResponse, reqwest::Error> {
    let client = reqwest::Client::new();
    client
        .get(format!("{BASE_URL}/run/config"))
        .send()
        .await?
        .json::<RunConfigResponse>()
        .await
}

pub async fn fetch_monster_move(
    request: &MonsterMoveRequest,
) -> Result<MonsterMoveResponse, reqwest::Error> {
    let client = reqwest::Client::new();
    client
        .post(format!("{BASE_URL}/monster/move"))
        .json(request)
        .send()
        .await?
        .json::<MonsterMoveResponse>()
        .await
}
