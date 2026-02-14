use std::sync::Arc;
use uuid::Uuid;
use chrono::Utc;

use crate::domain::indent::{PurchaseIndent, IndentStatus};
use crate::repository::indent_repo::IndentRepository;

pub struct IndentService {
    repo: Arc<dyn IndentRepository>,
}

impl IndentService {
    pub fn new(repo: Arc<dyn IndentRepository>) -> Self {
        Self { repo }
    }

    pub async fn create_indent(
        &self,
        org_id: Uuid,
        requester_id: Uuid,
        purpose: Option<String>,
    ) -> PurchaseIndent {
        let indent = PurchaseIndent {
            id: Uuid::now_v7(),
            org_id,
            requester_id,
            status: IndentStatus::Draft,
            purpose,
            created_at: Utc::now(),
            approved_at: None,
            approved_by: None,
        };

        self.repo.create(indent.clone()).await;
        indent
    }

    pub async fn submit_indent(&self, id: Uuid) -> Result<(), &'static str> {
        let mut indent = self.repo.get(id).await.ok_or("Not found")?;

        if indent.status != IndentStatus::Draft {
            return Err("Only Draft can be submitted");
        }

        indent.status = IndentStatus::Submitted;
        self.repo.update(indent).await;
        Ok(())
    }

    pub async fn approve_indent(
        &self,
        id: Uuid,
        approver_id: Uuid,
    ) -> Result<(), &'static str> {
        let mut indent = self.repo.get(id).await.ok_or("Not found")?;

        if indent.status != IndentStatus::Submitted {
            return Err("Only Submitted can be approved");
        }

        indent.status = IndentStatus::Approved;
        indent.approved_at = Some(Utc::now());
        indent.approved_by = Some(approver_id);

        self.repo.update(indent).await;
        Ok(())
    }
}
