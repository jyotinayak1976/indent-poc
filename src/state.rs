use std::sync::Arc;
use crate::repository::indent_repo::IndentRepository;

#[derive(Clone)]
pub struct AppState {
    pub indent_repo: Arc<dyn IndentRepository>,
}
