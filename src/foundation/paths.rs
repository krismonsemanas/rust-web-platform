use std::{
    env, io,
    path::{Path, PathBuf},
};

// ==========================================
// PROJECT PATHS
// ==========================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectPaths {
    base_path: PathBuf,
}

impl ProjectPaths {
    // --------------------------------------
    // Discover project root
    // --------------------------------------

    pub fn discover() -> io::Result<Self> {
        let current_dir = env::current_dir()?;

        let configured_path = env::var_os("APP_BASE_PATH").map(PathBuf::from);

        let base_path = select_base_path(configured_path, &current_dir);

        Ok(Self { base_path })
    }

    // --------------------------------------
    // Create from explicit base path
    // --------------------------------------

    pub fn new(base_path: impl Into<PathBuf>) -> io::Result<Self> {
        let current_dir = env::current_dir()?;

        let base_path = resolve_base_path(base_path.into(), &current_dir);

        Ok(Self { base_path })
    }

    // --------------------------------------
    // Base path
    // --------------------------------------

    pub fn base_path(&self) -> &Path {
        &self.base_path
    }

    // --------------------------------------
    // Generic path resolver
    // --------------------------------------

    pub fn resolve(&self, path: impl AsRef<Path>) -> PathBuf {
        let path = path.as_ref();

        if path.is_absolute() {
            return path.to_path_buf();
        }

        self.base_path.join(path)
    }

    // ======================================
    // STANDARD PROJECT DIRECTORIES
    // ======================================

    pub fn app_path(&self) -> PathBuf {
        self.resolve("src")
    }

    pub fn config_path(&self) -> PathBuf {
        self.resolve("config")
    }

    pub fn database_path(&self) -> PathBuf {
        self.resolve("database")
    }

    pub fn public_path(&self) -> PathBuf {
        self.resolve("public")
    }

    pub fn resources_path(&self) -> PathBuf {
        self.resolve("resources")
    }

    pub fn views_path(&self) -> PathBuf {
        self.resources_path().join("views")
    }

    // ======================================
    // STORAGE DIRECTORIES
    // ======================================

    pub fn storage_path(&self) -> PathBuf {
        self.resolve("storage")
    }

    pub fn framework_storage_path(&self) -> PathBuf {
        self.storage_path().join("framework")
    }

    pub fn cache_path(&self) -> PathBuf {
        self.framework_storage_path().join("cache")
    }

    pub fn sessions_path(&self) -> PathBuf {
        self.framework_storage_path().join("sessions")
    }

    pub fn logs_path(&self) -> PathBuf {
        self.storage_path().join("logs")
    }

    // ======================================
    // TEST DIRECTORIES
    // ======================================

    pub fn tests_path(&self) -> PathBuf {
        self.resolve("tests")
    }
}

// ==========================================
// INTERNAL PATH RESOLUTION
// ==========================================

fn select_base_path(configured_path: Option<PathBuf>, current_dir: &Path) -> PathBuf {
    match configured_path {
        Some(path) if !path.as_os_str().is_empty() => resolve_base_path(path, current_dir),
        _ => current_dir.to_path_buf(),
    }
}

fn resolve_base_path(path: PathBuf, current_dir: &Path) -> PathBuf {
    if path.is_absolute() {
        path
    } else {
        current_dir.join(path)
    }
}

// ==========================================
// UNIT TESTS
// ==========================================

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/foundation/project_paths.rs");
}
