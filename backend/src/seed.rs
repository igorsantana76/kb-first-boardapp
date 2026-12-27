//! Idempotent demo seed (`SEED_DEMO=true`).
//!
//! Creates one board ("KeyBoard MVP", prefix `KB`) with four columns and
//! eight realistic cards. Running it again on a database that already has
//! the board is a no-op.

use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::positioning::append_position;
use crate::models::Priority;

pub const DEMO_BOARD_NAME: &str = "KeyBoard MVP";
pub const DEMO_BOARD_PREFIX: &str = "KB";

struct DemoColumn {
    name: &'static str,
    wip_limit: Option<i64>,
}

const DEMO_COLUMNS: [DemoColumn; 4] = [
    DemoColumn {
        name: "Backlog",
        wip_limit: None,
    },
    DemoColumn {
        name: "To Do",
        wip_limit: None,
    },
    DemoColumn {
        name: "In Progress",
        wip_limit: Some(3),
    },
    DemoColumn {
        name: "Done",
        wip_limit: None,
    },
];

struct DemoCard {
    column: usize,
    title: &'static str,
    description: &'static str,
    priority: Priority,
}

const DEMO_CARDS: [DemoCard; 8] = [
    DemoCard {
        column: 0,
        title: "Definir atalhos de teclado da Fase 2",
        description: "Mapear atalhos para sprints, filtros e busca rápida.",
        priority: Priority::Low,
    },
    DemoCard {
        column: 0,
        title: "Pesquisar exportação CSV",
        description: "Avaliar a exportação do board completo em CSV para análise externa.",
        priority: Priority::Low,
    },
    DemoCard {
        column: 1,
        title: "Revisar documentação da API no Scalar",
        description: "Conferir exemplos de requisição e códigos de erro em /scalar.",
        priority: Priority::Medium,
    },
    DemoCard {
        column: 1,
        title: "Planejar Sprint 2: metas e backlog",
        description: "Selecionar os próximos itens do backlog e definir a meta da sprint.",
        priority: Priority::High,
    },
    DemoCard {
        column: 2,
        title: "Escrever testes E2E de arrastar e soltar",
        description: "Cobrir o fluxo de drag and drop com Playwright em viewport desktop.",
        priority: Priority::High,
    },
    DemoCard {
        column: 2,
        title: "Refinar contraste do tema claro",
        description: "Ajustar tokens de cor para atingir WCAG AA no tema claro.",
        priority: Priority::Urgent,
    },
    DemoCard {
        column: 3,
        title: "Configurar SQLite em modo WAL",
        description: "Ativar WAL, foreign_keys e busy_timeout na conexão.",
        priority: Priority::Medium,
    },
    DemoCard {
        column: 3,
        title: "Publicar a primeira spec SDD",
        description: "Documentar a fatia vertical 001 antes de implementar.",
        priority: Priority::Medium,
    },
];

fn seed_error(error: impl std::fmt::Display) -> sqlx::Error {
    sqlx::Error::Protocol(format!("demo seed failed: {error}"))
}

/// Applies the demo seed when the demo board does not exist yet.
///
/// Returns `Ok(true)` when the seed was created and `Ok(false)` when it was
/// already present.
pub async fn seed_demo(pool: &SqlitePool) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;

    let existing: Option<String> =
        sqlx::query_scalar("SELECT id FROM boards WHERE name = ? LIMIT 1")
            .bind(DEMO_BOARD_NAME)
            .fetch_optional(&mut *tx)
            .await?;

    if existing.is_some() {
        tx.rollback().await?;
        return Ok(false);
    }

    let now = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    let board_id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO boards (id, name, key_prefix, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&board_id)
    .bind(DEMO_BOARD_NAME)
    .bind(DEMO_BOARD_PREFIX)
    .bind(&now)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    let mut column_ids = Vec::with_capacity(DEMO_COLUMNS.len());
    let mut last_column_position: Option<f64> = None;

    for column in DEMO_COLUMNS {
        let position = append_position(last_column_position).map_err(seed_error)?;
        let column_id = Uuid::new_v4().to_string();

        sqlx::query(
            "INSERT INTO columns (id, board_id, name, position, wip_limit, created_at) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&column_id)
        .bind(&board_id)
        .bind(column.name)
        .bind(position)
        .bind(column.wip_limit)
        .bind(&now)
        .execute(&mut *tx)
        .await?;

        column_ids.push(column_id);
        last_column_position = Some(position);
    }

    let mut last_card_position: [Option<f64>; 4] = [None; 4];

    for (index, card) in DEMO_CARDS.iter().enumerate() {
        let position = append_position(last_card_position[card.column]).map_err(seed_error)?;
        last_card_position[card.column] = Some(position);

        let code = format!("{DEMO_BOARD_PREFIX}-{}", index + 1);

        sqlx::query(
            "INSERT INTO cards (id, board_id, column_id, code, title, description, priority, \
                                position, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&board_id)
        .bind(&column_ids[card.column])
        .bind(&code)
        .bind(card.title)
        .bind(card.description)
        .bind(card.priority)
        .bind(position)
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(true)
}
