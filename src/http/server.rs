use std::io;

use axum::serve;
use tokio::net::TcpListener;

use crate::{application::AppState, config::app::AppConfig, http::create_router};

pub async fn serve_http(config: &AppConfig, state: AppState) -> io::Result<()> {
    let listener = TcpListener::bind((config.host.as_str(), config.port)).await?;

    let address = listener.local_addr()?;

    tracing::info!(%address,"HTTP server listening");

    serve(listener, create_router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await
}

async fn shutdown_signal() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::error!(%error, "Failed to listen for Ctrl+C");
    }

    tracing::info!("Shutdown signal received");
}
