use rusqlite::{params, Connection, OptionalExtension};
use chrono::{DateTime, Utc};
use crate::models::{User, Session};
use crate::errors::AppResult;

/// Insert a new user into the database
pub fn insert_user(conn: &Connection, user: &User) -> AppResult<()> {
    conn.execute(
        "INSERT INTO users (id, username, email, password_hash, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            &user.id,
            &user.username,
            &user.email,
            &user.password_hash,
            &user.created_at.to_rfc3339(),
        ],
    )?;
    Ok(())
}

/// Find a user by username
pub fn find_user_by_username(conn: &Connection, username: &str) -> AppResult<Option<User>> {
    let result = conn
        .query_row(
            "SELECT id, username, email, password_hash, created_at FROM users WHERE username = ?1",
            params![username],
            |row| {
                Ok(User {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    email: row.get(2)?,
                    password_hash: row.get(3)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                        .unwrap()
                        .with_timezone(&Utc),
                })
            },
        )
        .optional()?;
    
    Ok(result)
}

/// Find a user by ID
pub fn find_user_by_id(conn: &Connection, user_id: &str) -> AppResult<Option<User>> {
    let result = conn
        .query_row(
            "SELECT id, username, email, password_hash, created_at FROM users WHERE id = ?1",
            params![user_id],
            |row| {
                Ok(User {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    email: row.get(2)?,
                    password_hash: row.get(3)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(4)?)
                        .unwrap()
                        .with_timezone(&Utc),
                })
            },
        )
        .optional()?;
    
    Ok(result)
}

/// Check if username exists
pub fn username_exists(conn: &Connection, username: &str) -> AppResult<bool> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM users WHERE username = ?1",
        params![username],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

/// Check if email exists
pub fn email_exists(conn: &Connection, email: &str) -> AppResult<bool> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM users WHERE email = ?1",
        params![email],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

/// Insert a new session token
pub fn insert_session(conn: &Connection, session: &Session) -> AppResult<()> {
    conn.execute(
        "INSERT INTO sessions (token, user_id, expires_at)
         VALUES (?1, ?2, ?3)",
        params![
            &session.token,
            &session.user_id,
            &session.expires_at.to_rfc3339(),
        ],
    )?;
    Ok(())
}

/// Find a session by token
pub fn find_session(conn: &Connection, token: &str) -> AppResult<Option<Session>> {
    let result = conn
        .query_row(
            "SELECT token, user_id, expires_at FROM sessions WHERE token = ?1",
            params![token],
            |row| {
                Ok(Session {
                    token: row.get(0)?,
                    user_id: row.get(1)?,
                    expires_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(2)?)
                        .unwrap()
                        .with_timezone(&Utc),
                })
            },
        )
        .optional()?;
    
    Ok(result)
}

/// Delete a session (logout)
pub fn delete_session(conn: &Connection, token: &str) -> AppResult<()> {
    conn.execute("DELETE FROM sessions WHERE token = ?1", params![token])?;
    Ok(())
}

/// Delete expired sessions
pub fn delete_expired_sessions(conn: &Connection) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute("DELETE FROM sessions WHERE expires_at < ?1", params![now])?;
    Ok(())
}
