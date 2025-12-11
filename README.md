# GitHub Status CLI

A terminal-based user interface for monitoring GitHub's operational status in real-time with audible notifications.

## Features

- **Dual View Modes**: Toggle between incidents view and components view
- **Real-time Monitoring**: Auto-refresh every 60 seconds with manual refresh option
- **Audible Notifications**: Get sound alerts when:
  - Components return to operational status
  - Incidents are resolved
  - Incident status improves (investigating → identified → monitoring → resolved)
- **Smart Subscriptions**: Subscribe to specific incidents or components for notifications
- **Vim-style Navigation**: Efficient keyboard controls for power users
- **Color-coded Status**: Instantly identify severity and status
- **Detailed Information**: View incident timelines and component details
- **Notification Cooldown**: 5-second cooldown prevents notification spam

## Installation

### Option 1: Using Nix (Recommended)

If you have [Nix](https://nixos.org/) with flakes enabled, you can build and run this project without any additional setup:

```bash
# Build the package
nix build

# Run directly
nix run

# Or install to your profile
nix profile install
```

The Nix flake automatically handles all dependencies (including ALSA libraries on Linux) for you.

#### Development Shell

Enter a development environment with all tools (Rust, cargo, rust-analyzer, clippy, etc.):

```bash
nix develop
```

This provides:
- Complete Rust toolchain (rustc, cargo, rustfmt, clippy)
- All build dependencies (pkg-config, alsa-lib, etc.)
- Development tools (cargo-watch, cargo-edit, rust-analyzer)

### Option 2: Using Cargo

#### Prerequisites

**Linux users**: Install audio development libraries before building:

```bash
# Debian/Ubuntu
sudo apt install pkg-config libasound2-dev

# Fedora/RHEL
sudo yum install pkgconfig alsa-lib-devel

# Arch Linux
sudo pacman -S pkg-config alsa-lib
```

**macOS/Windows**: No additional dependencies required.

#### Build

Make sure you have Rust installed. If not, install it from [rustup.rs](https://rustup.rs/).

```bash
cargo build --release
```

## Usage

### Basic Usage

```bash
cargo run
```

Or run the compiled binary:

```bash
./target/release/github-status-cli
```

### CLI Options

```bash
# Enable notifications at startup
./target/release/github-status-cli --notify

# Disable notifications (silent mode)
./target/release/github-status-cli --silent

# Use custom notification sound (WAV format)
./target/release/github-status-cli --sound-file path/to/sound.wav

# Enable notifications with custom sound
./target/release/github-status-cli --notify --sound-file assets/notification.wav

# Show help
./target/release/github-status-cli --help
```

## Controls

### View Management
- `c`: Toggle between incidents view and components view

### Navigation (Vim-style)
- `j` / `↓`: Navigate to next item
- `k` / `↑`: Navigate to previous item
- `gg`: Jump to first item (press `g` twice)
- `G`: Jump to last item
- `Ctrl-d`: Half page down
- `Ctrl-u`: Half page up

### Notifications
- `n`: Toggle notifications on/off
- `s`: Subscribe/unsubscribe to selected incident or component
- `S`: (Components view only) Subscribe to all broken components

### Actions
- `r`: Manually refresh status
- `q`: Quit application

## Notification System

### Subscription Workflow

**Individual subscription:**
1. Navigate to an incident or component using `j/k`
2. Press `s` to subscribe - you'll see a `[S]` indicator next to the item
3. Enable notifications with `n` if not already enabled
4. You'll receive sound alerts when the status changes positively

**Bulk subscription (Components view only):**
1. Switch to components view with `c`
2. Press `S` (Shift+s) to subscribe to all non-operational components
3. You'll receive a confirmation message with the count of subscribed components

### Status Message System

The footer displays temporary status messages (3 seconds) for:
- Subscription changes
- Incident resolutions
- Component recoveries
- Status improvements

### Custom Notification Sounds

Place a WAV file in the `assets/` directory and use the `--sound-file` flag:

```bash
./target/release/github-status-cli --sound-file assets/notification.wav
```

See [assets/README.md](assets/README.md) for recommended sound properties and resources.

## Data Source

This tool fetches data from the [GitHub Status API](https://www.githubstatus.com/api/v2/summary.json), which provides:
- Current status of all GitHub components
- Active incidents and their updates
- Scheduled maintenance windows

## Dependencies

- **ratatui**: Terminal UI framework
- **crossterm**: Cross-platform terminal manipulation
- **tokio**: Async runtime
- **reqwest**: HTTP client with rustls-tls
- **serde**: Serialization/deserialization
- **chrono**: Date and time handling
- **clap**: CLI argument parsing
- **rodio**: Cross-platform audio playback

## Troubleshooting

### Build Error: "Could not run pkg-config"

**Linux**: Install the required audio development libraries:

```bash
# Debian/Ubuntu
sudo apt install pkg-config libasound2-dev

# Fedora/RHEL
sudo yum install pkgconfig alsa-lib-devel

# Arch Linux
sudo pacman -S pkg-config alsa-lib
```

### Notifications Not Working

1. Check that notifications are enabled: Press `n` to toggle (status shown in footer)
2. Verify you're subscribed to an item: Press `s` on an incident/component to see `[S]` indicator
3. On Linux, ensure ALSA libraries are installed (see build error above)
4. If audio fails to initialize, the app will fall back to system beep

### Custom Sound File Not Playing

1. Ensure the file is in WAV format (not MP3 or other formats)
2. Check the file path is correct: `--sound-file path/to/file.wav`
3. Verify file permissions allow reading
4. If the file fails to load, the app falls back to system beep

## Architecture

For detailed architecture documentation and development guidance, see [CLAUDE.md](CLAUDE.md).
