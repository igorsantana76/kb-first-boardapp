//! Runtime configuration loaded from environment variables.

use std::{env, net::SocketAddr};

/// Default SQLite connection URL, relative to the process working directory
/// (the repository root when started through `make dev-back`).
pub const DEFAULT_DATABASE_URL: &str = "sqlite://./data/dev.db";
pub const DEFAULT_HOST: &str = "127.0.0.1";
/// Default API port. Chosen away from 3000 so it does not collide with other
/// local dev servers; override with `PORT`.
pub const DEFAULT_PORT: u16 = 3100;

/// Application configuration.
#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub seed_demo: bool,
    pub cors_origins: Vec<String>,
}

impl Config {
    /// Reads configuration from the process environment.
    ///
    /// | Variable       | Default                                   |
    /// |----------------|-------------------------------------------|
    /// | `HOST`         | `127.0.0.1`                               |
    /// | `PORT`         | `3100`                                    |
    /// | `DATABASE_URL` | `sqlite://./data/dev.db`                  |
    /// | `SEED_DEMO`    | `false` (`true`/`1`/`yes` enables it)     |
    /// | `CORS_ORIGINS` | `http://localhost:5174,http://127.0.0.1:5174` |
    pub fn from_env() -> Self {
        let host = env::var("HOST")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_HOST.to_string());

        let port = env::var("PORT")
            .ok()
            .and_then(|value| value.trim().parse::<u16>().ok())
            .unwrap_or(DEFAULT_PORT);

        let database_url = env::var("DATABASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_DATABASE_URL.to_string());

        let seed_demo = env::var("SEED_DEMO")
            .map(|value| matches!(value.to_ascii_lowercase().as_str(), "true" | "1" | "yes"))
            .unwrap_or(false);

        let cors_origins = env::var("CORS_ORIGINS")
            .map(|value| {
                value
                    .split(',')
                    .map(|origin| origin.trim().to_string())
                    .filter(|origin| !origin.is_empty())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|_| {
                vec![
                    "http://localhost:5174".to_string(),
                    "http://127.0.0.1:5174".to_string(),
                ]
            });

        Self {
            host,
            port,
            database_url,
            seed_demo,
            cors_origins,
        }
    }

    /// Socket address the HTTP server binds to.
    pub fn bind_addr(&self) -> SocketAddr {
        let fallback = SocketAddr::from(([127, 0, 0, 1], self.port));
        format!("{}:{}", self.host, self.port)
            .parse()
            .unwrap_or(fallback)
    }
}
