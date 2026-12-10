use axum::{
    Json, Router,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use utoipa::OpenApi;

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

#[derive(OpenApi)]
struct ApiDoc;

pub(crate) fn openapi() -> utoipa::openapi::OpenApi {
    let mut doc = ApiDoc::openapi();
    doc.merge(attributes::ApiDoc::openapi());
    doc.merge(custom::ApiDoc::openapi());
    doc.merge(daily::ApiDoc::openapi());
    doc.merge(random::ApiDoc::openapi());
    doc.merge(seed::SeedApiDoc::openapi());
    doc
}

pub(crate) fn http_router() -> Router {
    Router::new()
        .route("/api/openapi.json", get(|| async { Json(openapi()) }))
        .route(
            "/api/openapi.yaml",
            get(|| async {
                openapi()
                    .to_yaml()
                    .map(|yaml| {
                        (
                            [(axum::http::header::CONTENT_TYPE, "application/yaml")],
                            yaml,
                        )
                    })
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
            }),
        )
        .merge(attributes::router())
        .merge(custom::router())
        .merge(daily::router())
        .merge(random::router())
        // Axum captures the entire final segment, including any format suffix.
        .route("/api/seed/{seed}", get(seed::seed))
}
