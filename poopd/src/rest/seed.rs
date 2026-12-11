use axum::{extract::Path, http::StatusCode};
use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};

macro_rules! seed_endpoint {
    ($name:ident, $path:literal) => {
        #[utoipa::path(get, path = $path, params(("seed" = String, Path, description = "Seed")), responses((status = 501, description = "Not implemented")))]
        async fn $name() -> StatusCode {
            StatusCode::NOT_IMPLEMENTED
        }
    };
}

seed_endpoint!(seed_json, "/api/seed/{seed}.json");
seed_endpoint!(seed_svg, "/api/seed/{seed}.svg");
seed_endpoint!(seed_png, "/api/seed/{seed}.png");

#[utoipa::path(
    get,
    path = "/api/seed/{seed}",
    params(("seed" = String, Path, description = "Seed")),
    responses((status = 501, description = "Not implemented"))
)]
async fn seed(Path(value): Path<String>) -> StatusCode {
    if let Some(seed) = value.strip_suffix(".json") {
        return if seed.is_empty() {
            StatusCode::NOT_FOUND
        } else {
            seed_json().await
        };
    }
    if let Some(seed) = value.strip_suffix(".svg") {
        return if seed.is_empty() {
            StatusCode::NOT_FOUND
        } else {
            seed_svg().await
        };
    }
    if let Some(seed) = value.strip_suffix(".png") {
        return if seed.is_empty() {
            StatusCode::NOT_FOUND
        } else {
            seed_png().await
        };
    }
    StatusCode::NOT_IMPLEMENTED
}

#[derive(OpenApi)]
#[openapi(paths(seed_json, seed_svg, seed_png))]
struct SeedApiDoc;

pub(crate) fn router() -> OpenApiRouter {
    // Axum captures the format suffix as part of the seed path parameter.
    OpenApiRouter::with_openapi(SeedApiDoc::openapi()).routes(routes!(seed))
}
