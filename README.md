# Lucent Taskbar

> [!WARNING]
> **This project is unfinished. Please do not install it yet.**
> It is still under active development, features are incomplete and things may break. Check back later for a stable release.

A Windows taskbar application inspired by Apple's dock design, featuring liquid glass effects and widget integration. Built using the CleanGlass project structure.

![License: Apache 2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)
![Platform: Windows 10/11](https://img.shields.io/badge/platform-Windows_10%2F11-green.svg)
![Build Status](https://github.com/devdanny21/CleanGlass/actions/workflows/ci.yml/badge.svg)

## ✨ Features

- **Liquid Glass Effect**: Frosted transparency on the taskbar (framed by system tray)
- **Git Commit Tree Widget**: Auto-populated from your local repository's commit history using `git rev-list`
- **Calendar Widget**: Displays current date with month/year info
- **AI Usage Stats Dashboard**: Tracks AI model usage statistics (GPT-3.5, GPT-4o-mini, Claude)
- **Volume & Power Controls**: System controls for quick access
- **Seamless Integration**: Works alongside Windows taskbar (no fullscreen interruption)

## 🏗️ Project Structure

```
CleanGlass/
├── apps/                          # Main application
│   └── main/                      # Tauri 2 application
│       ├── Cargo.toml             # Rust dependencies
│       └── src/
│           ├── main.rs            # Application entry point
│           ├── state.rs           # State management
│           ├── ui.rs              # UI rendering logic
│           └── git.rs             # Git operations for commit tree
│   └── src-tauri/
│       └── renderer.html          # HTML widget interface (liquid glass)
├── README.md                      # This file
├── LICENSE                        # Apache License 2.0
└── CHANGELOG.md                   # Version history
```

## 🛠️ Prerequisites

1. **WebView2 Runtime**: Required for the webview component
   - Install via: https://developer.microsoft.com/en-us/microsoft-edge/webview-browser
   - Or enable WebView2 runtime through Windows 10/11 settings

2. **Git Repository** (Optional): For auto-populating commit tree data
   - The widget uses `git rev-list` to fetch local commit history

## 🔧 Building

```bash
# Build release version
cargo build --release

# Build debug version
cargo build
```

### Windows-Specific Notes

- WebView2 runtime is required for the webview renderer
- Use PowerShell for runtime installation:
  ```powershell
  Get-WebClient -Uri https://go.microsoft.com/fwlink/?linkid=2095364 | Invoke-WebRequest -Uri http://aka.ms/microsoft-edge-webview -outfile msedgewebviewruntime.msi
  ```

## 📁 Project Structure Details

### `apps/main/Cargo.toml`
Core Rust dependencies:
- **Tauri v2**: Application framework (WebView2 integration)
- **serde/serde_json**: JSON serialization for state
- **tokio/futures**: Async runtime and future handling
- **chrono**: Date/time management for calendar widget
- **git2**: Git operations for commit tree data

### `apps/main/src/main.rs`
Application entry point with:
- State initialization (`init_app_state()`)
- Pin app list configuration (VS Code, Chrome, Telegram)
- Git commit tree loading from local repo
- System tray setup (minimize/restore buttons)

### `apps/main/src/state.rs`
State management struct handling:
- Pinned applications with icons and shortcuts
- Open apps preview data
- AI usage statistics tracking
- Calendar widget state
- System controls (volume, power, mute)

### `apps/main/src/git.rs`
Git operations module providing:
- `load_git_commit_tree_data()`: Fetches commit history via `git rev-list --pretty=format: '%H|%s'`
- Fallback to sample data if no git repository found
- Keeps last 30 commits with hash deduplication

### `apps/main/src/ui.rs`
UI rendering logic for:
- Webview window creation
- Window properties (width: 1400px, height: 85px)
- Liquid glass effect styling in renderer.html

### `apps/main/src-tauri/renderer.html`
The widget interface featuring:
- Liquid glass backdrop filtering (blur: 20px)
- Git commit tree with hash ellipses (#000123)
- Interactive calendar grid
- AI usage stats dashboard
- System controls with volume slider

## 🎨 Design Principles (Apple-Inspired)

1. **Transparency**: Frosted glass effect using CSS backdrop-filter
2. **Color Palettes**: 
   - Git: #e94560 (red/pink accent)
   - Calendar: #4ecca3 (green/teal)
   - AI Stats: #9b59b6 (purple)
   - System Controls: #f1c40f (gold/yellow)

3. **Minimalism**: Clean layout with 24px padding, 14px text size
4. **Backdrop Blur**: blur(20px) for glass effect
5. **Responsive Grid**: auto-fit minmax(350px, 1fr)

## 📊 Git Commit Tree Widget

The widget displays your local repository's commits:

```bash
git rev-list --pretty=format: '%H|%s'
```

Format: `#XXXXXX commit message`

Features:
- Shows last 30 commits
- Deduplicates by short hash
- Newest commits first (reversed order)
- Auto-fills on application startup

## 🤖 AI Usage Dashboard

Tracks usage statistics from the Lucent dashboard:

- **Total Tokens Used**: 1.5M tokens across models
- **Average Response Time**: 245ms
- **Monthly Trend**: +12.5% increase

Monitored models:
- gpt-3.5-turbo (800k tokens)
- gpt-4o-mini (600k tokens)
- claude-sonnet (100k tokens)

## 📁 Widget Architecture

Each widget uses the same styling pattern:

```css
.widget {
    background: rgba(255, 255, 255, 0.06);
    backdrop-filter: blur(16px);
    border-radius: 14px;
    padding: 24px;
    border: 1px solid rgba(255, 255, 255, 0.08);
}
```

## 🚀 License

Apache License 2.0 - See LICENSE file for details

---

**⚡ Powered by my NVIDIA RTX 5070 and a local AI: [Ollama](https://ollama.com) running Qwen 3.5 (24B)**

**🤖 Generated with [Claude Code](https://claude.com/claude-code)**
