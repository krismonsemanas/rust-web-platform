use std::process::ExitCode;

use rust_web_platform::app::AppState;
use rust_web_platform::app::infrastructure::persistence::DatabasePool;
use rust_web_platform::bootstrap::{bootstrap, initialize_logging};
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

    let database = match DatabasePool::connect(&config.database, &config.paths).await {
        Ok(database) => database,
        Err(error) => {
            tracing::error!(
                %error,
                driver = %config.database.driver(),
                "Database connection failed"
            );
            return ExitCode::FAILURE;
        }
    };

    let state = AppState::from_config(&config.app, database);

    match serve_http(&config.app, state).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "HTTP Server Failed");
            ExitCode::FAILURE
        }
    }
}
