use super::not_implemented_response;
use super::poop_query::PoopQuery;
use crate::poop::Poop;
use axum::Json;
use axum::extract::Query;
use axum::response::Response;
use utoipa_axum::{router::OpenApiRouter, routes};

#[utoipa::path(
    get,
    path = "/api/poop",
    params(PoopQuery),
    responses(
        (
            status = 200,
            description = "The generated poop and its attributes in JSON format.",
            body = Poop
        )
    )
)]
async fn poop(Query(query): Query<PoopQuery>) -> Json<Poop> {
    Json(query.apply_to(&Poop::default()))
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
