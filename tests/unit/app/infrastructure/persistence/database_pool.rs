use super::*;
use crate::{
    app::support::ProjectPaths,
    config::database::{DatabaseConfig, DatabaseConnection, DatabasePoolConfig},
};

#[tokio::test]
async fn test_connects_to_sqlite_in_memory_database() {
    let config = DatabaseConfig {
        connection: DatabaseConnection::Sqlite {
            path: ":memory:".to_owned(),
        },
        pool: DatabasePoolConfig {
            max_connections: 1,
            min_connections: 1,
            connect_timeout_secs: 5,
        },
    };

    let paths = ProjectPaths::new(std::env::temp_dir()).unwrap();

    let pool = DatabasePool::connect(&config, &paths).await.unwrap();

    let pool = match pool {
        DatabasePool::Sqlite(pool) => pool,
        _ => panic!("Expected an SQLite pool"),
    };

    let row: (i64,) = sqlx::query_as("SELECT 42")
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(row.0, 42);
}