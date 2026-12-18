# Simple Task Manager (STM)

A fast, light Windows Task Manager replacement. Tauri 2, Rust (edition 2024), React 19, TypeScript.

## Code style

- Readable names: `service`, not `svc` or `s`. No single-letter names, including closures, generics in app code and loop variables.
- Readability comes before performance. Optimise only what was measured to be slow, and keep it easy to follow.
- Avoid deep nesting. Split steps into small, well-named functions.
- Comments are terse and only where the code cannot speak for itself: Windows quirks, `SAFETY:` notes, non-obvious choices.
- Comments say what something does. They are not a journal: no history, no reasoning about past attempts, no essays.
- One responsibility per file. No `utils`, `helpers` or `misc` files.

## Product rules

- Usable within 1 second of Ctrl+Shift+Esc.
- No webview and no sampling while the window is closed, unless a recording is running.
- The interface never waits on slow data. Names, icons and GPU usage may arrive late.
- Recording is always started and stopped by the user. App monitoring starts from Processes only.
- Startup apps and Services are view-only.
- Never end a critical system process.
- Only a copy in Program Files may start as administrator without asking. Other programs could replace it anywhere else.

## Layout

- `crates/system_monitor`: reads Windows. No Tauri. All `unsafe` lives in `src/windows_api/`.
- `src-tauri`: thin adapter. Background sampler, shortcut hook, window lifecycle, recordings, commands.
- `src`: React app. Every `invoke` goes through `src/backend/`. shadcn components live in `src/components/ui/`.

## Frontend

- React + Vite with bun. Biome for lint and format.
- TanStack Router (screens), Query (one-off requests), Table + Virtual (process lists), Pacer (search), Hotkeys (shortcuts).
- Live samples go to Zustand, not Query. Zod checks one-off responses and saved settings, not live samples.
- Live values change without animation, because it costs CPU every second. Only the large Performance graph glides.

## Commands

```
bun install
bun run tauri dev
bun run check
bun run typecheck
bun run test
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
