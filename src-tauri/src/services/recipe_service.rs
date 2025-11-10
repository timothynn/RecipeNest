use uuid::Uuid;
use chrono::Utc;
use std::path::PathBuf;
use std::fs;
use base64::{Engine as _, engine::general_purpose};
use crate::models::{Recipe, RecipeResponse, CreateRecipeRequest, UpdateRecipeRequest};
use crate::database::{Database, recipe_db};
use crate::errors::{AppError, AppResult};

/// Recipe service for CRUD operations
pub struct RecipeService;

impl RecipeService {
    /// Create a new recipe
    pub fn create_recipe(
        db: &Database,
        user_id: &str,
        req: CreateRecipeRequest,
        app_data_dir: PathBuf,
    ) -> AppResult<RecipeResponse> {
        // Validation
        if req.title.trim().is_empty() {
            return Err(AppError::Validation("Title cannot be empty".to_string()));
        }
        if req.ingredients.is_empty() {
            return Err(AppError::Validation("At least one ingredient is required".to_string()));
        }
        if req.instructions.trim().is_empty() {
            return Err(AppError::Validation("Instructions cannot be empty".to_string()));
        }

        // Handle photo upload
        let photo_path = if let Some(base64_photo) = req.photo_base64 {
            Some(Self::save_photo(&base64_photo, app_data_dir)?)
        } else {
            None
        };

        // Serialize ingredients
        let ingredients_json = serde_json::to_string(&req.ingredients)
            .map_err(|e| AppError::Generic(format!("Failed to serialize ingredients: {}", e)))?;

        let recipe = Recipe {
            id: Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            title: req.title.trim().to_string(),
            ingredients: ingredients_json,
            instructions: req.instructions.trim().to_string(),
            category: req.category.trim().to_string(),
            photo_path,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let db_conn = db.connection();
        let conn = db_conn.lock().unwrap();
        recipe_db::insert_recipe(&conn, &recipe)?;

        recipe.to_response()
            .map_err(|e| AppError::Generic(format!("Failed to convert recipe: {}", e)))
    }

    /// Get all recipes for a user
    pub fn get_user_recipes(db: &Database, user_id: &str) -> AppResult<Vec<RecipeResponse>> {
        let db_conn = db.connection();
        let conn = db_conn.lock().unwrap();
        let recipes = recipe_db::get_user_recipes(&conn, user_id)?;

        recipes
            .into_iter()
            .map(|r| r.to_response()
                .map_err(|e| AppError::Generic(format!("Failed to convert recipe: {}", e))))
            .collect()
    }

    /// Get a specific recipe by ID
    pub fn get_recipe(db: &Database, recipe_id: &str, user_id: &str) -> AppResult<RecipeResponse> {
        let db_conn = db.connection();
        let conn = db_conn.lock().unwrap();
        let recipe = recipe_db::get_recipe_by_id(&conn, recipe_id, user_id)?
            .ok_or_else(|| AppError::NotFound("Recipe not found".to_string()))?;

        recipe.to_response()
            .map_err(|e| AppError::Generic(format!("Failed to convert recipe: {}", e)))
    }

    /// Update a recipe
    pub fn update_recipe(
        db: &Database,
        recipe_id: &str,
        user_id: &str,
        req: UpdateRecipeRequest,
        app_data_dir: PathBuf,
    ) -> AppResult<RecipeResponse> {
        let db_conn = db.connection();
        let conn = db_conn.lock().unwrap();

        // Check if recipe exists
        let existing = recipe_db::get_recipe_by_id(&conn, recipe_id, user_id)?
            .ok_or_else(|| AppError::NotFound("Recipe not found".to_string()))?;

        // Handle photo update
        let photo_path = if let Some(base64_photo) = req.photo_base64 {
            // Delete old photo if exists
            if let Some(old_path) = &existing.photo_path {
                fs::remove_file(old_path).ok();
            }
            Some(Self::save_photo(&base64_photo, app_data_dir)?)
        } else {
            existing.photo_path
        };

        // Serialize ingredients if provided
        let ingredients_json = if let Some(ingredients) = req.ingredients {
            Some(serde_json::to_string(&ingredients)
                .map_err(|e| AppError::Generic(format!("Failed to serialize ingredients: {}", e)))?)
        } else {
            None
        };

        // Update recipe
        recipe_db::update_recipe(
            &conn,
            recipe_id,
            user_id,
            req.title.as_deref(),
            ingredients_json.as_deref(),
            req.instructions.as_deref(),
            req.category.as_deref(),
            photo_path.as_deref(),
        )?;

        // Fetch updated recipe
        let updated = recipe_db::get_recipe_by_id(&conn, recipe_id, user_id)?
            .ok_or_else(|| AppError::NotFound("Recipe not found after update".to_string()))?;

        updated.to_response()
            .map_err(|e| AppError::Generic(format!("Failed to convert recipe: {}", e)))
    }

    /// Delete a recipe
    pub fn delete_recipe(db: &Database, recipe_id: &str, user_id: &str) -> AppResult<()> {
        let db_conn = db.connection();
        let conn = db_conn.lock().unwrap();

        // Get recipe to delete photo
        if let Some(recipe) = recipe_db::get_recipe_by_id(&conn, recipe_id, user_id)? {
            if let Some(photo_path) = recipe.photo_path {
                fs::remove_file(photo_path).ok();
            }
        }

        recipe_db::delete_recipe(&conn, recipe_id, user_id)?;
        Ok(())
    }

    /// Search recipes
    pub fn search_recipes(db: &Database, user_id: &str, query: &str) -> AppResult<Vec<RecipeResponse>> {
        let db_conn = db.connection();
        let conn = db_conn.lock().unwrap();
        let recipes = recipe_db::search_recipes(&conn, user_id, query)?;

        recipes
            .into_iter()
            .map(|r| r.to_response()
                .map_err(|e| AppError::Generic(format!("Failed to convert recipe: {}", e))))
            .collect()
    }

    /// Get all categories for a user
    pub fn get_categories(db: &Database, user_id: &str) -> AppResult<Vec<String>> {
        let db_conn = db.connection();
        let conn = db_conn.lock().unwrap();
        recipe_db::get_user_categories(&conn, user_id)
    }

    /// Save a base64 encoded photo to disk
    fn save_photo(base64_data: &str, mut app_data_dir: PathBuf) -> AppResult<String> {
        // Decode base64
        let photo_data = general_purpose::STANDARD
            .decode(base64_data)
            .map_err(|e| AppError::Validation(format!("Invalid base64 photo data: {}", e)))?;

        // Create photos directory
        app_data_dir.push("recipenest");
        app_data_dir.push("photos");
        fs::create_dir_all(&app_data_dir)?;

        // Generate unique filename
        let filename = format!("{}.jpg", Uuid::new_v4());
        app_data_dir.push(filename);

        // Save file
        fs::write(&app_data_dir, photo_data)?;

        Ok(app_data_dir.to_string_lossy().to_string())
    }
}
