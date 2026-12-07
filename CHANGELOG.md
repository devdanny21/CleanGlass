# Changelog

All notable changes to this Lucent Taskbar project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial commit of Lucent Taskbar application
- Liquid glass effect on taskbar (framed by system tray)
- Git commit tree widget with auto-population from local repo
- Calendar widget showing current date/month/year
- AI usage statistics dashboard tracking model tokens and response times
- Volume, power buttons, and system controls widgets
- Seamless Windows taskbar integration (no fullscreen interruption)

### Architecture

- Project structure based on CleanGlass organization (`apps/`, `packages/`)
- Tauri v2 framework with minimal plugins for standalone taskbar
- Modular state management in `state.rs`
- HTML widget interface in `renderer.html` with backdrop-filter styling

### Design Features (Apple-Inspired)

- Frosted glass effect using CSS backdrop-filter: blur(20px)
- Color-coded accent colors per widget type
- Responsive grid layout (auto-fit minmax 350px, 1fr)
- Git commit hash ellipses (#XXXXXX) with message truncation
- Volume slider control in system controls widget

## [0.1.0] - 2026-12-05

### Initial Release

- Core taskbar application with pinned apps (VS Code, Chrome, Telegram)
- System tray integration with minimize/restore buttons
- Basic state management structure
- Sample commit tree data for non-repo environments

---

**🤖 Generated with [Claude Code](https://claude.com/claude-code)**
