//! Data models shared by the HTTP layer, SQLx and the OpenAPI schema.

pub mod board;
pub mod card;
pub mod column;

use serde::{Deserialize, Deserializer};

pub use board::{Board, BoardDetail, CreateBoard};
pub use card::{Card, CreateCard, MoveCard, Priority, UpdateCard};
pub use column::{Column, ColumnDetail, CreateColumn, UpdateColumn};

use crate::error::AppError;

pub const MAX_NAME_LEN: usize = 120;
pub const MAX_TITLE_LEN: usize = 200;
pub const MAX_DESCRIPTION_LEN: usize = 10_000;
pub const MAX_KEY_PREFIX_LEN: usize = 6;
pub const MIN_KEY_PREFIX_LEN: usize = 2;
pub const MAX_WIP_LIMIT: i64 = 999;

/// Trims a required text field and validates it is not empty and within
/// `max_len` characters.
pub fn clean_required(value: &str, field: &str, max_len: usize) -> Result<String, AppError> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return Err(AppError::BadRequest(format!("{field} must not be empty")));
    }

    if trimmed.chars().count() > max_len {
        return Err(AppError::BadRequest(format!(
            "{field} must be at most {max_len} characters"
        )));
    }

    Ok(trimmed.to_string())
}

/// Trims an optional text field and validates its maximum length.
pub fn clean_optional_text(value: &str, field: &str, max_len: usize) -> Result<String, AppError> {
    let trimmed = value.trim();

    if trimmed.chars().count() > max_len {
        return Err(AppError::BadRequest(format!(
            "{field} must be at most {max_len} characters"
        )));
    }

    Ok(trimmed.to_string())
}

/// A WIP limit, when present, must be between 1 and [`MAX_WIP_LIMIT`].
pub fn validate_wip_limit(wip_limit: Option<i64>) -> Result<Option<i64>, AppError> {
    match wip_limit {
        Some(limit) if !(1..=MAX_WIP_LIMIT).contains(&limit) => Err(AppError::BadRequest(format!(
            "wip_limit must be between 1 and {MAX_WIP_LIMIT}"
        ))),
        other => Ok(other),
    }
}

/// Deserializes a present field into `Some(value)`, preserving an explicit
/// JSON `null` as `Some(None)` for `Option<Option<T>>` PATCH fields.
pub fn deserialize_some<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    T::deserialize(deserializer).map(Some)
}
