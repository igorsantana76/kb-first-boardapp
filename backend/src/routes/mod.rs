//! HTTP layer: shared state, OpenAPI document and router assembly.

pub mod boards;
pub mod cards;
pub mod columns;
pub mod health;

use std::time::Duration;

use axum::{http::HeaderValue, routing::get, Json, Router};
use sqlx::SqlitePool;
use tower_http::{
    cors::{AllowOrigin, Any, CorsLayer},
    trace::TraceLayer,
};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_scalar::{Scalar, Servable};

use crate::error::{ErrorBody, ErrorResponse};
use crate::models::{
    Board, BoardDetail, Card, Column, ColumnDetail, CreateBoard, CreateCard, CreateColumn,
    MoveCard, Priority, UpdateCard, UpdateColumn,
};

/// Shared application state handed to every handler.
#[derive(Debug, Clone)]
pub struct AppState {
    pub pool: SqlitePool,
}

/// OpenAPI 3.1 document served at `/openapi.json` and rendered by Scalar at
/// `/scalar`.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "KeyBoard API",
        version = env!("CARGO_PKG_VERSION"),
        description = "HTTP API for KeyBoard — a keyboard-first Kanban/Scrum board with full parity for mouse and touch. Vertical Slice 001 covers boards, columns, cards, fractional ordering and card movement. Every error response uses the `ErrorResponse` envelope; all timestamps are RFC 3339 strings in UTC."
    ),
    tags(
        (name = "health", description = "Service liveness"),
        (name = "boards", description = "Boards and the aggregated board payload"),
        (name = "columns", description = "Columns inside a board (rename, reorder, WIP limit)"),
        (name = "cards", description = "Cards, sequential codes, editing and movement")
    ),
    components(schemas(
        health::HealthResponse,
        Board,
        BoardDetail,
        CreateBoard,
        Column,
        ColumnDetail,
        CreateColumn,
        UpdateColumn,
        Card,
        Priority,
        CreateCard,
        UpdateCard,
        MoveCard,
        ErrorResponse,
        ErrorBody
    ))
)]
pub struct ApiDoc;

/// Current UTC timestamp formatted as RFC 3339 with milliseconds (`Z`).
pub(crate) fn now_utc() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/// Builds the complete application router:
///
/// - API routes collected through `utoipa-axum` (and their OpenAPI paths)
/// - `GET /openapi.json` — the generated OpenAPI 3.1 document
/// - `GET /scalar` — the interactive Scalar reference UI
/// - permissive-for-local-dev CORS, tracing and state
pub fn build_router(state: AppState, cors_origins: &[String]) -> Router {
    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(health::router())
        .merge(boards::router())
        .merge(columns::router())
        .merge(cards::router())
        .split_for_parts();

    let openapi_json = api.clone();
    let router = router
        .route(
            "/openapi.json",
            get(move || {
                let document = openapi_json.clone();
                async move { Json(document) }
            }),
        )
        .with_state(state)
        .merge(Scalar::with_url("/scalar", api));

    router
        .layer(cors_layer(cors_origins))
        .layer(TraceLayer::new_for_http())
}

/// CORS for local development: the configured origins (Vite dev server by
/// default) may call any route with any method/header. With an empty list
/// every origin is allowed.
fn cors_layer(origins: &[String]) -> CorsLayer {
    let allowed: Vec<HeaderValue> = origins
        .iter()
        .filter_map(|origin| origin.parse::<HeaderValue>().ok())
        .collect();

    let layer = CorsLayer::new()
        .allow_methods(Any)
        .allow_headers(Any)
        .max_age(Duration::from_secs(600));

    if allowed.is_empty() {
        layer.allow_origin(Any)
    } else {
        layer.allow_origin(AllowOrigin::list(allowed))
    }
}
