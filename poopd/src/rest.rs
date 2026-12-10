use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use std::net::SocketAddr;
use tokio::net::TcpListener;

pub(crate) mod attributes;
pub(crate) mod custom;
pub(crate) mod daily;
pub(crate) mod random;

pub(crate) fn not_implemented_response() -> Response {
    StatusCode::NOT_IMPLEMENTED.into_response()
}

pub async fn http_listener(socket_address: SocketAddr) -> std::io::Result<TcpListener> {
    TcpListener::bind(socket_address).await
}
