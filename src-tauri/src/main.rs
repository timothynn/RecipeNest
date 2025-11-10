#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;
mod database;
mod services;
mod commands;
mod errors;

use tauri::Manager;
use database::{Database, get_db_path};
use commands::{
    register_user, login_user, logout_user, verify_session,
    create_recipe, get_recipes, get_recipe, update_recipe, delete_recipe,
    search_recipes, get_categories,
};

#[tokio::main]
async fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // Initialize database
            let db_path = get_db_path(app.handle());
            let database = Database::new(db_path)
                .expect("Failed to initialize database");
            
            database.initialize_schema()
                .expect("Failed to create database schema");

            app.manage(database);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Authentication commands
            register_user,
            login_user,
            logout_user,
            verify_session,
            // Recipe commands
            create_recipe,
            get_recipes,
            get_recipe,
            update_recipe,
            delete_recipe,
            search_recipes,
            get_categories,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}


