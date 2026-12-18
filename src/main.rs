use std::process::ExitCode;

use rust_web_platform::foundation::{bootstrap, initialize_logging};
use rust_web_platform::http::serve_http;

#[tokio::main]
async fn main() -> ExitCode {
    let config = match bootstrap() {
        Ok(config) => config,

        Err(error) => {
            eprintln!("Application startup failed: {error}");

            return ExitCode::FAILURE;
        }
    };

    if let Err(error) = initialize_logging(&config.logging) {
        eprintln!("Logging initialization failed: {error}");

        return ExitCode::FAILURE;
    }

    tracing::debug!("Logging runtime initialized");

    tracing::info!(
        application = %config.app.name,
        environment = %config.app.environment.as_str(),
        base_path = %config.paths.base_path().display(),
        "Application initialized successfully"
    );

    match serve_http(&config.app).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "HTTP Server Failed");
            ExitCode::FAILURE
        }
    }
}
