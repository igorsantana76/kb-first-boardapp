//! KeyBoard backend library.
//!
//! Exposes the router, state and database helpers so the binary (`main.rs`)
//! and the integration tests share exactly the same application wiring.

pub mod config;
pub mod db;
pub mod domain;
pub mod error;
pub mod models;
pub mod routes;
pub mod seed;

pub use routes::{build_router, ApiDoc, AppState};
