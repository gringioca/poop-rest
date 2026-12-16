use clap::Parser;
use std::net::SocketAddr;
use tokio::net::TcpListener;

mod config;
mod rest;
use config::{Command, Config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::parse();
    if let Some(command) = config.command {
        let (_, document) = rest::assembled_api();
        let output = match command {
            Command::OpenapiJson => document.to_json()?,
            Command::OpenapiYaml => document.to_yaml()?,
        };
        println!("{output}");
        return Ok(());
    }
    let http_listener = TcpListener::bind(SocketAddr::new(config.ip, config.port)).await?;

    axum::serve(http_listener, rest::http_router()?).await?;
    Ok(())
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
    async fn api_routes_return_not_implemented() {
        let app = rest::http_router().unwrap();
        for base in ["random", "custom", "daily", "seed/example"] {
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
        for seed in [".json", ".svg", ".png", "a.b"] {
            let path = format!("/api/seed/{seed}");
            let response = app
                .clone()
                .oneshot(Request::builder().uri(&path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path}");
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
        let response = rest::http_router()
            .unwrap()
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
        for suffix in ["", ".json", ".svg", ".png"] {
            let path = format!("/api/seed/{{seed}}{suffix}");
            assert!(
                spec["paths"][&path]["get"]["responses"]["400"].is_object(),
                "{path}"
            );
        }
        assert!(spec["paths"]["/api/attributes"]["get"]["responses"]["501"].is_object());
    }

    #[tokio::test]
    async fn openapi_yaml_matches_json() {
        let app = rest::http_router().unwrap();
        let response = app
            .clone()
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
            yaml,
            serde_json::from_slice::<serde_json::Value>(&body).unwrap()
        );
    }
}
