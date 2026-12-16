use super::not_implemented_response;
use axum::{
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};

#[derive(Debug, PartialEq, Eq)]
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
    #[case::default("example", Some(("example", Format::Default)))]
    #[case::json("example.json", Some(("example", Format::Json)))]
    #[case::json_case_insensitive("example.jSoN", Some(("example", Format::Json)))]
    #[case::png("example.png", Some(("example", Format::Png)))]
    #[case::svg("example.svg", Some(("example", Format::Svg)))]
    #[case::dotted_seed_json("a.b.json", Some(("a.b", Format::Json)))]
    #[case::dotted_seed_png("a.b.png", Some(("a.b", Format::Png)))]
    #[case::dotted_seed_svg("a.b.svg", Some(("a.b", Format::Svg)))]
    #[case::empty_seed_json(".json", None)]
    #[case::empty_seed_png(".png", None)]
    #[case::empty_seed_svg(".svg", None)]
    #[case::unsupported_format("example.txt", None)]
    #[case::blank_format("example.", None)]
    #[case::empty_string("", None)]
    #[test]
    fn parse_seed_properly_parses_seeds(
        #[case] raw: &str,
        #[case] expected: Option<(&str, Format)>,
    ) {
        assert_eq!(parse_seed(raw), expected);
    }

    #[rstest]
    #[case::default("/api/seed/example", StatusCode::NOT_IMPLEMENTED)]
    #[case::json("/api/seed/example.json", StatusCode::NOT_IMPLEMENTED)]
    #[case::json_case_insensitive("/api/seed/example.jSoN", StatusCode::NOT_IMPLEMENTED)]
    #[case::png("/api/seed/example.png", StatusCode::NOT_IMPLEMENTED)]
    #[case::svg("/api/seed/example.svg", StatusCode::NOT_IMPLEMENTED)]
    #[case::dotted_seed_json("/api/seed/a.b.json", StatusCode::NOT_IMPLEMENTED)]
    #[case::dotted_seed_png("/api/seed/a.b.png", StatusCode::NOT_IMPLEMENTED)]
    #[case::dotted_seed_svg("/api/seed/a.b.svg", StatusCode::NOT_IMPLEMENTED)]
    #[case::empty_seed_json("/api/seed/.json", StatusCode::BAD_REQUEST)]
    #[case::empty_seed_png("/api/seed/.png", StatusCode::BAD_REQUEST)]
    #[case::empty_seed_svg("/api/seed/.svg", StatusCode::BAD_REQUEST)]
    #[case::unsupported_format("/api/seed/example.txt", StatusCode::BAD_REQUEST)]
    #[case::blank_format("/api/seed/example.", StatusCode::BAD_REQUEST)]
    #[case::empty_parameter("/api/seed/", StatusCode::NOT_FOUND)]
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
