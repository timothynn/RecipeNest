use tauri::State;
use crate::database::Database;
use crate::services::AuthService;
use crate::models::{RegisterRequest, LoginRequest, UserResponse};
use crate::errors::ErrorResponse;

/// Register a new user
#[tauri::command]
pub async fn register_user(
    db: State<'_, Database>,
    req: RegisterRequest,
) -> Result<UserResponse, ErrorResponse> {
    AuthService::register(&db, req)
        .map_err(|e| e.into())
}

/// Login a user
#[tauri::command]
pub async fn login_user(
    db: State<'_, Database>,
    req: LoginRequest,
) -> Result<(UserResponse, String), ErrorResponse> {
    AuthService::login(&db, req)
        .map_err(|e| e.into())
}

/// Logout a user
#[tauri::command]
pub async fn logout_user(
    db: State<'_, Database>,
    token: String,
) -> Result<(), ErrorResponse> {
    AuthService::logout(&db, &token)
        .map_err(|e| e.into())
}

/// Verify session and get current user
#[tauri::command]
pub async fn verify_session(
    db: State<'_, Database>,
    token: String,
) -> Result<UserResponse, ErrorResponse> {
    AuthService::verify_session(&db, &token)
        .map_err(|e| e.into())
}
