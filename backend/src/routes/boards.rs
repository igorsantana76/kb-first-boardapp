//! Board routes: list, create and fetch the aggregated board payload.

use std::collections::HashMap;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::{now_utc, AppState};
use crate::domain::positioning::append_position;
use crate::error::{ApiJson, AppError, ErrorResponse};
use crate::models::board::{clean_board_name, resolve_key_prefix, DEFAULT_COLUMN_NAMES};
use crate::models::{Board, BoardDetail, Card, Column, ColumnDetail, CreateBoard};

/// Registers the board routes with OpenAPI.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_boards, create_board))
        .routes(routes!(get_board))
}

/// Lists every board, oldest first.
#[utoipa::path(
    get,
    path = "/api/boards",
    tag = "boards",
    operation_id = "list_boards",
    responses(
        (status = 200, description = "All boards ordered by creation time", body = Vec<Board>),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_boards(State(state): State<AppState>) -> Result<Json<Vec<Board>>, AppError> {
    let boards = sqlx::query_as::<_, Board>(
        "SELECT id, name, key_prefix, created_at, updated_at \
         FROM boards ORDER BY created_at ASC, name ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(boards))
}

/// Creates a board. When `with_default_columns` is not `false`, the columns
/// `Backlog`, `To Do`, `In Progress` and `Done` are created at positions
/// 1000, 2000, 3000 and 4000.
#[utoipa::path(
    post,
    path = "/api/boards",
    tag = "boards",
    operation_id = "create_board",
    request_body = CreateBoard,
    responses(
        (status = 201, description = "Board created", body = Board),
        (status = 400, description = "Invalid payload", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn create_board(
    State(state): State<AppState>,
    ApiJson(payload): ApiJson<CreateBoard>,
) -> Result<(StatusCode, Json<Board>), AppError> {
    let name = clean_board_name(&payload.name)?;
    let key_prefix = resolve_key_prefix(payload.key_prefix.as_deref(), &name)?;
    let with_default_columns = payload.with_default_columns.unwrap_or(true);

    let now = now_utc();
    let board = Board {
        id: Uuid::new_v4().to_string(),
        name,
        key_prefix,
        created_at: now.clone(),
        updated_at: now.clone(),
    };

    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;

    sqlx::query(
        "INSERT INTO boards (id, name, key_prefix, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&board.id)
    .bind(&board.name)
    .bind(&board.key_prefix)
    .bind(&board.created_at)
    .bind(&board.updated_at)
    .execute(&mut *tx)
    .await?;

    if with_default_columns {
        let mut last_position: Option<f64> = None;

        for column_name in DEFAULT_COLUMN_NAMES {
            let position = append_position(last_position)?;
            sqlx::query(
                "INSERT INTO columns (id, board_id, name, position, wip_limit, created_at) \
                 VALUES (?, ?, ?, ?, NULL, ?)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(&board.id)
            .bind(column_name)
            .bind(position)
            .bind(&now)
            .execute(&mut *tx)
            .await?;
            last_position = Some(position);
        }
    }

    tx.commit().await?;

    Ok((StatusCode::CREATED, Json(board)))
}

/// Returns the full board payload: the board, its columns ordered by
/// `position` and each column's cards ordered by `position`.
#[utoipa::path(
    get,
    path = "/api/boards/{board_id}",
    tag = "boards",
    operation_id = "get_board",
    params(("board_id" = String, Path, description = "Board id (UUID)")),
    responses(
        (status = 200, description = "Board with ordered columns and cards", body = BoardDetail),
        (status = 404, description = "Board not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_board(
    State(state): State<AppState>,
    Path(board_id): Path<String>,
) -> Result<Json<BoardDetail>, AppError> {
    let board = sqlx::query_as::<_, Board>(
        "SELECT id, name, key_prefix, created_at, updated_at FROM boards WHERE id = ?",
    )
    .bind(&board_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Board not found".to_string()))?;

    let columns = sqlx::query_as::<_, Column>(
        "SELECT id, board_id, name, position, wip_limit, created_at \
         FROM columns WHERE board_id = ? ORDER BY position ASC, id ASC",
    )
    .bind(&board_id)
    .fetch_all(&state.pool)
    .await?;

    let cards = sqlx::query_as::<_, Card>(
        "SELECT id, board_id, column_id, code, title, description, priority, position, \
                created_at, updated_at \
         FROM cards WHERE board_id = ? ORDER BY position ASC, id ASC",
    )
    .bind(&board_id)
    .fetch_all(&state.pool)
    .await?;

    let mut cards_by_column: HashMap<String, Vec<Card>> = HashMap::new();
    for card in cards {
        cards_by_column
            .entry(card.column_id.clone())
            .or_default()
            .push(card);
    }

    let columns = columns
        .into_iter()
        .map(|column| {
            let cards = cards_by_column.remove(&column.id).unwrap_or_default();
            ColumnDetail::new(column, cards)
        })
        .collect();

    Ok(Json(BoardDetail::new(board, columns)))
}
