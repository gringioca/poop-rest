use super::not_implemented_response;
use axum::{
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};

enum Format {
    Default,
    Json,
    Png,
    Svg,
}

#[must_use]
fn parse_seed(value: &str) -> Option<(&str, Format)> {
    let (seed, format) = match value.rsplit_once('.') {
        Some((seed, "json")) => (seed, Format::Json),
        Some((seed, "png")) => (seed, Format::Png),
        Some((seed, "svg")) => (seed, Format::Svg),
        Some(_) => return None,
        None => (value, Format::Default),
    };

    if seed.is_empty() {
        return None;
    }

    Some((seed, format))
}

#[utoipa::path(
    get,
    path = "/api/seed/{seed}.json",
    params(("seed" = String, Path, description = "Seed")),
    responses(
        (status = 400, description = "Invalid seed"),
        (status = 501, description = "Not implemented")
    )
)]
async fn seed_json() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/seed/{seed}.svg",
    params(("seed" = String, Path, description = "Seed")),
    responses(
        (status = 400, description = "Invalid seed"),
        (status = 501, description = "Not implemented")
    )
)]
async fn seed_svg() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/seed/{seed}.png",
    params(("seed" = String, Path, description = "Seed")),
    responses(
        (status = 400, description = "Invalid seed"),
        (status = 501, description = "Not implemented")
    )
)]
async fn seed_png() -> Response {
    not_implemented_response()
}

#[utoipa::path(
    get,
    path = "/api/seed/{seed}",
    params(("seed" = String, Path, description = "Seed")),
    responses(
        (status = 400, description = "Invalid seed"),
        (status = 501, description = "Not implemented")
    )
)]
async fn seed(Path(value): Path<String>) -> Response {
    let Some((_seed, format)) = parse_seed(&value) else {
        return StatusCode::BAD_REQUEST.into_response();
    };

    match format {
        Format::Default | Format::Json => seed_json().await,
        Format::Png => seed_png().await,
        Format::Svg => seed_svg().await,
    }
}

#[derive(OpenApi)]
#[openapi(paths(seed_json, seed_svg, seed_png))]
struct SeedApiDoc;

pub(super) fn router() -> OpenApiRouter {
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
            ("/api/seed/a.b.json", StatusCode::NOT_IMPLEMENTED),
            ("/api/seed/a.b.svg", StatusCode::NOT_IMPLEMENTED),
            ("/api/seed/a.b.png", StatusCode::NOT_IMPLEMENTED),
            ("/api/seed/.json", StatusCode::BAD_REQUEST),
            ("/api/seed/.svg", StatusCode::BAD_REQUEST),
            ("/api/seed/.png", StatusCode::BAD_REQUEST),
            ("/api/seed/example.txt", StatusCode::BAD_REQUEST),
            ("/api/seed/example.", StatusCode::BAD_REQUEST),
            ("/api/seed/example.JSON", StatusCode::BAD_REQUEST),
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
