use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum IndentStatus {
    Draft,
    Submitted,
    Approved,
    Rejected,
    ConvertedToPO,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseIndent {
    pub id: Uuid,
    pub org_id: Uuid,
    pub requester_id: Uuid,
    pub status: IndentStatus,
    pub purpose: Option<String>,
    pub created_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
    pub approved_by: Option<Uuid>,
}
