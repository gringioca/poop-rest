use super::not_implemented_response;
use axum::response::Response;
use utoipa_axum::{router::OpenApiRouter, routes};

#[utoipa::path(
    get,
    path = "/api/custom",
    responses((status = 501, description = "Not implemented"))
)]
async fn custom() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/custom.json",
    responses((status = 501, description = "Not implemented"))
)]
async fn custom_json() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/custom.svg",
    responses((status = 501, description = "Not implemented"))
)]
async fn custom_svg() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/custom.png",
    responses((status = 501, description = "Not implemented"))
)]
async fn custom_png() -> Response {
    not_implemented_response()
}

pub(super) fn router() -> OpenApiRouter {
    OpenApiRouter::default()
        .routes(routes!(custom))
        .routes(routes!(custom_json))
        .routes(routes!(custom_svg))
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
    async fn custom_endpoint_not_implemented_response() {
        let path_str = "/api/custom";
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
    async fn custom_json_endpoint_not_implemented_response() {
        let path_str = "/api/custom.json";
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
    async fn custom_svg_endpoint_not_implemented_response() {
        let path_str = "/api/custom.svg";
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
    async fn custom_png_endpoint_not_implemented_response() {
        let path_str = "/api/custom.png";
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
