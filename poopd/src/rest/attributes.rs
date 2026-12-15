use super::not_implemented_response;
use axum::response::Response;
use utoipa_axum::{router::OpenApiRouter, routes};

#[utoipa::path(
    get,
    path = "/api/attributes",
    responses((status = 501, description = "Not implemented"))
)]
async fn attributes() -> Response {
    not_implemented_response()
}

pub(crate) fn router() -> OpenApiRouter {
    OpenApiRouter::default().routes(routes!(attributes))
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
    async fn attributes_endpoint_not_implemented_response() {
        let path_str = "/api/attributes";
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
    }
}
