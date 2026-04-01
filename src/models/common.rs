use serde::{Deserialize, Serialize};

/// Common pagination parameters used across many endpoints
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Pagination {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_page: Option<u32>,
}

/// Common response wrapper for paginated results
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    #[serde(flatten)]
    pub data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagination: Option<PaginationInfo>,
}

#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
pub struct PaginationInfo {
    pub page: u32,
    pub per_page: u32,
    pub total_entries: u32,
    pub total_pages: u32,
}
