use ai_providers::ProviderError;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Debug)]
pub struct ApiError(pub StatusCode, pub &'static str, pub String);

impl ApiError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self(StatusCode::BAD_REQUEST, "INVALID_REQUEST", message.into())
    }
}

#[derive(Serialize)]
struct Envelope {
    error: Detail,
}
#[derive(Serialize)]
struct Detail {
    code: &'static str,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.0,
            Json(Envelope {
                error: Detail {
                    code: self.1,
                    message: self.2,
                },
            }),
        )
            .into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(_: sqlx::Error) -> Self {
        tracing::error!("Database operation failed");
        Self(
            StatusCode::INTERNAL_SERVER_ERROR,
            "DATABASE_ERROR",
            "Database operation failed".into(),
        )
    }
}

impl From<ProviderError> for ApiError {
    fn from(error: ProviderError) -> Self {
        let (status, code) = match error {
            ProviderError::InvalidConfig(_) | ProviderError::Unsupported => {
                (StatusCode::BAD_REQUEST, "INVALID_PROVIDER_CONFIG")
            }
            ProviderError::StructuredUnsupported => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "STRUCTURED_OUTPUT_UNSUPPORTED",
            ),
            ProviderError::InsufficientQuota => (
                StatusCode::SERVICE_UNAVAILABLE,
                "PROVIDER_INSUFFICIENT_QUOTA",
            ),
            ProviderError::UnsupportedModel => {
                (StatusCode::BAD_GATEWAY, "PROVIDER_UNSUPPORTED_MODEL")
            }
            ProviderError::NotFound => (StatusCode::BAD_GATEWAY, "PROVIDER_NOT_FOUND"),
            ProviderError::FormatRejected => (StatusCode::BAD_GATEWAY, "PROVIDER_FORMAT_REJECTED"),
            ProviderError::Connection => (StatusCode::BAD_GATEWAY, "PROVIDER_CONNECTION"),
            ProviderError::Timeout => (StatusCode::GATEWAY_TIMEOUT, "PROVIDER_TIMEOUT"),
            ProviderError::RateLimited => {
                (StatusCode::SERVICE_UNAVAILABLE, "PROVIDER_RATE_LIMITED")
            }
            ProviderError::Authentication => (StatusCode::BAD_GATEWAY, "PROVIDER_AUTHENTICATION"),
            _ => (StatusCode::BAD_GATEWAY, "PROVIDER_ERROR"),
        };
        Self(status, code, error.to_string())
    }
}
