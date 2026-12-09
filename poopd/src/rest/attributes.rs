use super::not_implemented_response;
use axum::{Router, response::Response, routing::get};
use utoipa::OpenApi;

#[utoipa::path(get, path = "/api/attributes", responses((status = 501, description = "Not implemented")))]
async fn attributes() -> Response {
    not_implemented_response()
}

#[derive(OpenApi)]
#[openapi(paths(attributes))]
pub(crate) struct ApiDoc;

pub(crate) fn router() -> Router {
    Router::new().route("/api/attributes", get(attributes))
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
        let path_str = "/api/attributes";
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
