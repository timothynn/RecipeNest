use tauri::State;
use std::path::PathBuf;
use crate::database::Database;
use crate::services::RecipeService;
use crate::models::{CreateRecipeRequest, UpdateRecipeRequest, RecipeResponse};
use crate::errors::ErrorResponse;

/// Get app data directory path
fn get_app_data_dir() -> Result<PathBuf, ErrorResponse> {
    let mut path = dirs::data_local_dir()
        .ok_or_else(|| ErrorResponse {
            error: "PathError".to_string(),
            message: "Failed to get app data directory".to_string(),
        })?;
    
    path.push("recipenest");
    std::fs::create_dir_all(&path)
        .map_err(|e| ErrorResponse {
            error: "IOError".to_string(),
            message: format!("Failed to create app data directory: {}", e),
        })?;
    
    Ok(path)
}

/// Create a new recipe
#[tauri::command]
pub async fn create_recipe(
    db: State<'_, Database>,
    user_id: String,
    req: CreateRecipeRequest,
) -> Result<RecipeResponse, ErrorResponse> {
    let app_data_dir = get_app_data_dir()?;

    RecipeService::create_recipe(&db, &user_id, req, app_data_dir)
        .map_err(|e| e.into())
}

/// Get all recipes for a user
#[tauri::command]
pub async fn get_recipes(
    db: State<'_, Database>,
    user_id: String,
) -> Result<Vec<RecipeResponse>, ErrorResponse> {
    RecipeService::get_user_recipes(&db, &user_id)
        .map_err(|e| e.into())
}

/// Get a specific recipe
#[tauri::command]
pub async fn get_recipe(
    db: State<'_, Database>,
    recipe_id: String,
    user_id: String,
) -> Result<RecipeResponse, ErrorResponse> {
    RecipeService::get_recipe(&db, &recipe_id, &user_id)
        .map_err(|e| e.into())
}

/// Update a recipe
#[tauri::command]
pub async fn update_recipe(
    db: State<'_, Database>,
    recipe_id: String,
    user_id: String,
    req: UpdateRecipeRequest,
) -> Result<RecipeResponse, ErrorResponse> {
    let app_data_dir = get_app_data_dir()?;

    RecipeService::update_recipe(&db, &recipe_id, &user_id, req, app_data_dir)
        .map_err(|e| e.into())
}

/// Delete a recipe
#[tauri::command]
pub async fn delete_recipe(
    db: State<'_, Database>,
    recipe_id: String,
    user_id: String,
) -> Result<(), ErrorResponse> {
    RecipeService::delete_recipe(&db, &recipe_id, &user_id)
        .map_err(|e| e.into())
}

/// Search recipes
#[tauri::command]
pub async fn search_recipes(
    db: State<'_, Database>,
    user_id: String,
    query: String,
) -> Result<Vec<RecipeResponse>, ErrorResponse> {
    RecipeService::search_recipes(&db, &user_id, &query)
        .map_err(|e| e.into())
}

/// Get all categories for a user
#[tauri::command]
pub async fn get_categories(
    db: State<'_, Database>,
    user_id: String,
) -> Result<Vec<String>, ErrorResponse> {
    RecipeService::get_categories(&db, &user_id)
        .map_err(|e| e.into())
}
