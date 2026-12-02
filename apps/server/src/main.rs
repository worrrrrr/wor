//! WOR server entry point: the HTTP API used by the Web interface.

use std::sync::Arc;

use wor_app::Workbench;
use wor_server::{ServerConfig, app_with_config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = ServerConfig::from_env()?;
    let workbench = Arc::new(Workbench::open(&config.database_path)?);
    let router = app_with_config(workbench, &config);

    let listener = tokio::net::TcpListener::bind(&config.address).await?;
    let auth = if config.api_token.is_some() {
        "bearer token required"
    } else {
        "no token (loopback only)"
    };
    println!(
        "WOR server listening on http://{} (database: {}, auth: {})",
        config.address,
        config.database_path.display(),
        auth
    );

    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
