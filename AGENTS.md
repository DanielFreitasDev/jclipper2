# Repository Guidelines

## Project Structure & Module Organization
- `src/`: SvelteKit frontend (routes, UI state, and Tauri API bindings in `src/lib/`).
- `src/routes/+page.svelte`: main clipboard history interface.
- `src-tauri/`: Rust desktop backend (Tauri app).
- `src-tauri/src/core`: domain logic for history and retention.
- `src-tauri/src/storage`: SQLite repository and persistence.
- `src-tauri/src/platform`: OS integration (clipboard monitoring, platform hooks).
- `static/`: static web assets.
- `build/` and `.svelte-kit/`: generated artifacts; do not hand-edit.

## Build, Test, and Development Commands
- `pnpm install`: install JavaScript dependencies.
- `pnpm check`: run Svelte + TypeScript checks.
- `pnpm dev`: run frontend in browser-only dev mode.
- `pnpm tauri:dev`: run full desktop app in development.
- `pnpm tauri:build`: produce release desktop binaries.
- `cd src-tauri && cargo check`: fast Rust compile validation.
- `cd src-tauri && cargo test`: run Rust unit/integration tests (when present).

## Coding Style & Naming Conventions
- Frontend: TypeScript + Svelte with 2-space indentation; keep functions small and focused.
- Rust: idiomatic `snake_case` for functions/modules and `CamelCase` for structs/enums.
- Keep naming consistent with existing Portuguese domain terms (`historico`, `repositorio`, etc.).
- Prefer explicit types at API boundaries (`src/lib/types.ts`, Tauri commands).
- Run `pnpm check` before opening a PR; run `cargo fmt` in `src-tauri/` when editing Rust.

## Testing Guidelines
- Frontend currently relies on static/type checks (`pnpm check`).
- Rust tests should live near modules (`mod tests`) or in `src-tauri/tests/` for integration flows.
- Name tests by behavior, e.g., `registrar_item_remove_duplicata_consecutiva`.
- Validate both sides of changes: UI behavior and Rust command/data flow.

## Commit & Pull Request Guidelines
- Follow Conventional Commit style where possible (`fix:`, `feat:`, `chore:`).
- Keep commits focused and atomic; avoid mixing frontend and backend refactors without need.
- PRs should include: summary, affected paths, validation steps run, and screenshots/GIFs for UI changes.
- Link related issues/tasks and mention platform tested (e.g., Ubuntu/Kubuntu + Wayland/X11).

## Security & Configuration Tips
- Do not commit local DB files, secrets, or machine-specific absolute paths.
- Review `src-tauri/capabilities/default.json` and `tauri.conf.json` when adding new permissions.
