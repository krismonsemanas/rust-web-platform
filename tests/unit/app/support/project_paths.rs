
use super::*;

#[test]
fn test_project_paths_preserves_absolute_base_path() {
    let root = env::temp_dir().join("rust-web-platform");

    let paths = ProjectPaths::new(root.clone()).unwrap();

    assert_eq!(paths.base_path(), root.as_path());
}

#[test]
fn test_project_paths_resolves_relative_base_path() {
    let current_dir = env::current_dir().unwrap();

    let paths = ProjectPaths::new("workspace").unwrap();

    assert_eq!(
        paths.base_path(),
        current_dir.join("workspace").as_path()
    );
}

#[test]
fn test_project_paths_discovers_current_directory_by_default() {
    let current_dir = env::current_dir().unwrap();

    let result = select_base_path(None, &current_dir);

    assert_eq!(result, current_dir);
}

#[test]
fn test_project_paths_resolves_relative_paths() {
    let root = env::temp_dir().join("rust-web-platform");

    let paths = ProjectPaths::new(root.clone()).unwrap();

    assert_eq!(
        paths.resolve("storage/logs"),
        root.join("storage/logs")
    );
}

#[test]
fn test_project_paths_preserves_absolute_resolved_paths() {
    let root = env::temp_dir().join("rust-web-platform");
    let external = env::temp_dir().join("external");

    let paths = ProjectPaths::new(root).unwrap();

    assert_eq!(
        paths.resolve(&external),
        external
    );
}

#[test]
fn test_project_paths_storage_directories() {
    let root = env::temp_dir().join("rust-web-platform");

    let paths = ProjectPaths::new(root.clone()).unwrap();

    assert_eq!(
        paths.cache_path(),
        root.join("storage/framework/cache")
    );

    assert_eq!(
        paths.sessions_path(),
        root.join("storage/framework/sessions")
    );

    assert_eq!(
        paths.logs_path(),
        root.join("storage/logs")
    );
}

#[test]
fn test_project_paths_standard_directories() {
    let root = env::temp_dir().join("rust-web-platform");

    let paths = ProjectPaths::new(root.clone()).unwrap();

    assert_eq!(paths.app_path(), root.join("src"));
    assert_eq!(paths.config_path(), root.join("config"));
    assert_eq!(paths.database_path(), root.join("database"));
    assert_eq!(paths.public_path(), root.join("public"));
    assert_eq!(paths.views_path(), root.join("resources/views"));
}
