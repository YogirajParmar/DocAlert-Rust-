use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub id: Option<i32>,
    pub asset_id: Option<i64>,
    pub vehicle_number: String,
    pub vehicle_type: String,
    pub issue_date: String,
    pub expiration_date: String,
    pub document_type: Option<String>,
    pub user_id: i32,
    pub deleted: bool,
    pub deleted_at: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentStats {
    pub total_documents: i64,
    pub expired_docs: i64,
    pub expiring_this_month: i64,
}
