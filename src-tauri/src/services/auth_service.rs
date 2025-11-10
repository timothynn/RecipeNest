use bcrypt::{hash, verify, DEFAULT_COST};
use uuid::Uuid;
use chrono::{Duration, Utc};
use crate::models::{User, Session, RegisterRequest, LoginRequest, UserResponse};
use crate::database::{Database, user_db};
use crate::errors::{AppError, AppResult};

/// Authentication service for user registration, login, and session management
pub struct AuthService;

impl AuthService {
    /// Register a new user
    pub fn register(db: &Database, req: RegisterRequest) -> AppResult<UserResponse> {
        // Validation
        if req.username.trim().is_empty() {
            return Err(AppError::Validation("Username cannot be empty".to_string()));
        }
        if req.email.trim().is_empty() || !req.email.contains('@') {
            return Err(AppError::Validation("Invalid email address".to_string()));
        }
        if req.password.len() < 6 {
            return Err(AppError::Validation("Password must be at least 6 characters".to_string()));
        }

        let db_conn = db.connection();
        let conn = db_conn.lock().unwrap();

        // Check if username exists
        if user_db::username_exists(&conn, &req.username)? {
            return Err(AppError::Auth("Username already exists".to_string()));
        }

        // Check if email exists
        if user_db::email_exists(&conn, &req.email)? {
            return Err(AppError::Auth("Email already registered".to_string()));
        }

        // Hash password
        let password_hash = hash(&req.password, DEFAULT_COST)
            .map_err(|e| AppError::Generic(format!("Password hashing failed: {}", e)))?;

        // Create user
        let user = User {
            id: Uuid::new_v4().to_string(),
            username: req.username.trim().to_string(),
            email: req.email.trim().to_string(),
            password_hash,
            created_at: Utc::now(),
        };

        // Insert user
        user_db::insert_user(&conn, &user)?;

        Ok(user.into())
    }

    /// Login a user and create a session
    pub fn login(db: &Database, req: LoginRequest) -> AppResult<(UserResponse, String)> {
        let db_conn = db.connection();
        let conn = db_conn.lock().unwrap();

        // Find user
        let user = user_db::find_user_by_username(&conn, &req.username)?
            .ok_or_else(|| AppError::Auth("Invalid username or password".to_string()))?;

        // Verify password
        let valid = verify(&req.password, &user.password_hash)
            .map_err(|e| AppError::Generic(format!("Password verification failed: {}", e)))?;

        if !valid {
            return Err(AppError::Auth("Invalid username or password".to_string()));
        }

        // Create session token
        let token = Uuid::new_v4().to_string();
        let session = Session {
            user_id: user.id.clone(),
            token: token.clone(),
            expires_at: Utc::now() + Duration::days(30),
        };

        // Clean up expired sessions
        user_db::delete_expired_sessions(&conn)?;

        // Store session
        user_db::insert_session(&conn, &session)?;

        Ok((user.into(), token))
    }

    /// Logout a user by deleting their session
    pub fn logout(db: &Database, token: &str) -> AppResult<()> {
        let db_conn = db.connection();
        let conn = db_conn.lock().unwrap();
        user_db::delete_session(&conn, token)?;
        Ok(())
    }

    /// Verify a session token and return the user
    pub fn verify_session(db: &Database, token: &str) -> AppResult<UserResponse> {
        let db_conn = db.connection();
        let conn = db_conn.lock().unwrap();

        // Find session
        let session = user_db::find_session(&conn, token)?
            .ok_or_else(|| AppError::Auth("Invalid or expired session".to_string()))?;

        // Check if expired
        if session.expires_at < Utc::now() {
            user_db::delete_session(&conn, token)?;
            return Err(AppError::Auth("Session expired".to_string()));
        }

        // Get user
        let user = user_db::find_user_by_id(&conn, &session.user_id)?
            .ok_or_else(|| AppError::Auth("User not found".to_string()))?;

        Ok(user.into())
    }
}
