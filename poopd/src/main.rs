use axum::{Json, Router, extract::Path, http::StatusCode, routing::get};
use utoipa::OpenApi;

macro_rules! endpoint {
    ($name:ident, $path:literal) => {
        #[utoipa::path(get, path = $path, responses((status = 501, description = "Not implemented")))]
        async fn $name() -> StatusCode {
            StatusCode::NOT_IMPLEMENTED
        }
    };
}

macro_rules! seed_endpoint {
    ($name:ident, $path:literal) => {
        #[utoipa::path(get, path = $path, params(("seed" = String, Path, description = "Seed")), responses((status = 501, description = "Not implemented")))]
        async fn $name() -> StatusCode {
            StatusCode::NOT_IMPLEMENTED
        }
    };
}

endpoint!(random, "/api/random");
endpoint!(random_json, "/api/random.json");
endpoint!(random_svg, "/api/random.svg");
endpoint!(random_png, "/api/random.png");
endpoint!(custom, "/api/custom");
endpoint!(custom_json, "/api/custom.json");
endpoint!(custom_svg, "/api/custom.svg");
endpoint!(custom_png, "/api/custom.png");
endpoint!(daily, "/api/daily");
endpoint!(daily_json, "/api/daily.json");
endpoint!(daily_svg, "/api/daily.svg");
endpoint!(daily_png, "/api/daily.png");
endpoint!(attributes, "/api/attributes");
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
#[openapi(paths(
    random,
    random_json,
    random_svg,
    random_png,
    custom,
    custom_json,
    custom_svg,
    custom_png,
    daily,
    daily_json,
    daily_svg,
    daily_png,
    attributes,
    seed,
    seed_json,
    seed_svg,
    seed_png
))]
struct ApiDoc;

fn openapi() -> utoipa::openapi::OpenApi {
    let mut doc = ApiDoc::openapi();
    doc.merge(rest::random::ApiDoc::openapi());
    doc
}

fn app() -> Router {
    Router::new()
        .route("/api/random", get(random))
        .route("/api/random.json", get(random_json))
        .route("/api/random.svg", get(random_svg))
        .route("/api/random.png", get(random_png))
        .route("/api/custom", get(custom))
        .route("/api/custom.json", get(custom_json))
        .route("/api/custom.svg", get(custom_svg))
        .route("/api/custom.png", get(custom_png))
        .route("/api/daily", get(daily))
        .route("/api/daily.json", get(daily_json))
        .route("/api/daily.svg", get(daily_svg))
        .route("/api/daily.png", get(daily_png))
        .route("/api/attributes", get(attributes))
        // Axum captures the entire final segment, including any format suffix.
        .route("/api/seed/{seed}", get(seed))
        .route("/api/openapi.json", get(|| async { Json(openapi()) }))
        .route(
            "/api/openapi.yaml",
            get(|| async {
                openapi()
                    .to_yaml()
                    .map(|yaml| {
                        (
                            [(axum::http::header::CONTENT_TYPE, "application/yaml")],
                            yaml,
                        )
                    })
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
            }),
        )
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app()).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn api_routes_return_not_implemented() {
        let app = app();
        for base in ["random", "custom", "daily", "seed/example", "seed/a.b"] {
            for suffix in ["", ".json", ".svg", ".png"] {
                let path = format!("/api/{base}{suffix}");
                let response = app
                    .clone()
                    .oneshot(Request::builder().uri(&path).body(Body::empty()).unwrap())
                    .await
                    .unwrap();
                assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED, "{path}");
                assert!(
                    to_bytes(response.into_body(), usize::MAX)
                        .await
                        .unwrap()
                        .is_empty(),
                    "{path}"
                );
            }
        }
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/attributes")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
    }

    #[tokio::test]
    async fn openapi_documents_all_operations() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/api/openapi.json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let spec: serde_json::Value = serde_json::from_slice(&body).unwrap();
        for base in ["random", "custom", "daily", "seed/{seed}"] {
            for suffix in ["", ".json", ".svg", ".png"] {
                let path = format!("/api/{base}{suffix}");
                assert!(
                    spec["paths"][&path]["get"]["responses"]["501"].is_object(),
                    "{path}"
                );
            }
        }
        assert!(spec["paths"]["/api/attributes"]["get"]["responses"]["501"].is_object());
    }

    #[tokio::test]
    async fn openapi_yaml_matches_json() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/api/openapi.yaml")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()[axum::http::header::CONTENT_TYPE],
            "application/yaml"
        );
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let yaml: serde_json::Value = serde_norway::from_slice(&body).unwrap();
        assert_eq!(yaml, serde_json::to_value(openapi()).unwrap());
    }
}
