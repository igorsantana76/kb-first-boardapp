//! Card routes: create (sequential code), read, update, move and delete.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sqlx::{Sqlite, SqlitePool, Transaction};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::columns::fetch_column;
use super::{now_utc, AppState};
use crate::domain::positioning::append_position;
use crate::error::{ApiJson, AppError, ErrorResponse};
use crate::models::{
    clean_optional_text, clean_required, Card, CreateCard, MoveCard, UpdateCard,
    MAX_DESCRIPTION_LEN, MAX_TITLE_LEN,
};

/// How many times card creation retries when a concurrent request took the
/// generated code first.
const MAX_CODE_ATTEMPTS: usize = 5;

/// Registers the card routes with OpenAPI.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_card))
        .routes(routes!(get_card, update_card, delete_card))
        .routes(routes!(move_card))
}

/// Loads a card by id or returns `404`.
async fn fetch_card(pool: &SqlitePool, card_id: &str) -> Result<Card, AppError> {
    sqlx::query_as::<_, Card>(
        "SELECT id, board_id, column_id, code, title, description, priority, position, \
                created_at, updated_at \
         FROM cards WHERE id = ?",
    )
    .bind(card_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Card not found".to_string()))
}

/// Computes the next sequential card code for a board inside `tx`, e.g.
/// `KB-1`, `KB-2`, ... Missing numbers (deleted cards) are never reused.
async fn next_card_code(
    tx: &mut Transaction<'_, Sqlite>,
    board_id: &str,
) -> Result<String, AppError> {
    let key_prefix: String = sqlx::query_scalar("SELECT key_prefix FROM boards WHERE id = ?")
        .bind(board_id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Board not found".to_string()))?;

    let prefix = format!("{key_prefix}-");
    let suffix_start = (prefix.chars().count() + 1) as i64;
    let pattern = format!("{prefix}%");

    let next_number: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(CAST(substr(code, ?1) AS INTEGER)), 0) + 1 \
         FROM cards WHERE board_id = ?2 AND code LIKE ?3",
    )
    .bind(suffix_start)
    .bind(board_id)
    .bind(&pattern)
    .fetch_one(&mut **tx)
    .await?;

    Ok(format!("{prefix}{next_number}"))
}

/// Creates a card at the end of the column. The `code` is generated
/// sequentially from the board's `key_prefix` (e.g. `KB-9`) and `position`
/// is `last position + 1000`.
#[utoipa::path(
    post,
    path = "/api/columns/{column_id}/cards",
    tag = "cards",
    operation_id = "create_card",
    params(("column_id" = String, Path, description = "Column id (UUID)")),
    request_body = CreateCard,
    responses(
        (status = 201, description = "Card created", body = Card),
        (status = 400, description = "Invalid payload", body = ErrorResponse),
        (status = 404, description = "Column not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn create_card(
    State(state): State<AppState>,
    Path(column_id): Path<String>,
    ApiJson(payload): ApiJson<CreateCard>,
) -> Result<(StatusCode, Json<Card>), AppError> {
    let title = clean_required(&payload.title, "title", MAX_TITLE_LEN)?;
    let description = match payload.description {
        Some(raw) => clean_optional_text(&raw, "description", MAX_DESCRIPTION_LEN)?,
        None => String::new(),
    };
    let priority = payload.priority.unwrap_or_default();

    // Fails fast with 404 before starting a write transaction; the column is
    // read again inside the transaction to close the race with deletion.
    let _ = fetch_column(&state.pool, &column_id).await?;

    for attempt in 0..MAX_CODE_ATTEMPTS {
        let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;

        let column = sqlx::query_as::<_, crate::models::Column>(
            "SELECT id, board_id, name, position, wip_limit, created_at \
             FROM columns WHERE id = ?",
        )
        .bind(&column_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Column not found".to_string()))?;

        let code = next_card_code(&mut tx, &column.board_id).await?;

        let last_position: Option<f64> =
            sqlx::query_scalar("SELECT MAX(position) FROM cards WHERE column_id = ?")
                .bind(&column_id)
                .fetch_one(&mut *tx)
                .await?;
        let position = append_position(last_position)?;

        let now = now_utc();
        let card = Card {
            id: Uuid::new_v4().to_string(),
            board_id: column.board_id.clone(),
            column_id: column_id.clone(),
            code,
            title: title.clone(),
            description: description.clone(),
            priority,
            position,
            created_at: now.clone(),
            updated_at: now.clone(),
        };

        let insert = sqlx::query(
            "INSERT INTO cards (id, board_id, column_id, code, title, description, priority, \
                                position, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&card.id)
        .bind(&card.board_id)
        .bind(&card.column_id)
        .bind(&card.code)
        .bind(&card.title)
        .bind(&card.description)
        .bind(card.priority)
        .bind(card.position)
        .bind(&card.created_at)
        .bind(&card.updated_at)
        .execute(&mut *tx)
        .await;

        match insert {
            Ok(_) => {
                sqlx::query("UPDATE boards SET updated_at = ? WHERE id = ?")
                    .bind(&now)
                    .bind(&card.board_id)
                    .execute(&mut *tx)
                    .await?;
                tx.commit().await?;
                return Ok((StatusCode::CREATED, Json(card)));
            }
            Err(sqlx::Error::Database(db_error))
                if db_error.is_unique_violation() && attempt + 1 < MAX_CODE_ATTEMPTS =>
            {
                tx.rollback().await?;
            }
            Err(error) => return Err(error.into()),
        }
    }

    tracing::error!(%column_id, "could not allocate a unique card code after retries");
    Err(AppError::Conflict(
        "Could not allocate a unique card code; please retry".to_string(),
    ))
}

/// Returns a single card by id.
#[utoipa::path(
    get,
    path = "/api/cards/{card_id}",
    tag = "cards",
    operation_id = "get_card",
    params(("card_id" = String, Path, description = "Card id (UUID)")),
    responses(
        (status = 200, description = "Card found", body = Card),
        (status = 404, description = "Card not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_card(
    State(state): State<AppState>,
    Path(card_id): Path<String>,
) -> Result<Json<Card>, AppError> {
    Ok(Json(fetch_card(&state.pool, &card_id).await?))
}

/// Updates a card's title, description and/or priority.
#[utoipa::path(
    patch,
    path = "/api/cards/{card_id}",
    tag = "cards",
    operation_id = "update_card",
    params(("card_id" = String, Path, description = "Card id (UUID)")),
    request_body = UpdateCard,
    responses(
        (status = 200, description = "Card updated", body = Card),
        (status = 400, description = "Invalid payload", body = ErrorResponse),
        (status = 404, description = "Card not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn update_card(
    State(state): State<AppState>,
    Path(card_id): Path<String>,
    ApiJson(payload): ApiJson<UpdateCard>,
) -> Result<Json<Card>, AppError> {
    let current = fetch_card(&state.pool, &card_id).await?;

    if payload.title.is_none() && payload.description.is_none() && payload.priority.is_none() {
        return Ok(Json(current));
    }

    let title = match payload.title {
        Some(raw) => clean_required(&raw, "title", MAX_TITLE_LEN)?,
        None => current.title.clone(),
    };
    let description = match payload.description {
        Some(raw) => clean_optional_text(&raw, "description", MAX_DESCRIPTION_LEN)?,
        None => current.description.clone(),
    };
    let priority = payload.priority.unwrap_or(current.priority);

    let now = now_utc();
    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;

    sqlx::query(
        "UPDATE cards SET title = ?, description = ?, priority = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&title)
    .bind(&description)
    .bind(priority)
    .bind(&now)
    .bind(&card_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query("UPDATE boards SET updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(&current.board_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(Json(Card {
        title,
        description,
        priority,
        updated_at: now,
        ..current
    }))
}

/// Moves a card to `target_column_id` at the given fractional `position`.
/// Supports moving across columns of the same board and reordering inside a
/// column (send the card's own column as `target_column_id`).
#[utoipa::path(
    post,
    path = "/api/cards/{card_id}/move",
    tag = "cards",
    operation_id = "move_card",
    params(("card_id" = String, Path, description = "Card id (UUID)")),
    request_body = MoveCard,
    responses(
        (status = 200, description = "Card moved", body = Card),
        (status = 400, description = "Invalid payload, non-finite position or column from another board", body = ErrorResponse),
        (status = 404, description = "Card or target column not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn move_card(
    State(state): State<AppState>,
    Path(card_id): Path<String>,
    ApiJson(payload): ApiJson<MoveCard>,
) -> Result<Json<Card>, AppError> {
    if !payload.position.is_finite() {
        return Err(AppError::BadRequest(
            "position must be a finite number".to_string(),
        ));
    }

    let now = now_utc();
    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;

    let card = sqlx::query_as::<_, Card>(
        "SELECT id, board_id, column_id, code, title, description, priority, position, \
                created_at, updated_at \
         FROM cards WHERE id = ?",
    )
    .bind(&card_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Card not found".to_string()))?;

    let target = sqlx::query_as::<_, crate::models::Column>(
        "SELECT id, board_id, name, position, wip_limit, created_at \
         FROM columns WHERE id = ?",
    )
    .bind(&payload.target_column_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Target column not found".to_string()))?;

    if target.board_id != card.board_id {
        return Err(AppError::BadRequest(
            "Card and target column must belong to the same board".to_string(),
        ));
    }

    let is_noop = card.column_id == target.id && card.position == payload.position;
    if is_noop {
        tx.commit().await?;
        return Ok(Json(card));
    }

    sqlx::query("UPDATE cards SET column_id = ?, position = ?, updated_at = ? WHERE id = ?")
        .bind(&target.id)
        .bind(payload.position)
        .bind(&now)
        .bind(&card_id)
        .execute(&mut *tx)
        .await?;

    sqlx::query("UPDATE boards SET updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(&card.board_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(Json(Card {
        column_id: target.id,
        position: payload.position,
        updated_at: now,
        ..card
    }))
}

/// Deletes a card permanently.
#[utoipa::path(
    delete,
    path = "/api/cards/{card_id}",
    tag = "cards",
    operation_id = "delete_card",
    params(("card_id" = String, Path, description = "Card id (UUID)")),
    responses(
        (status = 204, description = "Card deleted"),
        (status = 404, description = "Card not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn delete_card(
    State(state): State<AppState>,
    Path(card_id): Path<String>,
) -> Result<StatusCode, AppError> {
    let card = fetch_card(&state.pool, &card_id).await?;
    let now = now_utc();

    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;

    sqlx::query("DELETE FROM cards WHERE id = ?")
        .bind(&card_id)
        .execute(&mut *tx)
        .await?;

    sqlx::query("UPDATE boards SET updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(&card.board_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}
