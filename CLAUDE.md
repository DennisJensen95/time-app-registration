# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
# Install Dioxus CLI (required once)
curl -sSL http://dioxus.dev/install.sh | sh

# Install npm dependencies (required once)
npm install

# Compile Tailwind CSS (run in separate terminal)
npm run tailwind

# Serve for development (web)
dx serve --platform web

# Build for release
npm run tailwind:build && dx build --release
```

The app runs on port 3000 by default (configured in Dioxus.toml).

### Development Workflow
1. Run `npm run tailwind` in one terminal (watches for CSS changes)
2. Run `dx serve` in another terminal (serves the app with hot reload)

## Architecture

This is a Dioxus 0.7 fullstack Rust application - a **time tracking app** that lets users track time spent on 4 categories: Sales, Marketing, Engineering, and Product.

### Project Structure
- `src/main.rs` - Entry point, defines routes and App component
- `src/models.rs` - Category enum, TimeEntry, DailySummary data types
- `src/db.rs` - SQLite database functions (server-side only)
- `src/server.rs` - Server functions for timer start/stop, entries, summaries
- `src/views/` - Route components (Home, Navbar)
- `src/components/` - UI components (TimeTracker, EntriesList, DailySummaryView)
- `assets/` - Static assets and stylesheets

### Database
SQLite database stored at `~/.time-registration/data.db`. The db module only compiles for non-wasm targets (server-side).

### Server Functions
Use `#[server]` macro for async functions that run on server. Client calls them like regular async functions - Dioxus handles HTTP transport.

### Key Components
- **TimeTracker**: Timer with category selector, start/stop button
- **DailySummaryView**: Progress bars showing percentage breakdown per category
- **EntriesList**: Table of all time entries with delete capability

## Dioxus 0.7 Key Points

- `cx`, `Scope`, and `use_state` are removed - use `use_signal` for state
- Components are functions annotated with `#[component]`
- Use `rsx!` macro for UI, `asset!` macro for static files
- Signals: call like function for clone (`count()`), `.read()` for ref, `.write()` for mutation
- For async data, use `use_resource` (client) or `use_server_future` (SSR/hydration)
