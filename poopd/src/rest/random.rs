use super::not_implemented_response;
use axum::{Router, response::Response, routing::get};
use utoipa::OpenApi;

#[utoipa::path(get, path = "/api/random", responses((status = 501, description = "Not implemented")))]
async fn random() -> Response {
    not_implemented_response()
}

#[utoipa::path(get, path = "/api/random.json", responses((status = 501, description = "Not implemented")))]
async fn random_json() -> Response {
    not_implemented_response()
}

#[utoipa::path(get, path = "/api/random.svg", responses((status = 501, description = "Not implemented")))]
async fn random_svg() -> Response {
    not_implemented_response()
}

#[utoipa::path(get, path = "/api/random.png", responses((status = 501, description = "Not implemented")))]
async fn random_png() -> Response {
    not_implemented_response()
}

#[derive(OpenApi)]
#[openapi(paths(random, random_json, random_svg, random_png))]
pub(crate) struct ApiDoc;

pub(crate) fn router() -> Router {
    Router::new()
        .route("/api/random", get(random))
        .route("/api/random.json", get(random_json))
        .route("/api/random.svg", get(random_svg))
        .route("/api/random.png", get(random_png))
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
    async fn random_endpoint_not_implemented_response() {
        let path_str = "/api/random";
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
    async fn random_json_endpoint_not_implemented_response() {
        let path_str = "/api/random.json";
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
    async fn random_svg_endpoint_not_implemented_response() {
        let path_str = "/api/random.svg";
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
    async fn random_png_endpoint_not_implemented_response() {
        let path_str = "/api/random.png";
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
