# LatLat

**A modern, flexible multi-pane file manager for Windows.**

LatLat is an independent Windows desktop file-manager project derived from Grids. It aims to retain the strengths of native Windows Explorer views and file operations while building a more flexible pane-layout system, a complete theme system and reusable workspaces.

> **Project status: early development (0.1.0).** The application package, executable, window classes, single-instance namespace, Explorer integration labels and update feed now use the LatLat identity on the `latlat/identity-migration` branch. When no `latlat.ini` exists, LatLat can read an existing `grids.ini` beside the executable; it writes future settings to `latlat.ini` and leaves the original file untouched. Existing `.grids` and `.qdr` session files remain loadable; new sessions use `.latlat`. The inherited Grids application icon is temporary and will be replaced with LatLat branding. The freeform layout and complete theme system remain planned work.

[简体中文](README.zh-CN.md)

## Project goals

- **Truly flexible multi-pane layouts:** position and resize panes independently instead of being limited to shared column tracks.
- **Saved workspaces:** create, name, switch and restore layouts for different tasks.
- **A complete theme system:** built-in One Dark, Nord and Dracula themes, with import and export for custom themes.
- **Better navigation:** a visible Refresh button beside the address bar, while retaining F5.
- **Native Windows file management:** preserve Explorer views, context menus, drag and drop, copy, move, rename and undo behaviour.

These are project goals, not claims that the features are already implemented. See the [roadmap](ROADMAP.md).

## Current code baseline

- Source: [`efww/grids`](https://github.com/efww/grids)
- Imported baseline: Grids 0.7.10
- Imported commit: [`68cf176`](https://github.com/efww/grids/commit/68cf1761539bbcd473d67cc10a74c395721f62f8)
- LatLat development version: `0.1.0`
- Technology: Rust and the Windows API, with native Windows Explorer views.

The current layout engine remains the inherited columns-first Grids model; it is not yet the freeform layout planned for LatLat.

## Development

See [Development Setup](docs/DEVELOPMENT.md) for cloning LatLat, configuring the original Grids repository as a local Git `upstream` remote, and building the Windows application.

## Project documents

- [Roadmap](ROADMAP.md)
- [Changelog](CHANGELOG.md)
- [Development Setup](docs/DEVELOPMENT.md)

## License and attribution

LatLat currently derives from the [Grids](https://github.com/efww/grids) codebase. The original MIT license and copyright notices are retained in [LICENSE](LICENSE). Continue to comply with that license when modifying, redistributing or publishing derived code.

LatLat is an independently developed repository, not a GitHub Fork of Grids; however, this repository preserves the Git commit history imported from the original project. For the upstream project, see [efww/grids](https://github.com/efww/grids).
