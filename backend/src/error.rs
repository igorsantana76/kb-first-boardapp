//! Unified API error type and the JSON error envelope.
//!
//! Every non-2xx response produced by a handler looks like:
//!
//! ```json
//! { "error": { "code": "not_found", "message": "Card not found" } }
//! ```

use axum::{
    extract::{FromRequest, Request},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use utoipa::ToSchema;

use crate::domain::positioning::PositioningError;

/// Machine-readable error code + human-readable message.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ErrorBody {
    /// Stable, machine-readable code (`bad_request`, `not_found`, `conflict`, `internal_error`).
    #[schema(example = "not_found")]
    pub code: String,
    /// Human-readable description of what went wrong.
    #[schema(example = "Card not found")]
    pub message: String,
}

/// Envelope returned for every error response.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

/// All errors a request handler can return.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AppError {
    /// Invalid input from the client (HTTP 400).
    #[error("{0}")]
    BadRequest(String),
    /// The requested resource does not exist (HTTP 404).
    #[error("{0}")]
    NotFound(String),
    /// The request conflicts with existing data (HTTP 409).
    #[error("{0}")]
    Conflict(String),
    /// Unexpected server-side failure (HTTP 500). Details are logged, never leaked.
    #[error("internal server error")]
    Internal,
}

impl AppError {
    /// Builds the HTTP status and the JSON error envelope for this error.
    fn parts(&self) -> (StatusCode, &'static str, String) {
        match self {
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, "bad_request", message.clone()),
            Self::NotFound(message) => (StatusCode::NOT_FOUND, "not_found", message.clone()),
            Self::Conflict(message) => (StatusCode::CONFLICT, "conflict", message.clone()),
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "Unexpected internal error".to_string(),
            ),
        }
    }

    /// Consistent JSON error payload, shared by every error response.
    pub fn body(&self) -> ErrorResponse {
        let (_, code, message) = self.parts();
        ErrorResponse {
            error: ErrorBody {
                code: code.to_string(),
                message,
            },
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, _, _) = self.parts();
        (status, Json(self.body())).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        match &error {
            sqlx::Error::RowNotFound => AppError::NotFound("Resource not found".to_string()),
            sqlx::Error::Database(db_error) if db_error.is_unique_violation() => {
                AppError::Conflict("Resource already exists".to_string())
            }
            sqlx::Error::Database(db_error) if db_error.is_foreign_key_violation() => {
                AppError::BadRequest("Referenced resource does not exist".to_string())
            }
            _ => {
                tracing::error!(error = %error, "database error");
                AppError::Internal
            }
        }
    }
}

impl From<PositioningError> for AppError {
    fn from(error: PositioningError) -> Self {
        tracing::error!(error = %error, "positioning error while persisting an ordering");
        AppError::Internal
    }
}

/// `Json<T>` extractor that turns every deserialization problem (missing
/// field, wrong type, unknown priority, malformed JSON) into a `400`
/// `bad_request` envelope instead of Axum's default plain-text rejection.
#[derive(Debug, Clone, Copy)]
pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = AppError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(AppError::BadRequest(rejection.body_text())),
        }
    }
}
