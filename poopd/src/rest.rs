use axum::{
    Router,
    http::StatusCode,
    response::{IntoResponse, Response},
};

mod attributes;
mod custom;
mod daily;
mod openapi;
mod random;
mod seed;

fn not_implemented_response() -> Response {
    StatusCode::NOT_IMPLEMENTED.into_response()
}

pub(crate) fn http_router() -> Result<Router, Box<dyn std::error::Error>> {
    let (router, doc) = assembled_api();
    openapi::with_document(router, doc)
}

pub(crate) fn assembled_api() -> (Router, utoipa::openapi::OpenApi) {
    openapi::router()
        .merge(attributes::router())
        .merge(custom::router())
        .merge(daily::router())
        .merge(random::router())
        .merge(seed::router())
        .split_for_parts()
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
    async fn assembled_api_preserves_metadata_and_registers_routes() {
        let (_, original) = openapi::router().split_for_parts();
        let (_, assembled) = assembled_api();
        let original = serde_json::to_value(original).unwrap();
        let doc = serde_json::to_value(&assembled).unwrap();
        assert_eq!(doc["info"], original["info"]);
        assert_eq!(doc["servers"], original["servers"]);

        let mut routes = vec![
            (
                "/api/openapi.json".to_owned(),
                "/api/openapi.json".to_owned(),
            ),
            (
                "/api/openapi.yaml".to_owned(),
                "/api/openapi.yaml".to_owned(),
            ),
            ("/api/attributes".to_owned(), "/api/attributes".to_owned()),
        ];
        for base in ["random", "custom", "daily", "seed/example"] {
            for suffix in ["", ".json", ".svg", ".png"] {
                let path = format!("/api/{base}{suffix}");
                let documented = path.replace("seed/example", "seed/{seed}");
                routes.push((path, documented));
            }
        }
        let app = http_router().unwrap();
        for (path, documented) in routes {
            let response = app
                .clone()
                .oneshot(Request::builder().uri(&path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_ne!(response.status(), StatusCode::NOT_FOUND, "{path}");
            assert!(doc["paths"][&documented]["get"].is_object(), "{documented}");
            if !path.contains("openapi.") {
                assert!(
                    doc["paths"][&documented]["get"]["responses"]["501"].is_object(),
                    "{documented}"
                );
            }
            if path.starts_with("/api/seed/") {
                assert!(
                    doc["paths"][&documented]["get"]["responses"]["400"].is_object(),
                    "{documented}"
                );
            }
        }
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/openapi.json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
            doc
        );
    }
}
