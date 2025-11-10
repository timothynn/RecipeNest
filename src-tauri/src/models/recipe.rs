use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Recipe model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub id: String,
    pub user_id: String,
    pub title: String,
    pub ingredients: String, // JSON array stored as string
    pub instructions: String,
    pub category: String,
    pub photo_path: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request to create a new recipe
#[derive(Debug, Deserialize)]
pub struct CreateRecipeRequest {
    pub title: String,
    pub ingredients: Vec<String>,
    pub instructions: String,
    pub category: String,
    pub photo_base64: Option<String>, // Optional base64 encoded photo
}

/// Request to update an existing recipe
#[derive(Debug, Deserialize)]
pub struct UpdateRecipeRequest {
    pub title: Option<String>,
    pub ingredients: Option<Vec<String>>,
    pub instructions: Option<String>,
    pub category: Option<String>,
    pub photo_base64: Option<String>,
}

/// Recipe response with parsed ingredients
#[derive(Debug, Serialize, Deserialize)]
pub struct RecipeResponse {
    pub id: String,
    pub user_id: String,
    pub title: String,
    pub ingredients: Vec<String>,
    pub instructions: String,
    pub category: String,
    pub photo_path: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Recipe {
    /// Convert Recipe to RecipeResponse with parsed ingredients
    pub fn to_response(self) -> Result<RecipeResponse, serde_json::Error> {
        let ingredients: Vec<String> = serde_json::from_str(&self.ingredients)?;
        
        Ok(RecipeResponse {
            id: self.id,
            user_id: self.user_id,
            title: self.title,
            ingredients,
            instructions: self.instructions,
            category: self.category,
            photo_path: self.photo_path,
            created_at: self.created_at,
            updated_at: self.updated_at,
        })
    }
}
