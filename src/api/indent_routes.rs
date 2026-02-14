use axum::{
    extract::{State, Path, Json},
    routing::post,
    Router,
};
use uuid::Uuid;

use crate::state::AppState;
use crate::application::indent_service::IndentService;

#[derive(serde::Deserialize)]
pub struct CreateIndentRequest {
    pub org_id: Uuid,
    pub requester_id: Uuid,
    pub purpose: Option<String>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/indents", post(create))
        .route("/indents/:id/submit", post(submit))
        .route("/indents/:id/approve", post(approve))
}

async fn create(
    State(state): State<AppState>,
    Json(req): Json<CreateIndentRequest>,
) -> Json<Uuid> {
    let service = IndentService::new(state.indent_repo.clone());
    let indent = service
        .create_indent(req.org_id, req.requester_id, req.purpose)
        .await;

    Json(indent.id)
}

async fn submit(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) {
    let service = IndentService::new(state.indent_repo.clone());
    service.submit_indent(id).await.unwrap();
}

async fn approve(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(approver_id): Json<Uuid>,
) {
    let service = IndentService::new(state.indent_repo.clone());
    service.approve_indent(id, approver_id).await.unwrap();
}
