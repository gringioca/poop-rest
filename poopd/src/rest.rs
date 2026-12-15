use axum::{
    Router,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use std::net::SocketAddr;
use tokio::net::TcpListener;

mod attributes;
mod custom;
mod daily;
mod openapi;
mod random;
mod seed;

pub(crate) fn not_implemented_response() -> Response {
    StatusCode::NOT_IMPLEMENTED.into_response()
}

pub async fn http_listener(socket_address: SocketAddr) -> std::io::Result<TcpListener> {
    TcpListener::bind(socket_address).await
}

pub(crate) fn http_router() -> Result<Router, Box<dyn std::error::Error>> {
    let (router, doc) = assembled_api();
    openapi::with_document(router, doc)
}

pub(crate) fn assembled_api() -> (Router, utoipa::openapi::OpenApi) {
    let (router, doc) = openapi::router()
        .merge(attributes::router())
        .merge(custom::router())
        .merge(daily::router())
        .merge(random::router())
        .merge(seed::router())
        .split_for_parts();

    (router, doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn assembled_openapi_preserves_metadata_and_routes() {
        let (_, assembled) = assembled_api();
        let response = http_router()
            .unwrap()
            .oneshot(
                Request::builder()
                    .uri("/api/openapi.json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let doc: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(doc, serde_json::to_value(assembled).unwrap());
        assert_eq!(doc["info"]["title"], "poop.rest");
        assert_eq!(
            doc["info"]["description"],
            "An API for generating poop emojis."
        );
        assert_eq!(doc["info"]["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(doc["info"]["contact"]["name"], "gringioca");
        assert_eq!(doc["info"]["license"]["name"], "MIT");
        for path in ["/api/openapi.json", "/api/openapi.yaml", "/api/attributes"] {
            assert!(doc["paths"][path]["get"].is_object());
        }
    }
}
