use super::not_implemented_response;
use crate::poop::Poop;
use axum::Json;
use axum::response::Response;
use utoipa_axum::{router::OpenApiRouter, routes};

#[utoipa::path(
    get,
    path = "/api/poop",
    responses(
        (
            status = 200,
            description = "A representation of a Poop",
            body = Poop
        )
    )
)]
async fn poop() -> Json<Poop> {
    poop_json().await
}

#[utoipa::path(
    get,
    path = "/api/poop.json",
    responses(
        (
            status = 200,
            description = "A representation of a Poop",
            body = Poop
        )
    )
)]
async fn poop_json() -> Json<Poop> {
    Json(Poop::default())
}

#[utoipa::path(
    get,
    path = "/api/poop.svg",
    responses((status = 501, description = "Not implemented"))
)]
async fn poop_svg() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/poop.png",
    responses((status = 501, description = "Not implemented"))
)]
async fn custom_png() -> Response {
    not_implemented_response()
}

pub(super) fn router() -> OpenApiRouter {
    OpenApiRouter::default()
        .routes(routes!(poop))
        .routes(routes!(poop_json))
        .routes(routes!(poop_svg))
        .routes(routes!(custom_png))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn poop_endpoint_not_implemented_response() {
        let path_str = "/api/poop";
        let (app, _) = router().split_for_parts();
        let response = app
            .oneshot(
                Request::builder()
                    .uri(path_str)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
        assert!(
            to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn poop_json_endpoint_not_implemented_response() {
        let path_str = "/api/poop.json";
        let (app, _) = router().split_for_parts();
        let response = app
            .oneshot(
                Request::builder()
                    .uri(path_str)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
        assert!(
            to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn poop_svg_endpoint_not_implemented_response() {
        let path_str = "/api/poop.svg";
        let (app, _) = router().split_for_parts();
        let response = app
            .oneshot(
                Request::builder()
                    .uri(path_str)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
        assert!(
            to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn poop_png_endpoint_not_implemented_response() {
        let path_str = "/api/poop.png";
        let (app, _) = router().split_for_parts();
        let response = app
            .oneshot(
                Request::builder()
                    .uri(path_str)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
        assert!(
            to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap()
                .is_empty()
        );
    }
}
