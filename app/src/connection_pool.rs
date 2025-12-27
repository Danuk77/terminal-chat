use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;

pub fn create_connection_pool(db_path: &str) -> Pool<SqliteConnectionManager> {
    let connection_manager = SqliteConnectionManager::file(db_path);
    r2d2::Pool::new(connection_manager).expect("Could not create a database connection pool")
}
