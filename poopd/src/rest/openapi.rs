use axum::{Extension, body::Bytes, http::header::CONTENT_TYPE};
use utoipa::{OpenApi, openapi::OpenApi as Document};
use utoipa_axum::{router::OpenApiRouter, routes};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "poop.rest",
        description = "An API for generating poop emojis.",
        version = env!("CARGO_PKG_VERSION"),
        contact(name = "gringioca", email = "gringioca@poop.rest", url = "https://poop.rest"),
        license(name = "MIT")
    ),
    servers((url = "https://poop.rest"))
)]
struct ApiDoc;

#[derive(Clone)]
struct SerializedDocument {
    json: Bytes,
    yaml: Bytes,
}

#[utoipa::path(get, path = "/api/openapi.json", responses((status = 200, description = "OpenAPI document", content_type = "application/json")))]
async fn openapi_json(
    Extension(doc): Extension<SerializedDocument>,
) -> ([(axum::http::HeaderName, &'static str); 1], Bytes) {
    ([(CONTENT_TYPE, "application/json")], doc.json)
}

#[utoipa::path(get, path = "/api/openapi.yaml", responses((status = 200, description = "OpenAPI document", content_type = "application/yaml")))]
async fn openapi_yaml(
    Extension(doc): Extension<SerializedDocument>,
) -> ([(axum::http::HeaderName, &'static str); 1], Bytes) {
    ([(CONTENT_TYPE, "application/yaml")], doc.yaml)
}

pub(super) fn with_document(
    router: axum::Router,
    doc: Document,
) -> Result<axum::Router, Box<dyn std::error::Error>> {
    let document = SerializedDocument {
        json: Bytes::from(doc.to_json()?),
        yaml: Bytes::from(doc.to_yaml()?),
    };
    Ok(router.layer(Extension(document)))
}

pub(super) fn router() -> OpenApiRouter {
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(openapi_json))
        .routes(routes!(openapi_yaml))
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
    async fn documentation_routes_serve_injected_document() {
        let (app, doc) = router().split_for_parts();
        let app = with_document(app, doc).unwrap();
        let mut documents = Vec::new();
        for (path, content_type) in [
            ("/api/openapi.json", "application/json"),
            ("/api/openapi.yaml", "application/yaml"),
        ] {
            let response = app
                .clone()
                .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers()[CONTENT_TYPE], content_type);
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            let document: serde_json::Value = if path.ends_with(".json") {
                serde_json::from_slice(&body).unwrap()
            } else {
                serde_norway::from_slice(&body).unwrap()
            };
            documents.push(document);
        }
        assert_eq!(documents[0], documents[1]);
        let doc = &documents[0];
        assert_eq!(doc["info"]["title"], "poop.rest");
        assert_eq!(
            doc["info"]["description"],
            "An API for generating poop emojis."
        );
        assert_eq!(doc["info"]["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(doc["info"]["contact"]["name"], "gringioca");
        assert_eq!(doc["info"]["contact"]["email"], "gringioca@poop.rest");
        assert_eq!(doc["info"]["contact"]["url"], "https://poop.rest");
        assert_eq!(doc["info"]["license"]["name"], "MIT");
        assert_eq!(doc["servers"][0]["url"], "https://poop.rest");
        for path in ["/api/openapi.json", "/api/openapi.yaml"] {
            assert!(doc["paths"][path]["get"].is_object());
        }
    }
}
