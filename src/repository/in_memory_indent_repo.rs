use std::collections::HashMap;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::domain::indent::PurchaseIndent;
use crate::repository::indent_repo::IndentRepository;

pub struct InMemoryIndentRepo {
    store: RwLock<HashMap<Uuid, PurchaseIndent>>,
}

impl InMemoryIndentRepo {
    pub fn new() -> Self {
        Self {
            store: RwLock::new(HashMap::new()),
        }
    }
}

#[async_trait::async_trait]
impl IndentRepository for InMemoryIndentRepo {
    async fn create(&self, indent: PurchaseIndent){
        self.store.write().await.insert(indent.id, indent);
    }

    async fn update(&self, indent: PurchaseIndent) {
        self.store.write().await.insert(indent.id, indent);
    }

    async fn get(&self, id: Uuid) -> Option<PurchaseIndent> {
        self.store.read().await.get(&id).cloned()
    }
}