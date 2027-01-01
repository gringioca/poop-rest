use clap::Parser;
use std::net::SocketAddr;
use tokio::net::TcpListener;

mod config;
pub(crate) mod poop;
mod rest;
mod shutdown;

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
        .with_graceful_shutdown(shutdown::signal())
        .await?;
    Ok(())
}
