use std::process::ExitCode;

use rust_web_platform::foundation::bootstrap;

fn main() -> ExitCode {
    match bootstrap() {
        Ok(config) => {
            println!("{} initialized successfully", config.app.name);
            println!("Environment: {}", config.app.environment.as_str());
            println!("Base path: {}", config.paths.base_path().display());

            ExitCode::SUCCESS
        }

        Err(error) => {
            eprintln!("Application startup failed: {error}");

            ExitCode::FAILURE
        }
    }
}
