use super::not_implemented_response;
use axum::{
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};

#[utoipa::path(
    get,
    path = "/api/seed/{seed}.json",
    params(("seed" = String, Path, description = "Seed")),
    responses((status = 501, description = "Not implemented"))
)]
async fn seed_json() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/seed/{seed}.svg",
    params(("seed" = String, Path, description = "Seed")),
    responses((status = 501, description = "Not implemented"))
)]
async fn seed_svg() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/seed/{seed}.png",
    params(("seed" = String, Path, description = "Seed")),
    responses((status = 501, description = "Not implemented"))
)]
async fn seed_png() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/seed/{seed}",
    params(("seed" = String, Path, description = "Seed")),
    responses((status = 501, description = "Not implemented"))
)]
async fn seed(Path(value): Path<String>) -> Response {
    if let Some(seed) = value.strip_suffix(".json") {
        return if seed.is_empty() {
            StatusCode::NOT_FOUND.into_response()
        } else {
            seed_json().await
        };
    }
    if let Some(seed) = value.strip_suffix(".svg") {
        return if seed.is_empty() {
            StatusCode::NOT_FOUND.into_response()
        } else {
            seed_svg().await
        };
    }
    if let Some(seed) = value.strip_suffix(".png") {
        return if seed.is_empty() {
            StatusCode::NOT_FOUND.into_response()
        } else {
            seed_png().await
        };
    }
    StatusCode::NOT_IMPLEMENTED.into_response()
}

#[derive(OpenApi)]
#[openapi(paths(seed_json, seed_svg, seed_png))]
struct SeedApiDoc;

pub(crate) fn router() -> OpenApiRouter {
    // Axum captures the format suffix as part of the seed path parameter.
    OpenApiRouter::with_openapi(SeedApiDoc::openapi()).routes(routes!(seed))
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
    async fn seed_routes_preserve_responses() {
        let (app, _) = router().split_for_parts();
        for (path, expected) in [
            ("/api/seed/example", StatusCode::NOT_IMPLEMENTED),
            ("/api/seed/example.json", StatusCode::NOT_IMPLEMENTED),
            ("/api/seed/example.svg", StatusCode::NOT_IMPLEMENTED),
            ("/api/seed/example.png", StatusCode::NOT_IMPLEMENTED),
            ("/api/seed/.json", StatusCode::NOT_FOUND),
            ("/api/seed/.svg", StatusCode::NOT_FOUND),
            ("/api/seed/.png", StatusCode::NOT_FOUND),
        ] {
            let response = app
                .clone()
                .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), expected, "{path}");
        }
    }
}
