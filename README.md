# RecipeNest 🍳

A secure, efficient personal recipe management desktop application built with Tauri, Rust, and React.

## Features

- ✅ **User Authentication** - Secure registration, login, and logout
- ✅ **Recipe Management** - Full CRUD operations (Create, Read, Update, Delete)
- ✅ **Photo Upload** - Optional photo support for recipes
- ✅ **Categories** - Organize recipes by category
- ✅ **Search** - Find recipes by title or category
- ✅ **Local Database** - SQLite database with secure data storage
- ✅ **Password Hashing** - BCrypt encryption for user passwords
- ✅ **Session Management** - Secure, persistent user sessions

## Tech Stack

### Backend (Rust)
- **Tauri 2.0** - Desktop application framework
- **SQLite** (rusqlite) - Local embedded database
- **BCrypt** - Password hashing
- **Serde** - Serialization/deserialization
- **Chrono** - Date/time handling
- **UUID** - Unique identifiers

### Frontend (React + TypeScript)
- **React 18** - UI framework
- **TypeScript** - Type-safe JavaScript
- **Vite** - Fast build tool
- **React Router** - Navigation
- **TanStack Query** - State management & caching

## Prerequisites

- Rust toolchain (stable 1.70+)
- Node.js 20+
- On Linux: `webkit2gtk`, `openssl`, `pkg-config` and related dependencies
- If you use Nix, a `flake.nix` is provided with all dependencies

## Quick Start

### Using Nix (Recommended)
```bash
# Enter Nix development shell (provides Rust, Node.js, and all dependencies)
nix develop

# Install NPM dependencies
npm install

# Run development server
npm run tauri:dev
```

### Without Nix
```bash
# Install dependencies
npm install

# Run development server
npm run tauri:dev
```

## Scripts

- `npm run dev` - Start Vite dev server only
- `npm run build` - Build frontend with Vite
- `npm run tauri:dev` - Run full Tauri app in development mode
- `npm run tauri:build` - Build production-ready Tauri bundle
- `npm run preview` - Preview production build

## Project Structure

```
RecipeNest/
├── src/                    # Frontend source
│   ├── ui/
│   │   └── App.tsx        # Main app component
│   └── main.tsx           # Entry point
├── src-tauri/             # Backend source
│   ├── src/
│   │   ├── main.rs        # Main Rust entry point
│   │   ├── commands/      # Tauri commands (API endpoints)
│   │   │   ├── auth_commands.rs
│   │   │   └── recipe_commands.rs
│   │   ├── database/      # Database layer
│   │   │   ├── connection.rs
│   │   │   ├── schema.rs
│   │   │   ├── user_db.rs
│   │   │   └── recipe_db.rs
│   │   ├── models/        # Data models
│   │   │   ├── user.rs
│   │   │   └── recipe.rs
│   │   ├── services/      # Business logic
│   │   │   ├── auth_service.rs
│   │   │   └── recipe_service.rs
│   │   └── errors/        # Error handling
│   │       └── mod.rs
│   ├── Cargo.toml         # Rust dependencies
│   ├── build.rs           # Build script
│   └── tauri.conf.json    # Tauri configuration
├── package.json           # NPM dependencies
└── vite.config.ts         # Vite configuration
```

## Database Schema

### Users Table
```sql
CREATE TABLE users (
    id TEXT PRIMARY KEY,          -- UUID
    username TEXT NOT NULL UNIQUE,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,   -- BCrypt hashed
    created_at TEXT NOT NULL       -- ISO 8601 timestamp
)
```

### Recipes Table
```sql
CREATE TABLE recipes (
    id TEXT PRIMARY KEY,           -- UUID
    user_id TEXT NOT NULL,         -- FK to users
    title TEXT NOT NULL,
    ingredients TEXT NOT NULL,     -- JSON array
    instructions TEXT NOT NULL,
    category TEXT NOT NULL,
    photo_path TEXT,              -- Optional
    created_at TEXT NOT NULL,      -- ISO 8601
    updated_at TEXT NOT NULL,      -- ISO 8601
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
)
```

### Sessions Table
```sql
CREATE TABLE sessions (
    token TEXT PRIMARY KEY,        -- UUID session token
    user_id TEXT NOT NULL,         -- FK to users
    expires_at TEXT NOT NULL,      -- 30 days from creation
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
)
```

## API Commands

### Authentication Commands
- `register_user(RegisterRequest)` → `UserResponse`
- `login_user(LoginRequest)` → `(UserResponse, String)`
- `logout_user(token: String)` → `()`
- `verify_session(token: String)` → `UserResponse`

### Recipe Commands
- `create_recipe(user_id, CreateRecipeRequest)` → `RecipeResponse`
- `get_recipes(user_id)` → `Vec<RecipeResponse>`
- `get_recipe(recipe_id, user_id)` → `RecipeResponse`
- `update_recipe(recipe_id, user_id, UpdateRecipeRequest)` → `RecipeResponse`
- `delete_recipe(recipe_id, user_id)` → `()`
- `search_recipes(user_id, query)` → `Vec<RecipeResponse>`
- `get_categories(user_id)` → `Vec<String>`

## Security Features

### Password Security
- BCrypt hashing with cost factor 12
- Passwords never stored in plain text
- Constant-time password verification

### Session Management
- Cryptographically random UUID v4 tokens
- 30-day expiration
- Automatic cleanup of expired sessions

### Input Validation
- Username: Required, non-empty
- Email: Required, must contain '@'
- Password: Minimum 6 characters
- Recipe fields: Validated for completeness

### Database Security
- Prepared statements (SQL injection protection)
- Foreign key constraints enforced
- Cascade delete for data integrity
- Thread-safe access with Arc<Mutex>

## Data Storage Locations

- **Linux**: `~/.local/share/recipenest/`
- **macOS**: `~/Library/Application Support/recipenest/`
- **Windows**: `%APPDATA%\\recipenest\\`

Database: `recipenest.db`  
Photos: `photos/<uuid>.jpg`

## Development Status

### ✅ Phase 1: Backend Infrastructure (COMPLETE)
- [x] Database schema & migrations
- [x] User authentication (register, login, logout)
- [x] Password hashing with BCrypt
- [x] Session management
- [x] Recipe CRUD operations
- [x] Photo upload/storage
- [x] Search & categories
- [x] Error handling
- [x] Type-safe models
- [x] Backend compilation successful

### 📋 Phase 2: Frontend UI (NEXT)
- [ ] Authentication screens (Login/Register)
- [ ] Recipe list/grid view
- [ ] Recipe detail view
- [ ] Recipe form (Add/Edit)
- [ ] Navigation with React Router
- [ ] State management (Context + TanStack Query)
- [ ] Loading states & error handling
- [ ] Responsive design

### 📋 Phase 3: Testing & Polish
- [ ] Unit tests (Rust backend)
- [ ] Integration tests
- [ ] Component tests (React)
- [ ] End-to-end tests
- [ ] Performance optimization
- [ ] Documentation

## Architecture Highlights

- **Layered Architecture**: Clear separation between commands, services, database, and models
- **Type Safety**: Full TypeScript on frontend, strong typing in Rust
- **Error Handling**: Comprehensive error types with user-friendly messages
- **Security First**: Authentication, authorization, and input validation at every layer
- **Modular Design**: Easy to extend and maintain

## License

MIT License

---

**Status**: Phase 1 Complete ✅  
Backend infrastructure is fully functional. Ready for frontend UI implementation!


