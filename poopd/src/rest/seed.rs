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
