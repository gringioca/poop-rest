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
        Some((seed, ext)) if ext.eq_ignore_ascii_case("json") => (seed, Format::Json),
        Some((seed, ext)) if ext.eq_ignore_ascii_case("png") => (seed, Format::Png),
        Some((seed, ext)) if ext.eq_ignore_ascii_case("svg") => (seed, Format::Svg),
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
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use rstest::rstest;
    use tower::ServiceExt;

    #[rstest]
    #[case("/api/seed/example", StatusCode::NOT_IMPLEMENTED)]
    #[case("/api/seed/example.json", StatusCode::NOT_IMPLEMENTED)]
    #[case("/api/seed/example.jSoN", StatusCode::NOT_IMPLEMENTED)]
    #[case("/api/seed/example.svg", StatusCode::NOT_IMPLEMENTED)]
    #[case("/api/seed/example.png", StatusCode::NOT_IMPLEMENTED)]
    #[case("/api/seed/a.b.json", StatusCode::NOT_IMPLEMENTED)]
    #[case("/api/seed/a.b.svg", StatusCode::NOT_IMPLEMENTED)]
    #[case("/api/seed/a.b.png", StatusCode::NOT_IMPLEMENTED)]
    #[case("/api/seed/.json", StatusCode::BAD_REQUEST)]
    #[case("/api/seed/.svg", StatusCode::BAD_REQUEST)]
    #[case("/api/seed/.png", StatusCode::BAD_REQUEST)]
    #[case("/api/seed/a.b", StatusCode::BAD_REQUEST)]
    #[case("/api/seed/example.txt", StatusCode::BAD_REQUEST)]
    #[case("/api/seed/example.", StatusCode::BAD_REQUEST)]
    #[tokio::test]
    async fn seed_routes_preserve_responses(#[case] path: &str, #[case] expected: StatusCode) {
        let (app, _) = router().split_for_parts();
        let response = app
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), expected, "{path}");
        if expected == StatusCode::NOT_IMPLEMENTED {
            assert!(
                to_bytes(response.into_body(), usize::MAX)
                    .await
                    .unwrap()
                    .is_empty(),
                "{path}"
            );
        }
    }
}
