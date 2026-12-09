use super::not_implemented_response;
use axum::{Router, response::Response, routing::get};
use utoipa::OpenApi;

#[utoipa::path(get, path = "/api/daily", responses((status = 501, description = "Not implemented")))]
async fn daily() -> Response {
    not_implemented_response()
}

#[utoipa::path(get, path = "/api/daily.json", responses((status = 501, description = "Not implemented")))]
async fn daily_json() -> Response {
    not_implemented_response()
}

#[utoipa::path(get, path = "/api/daily.svg", responses((status = 501, description = "Not implemented")))]
async fn daily_svg() -> Response {
    not_implemented_response()
}

#[utoipa::path(get, path = "/api/daily.png", responses((status = 501, description = "Not implemented")))]
async fn daily_png() -> Response {
    not_implemented_response()
}

#[derive(OpenApi)]
#[openapi(paths(daily, daily_json, daily_svg, daily_png))]
pub(crate) struct ApiDoc;

pub(crate) fn router() -> Router {
    Router::new()
        .route("/api/daily", get(daily))
        .route("/api/daily.json", get(daily_json))
        .route("/api/daily.svg", get(daily_svg))
        .route("/api/daily.png", get(daily_png))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn daily_endpoint_not_implemented_response() {
        let path_str = "/api/daily";
        let response = router()
            .oneshot(
                Request::builder()
                    .uri(path_str)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
    }

    #[tokio::test]
    async fn daily_json_endpoint_not_implemented_response() {
        let path_str = "/api/daily.json";
        let response = router()
            .oneshot(
                Request::builder()
                    .uri(path_str)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
    }

    #[tokio::test]
    async fn daily_svg_endpoint_not_implemented_response() {
        let path_str = "/api/daily.svg";
        let response = router()
            .oneshot(
                Request::builder()
                    .uri(path_str)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
    }

    #[tokio::test]
    async fn daily_png_endpoint_not_implemented_response() {
        let path_str = "/api/daily.png";
        let response = router()
            .oneshot(
                Request::builder()
                    .uri(path_str)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
    }
}
