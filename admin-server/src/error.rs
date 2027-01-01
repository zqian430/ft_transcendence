//! the error of every JSON route: a status code + {"error": "..."}, sometimes with a "field" or a "code"
use axum::{
    Json,
    extract::rejection::JsonRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use std::{fmt::Display, panic::Location};

pub struct ApiError {
    status: StatusCode,
    body: Value,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(self.body)).into_response()
    }
}

pub fn error(status: StatusCode, message: &str) -> ApiError {
    ApiError { status, body: json!({ "error": message }) }
}

/// error caused by one field of a form: the page shows it under this field
pub fn field_error(status: StatusCode, field: &str, message: &str) -> ApiError {
    ApiError { status, body: json!({ "error": message, "field": field }) }
}

/// error that the page must recognise: it checks the code, the message is for the player
pub fn code_error(status: StatusCode, code: &str, message: &str) -> ApiError {
    ApiError { status, body: json!({ "error": message, "code": code }) }
}

/// something broke on our side: the details are for the logs only
pub fn internal_error(what: &str, e: impl Display) -> ApiError {
    tracing::error!(error = %e, "{what} failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
}

/// lets a route write "?" after a database query
impl From<sqlx::Error> for ApiError {
    // track_caller: the log gives the line of this "?", so we know which query failed
    #[track_caller]
    fn from(e: sqlx::Error) -> Self {
        internal_error(&format!("database query at {}", Location::caller()), e)
    }
}

/// axum could not read the JSON body: answer in our {"error": ...} format
impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        tracing::info!(error = %rejection, "bad request body");
        let message = match &rejection {
            JsonRejection::MissingJsonContentType(_) => "Content-Type must be application/json",
            JsonRejection::JsonSyntaxError(_) => "malformed JSON",
            JsonRejection::JsonDataError(_) => "missing or invalid field",
            _ => "invalid request body",
        };
        error(rejection.status(), message)
    }
}
