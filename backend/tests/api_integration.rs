//! Integration tests: the real Axum router (including `/openapi.json` and
//! `/scalar`) against a real temporary SQLite database with migrations
//! applied and WAL/foreign keys enabled.

use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
    Router,
};
use http_body_util::BodyExt;
use kb_backend::{build_router, db, seed, AppState};
use serde_json::{json, Value};
use sqlx::SqlitePool;
use tempfile::TempDir;
use tower::ServiceExt;

struct TestApp {
    app: Router,
    pool: SqlitePool,
    /// Keeps the temporary database directory alive for the test's lifetime.
    _dir: TempDir,
}

impl TestApp {
    async fn new(seed_demo: bool) -> Self {
        let dir = tempfile::tempdir().expect("create temp dir");
        let db_path = dir.path().join("test.db");
        let url = format!("sqlite://{}", db_path.display());

        let pool = db::init(&url).await.expect("initialise database");
        if seed_demo {
            seed::seed_demo(&pool).await.expect("seed demo data");
        }

        let app = build_router(
            AppState { pool: pool.clone() },
            &["http://localhost:5173".to_string()],
        );

        Self {
            app,
            pool,
            _dir: dir,
        }
    }

    async fn call_raw(
        &self,
        method: Method,
        uri: &str,
        body: Option<&str>,
        content_type: Option<&str>,
    ) -> (StatusCode, String, Option<String>) {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(content_type) = content_type {
            builder = builder.header(header::CONTENT_TYPE, content_type);
        }
        let request = builder
            .body(match body {
                Some(payload) => Body::from(payload.to_string()),
                None => Body::empty(),
            })
            .expect("build request");

        let response = self
            .app
            .clone()
            .oneshot(request)
            .await
            .expect("execute request");
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("collect response body")
            .to_bytes();

        (
            status,
            String::from_utf8_lossy(&bytes).into_owned(),
            content_type,
        )
    }

    async fn call(&self, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let payload = body.map(|value| value.to_string());
        let content_type = payload.as_ref().map(|_| "application/json");

        let (status, text, _) = self
            .call_raw(method, uri, payload.as_deref(), content_type)
            .await;

        let json = if text.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text).unwrap_or_else(|_| panic!("response is not JSON: {text}"))
        };

        (status, json)
    }

    async fn get(&self, uri: &str) -> (StatusCode, Value) {
        self.call(Method::GET, uri, None).await
    }

    async fn post(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        self.call(Method::POST, uri, Some(body)).await
    }

    async fn patch(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        self.call(Method::PATCH, uri, Some(body)).await
    }

    async fn delete(&self, uri: &str) -> (StatusCode, Value) {
        self.call(Method::DELETE, uri, None).await
    }
}

fn as_array(value: &Value) -> &Vec<Value> {
    value.as_array().expect("expected JSON array")
}

fn as_str(value: &Value) -> &str {
    value.as_str().expect("expected JSON string")
}

fn as_f64(value: &Value) -> f64 {
    value.as_f64().expect("expected JSON number")
}

fn column_names(board: &Value) -> Vec<String> {
    as_array(&board["columns"])
        .iter()
        .map(|column| as_str(&column["name"]).to_string())
        .collect()
}

fn card_titles(board: &Value, column_name: &str) -> Vec<String> {
    let column = as_array(&board["columns"])
        .iter()
        .find(|column| column["name"] == column_name)
        .unwrap_or_else(|| panic!("column {column_name} not found"));
    as_array(&column["cards"])
        .iter()
        .map(|card| as_str(&card["title"]).to_string())
        .collect()
}

fn codes(board: &Value, column_name: &str) -> Vec<String> {
    let column = as_array(&board["columns"])
        .iter()
        .find(|column| column["name"] == column_name)
        .unwrap_or_else(|| panic!("column {column_name} not found"));
    as_array(&column["cards"])
        .iter()
        .map(|card| as_str(&card["code"]).to_string())
        .collect()
}

async fn create_board(app: &TestApp, body: Value) -> Value {
    let (status, board) = app.post("/api/boards", body).await;
    assert_eq!(status, StatusCode::CREATED, "create board: {board}");
    board
}

async fn create_column(app: &TestApp, board_id: &str, body: Value) -> Value {
    let (status, column) = app
        .post(&format!("/api/boards/{board_id}/columns"), body)
        .await;
    assert_eq!(status, StatusCode::CREATED, "create column: {column}");
    column
}

async fn create_card(app: &TestApp, column_id: &str, body: Value) -> Value {
    let (status, card) = app
        .post(&format!("/api/columns/{column_id}/cards"), body)
        .await;
    assert_eq!(status, StatusCode::CREATED, "create card: {card}");
    card
}

async fn get_board(app: &TestApp, board_id: &str) -> Value {
    let (status, board) = app.get(&format!("/api/boards/{board_id}")).await;
    assert_eq!(status, StatusCode::OK, "get board: {board}");
    board
}

fn assert_error(
    status: StatusCode,
    body: &Value,
    expected_status: StatusCode,
    expected_code: &str,
) {
    assert_eq!(
        status, expected_status,
        "unexpected status with body {body}"
    );
    assert_eq!(
        body["error"]["code"], expected_code,
        "unexpected error code: {body}"
    );
    assert!(
        body["error"]["message"]
            .as_str()
            .is_some_and(|message| !message.is_empty()),
        "error message must be a non-empty string: {body}"
    );
}

// ---------------------------------------------------------------------------
// Health, OpenAPI and Scalar
// ---------------------------------------------------------------------------

#[tokio::test]
async fn health_openapi_and_scalar_are_served() {
    let app = TestApp::new(false).await;

    let (status, body) = app.get("/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "status": "ok" }));

    let (status, text, content_type) = app.call_raw(Method::GET, "/openapi.json", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(content_type
        .unwrap_or_default()
        .starts_with("application/json"));

    let spec: Value = serde_json::from_str(&text).expect("openapi.json must be valid JSON");
    assert_eq!(spec["openapi"], "3.1.0");
    assert_eq!(spec["info"]["title"], "KeyBoard API");
    assert!(spec["info"]["version"].is_string());

    let paths = spec["paths"].as_object().expect("paths object");
    for path in [
        "/health",
        "/api/boards",
        "/api/boards/{board_id}",
        "/api/boards/{board_id}/columns",
        "/api/columns/{column_id}",
        "/api/columns/{column_id}/cards",
        "/api/cards/{card_id}",
        "/api/cards/{card_id}/move",
    ] {
        assert!(paths.contains_key(path), "missing OpenAPI path {path}");
    }

    assert!(paths["/api/boards"]["get"].is_object());
    assert!(paths["/api/boards"]["post"].is_object());
    assert!(paths["/api/boards/{board_id}"]["get"].is_object());
    assert!(paths["/api/boards/{board_id}/columns"]["post"].is_object());
    assert!(paths["/api/columns/{column_id}"]["patch"].is_object());
    assert!(paths["/api/columns/{column_id}"]["delete"].is_object());
    assert!(paths["/api/columns/{column_id}/cards"]["post"].is_object());
    assert!(paths["/api/cards/{card_id}"]["get"].is_object());
    assert!(paths["/api/cards/{card_id}"]["patch"].is_object());
    assert!(paths["/api/cards/{card_id}"]["delete"].is_object());
    assert!(paths["/api/cards/{card_id}/move"]["post"].is_object());

    // Error responses are documented on routes that can return them.
    assert!(paths["/api/cards/{card_id}"]["get"]["responses"]["404"].is_object());

    let schemas = spec["components"]["schemas"]
        .as_object()
        .expect("components.schemas");
    for schema in [
        "Board",
        "BoardDetail",
        "Column",
        "ColumnDetail",
        "Card",
        "CreateBoard",
        "CreateColumn",
        "UpdateColumn",
        "CreateCard",
        "UpdateCard",
        "MoveCard",
        "ErrorResponse",
        "ErrorBody",
        "Priority",
        "HealthResponse",
    ] {
        assert!(schemas.contains_key(schema), "missing schema {schema}");
    }

    let priority_values: Vec<&str> = schemas["Priority"]["enum"]
        .as_array()
        .expect("Priority enum")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(priority_values, vec!["low", "medium", "high", "urgent"]);

    let (status, html, content_type) = app.call_raw(Method::GET, "/scalar", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(content_type.unwrap_or_default().starts_with("text/html"));
    assert!(
        html.to_lowercase().contains("scalar"),
        "Scalar HTML should reference scalar: {html}"
    );
}

#[tokio::test]
async fn sqlite_uses_wal_foreign_keys_and_busy_timeout() {
    let app = TestApp::new(false).await;

    let journal_mode: String = sqlx::query_scalar("PRAGMA journal_mode")
        .fetch_one(&app.pool)
        .await
        .expect("read journal_mode");
    assert_eq!(journal_mode.to_lowercase(), "wal");

    let foreign_keys: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
        .fetch_one(&app.pool)
        .await
        .expect("read foreign_keys");
    assert_eq!(foreign_keys, 1);

    let busy_timeout: i64 = sqlx::query_scalar("PRAGMA busy_timeout")
        .fetch_one(&app.pool)
        .await
        .expect("read busy_timeout");
    assert_eq!(busy_timeout, 5000);
}

// ---------------------------------------------------------------------------
// Boards
// ---------------------------------------------------------------------------

#[tokio::test]
async fn creates_board_with_default_columns_and_retrieves_it() {
    let app = TestApp::new(false).await;

    let (status, list) = app.get("/api/boards").await;
    assert_eq!(status, StatusCode::OK);
    assert!(as_array(&list).is_empty());

    let board = create_board(
        &app,
        json!({ "name": "  Projeto Teste  ", "key_prefix": "pt" }),
    )
    .await;
    let board_id = as_str(&board["id"]).to_string();
    assert_eq!(board["name"], "Projeto Teste");
    assert_eq!(board["key_prefix"], "PT");
    assert!(board["created_at"].is_string());
    assert!(board["updated_at"].is_string());

    let detail = get_board(&app, &board_id).await;
    assert_eq!(detail["id"], board_id.as_str());
    assert_eq!(detail["name"], "Projeto Teste");
    assert_eq!(
        column_names(&detail),
        vec!["Backlog", "To Do", "In Progress", "Done"]
    );

    let columns = as_array(&detail["columns"]);
    let positions: Vec<f64> = columns
        .iter()
        .map(|column| as_f64(&column["position"]))
        .collect();
    assert_eq!(positions, vec![1000.0, 2000.0, 3000.0, 4000.0]);
    for column in columns {
        assert!(as_array(&column["cards"]).is_empty());
        assert!(column["wip_limit"].is_null());
        assert_eq!(column["board_id"], board_id.as_str());
    }

    let (status, list) = app.get("/api/boards").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(as_array(&list).len(), 1);
    assert_eq!(list[0]["id"], board_id.as_str());

    // Optional columns can be skipped.
    let empty_board = create_board(
        &app,
        json!({ "name": "Sem Colunas", "key_prefix": "SC", "with_default_columns": false }),
    )
    .await;
    let empty_detail = get_board(&app, as_str(&empty_board["id"])).await;
    assert!(as_array(&empty_detail["columns"]).is_empty());

    // Key prefix is derived from the name when omitted.
    let derived = create_board(&app, json!({ "name": "KeyBoard MVP" })).await;
    assert_eq!(derived["key_prefix"], "KEY");
}

#[tokio::test]
async fn board_validation_and_missing_board_errors() {
    let app = TestApp::new(false).await;

    let (status, body) = app.post("/api/boards", json!({ "name": "   " })).await;
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");

    let (status, body) = app
        .post("/api/boards", json!({ "name": "X", "key_prefix": "A" }))
        .await;
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");

    let (status, body) = app
        .post(
            "/api/boards",
            json!({ "name": "X", "key_prefix": "TOO-LONG" }),
        )
        .await;
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");

    let (status, body) = app.get("/api/boards/does-not-exist").await;
    assert_error(status, &body, StatusCode::NOT_FOUND, "not_found");
    assert_eq!(body["error"]["message"], "Board not found");

    let (status, body) = app.post("/api/boards", json!({ "key_prefix": "KB" })).await;
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");
}

// ---------------------------------------------------------------------------
// Columns
// ---------------------------------------------------------------------------

#[tokio::test]
async fn columns_can_be_created_renamed_reordered_limited_and_deleted() {
    let app = TestApp::new(false).await;
    let board = create_board(
        &app,
        json!({ "name": "Colunas", "key_prefix": "CL", "with_default_columns": false }),
    )
    .await;
    let board_id = as_str(&board["id"]).to_string();

    let backlog = create_column(&app, &board_id, json!({ "name": "  Backlog  " })).await;
    let backlog_id = as_str(&backlog["id"]).to_string();
    assert_eq!(backlog["name"], "Backlog");
    assert_eq!(as_f64(&backlog["position"]), 1000.0);
    assert!(backlog["wip_limit"].is_null());

    let doing = create_column(
        &app,
        &board_id,
        json!({ "name": "Fazendo", "wip_limit": 3 }),
    )
    .await;
    let doing_id = as_str(&doing["id"]).to_string();
    assert_eq!(as_f64(&doing["position"]), 2000.0);
    assert_eq!(doing["wip_limit"], 3);

    let detail = get_board(&app, &board_id).await;
    assert_eq!(column_names(&detail), vec!["Backlog", "Fazendo"]);

    // Rename + change WIP limit.
    let (status, updated) = app
        .patch(
            &format!("/api/columns/{backlog_id}"),
            json!({ "name": "A Fazer", "wip_limit": 5 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["name"], "A Fazer");
    assert_eq!(updated["wip_limit"], 5);
    assert_eq!(as_f64(&updated["position"]), 1000.0);

    // Explicit null clears the WIP limit; omitted fields stay untouched.
    let (status, updated) = app
        .patch(
            &format!("/api/columns/{backlog_id}"),
            json!({ "wip_limit": null }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(updated["wip_limit"].is_null());
    assert_eq!(updated["name"], "A Fazer");

    // Reordering = patching the fractional position.
    let (status, updated) = app
        .patch(
            &format!("/api/columns/{backlog_id}"),
            json!({ "position": 500.0 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(as_f64(&updated["position"]), 500.0);

    let (status, updated) = app
        .patch(
            &format!("/api/columns/{doing_id}"),
            json!({ "position": 250.0 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(as_f64(&updated["position"]), 250.0);

    let detail = get_board(&app, &board_id).await;
    assert_eq!(column_names(&detail), vec!["Fazendo", "A Fazer"]);

    // Empty PATCH is a no-op.
    let (status, unchanged) = app
        .patch(&format!("/api/columns/{backlog_id}"), json!({}))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(unchanged["name"], "A Fazer");
    assert_eq!(as_f64(&unchanged["position"]), 500.0);

    // Validation.
    for invalid in [
        json!({ "name": "   " }),
        json!({ "wip_limit": 0 }),
        json!({ "wip_limit": -2 }),
        json!({ "wip_limit": 1000 }),
        json!({ "position": "abc" }),
    ] {
        let (status, body) = app
            .patch(&format!("/api/columns/{backlog_id}"), invalid)
            .await;
        assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");
    }

    let (status, body) = app
        .post(
            &format!("/api/boards/{board_id}/columns"),
            json!({ "name": "Z", "wip_limit": 0 }),
        )
        .await;
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");

    let (status, body) = app
        .post("/api/boards/missing-board/columns", json!({ "name": "Z" }))
        .await;
    assert_error(status, &body, StatusCode::NOT_FOUND, "not_found");

    let (status, body) = app
        .patch("/api/columns/missing-column", json!({ "name": "Z" }))
        .await;
    assert_error(status, &body, StatusCode::NOT_FOUND, "not_found");

    // Deleting a column cascades to its cards.
    let card = create_card(&app, &backlog_id, json!({ "title": "Card órfão" })).await;
    let card_id = as_str(&card["id"]).to_string();

    let (status, body) = app.delete(&format!("/api/columns/{backlog_id}")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_null());

    let (status, body) = app.get(&format!("/api/cards/{card_id}")).await;
    assert_error(status, &body, StatusCode::NOT_FOUND, "not_found");

    let detail = get_board(&app, &board_id).await;
    assert_eq!(column_names(&detail), vec!["Fazendo"]);

    let (status, body) = app.delete(&format!("/api/columns/{backlog_id}")).await;
    assert_error(status, &body, StatusCode::NOT_FOUND, "not_found");
}

// ---------------------------------------------------------------------------
// Cards
// ---------------------------------------------------------------------------

#[tokio::test]
async fn cards_get_sequential_codes_and_can_be_updated() {
    let app = TestApp::new(false).await;
    let board = create_board(
        &app,
        json!({ "name": "Cards", "key_prefix": "KB", "with_default_columns": false }),
    )
    .await;
    let board_id = as_str(&board["id"]).to_string();
    let column = create_column(&app, &board_id, json!({ "name": "Backlog" })).await;
    let column_id = as_str(&column["id"]).to_string();

    let first = create_card(&app, &column_id, json!({ "title": "Primeiro card" })).await;
    let second = create_card(&app, &column_id, json!({ "title": "Segundo card" })).await;
    let third = create_card(
        &app,
        &column_id,
        json!({
            "title": "  Terceiro card  ",
            "description": "  detalhes  ",
            "priority": "urgent"
        }),
    )
    .await;

    assert_eq!(first["code"], "KB-1");
    assert_eq!(second["code"], "KB-2");
    assert_eq!(third["code"], "KB-3");
    assert_eq!(first["board_id"], board_id.as_str());
    assert_eq!(first["column_id"], column_id.as_str());
    assert_eq!(first["priority"], "medium");
    assert_eq!(first["description"], "");
    assert_eq!(as_f64(&first["position"]), 1000.0);
    assert_eq!(as_f64(&second["position"]), 2000.0);
    assert_eq!(as_f64(&third["position"]), 3000.0);
    assert_eq!(third["title"], "Terceiro card");
    assert_eq!(third["description"], "detalhes");
    assert_eq!(third["priority"], "urgent");

    // Deleting a card never recycles its code.
    let second_id = as_str(&second["id"]).to_string();
    let (status, _) = app.delete(&format!("/api/cards/{second_id}")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let fourth = create_card(&app, &column_id, json!({ "title": "Quarto card" })).await;
    assert_eq!(fourth["code"], "KB-4");

    // Fetch a single card.
    let first_id = as_str(&first["id"]).to_string();
    let (status, fetched) = app.get(&format!("/api/cards/{first_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched["title"], "Primeiro card");

    // Partial updates keep the other fields.
    let (status, updated) = app
        .patch(
            &format!("/api/cards/{first_id}"),
            json!({ "title": "Primeiro atualizado", "priority": "high" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["title"], "Primeiro atualizado");
    assert_eq!(updated["priority"], "high");
    assert_eq!(updated["description"], "");
    assert_eq!(updated["code"], "KB-1");

    let (status, updated) = app
        .patch(
            &format!("/api/cards/{first_id}"),
            json!({ "description": "Nova descrição" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["description"], "Nova descrição");
    assert_eq!(updated["priority"], "high");
    assert_eq!(updated["title"], "Primeiro atualizado");

    // Invalid priority strings are rejected with 400 (not 422).
    let (status, body) = app
        .post(
            &format!("/api/columns/{column_id}/cards"),
            json!({ "title": "X", "priority": "critical" }),
        )
        .await;
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");

    let (status, body) = app
        .patch(
            &format!("/api/cards/{first_id}"),
            json!({ "priority": "critical" }),
        )
        .await;
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");

    // Other validation errors.
    let (status, body) = app
        .post(
            &format!("/api/columns/{column_id}/cards"),
            json!({ "title": "   " }),
        )
        .await;
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");

    let (status, body) = app
        .patch(&format!("/api/cards/{first_id}"), json!({ "title": "" }))
        .await;
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");

    let (status, body) = app
        .post("/api/columns/missing-column/cards", json!({ "title": "X" }))
        .await;
    assert_error(status, &body, StatusCode::NOT_FOUND, "not_found");

    let (status, body) = app
        .patch("/api/cards/missing-card", json!({ "title": "X" }))
        .await;
    assert_error(status, &body, StatusCode::NOT_FOUND, "not_found");

    let (status, body) = app.get("/api/cards/missing-card").await;
    assert_error(status, &body, StatusCode::NOT_FOUND, "not_found");

    // The CHECK constraint also protects the table from invalid priorities.
    let raw_insert = sqlx::query(
        "INSERT INTO cards (id, board_id, column_id, code, title, description, priority, position, created_at, updated_at) \
         VALUES ('raw-id', ?, ?, 'KB-999', 'Inválido', '', 'critical', 99000.0, '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
    )
    .bind(&board_id)
    .bind(&column_id)
    .execute(&app.pool)
    .await;
    assert!(
        raw_insert.is_err(),
        "CHECK constraint must reject invalid priority"
    );

    // Deleting a card removes it from the board payload.
    let (status, _) = app.delete(&format!("/api/cards/{first_id}")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, body) = app.get(&format!("/api/cards/{first_id}")).await;
    assert_error(status, &body, StatusCode::NOT_FOUND, "not_found");

    let board_detail = get_board(&app, &board_id).await;
    assert_eq!(
        card_titles(&board_detail, "Backlog"),
        vec!["Terceiro card", "Quarto card"]
    );
    assert_eq!(codes(&board_detail, "Backlog"), vec!["KB-3", "KB-4"]);
}

#[tokio::test]
async fn cards_move_between_columns_and_reorder_within_a_column() {
    let app = TestApp::new(false).await;
    let board = create_board(
        &app,
        json!({ "name": "Movimento", "key_prefix": "MV", "with_default_columns": false }),
    )
    .await;
    let board_id = as_str(&board["id"]).to_string();

    let col_a = create_column(&app, &board_id, json!({ "name": "A" })).await;
    let col_b = create_column(&app, &board_id, json!({ "name": "B" })).await;
    let col_a_id = as_str(&col_a["id"]).to_string();
    let col_b_id = as_str(&col_b["id"]).to_string();

    let a1 = create_card(&app, &col_a_id, json!({ "title": "A1" })).await;
    let _a2 = create_card(&app, &col_a_id, json!({ "title": "A2" })).await;
    let a3 = create_card(&app, &col_a_id, json!({ "title": "A3" })).await;
    let _b1 = create_card(&app, &col_b_id, json!({ "title": "B1" })).await;

    let a1_id = as_str(&a1["id"]).to_string();
    let a3_id = as_str(&a3["id"]).to_string();

    assert_eq!(
        codes(&get_board(&app, &board_id).await, "A"),
        vec!["MV-1", "MV-2", "MV-3"]
    );
    assert_eq!(codes(&get_board(&app, &board_id).await, "B"), vec!["MV-4"]);

    // Move A3 between the start of B (position 500 < 1000 of B1).
    let (status, moved) = app
        .post(
            &format!("/api/cards/{a3_id}/move"),
            json!({ "target_column_id": col_b_id, "position": 500.0 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "move A3: {moved}");
    assert_eq!(moved["column_id"], col_b_id.as_str());
    assert_eq!(as_f64(&moved["position"]), 500.0);
    assert_eq!(moved["code"], "MV-3");

    let detail = get_board(&app, &board_id).await;
    assert_eq!(card_titles(&detail, "A"), vec!["A1", "A2"]);
    assert_eq!(card_titles(&detail, "B"), vec!["A3", "B1"]);

    // Reorder inside A: move A1 after A2.
    let (status, moved) = app
        .post(
            &format!("/api/cards/{a1_id}/move"),
            json!({ "target_column_id": col_a_id, "position": 2500.0 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "reorder A1: {moved}");
    assert_eq!(moved["column_id"], col_a_id.as_str());
    assert_eq!(as_f64(&moved["position"]), 2500.0);

    let detail = get_board(&app, &board_id).await;
    assert_eq!(card_titles(&detail, "A"), vec!["A2", "A1"]);
    assert_eq!(card_titles(&detail, "B"), vec!["A3", "B1"]);

    // Fractional midpoint append at the end of B.
    let (status, _) = app
        .post(
            &format!("/api/cards/{a1_id}/move"),
            json!({ "target_column_id": col_b_id, "position": 1250.0 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let detail = get_board(&app, &board_id).await;
    assert_eq!(card_titles(&detail, "A"), vec!["A2"]);
    assert_eq!(card_titles(&detail, "B"), vec!["A3", "B1", "A1"]);
    assert_eq!(codes(&detail, "B"), vec!["MV-3", "MV-4", "MV-1"]);

    // A no-op move (same column, same position) keeps the card intact.
    let a2_id = as_str(&as_array(&as_array(&detail["columns"])[0]["cards"])[0]["id"]).to_string();
    let (status, unchanged) = app
        .post(
            &format!("/api/cards/{a2_id}/move"),
            json!({ "target_column_id": col_a_id, "position": 2000.0 }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(unchanged["column_id"], col_a_id.as_str());

    // Missing card / column.
    let (status, body) = app
        .post(
            "/api/cards/missing-card/move",
            json!({ "target_column_id": col_b_id, "position": 10.0 }),
        )
        .await;
    assert_error(status, &body, StatusCode::NOT_FOUND, "not_found");

    let (status, body) = app
        .post(
            &format!("/api/cards/{a2_id}/move"),
            json!({ "target_column_id": "missing-column", "position": 10.0 }),
        )
        .await;
    assert_error(status, &body, StatusCode::NOT_FOUND, "not_found");

    // Invalid payloads for move.
    for invalid in [
        json!({ "target_column_id": col_b_id }),
        json!({ "target_column_id": col_b_id, "position": "abc" }),
        json!({ "target_column_id": col_b_id, "position": null }),
        json!({ "position": 10.0 }),
    ] {
        let (status, body) = app.post(&format!("/api/cards/{a2_id}/move"), invalid).await;
        assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");
    }

    // Moving to a column of another board is rejected with 400.
    let other_board = create_board(
        &app,
        json!({ "name": "Outro", "key_prefix": "OU", "with_default_columns": true }),
    )
    .await;
    let other_detail = get_board(&app, as_str(&other_board["id"])).await;
    let other_column_id = as_str(&as_array(&other_detail["columns"])[0]["id"]).to_string();

    let (status, body) = app
        .post(
            &format!("/api/cards/{a2_id}/move"),
            json!({ "target_column_id": other_column_id, "position": 10.0 }),
        )
        .await;
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");

    // The rejected move did not change the card.
    let (status, card) = app.get(&format!("/api/cards/{a2_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(card["column_id"], col_a_id.as_str());
}

// ---------------------------------------------------------------------------
// Demo seed
// ---------------------------------------------------------------------------

#[tokio::test]
async fn demo_seed_is_idempotent_and_creates_the_expected_board() {
    let app = TestApp::new(false).await;

    assert!(seed::seed_demo(&app.pool).await.expect("first seed"));
    assert!(
        !seed::seed_demo(&app.pool).await.expect("second seed"),
        "second seed must be a no-op"
    );

    let (status, boards) = app.get("/api/boards").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(as_array(&boards).len(), 1);
    assert_eq!(boards[0]["name"], "KeyBoard MVP");
    assert_eq!(boards[0]["key_prefix"], "KB");

    let board_id = as_str(&boards[0]["id"]).to_string();
    let detail = get_board(&app, &board_id).await;
    assert_eq!(
        column_names(&detail),
        vec!["Backlog", "To Do", "In Progress", "Done"]
    );

    let columns = as_array(&detail["columns"]);
    let positions: Vec<f64> = columns
        .iter()
        .map(|column| as_f64(&column["position"]))
        .collect();
    assert_eq!(positions, vec![1000.0, 2000.0, 3000.0, 4000.0]);

    let in_progress = &columns[2];
    assert_eq!(in_progress["wip_limit"], 3);
    assert!(columns[0]["wip_limit"].is_null());

    for column in columns {
        assert_eq!(
            as_array(&column["cards"]).len(),
            2,
            "each column has 2 seed cards"
        );
    }

    let mut all_codes: Vec<String> = columns
        .iter()
        .flat_map(|column| codes(&detail, as_str(&column["name"])))
        .collect();
    all_codes.sort();
    assert_eq!(
        all_codes,
        vec!["KB-1", "KB-2", "KB-3", "KB-4", "KB-5", "KB-6", "KB-7", "KB-8"]
    );

    assert_eq!(
        card_titles(&detail, "Backlog"),
        vec![
            "Definir atalhos de teclado da Fase 2",
            "Pesquisar exportação CSV"
        ]
    );
    assert_eq!(
        card_titles(&detail, "To Do"),
        vec![
            "Revisar documentação da API no Scalar",
            "Planejar Sprint 2: metas e backlog"
        ]
    );
    assert_eq!(
        card_titles(&detail, "In Progress"),
        vec![
            "Escrever testes E2E de arrastar e soltar",
            "Refinar contraste do tema claro"
        ]
    );
    assert_eq!(
        card_titles(&detail, "Done"),
        vec![
            "Configurar SQLite em modo WAL",
            "Publicar a primeira spec SDD"
        ]
    );

    let urgent = as_array(&columns[2]["cards"])
        .iter()
        .find(|card| card["code"] == "KB-6")
        .expect("KB-6 exists");
    assert_eq!(urgent["priority"], "urgent");

    // The next card continues the sequence after the seeded codes.
    let backlog_id = as_str(&columns[0]["id"]).to_string();
    let next = create_card(&app, &backlog_id, json!({ "title": "Próximo card" })).await;
    assert_eq!(next["code"], "KB-9");
    assert_eq!(as_f64(&next["position"]), 3000.0);
}

// ---------------------------------------------------------------------------
// Error envelope
// ---------------------------------------------------------------------------

#[tokio::test]
async fn malformed_json_returns_the_standard_error_envelope() {
    let app = TestApp::new(false).await;

    let (status, text, content_type) = app
        .call_raw(
            Method::POST,
            "/api/boards",
            Some("{ this is not json"),
            Some("application/json"),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(content_type
        .unwrap_or_default()
        .starts_with("application/json"));

    let body: Value = serde_json::from_str(&text).expect("error envelope is JSON");
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");

    // Missing Content-Type is also a 400 with the same envelope.
    let (status, text, _) = app
        .call_raw(Method::POST, "/api/boards", Some("{}"), None)
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let body: Value = serde_json::from_str(&text).expect("error envelope is JSON");
    assert_error(status, &body, StatusCode::BAD_REQUEST, "bad_request");
}
