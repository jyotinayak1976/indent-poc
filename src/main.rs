use axum::Router;
use std::sync::Arc;
use tokio::net::TcpListener;

mod domain;
mod repository;
mod application;
mod api;
mod state;

use repository::in_memory_indent_repo::InMemoryIndentRepo;
use state::AppState;

#[tokio::main]
async fn main() {
    let state = AppState {
        indent_repo: Arc::new(InMemoryIndentRepo::new()),
    };

    let app = Router::new()
        .merge(api::indent_routes::routes())
        .with_state(state);

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

