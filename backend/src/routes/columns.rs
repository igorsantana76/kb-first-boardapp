//! Column routes: create, rename/reorder/update WIP limit and delete.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sqlx::SqlitePool;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use super::{now_utc, AppState};
use crate::domain::positioning::append_position;
use crate::error::{ApiJson, AppError, ErrorResponse};
use crate::models::column::clean_column_name;
use crate::models::{validate_wip_limit, Column, CreateColumn, UpdateColumn};

/// Registers the column routes with OpenAPI.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_column))
        .routes(routes!(update_column, delete_column))
}

/// Loads a column by id or returns `404`.
pub(crate) async fn fetch_column(pool: &SqlitePool, column_id: &str) -> Result<Column, AppError> {
    sqlx::query_as::<_, Column>(
        "SELECT id, board_id, name, position, wip_limit, created_at \
         FROM columns WHERE id = ?",
    )
    .bind(column_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Column not found".to_string()))
}

/// Appends a new column at the end of the board (`last position + 1000`, or
/// `1000` when the board has no columns).
#[utoipa::path(
    post,
    path = "/api/boards/{board_id}/columns",
    tag = "columns",
    operation_id = "create_column",
    params(("board_id" = String, Path, description = "Board id (UUID)")),
    request_body = CreateColumn,
    responses(
        (status = 201, description = "Column created", body = Column),
        (status = 400, description = "Invalid payload", body = ErrorResponse),
        (status = 404, description = "Board not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn create_column(
    State(state): State<AppState>,
    Path(board_id): Path<String>,
    ApiJson(payload): ApiJson<CreateColumn>,
) -> Result<(StatusCode, Json<Column>), AppError> {
    let name = clean_column_name(&payload.name)?;
    let wip_limit = validate_wip_limit(payload.wip_limit)?;
    let now = now_utc();

    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;

    let board_exists: Option<String> = sqlx::query_scalar("SELECT id FROM boards WHERE id = ?")
        .bind(&board_id)
        .fetch_optional(&mut *tx)
        .await?;
    if board_exists.is_none() {
        return Err(AppError::NotFound("Board not found".to_string()));
    }

    let last_position: Option<f64> =
        sqlx::query_scalar("SELECT MAX(position) FROM columns WHERE board_id = ?")
            .bind(&board_id)
            .fetch_one(&mut *tx)
            .await?;
    let position = append_position(last_position)?;

    let column = Column {
        id: Uuid::new_v4().to_string(),
        board_id: board_id.clone(),
        name,
        position,
        wip_limit,
        created_at: now.clone(),
    };

    sqlx::query(
        "INSERT INTO columns (id, board_id, name, position, wip_limit, created_at) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&column.id)
    .bind(&column.board_id)
    .bind(&column.name)
    .bind(column.position)
    .bind(column.wip_limit)
    .bind(&column.created_at)
    .execute(&mut *tx)
    .await?;

    sqlx::query("UPDATE boards SET updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(&board_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok((StatusCode::CREATED, Json(column)))
}

/// Updates a column. Only the fields present in the body are changed; send
/// `"wip_limit": null` to remove the WIP limit.
#[utoipa::path(
    patch,
    path = "/api/columns/{column_id}",
    tag = "columns",
    operation_id = "update_column",
    params(("column_id" = String, Path, description = "Column id (UUID)")),
    request_body = UpdateColumn,
    responses(
        (status = 200, description = "Column updated", body = Column),
        (status = 400, description = "Invalid payload", body = ErrorResponse),
        (status = 404, description = "Column not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn update_column(
    State(state): State<AppState>,
    Path(column_id): Path<String>,
    ApiJson(payload): ApiJson<UpdateColumn>,
) -> Result<Json<Column>, AppError> {
    let current = fetch_column(&state.pool, &column_id).await?;

    if payload.name.is_none() && payload.position.is_none() && payload.wip_limit.is_none() {
        return Ok(Json(current));
    }

    let name = match payload.name {
        Some(raw) => clean_column_name(&raw)?,
        None => current.name.clone(),
    };

    let position = match payload.position {
        Some(value) if !value.is_finite() => {
            return Err(AppError::BadRequest(
                "position must be a finite number".to_string(),
            ));
        }
        Some(value) => value,
        None => current.position,
    };

    let wip_limit = match payload.wip_limit {
        Some(inner) => validate_wip_limit(inner)?,
        None => current.wip_limit,
    };

    let now = now_utc();
    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;

    sqlx::query("UPDATE columns SET name = ?, position = ?, wip_limit = ? WHERE id = ?")
        .bind(&name)
        .bind(position)
        .bind(wip_limit)
        .bind(&column_id)
        .execute(&mut *tx)
        .await?;

    sqlx::query("UPDATE boards SET updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(&current.board_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(Json(Column {
        name,
        position,
        wip_limit,
        ..current
    }))
}

/// Deletes a column. Its cards are removed by the `ON DELETE CASCADE`
/// foreign key.
#[utoipa::path(
    delete,
    path = "/api/columns/{column_id}",
    tag = "columns",
    operation_id = "delete_column",
    params(("column_id" = String, Path, description = "Column id (UUID)")),
    responses(
        (status = 204, description = "Column deleted"),
        (status = 404, description = "Column not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn delete_column(
    State(state): State<AppState>,
    Path(column_id): Path<String>,
) -> Result<StatusCode, AppError> {
    let column = fetch_column(&state.pool, &column_id).await?;
    let now = now_utc();

    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;

    sqlx::query("DELETE FROM columns WHERE id = ?")
        .bind(&column_id)
        .execute(&mut *tx)
        .await?;

    sqlx::query("UPDATE boards SET updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(&column.board_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}
