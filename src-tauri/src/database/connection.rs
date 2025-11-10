use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use std::path::PathBuf;
use crate::errors::AppResult;

/// Database connection wrapper with thread-safe access
pub struct Database {
    connection: Arc<Mutex<Connection>>,
}

impl Database {
    /// Create a new database connection
    pub fn new(db_path: PathBuf) -> AppResult<Self> {
        let connection = Connection::open(db_path)?;
        
        // Enable foreign keys
        connection.execute("PRAGMA foreign_keys = ON;", [])?;
        
        Ok(Database {
            connection: Arc::new(Mutex::new(connection)),
        })
    }

    /// Get a reference to the connection for executing queries
    pub fn connection(&self) -> Arc<Mutex<Connection>> {
        Arc::clone(&self.connection)
    }

    /// Initialize database schema
    pub fn initialize_schema(&self) -> AppResult<()> {
        let conn = self.connection.lock().unwrap();
        super::schema::create_tables(&conn)?;
        Ok(())
    }
}

/// Get the default database path in the app data directory
pub fn get_db_path(_app_handle: &tauri::AppHandle) -> PathBuf {
    let mut path = dirs::data_local_dir()
        .expect("Failed to get app data directory");
    
    path.push("recipenest");
    std::fs::create_dir_all(&path).expect("Failed to create app data directory");
    path.push("recipenest.db");
    
    path
}
