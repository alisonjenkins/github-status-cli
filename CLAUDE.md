# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A Rust-based terminal user interface (TUI) for monitoring GitHub's operational status. The application fetches unresolved incidents from the GitHub Status API and displays them in an interactive terminal interface built with ratatui.

## Common Commands

### Using Nix (Recommended)
```bash
nix build             # Build the project with Nix
nix run               # Build and run the application
nix develop           # Enter development shell with all tools
nix flake check       # Validate flake configuration
```

### Using Cargo
```bash
cargo build           # Build the project
cargo run             # Run the application
cargo build --release # Build optimized release binary
cargo check           # Check for compilation errors without building
```

### Testing and Quality
```bash
cargo test            # Run all tests
cargo clippy          # Run linter for code quality checks
cargo fmt             # Format code according to Rust style
```

## Development Environment

### Nix Flake

This project includes a Nix flake (`flake.nix`) that provides:

- **Reproducible builds**: All dependencies (including ALSA libraries) are managed by Nix
- **Development shell**: `nix develop` provides a complete development environment with:
  - Rust toolchain (rustc, cargo, rustfmt, clippy)
  - LSP support (rust-analyzer)
  - Build dependencies (pkg-config, alsa-lib)
  - Development tools (cargo-watch, cargo-edit)
- **Cross-platform**: Automatically handles platform-specific dependencies (ALSA on Linux, CoreAudio on macOS)

The flake defines:
- `packages.default`: The main application package
- `devShells.default`: Development environment with all tools

## Architecture

### Module Structure

The application is organized into seven main modules:

- **models.rs**: Serde-based data structures that map to the GitHub Status API response
  - `GitHubStatusResponse`: Root response containing page info, incidents, and components
  - `Incident`: Represents an unresolved GitHub incident with updates and metadata
  - `Component`: Represents GitHub service components with status tracking
  - `IncidentUpdate`: Individual status updates within an incident
  - All timestamps use `chrono::DateTime<Utc>` for proper timezone handling

- **api.rs**: HTTP client layer for fetching status data
  - Single function `fetch_github_status()` using reqwest with rustls-tls
  - Endpoint: `https://www.githubstatus.com/api/v2/summary.json`
  - Returns deserialized `GitHubStatusResponse` containing:
    - All GitHub service components with their current statuses
    - Active incidents and their updates
    - Scheduled maintenance windows
    - Overall system status indicator

- **cli.rs**: Command-line argument parsing using clap
  - `CliArgs` struct with derive macros
  - Flags: `--notify`, `--silent`, `--sound-file <PATH>`
  - Handles conflicting arguments (notify vs silent)

- **ui.rs**: Ratatui-based interface rendering
  - `App` struct maintains application state including:
    - Current and previous status data for change detection
    - View mode (Incidents or Components)
    - Selected item indices for both views
    - Notification manager instance
    - Status message with expiry time
  - Dual view modes: incidents view and components view
  - Split-pane layout: item list (left, 40%) and details view (right, 60%)
  - Color-coded statuses:
    - Incidents: critical (red), major (yellow), minor (blue)
    - Components: operational (green), degraded (yellow), outage (red), maintenance (blue)
  - Footer displays view mode, controls, refresh timer, notification status, and temporary status messages
  - Subscription indicators `[S]` shown next to subscribed items

- **change_detector.rs**: Status change detection logic
  - `StatusChange` and `ChangeType` enums for representing changes:
    - `IncidentResolved`: Incident no longer appears or has resolved_at timestamp
    - `IncidentImproved`: Status priority increased (investigating → identified → monitoring → resolved)
    - `ComponentRecovered`: Component status changed to operational
  - `detect_changes()` compares old and new responses to find positive changes
  - Priority-based status comparison for detecting improvements

- **notifications.rs**: Audible notification system
  - `NotificationManager` handles audio playback and subscription management
  - Uses rodio for cross-platform audio (ALSA on Linux, CoreAudio on macOS, WASAPI on Windows)
  - Graceful fallback to system beep if audio initialization fails
  - Subscription tracking with HashSets for O(1) lookup
  - 5-second cooldown to prevent notification spam
  - Supports custom WAV files via `--sound-file` flag

- **main.rs**: Application entry point and event loop
  - Parses CLI arguments with clap
  - Sets up terminal with crossterm backend
  - Tokio async runtime for concurrent API fetching and event handling
  - Auto-refresh every 60 seconds with manual refresh support
  - Event polling at 100ms intervals for responsive input
  - Change detection on every refresh (manual and automatic)
  - Keybinding routing based on view mode

### Key Design Patterns

**Async Architecture**: The app uses Tokio for asynchronous operations, allowing non-blocking API requests while maintaining UI responsiveness.

**State Management**: The `App` struct in ui.rs serves as the single source of truth for application state. Updates flow from API → App → UI rendering.

**Terminal Management**: Uses crossterm for raw mode terminal control and ratatui for widget-based rendering. The terminal is properly restored on exit via cleanup in main.rs.

## API Response Structure

The GitHub Status API (`/api/v2/summary.json`) returns a complete status summary with:

**Incidents**:
- Status values: investigating, identified, monitoring, resolved
- Impact levels: minor, major, critical
- Chronological incident updates with affected components
- Component status changes tracked per update

**Components** (11 total):
- Service components like "API Requests", "Git Operations", "Webhooks", etc.
- Status values: operational, degraded_performance, partial_outage, major_outage, under_maintenance
- Position field for ordering
- Description and metadata

**Overall Status**:
- Indicator: none, minor, major, critical
- Description: Current system-wide status message

When adding features that parse API data, note that many fields are optional (e.g., `resolved_at`, `monitoring_at`, `description`, `status`) and must be handled as `Option<T>`.

## User Controls

### View Management
- `c`: Toggle between incidents view and components view

### Navigation (Vim-style)
- `j` or `↓`: Next item (works in both views)
- `k` or `↑`: Previous item (works in both views)
- `gg`: Jump to first item (press `g` twice)
- `G`: Jump to last item
- `Ctrl-d`: Half page down (jump 5 items down)
- `Ctrl-u`: Half page up (jump 5 items up)

### Notifications
- `n`: Toggle notifications on/off globally
- `s`: Subscribe/unsubscribe to selected incident or component
- `S`: (Components view only) Subscribe to all broken (non-operational) components

### Actions
- `r`: Manual refresh (triggers change detection)
- `q`: Quit application

### Implementation Notes
- The `pending_g` flag in App tracks the first `g` press for the `gg` command
- Any key press other than a second `g` will reset `pending_g`
- UI refreshes every 100ms to show live countdown timers and status messages
- Navigation methods are duplicated for incidents and components (e.g., `next_incident()` and `next_component()`)
- Keybindings are routed based on `app.view_mode` in the main event loop
- Status messages auto-expire after 3 seconds using `Instant::now() + Duration::from_secs(3)`
- Components filtering: `get_filtered_components()` excludes placeholder components (those starting with "Visit www.githubstatus.com")
- Bulk subscription: `S` key (Shift+s) subscribes to all components where `status != "operational"` in components view only
- Footer help text dynamically changes based on view mode to show relevant controls

## Notification System Architecture

### Change Detection Flow
1. Before each refresh (manual or automatic), clone current status data to `previous_status_data`
2. Fetch new status data from API
3. Call `change_detector::detect_changes(old, new)` to identify positive changes
4. Call `app.handle_status_changes(changes)` to process changes:
   - Check if change affects a subscribed item
   - Play notification if enabled and subscribed
   - Display status message in footer

### Notification Manager Design
- **Audio Stream Lifecycle**: `OutputStream` and `OutputStreamHandle` are kept alive as Arc references in the manager
- **Graceful Degradation**: If audio fails to initialize, notifications are automatically disabled but the app continues running
- **Subscription Storage**: Uses `HashSet<String>` for O(1) subscription lookups by incident/component ID
- **Cooldown**: Tracks `last_notification` timestamp to enforce 5-second minimum between sounds

### Status Message System
- App stores `Option<(String, Instant)>` where Instant is the expiry time
- Footer rendering checks if current time < expiry before displaying message
- Messages are set for:
  - Subscription toggles ("Subscribed to: X", "Unsubscribed from: X")
  - Incident resolutions ("Incident resolved: X")
  - Status improvements ("Incident improved: X (investigating → identified)")
  - Component recoveries ("Component recovered: X (degraded_performance → operational)")
