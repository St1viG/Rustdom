mod game_data;
mod monster_ai;
mod routes;

use axum::{Router, routing::{get, post}};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/run/config", get(routes::get_run_config))
        .route("/monster/move", post(routes::get_monster_move));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Server listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
