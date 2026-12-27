//! KeyBoard backend binary: config -> database -> optional demo seed ->
//! Axum server with graceful shutdown.

use kb_backend::{build_router, config::Config, db, seed, AppState};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    init_tracing();

    if let Err(error) = run().await {
        eprintln!("Fatal: {error}");
        std::process::exit(1);
    }
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("kb_backend=info,tower_http=info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .init();
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env();

    let pool = db::init(&config.database_url).await?;

    if config.seed_demo {
        if seed::seed_demo(&pool).await? {
            tracing::info!("demo seed created (board \"{}\")", seed::DEMO_BOARD_NAME);
        } else {
            tracing::info!("demo seed already present; skipping");
        }
    }

    let app = build_router(AppState { pool: pool.clone() }, &config.cors_origins);

    let addr = config.bind_addr();
    let listener = TcpListener::bind(addr).await?;

    tracing::info!("KeyBoard API listening on http://{addr}");
    tracing::info!("OpenAPI document: http://{addr}/openapi.json");
    tracing::info!("Scalar API reference: http://{addr}/scalar");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    pool.close().await;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }

    tracing::info!("shutdown signal received");
}
