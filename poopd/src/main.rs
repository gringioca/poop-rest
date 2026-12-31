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

    axum::serve(http_listener, rest::http_router()?)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to listen for SIGINT");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
