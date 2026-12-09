use super::not_implemented_response;
use axum::{Router, response::Response, routing::get};
use utoipa::OpenApi;

#[utoipa::path(get, path = "/api/custom", responses((status = 501, description = "Not implemented")))]
async fn custom() -> Response {
    not_implemented_response()
}

#[utoipa::path(get, path = "/api/custom.json", responses((status = 501, description = "Not implemented")))]
async fn custom_json() -> Response {
    not_implemented_response()
}

#[utoipa::path(get, path = "/api/custom.svg", responses((status = 501, description = "Not implemented")))]
async fn custom_svg() -> Response {
    not_implemented_response()
}

#[utoipa::path(get, path = "/api/custom.png", responses((status = 501, description = "Not implemented")))]
async fn custom_png() -> Response {
    not_implemented_response()
}

#[derive(OpenApi)]
#[openapi(paths(custom, custom_json, custom_svg, custom_png))]
pub(crate) struct ApiDoc;

pub(crate) fn router() -> Router {
    Router::new()
        .route("/api/custom", get(custom))
        .route("/api/custom.json", get(custom_json))
        .route("/api/custom.svg", get(custom_svg))
        .route("/api/custom.png", get(custom_png))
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
    async fn custom_endpoint_not_implemented_response() {
        let path_str = "/api/custom";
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
    async fn custom_json_endpoint_not_implemented_response() {
        let path_str = "/api/custom.json";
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
    async fn custom_svg_endpoint_not_implemented_response() {
        let path_str = "/api/custom.svg";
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
    async fn custom_png_endpoint_not_implemented_response() {
        let path_str = "/api/custom.png";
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
