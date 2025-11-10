# RecipeNest (Tauri + React + TypeScript)

RecipeNest is a personal recipe management desktop app built with Tauri (Rust backend) and React (TypeScript) frontend.

## Prerequisites
- Rust toolchain (stable)
- Node.js 18+ (recommended 20)
- On Linux: `webkit2gtk`, `openssl`, `pkg-config` and related dependencies. If you use Nix, a `flake.nix` is provided with all deps.

## Quick start

Using Nix:
```bash
nix develop
npm install
npm run dev
```

Without Nix:
```bash
npm install
npm run dev
```

## Scripts
- `npm run dev` - Start frontend and Tauri in dev mode
- `npm run build` - Build frontend (Vite) and Tauri bundle
- `npm run tauri:dev` - Run Tauri dev only
- `npm run tauri:build` - Build Tauri bundle only

## Project structure
- Frontend (Vite React TS) at repo root under `src/`
- Tauri Rust backend under `src-tauri/`

## License
MIT


