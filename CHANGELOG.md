# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/), the project
adheres to [Semantic Versioning](https://semver.org/).

## [1.5.0] - 2026-12-14

### Added
- Modern dark frameless installer (.NET Framework, single-file, RU/EN) with
  previous-install detection, WinDivert stop-before-copy, and duplicate-shortcut cleanup.
- Native window dragging for the frameless titlebar.
- `THIRD-PARTY-NOTICES.md`, `CHANGELOG.md`, CI workflow.

### Fixed
- Cyrillic rendering in the installer (UTF-8 codepage).
- Language switcher layout / clipping at any DPI.
- Taskbar icon (BMP-based ICO).
- Dark scrollbars in expert mode.

## [1.4.0] - 2026-12-11

### Added
- Unified transparent titlebar/sidebar, circular animated power button,
  mode-switch animation, brand logo.

## [1.3.0] - 2026-12-11

### Added
- Frameless window with custom controls and animations.

## [1.0.0]

### Added
- Initial Tauri/Rust GUI for the zapret engine (simple/expert modes, RU/EN).