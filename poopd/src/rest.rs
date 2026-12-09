use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

pub(crate) mod attributes;
pub(crate) mod custom;
pub(crate) mod daily;
pub(crate) mod random;

pub(crate) fn not_implemented_response() -> Response {
    StatusCode::NOT_IMPLEMENTED.into_response()
}
