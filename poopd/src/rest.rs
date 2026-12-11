use axum::{
    Json, Router,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use utoipa_axum::router::OpenApiRouter;

pub(crate) mod attributes;
pub(crate) mod custom;
pub(crate) mod daily;
pub(crate) mod random;
pub(crate) mod seed;

pub(crate) fn not_implemented_response() -> Response {
    StatusCode::NOT_IMPLEMENTED.into_response()
}

pub async fn http_listener(socket_address: SocketAddr) -> std::io::Result<TcpListener> {
    TcpListener::bind(socket_address).await
}

pub(crate) fn http_router() -> Router {
    let (router, doc) = OpenApiRouter::new()
        .merge(attributes::router())
        .merge(custom::router())
        .merge(daily::router())
        .merge(random::router())
        .merge(seed::router())
        .split_for_parts();

    let json = Json(doc.clone());
    router
        .route("/api/openapi.json", get(async move || json))
        .route(
            "/api/openapi.yaml",
            get(async move || {
                doc.to_yaml()
                    .map(|yaml| {
                        (
                            [(axum::http::header::CONTENT_TYPE, "application/yaml")],
                            yaml,
                        )
                    })
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
            }),
        )
}
