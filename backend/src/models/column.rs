//! Column model and payloads.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::card::Card;
use super::{clean_required, deserialize_some, MAX_NAME_LEN};
use crate::error::AppError;

/// A column inside a board. `position` defines its left-to-right order.
#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct Column {
    /// UUID v4.
    pub id: String,
    /// Board that owns this column.
    pub board_id: String,
    #[schema(example = "In Progress")]
    pub name: String,
    /// Fractional position (ascending order, gaps of 1000 are standard).
    #[schema(example = 3000.0)]
    pub position: f64,
    /// Optional work-in-progress limit. Exceeding it only warns in the UI.
    #[schema(example = 3, nullable)]
    pub wip_limit: Option<i64>,
    /// RFC 3339 timestamp in UTC.
    pub created_at: String,
}

/// A column together with its ordered cards (used in the board payload).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ColumnDetail {
    pub id: String,
    pub board_id: String,
    pub name: String,
    pub position: f64,
    pub wip_limit: Option<i64>,
    pub created_at: String,
    pub cards: Vec<Card>,
}

impl ColumnDetail {
    pub fn new(column: Column, cards: Vec<Card>) -> Self {
        Self {
            id: column.id,
            board_id: column.board_id,
            name: column.name,
            position: column.position,
            wip_limit: column.wip_limit,
            created_at: column.created_at,
            cards,
        }
    }
}

/// Body of `POST /api/boards/{board_id}/columns`.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateColumn {
    /// Column name (1–120 characters after trimming).
    #[schema(example = "Revisão")]
    pub name: String,
    /// Optional WIP limit (1–999).
    #[schema(example = 3)]
    pub wip_limit: Option<i64>,
}

/// Body of `PATCH /api/columns/{column_id}`. Every field is optional; only
/// the fields present are changed. Send `"wip_limit": null` to remove the
/// limit.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct UpdateColumn {
    /// New name (trimmed, 1–120 characters).
    #[schema(example = "Em revisão")]
    pub name: Option<String>,
    /// New fractional position.
    #[schema(example = 2500.0)]
    pub position: Option<f64>,
    /// New WIP limit; `null` removes the limit, omitting keeps it.
    #[serde(default, deserialize_with = "deserialize_some")]
    #[schema(value_type = Option<i64>, example = 3)]
    pub wip_limit: Option<Option<i64>>,
}

/// Validates and normalizes a column name.
pub fn clean_column_name(raw: &str) -> Result<String, AppError> {
    clean_required(raw, "name", MAX_NAME_LEN)
}
