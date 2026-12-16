use super::not_implemented_response;
use axum::response::Response;
use utoipa_axum::{router::OpenApiRouter, routes};

#[utoipa::path(
    get,
    path = "/api/random",
    responses((status = 501, description = "Not implemented"))
)]
async fn random() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/random.json",
    responses((status = 501, description = "Not implemented"))
)]
async fn random_json() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/random.svg",
    responses((status = 501, description = "Not implemented"))
)]
async fn random_svg() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/random.png",
    responses((status = 501, description = "Not implemented"))
)]
async fn random_png() -> Response {
    not_implemented_response()
}

pub(super) fn router() -> OpenApiRouter {
    OpenApiRouter::default()
        .routes(routes!(random))
        .routes(routes!(random_json))
        .routes(routes!(random_svg))
        .routes(routes!(random_png))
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
    async fn random_endpoint_not_implemented_response() {
        let path_str = "/api/random";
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
    async fn random_json_endpoint_not_implemented_response() {
        let path_str = "/api/random.json";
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
    async fn random_svg_endpoint_not_implemented_response() {
        let path_str = "/api/random.svg";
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
    async fn random_png_endpoint_not_implemented_response() {
        let path_str = "/api/random.png";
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
