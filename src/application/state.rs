use std::sync::Arc;

use crate::config::app::{AppConfig, AppEnvironment};

// ==========================================
// APPLICATION STATE
// ==========================================
#[derive(Clone)]
pub struct AppState {
    inner: Arc<AppStateInner>,
}

// ==========================================
// APPLICATION STATE INNER
// ==========================================
struct AppStateInner {
    name: String,
    environment: AppEnvironment,
    debug: bool,
}

impl AppState {
    pub fn new(name: impl Into<String>, environment: AppEnvironment, debug: bool) -> Self {
        Self {
            inner: Arc::new(AppStateInner {
                name: name.into(),
                environment,
                debug,
            }),
        }
    }

    pub fn name(&self) -> &str {
        &self.inner.name
    }

    pub fn environment(&self) -> AppEnvironment {
        self.inner.environment
    }

    pub fn is_debug(&self) -> bool {
        self.inner.debug
    }

    pub fn from_config(config: &AppConfig) -> Self {
        Self::new(config.name.clone(), config.environment, config.debug)
    }

    pub fn version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }
}

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/application/app_state.rs");
}
