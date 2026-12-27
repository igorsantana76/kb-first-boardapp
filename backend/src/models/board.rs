//! Board model and payloads.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::column::ColumnDetail;
use super::{clean_required, MAX_KEY_PREFIX_LEN, MAX_NAME_LEN, MIN_KEY_PREFIX_LEN};
use crate::error::AppError;

/// Columns created automatically when a board is created with
/// `with_default_columns` enabled (the default).
pub const DEFAULT_COLUMN_NAMES: [&str; 4] = ["Backlog", "To Do", "In Progress", "Done"];

/// A Kanban board. `key_prefix` is used to build card codes such as `KB-1`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct Board {
    /// UUID v4.
    #[schema(example = "6f1c2a4e-8b1d-4a55-9d4e-2f0f4b8c9a11")]
    pub id: String,
    #[schema(example = "KeyBoard MVP")]
    pub name: String,
    /// Uppercase alphanumeric prefix (2–6 chars) used in card codes.
    #[schema(example = "KB")]
    pub key_prefix: String,
    /// RFC 3339 timestamp in UTC.
    #[schema(example = "2026-01-15T12:00:00.000Z")]
    pub created_at: String,
    /// RFC 3339 timestamp in UTC.
    #[schema(example = "2026-01-15T12:00:00.000Z")]
    pub updated_at: String,
}

/// Body of `POST /api/boards`.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateBoard {
    /// Display name (1–120 characters after trimming).
    #[schema(example = "KeyBoard MVP")]
    pub name: String,
    /// Optional card-code prefix (2–6 alphanumeric characters, uppercased).
    /// When omitted it is derived from the board name.
    #[schema(example = "KB")]
    pub key_prefix: Option<String>,
    /// Create the default columns (Backlog, To Do, In Progress, Done).
    /// Defaults to `true`.
    #[schema(example = true)]
    pub with_default_columns: Option<bool>,
}

/// Full board payload: the board plus its columns in order, each with its
/// cards in order.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BoardDetail {
    pub id: String,
    pub name: String,
    pub key_prefix: String,
    pub created_at: String,
    pub updated_at: String,
    pub columns: Vec<ColumnDetail>,
}

impl BoardDetail {
    pub fn new(board: Board, columns: Vec<ColumnDetail>) -> Self {
        Self {
            id: board.id,
            name: board.name,
            key_prefix: board.key_prefix,
            created_at: board.created_at,
            updated_at: board.updated_at,
            columns,
        }
    }
}

/// Validates and normalizes a user-provided key prefix, or derives one from
/// the board name when omitted.
pub fn resolve_key_prefix(raw: Option<&str>, board_name: &str) -> Result<String, AppError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        Some(prefix) => normalize_key_prefix(prefix),
        None => Ok(derive_key_prefix(board_name)),
    }
}

fn normalize_key_prefix(raw: &str) -> Result<String, AppError> {
    let prefix = raw.to_uppercase();
    let length = prefix.chars().count();
    let valid_chars = prefix.chars().all(|c| c.is_ascii_alphanumeric());

    if !valid_chars || !(MIN_KEY_PREFIX_LEN..=MAX_KEY_PREFIX_LEN).contains(&length) {
        return Err(AppError::BadRequest(format!(
            "key_prefix must contain {MIN_KEY_PREFIX_LEN} to {MAX_KEY_PREFIX_LEN} alphanumeric characters"
        )));
    }

    Ok(prefix)
}

fn derive_key_prefix(board_name: &str) -> String {
    let derived: String = board_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(3)
        .collect::<String>()
        .to_uppercase();

    if derived.len() >= MIN_KEY_PREFIX_LEN {
        derived
    } else {
        "KB".to_string()
    }
}

/// Validates and normalizes a board name.
pub fn clean_board_name(raw: &str) -> Result<String, AppError> {
    clean_required(raw, "name", MAX_NAME_LEN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_prefix_from_board_name() {
        assert_eq!(
            resolve_key_prefix(None, "KeyBoard MVP"),
            Ok("KEY".to_string())
        );
        assert_eq!(resolve_key_prefix(None, "Projeto X"), Ok("PRO".to_string()));
    }

    #[test]
    fn falls_back_to_kb_when_name_has_too_few_characters() {
        assert_eq!(resolve_key_prefix(None, "A"), Ok("KB".to_string()));
        assert_eq!(resolve_key_prefix(None, "!!!"), Ok("KB".to_string()));
    }

    #[test]
    fn normalizes_and_validates_explicit_prefix() {
        assert_eq!(
            resolve_key_prefix(Some(" kb "), "Qualquer"),
            Ok("KB".to_string())
        );
        assert!(resolve_key_prefix(Some("K"), "Qualquer").is_err());
        assert!(resolve_key_prefix(Some("TOOLONG7"), "Qualquer").is_err());
        assert!(resolve_key_prefix(Some("K-B"), "Qualquer").is_err());
    }
}
