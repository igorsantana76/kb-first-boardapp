//! Card model and payloads.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Card priority. The string values are part of the API contract.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema,
)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Priority {
    Low,
    #[default]
    Medium,
    High,
    Urgent,
}

impl Priority {
    /// All priorities from lowest to highest.
    pub const ALL: [Priority; 4] = [
        Priority::Low,
        Priority::Medium,
        Priority::High,
        Priority::Urgent,
    ];
}

/// A card. `code` is unique across the whole database (`{key_prefix}-{n}`)
/// and `position` orders cards inside their column.
#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct Card {
    /// UUID v4.
    pub id: String,
    /// Board that owns this card.
    pub board_id: String,
    /// Column the card currently lives in.
    pub column_id: String,
    /// Sequential human-friendly code, e.g. `KB-1`.
    #[schema(example = "KB-1")]
    pub code: String,
    #[schema(example = "Configurar SQLite em modo WAL")]
    pub title: String,
    #[schema(example = "Ativar WAL, foreign_keys e busy_timeout na conexão.")]
    pub description: String,
    pub priority: Priority,
    /// Fractional position inside the column (ascending order).
    #[schema(example = 1000.0)]
    pub position: f64,
    /// RFC 3339 timestamp in UTC.
    pub created_at: String,
    /// RFC 3339 timestamp in UTC.
    pub updated_at: String,
}

/// Body of `POST /api/columns/{column_id}/cards`.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateCard {
    /// Card title (1–200 characters after trimming).
    #[schema(example = "Escrever testes E2E")]
    pub title: String,
    /// Optional description (max 10 000 characters). Defaults to `""`.
    pub description: Option<String>,
    /// Priority: `low`, `medium` (default), `high` or `urgent`.
    pub priority: Option<Priority>,
}

/// Body of `PATCH /api/cards/{card_id}`. Only the fields present are changed.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct UpdateCard {
    /// New title (trimmed, 1–200 characters).
    #[schema(example = "Escrever testes E2E de arrastar e soltar")]
    pub title: Option<String>,
    /// New description (max 10 000 characters).
    pub description: Option<String>,
    /// New priority: `low`, `medium`, `high` or `urgent`.
    pub priority: Option<Priority>,
}

/// Body of `POST /api/cards/{card_id}/move`.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct MoveCard {
    /// Column that will receive the card (must belong to the same board).
    pub target_column_id: String,
    /// New fractional position inside the target column. Clients usually
    /// send the midpoint between the desired neighbours, `last + 1000` to
    /// append or `first - 1000` to prepend.
    #[schema(example = 1500.0)]
    pub position: f64,
}
