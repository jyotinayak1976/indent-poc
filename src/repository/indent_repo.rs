use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::indent::PurchaseIndent;

#[async_trait]
pub trait IndentRepository: Send + Sync {
    async fn create(&self, indent: PurchaseIndent);
    async fn update(&self, indent: PurchaseIndent);
    async fn get(&self, id: Uuid) -> Option<PurchaseIndent>;
}

