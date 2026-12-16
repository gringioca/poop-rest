use super::not_implemented_response;
use axum::response::Response;
use utoipa_axum::{router::OpenApiRouter, routes};

#[utoipa::path(
    get,
    path = "/api/daily",
    responses((status = 501, description = "Not implemented"))
)]
async fn daily() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/daily.json",
    responses((status = 501, description = "Not implemented"))
)]
async fn daily_json() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/daily.svg",
    responses((status = 501, description = "Not implemented"))
)]
async fn daily_svg() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/daily.png",
    responses((status = 501, description = "Not implemented"))
)]
async fn daily_png() -> Response {
    not_implemented_response()
}

pub(super) fn router() -> OpenApiRouter {
    OpenApiRouter::default()
        .routes(routes!(daily))
        .routes(routes!(daily_json))
        .routes(routes!(daily_svg))
        .routes(routes!(daily_png))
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
    async fn daily_endpoint_not_implemented_response() {
        let path_str = "/api/daily";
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
    async fn daily_json_endpoint_not_implemented_response() {
        let path_str = "/api/daily.json";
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
    async fn daily_svg_endpoint_not_implemented_response() {
        let path_str = "/api/daily.svg";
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
    async fn daily_png_endpoint_not_implemented_response() {
        let path_str = "/api/daily.png";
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
