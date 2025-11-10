use rusqlite::{params, Connection, OptionalExtension};
use chrono::{DateTime, Utc};
use crate::models::Recipe;
use crate::errors::AppResult;

/// Insert a new recipe into the database
pub fn insert_recipe(conn: &Connection, recipe: &Recipe) -> AppResult<()> {
    conn.execute(
        "INSERT INTO recipes (id, user_id, title, ingredients, instructions, category, photo_path, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            &recipe.id,
            &recipe.user_id,
            &recipe.title,
            &recipe.ingredients,
            &recipe.instructions,
            &recipe.category,
            &recipe.photo_path,
            &recipe.created_at.to_rfc3339(),
            &recipe.updated_at.to_rfc3339(),
        ],
    )?;
    Ok(())
}

/// Get all recipes for a specific user
pub fn get_user_recipes(conn: &Connection, user_id: &str) -> AppResult<Vec<Recipe>> {
    let mut stmt = conn.prepare(
        "SELECT id, user_id, title, ingredients, instructions, category, photo_path, created_at, updated_at
         FROM recipes
         WHERE user_id = ?1
         ORDER BY updated_at DESC"
    )?;

    let recipes = stmt
        .query_map(params![user_id], |row| {
            Ok(Recipe {
                id: row.get(0)?,
                user_id: row.get(1)?,
                title: row.get(2)?,
                ingredients: row.get(3)?,
                instructions: row.get(4)?,
                category: row.get(5)?,
                photo_path: row.get(6)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                    .unwrap()
                    .with_timezone(&Utc),
                updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(8)?)
                    .unwrap()
                    .with_timezone(&Utc),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(recipes)
}

/// Get a specific recipe by ID
pub fn get_recipe_by_id(conn: &Connection, recipe_id: &str, user_id: &str) -> AppResult<Option<Recipe>> {
    let result = conn
        .query_row(
            "SELECT id, user_id, title, ingredients, instructions, category, photo_path, created_at, updated_at
             FROM recipes
             WHERE id = ?1 AND user_id = ?2",
            params![recipe_id, user_id],
            |row| {
                Ok(Recipe {
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    title: row.get(2)?,
                    ingredients: row.get(3)?,
                    instructions: row.get(4)?,
                    category: row.get(5)?,
                    photo_path: row.get(6)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .unwrap()
                        .with_timezone(&Utc),
                    updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(8)?)
                        .unwrap()
                        .with_timezone(&Utc),
                })
            },
        )
        .optional()?;

    Ok(result)
}

/// Update a recipe
pub fn update_recipe(
    conn: &Connection,
    recipe_id: &str,
    user_id: &str,
    title: Option<&str>,
    ingredients: Option<&str>,
    instructions: Option<&str>,
    category: Option<&str>,
    photo_path: Option<&str>,
) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();

    // Build dynamic update query
    let mut query_parts = Vec::new();
    
    if title.is_some() {
        query_parts.push("title = ?");
    }
    if ingredients.is_some() {
        query_parts.push("ingredients = ?");
    }
    if instructions.is_some() {
        query_parts.push("instructions = ?");
    }
    if category.is_some() {
        query_parts.push("category = ?");
    }
    if photo_path.is_some() {
        query_parts.push("photo_path = ?");
    }

    if query_parts.is_empty() {
        return Ok(());
    }

    query_parts.push("updated_at = ?");

    let query = format!(
        "UPDATE recipes SET {} WHERE id = ? AND user_id = ?",
        query_parts.join(", ")
    );

    // Build params vector
    let mut stmt = conn.prepare(&query)?;
    let mut param_index = 1;
    
    if let Some(t) = title {
        stmt.raw_bind_parameter(param_index, t)?;
        param_index += 1;
    }
    if let Some(i) = ingredients {
        stmt.raw_bind_parameter(param_index, i)?;
        param_index += 1;
    }
    if let Some(inst) = instructions {
        stmt.raw_bind_parameter(param_index, inst)?;
        param_index += 1;
    }
    if let Some(c) = category {
        stmt.raw_bind_parameter(param_index, c)?;
        param_index += 1;
    }
    if let Some(p) = photo_path {
        stmt.raw_bind_parameter(param_index, p)?;
        param_index += 1;
    }
    
    stmt.raw_bind_parameter(param_index, &now)?;
    param_index += 1;
    stmt.raw_bind_parameter(param_index, recipe_id)?;
    param_index += 1;
    stmt.raw_bind_parameter(param_index, user_id)?;

    stmt.raw_execute()?;
    Ok(())
}

/// Delete a recipe
pub fn delete_recipe(conn: &Connection, recipe_id: &str, user_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM recipes WHERE id = ?1 AND user_id = ?2",
        params![recipe_id, user_id],
    )?;
    Ok(())
}

/// Search recipes by title or category
pub fn search_recipes(conn: &Connection, user_id: &str, query: &str) -> AppResult<Vec<Recipe>> {
    let search_pattern = format!("%{}%", query);
    let mut stmt = conn.prepare(
        "SELECT id, user_id, title, ingredients, instructions, category, photo_path, created_at, updated_at
         FROM recipes
         WHERE user_id = ?1 AND (title LIKE ?2 OR category LIKE ?2)
         ORDER BY updated_at DESC"
    )?;

    let recipes = stmt
        .query_map(params![user_id, &search_pattern], |row| {
            Ok(Recipe {
                id: row.get(0)?,
                user_id: row.get(1)?,
                title: row.get(2)?,
                ingredients: row.get(3)?,
                instructions: row.get(4)?,
                category: row.get(5)?,
                photo_path: row.get(6)?,
                created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                    .unwrap()
                    .with_timezone(&Utc),
                updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(8)?)
                    .unwrap()
                    .with_timezone(&Utc),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(recipes)
}

/// Get all unique categories for a user
pub fn get_user_categories(conn: &Connection, user_id: &str) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT category FROM recipes WHERE user_id = ?1 ORDER BY category"
    )?;

    let categories = stmt
        .query_map(params![user_id], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(categories)
}
