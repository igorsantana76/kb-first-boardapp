//! SQLite pool setup, pragmas and embedded migrations.
//!
//! Every connection is opened with:
//! - `journal_mode = WAL`     (readers never block the writer)
//! - `foreign_keys = ON`      (cascade deletes actually happen)
//! - `busy_timeout = 5000ms`  (wait instead of failing on short write locks)
//! - `synchronous = NORMAL`   (safe with WAL, much faster than FULL)

use std::{path::Path, str::FromStr, time::Duration};

use sqlx::sqlite::{
    SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions, SqliteSynchronous,
};

/// Small pool: SQLite allows a single writer at a time anyway.
pub const MAX_CONNECTIONS: u32 = 8;
pub const BUSY_TIMEOUT: Duration = Duration::from_millis(5000);

/// Errors that can happen while bootstrapping the database.
#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("failed to create database directory: {0}")]
    Io(#[from] std::io::Error),
    #[error("database error: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("migration error: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
}

/// Opens a SQLite pool with the project pragmas applied and runs all
/// embedded migrations.
pub async fn init(database_url: &str) -> Result<SqlitePool, DbError> {
    let pool = connect(database_url).await?;
    migrate(&pool).await?;
    Ok(pool)
}

/// Opens a SQLite pool with the project pragmas applied (no migrations).
pub async fn connect(database_url: &str) -> Result<SqlitePool, DbError> {
    ensure_parent_dir(database_url)?;

    let options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(BUSY_TIMEOUT);

    let pool = SqlitePoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(BUSY_TIMEOUT)
        .connect_with(options)
        .await?;

    Ok(pool)
}

/// Runs the migrations embedded at compile time from `backend/migrations/`.
pub async fn migrate(pool: &SqlitePool) -> Result<(), DbError> {
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

/// Creates the parent directory of a file-backed SQLite URL when missing.
///
/// Ignored for in-memory databases and for paths without a parent directory.
fn ensure_parent_dir(database_url: &str) -> Result<(), std::io::Error> {
    let raw = database_url
        .strip_prefix("sqlite://")
        .or_else(|| database_url.strip_prefix("sqlite:"))
        .unwrap_or(database_url);
    let path = raw.split('?').next().unwrap_or(raw);

    if path.is_empty() || path == ":memory:" || database_url.contains("mode=memory") {
        return Ok(());
    }

    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }

    Ok(())
}
