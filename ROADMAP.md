# LatLat Roadmap

This roadmap describes the intended direction of LatLat. Items marked **Planned** are goals, not features that are already implemented.

## Product direction

LatLat is an independent Windows multi-pane file manager derived from the Grids codebase. The goal is to retain the practical strengths of native Windows Explorer views and file operations while building a more flexible layout system and a richer visual theme system.

## Stage 0 — Repository foundation

**Status: Complete**

- [x] Create the public `dengxuebin/LatLat` repository.
- [x] Import the Grids source and its Git history.
- [x] Retain the upstream MIT license and copyright notices.
- [x] Establish the LatLat project description, development notes and roadmap.
- [ ] Configure the local `upstream` Git remote in each developer's working copy.

## Stage 1 — Independent application identity

**Status: In progress**

Move from inherited Grids identity to a distinct LatLat application identity as one coordinated change.

- [x] Rename the Cargo package and generated executable to `latlat` (version `0.1.0`).
- [x] Update the window classes, single-instance namespace, IPC identifiers and user-facing app identity.
- [x] Write application settings to `latlat.ini` beside the executable.
- [x] Read legacy `grids.ini` as a fallback when `latlat.ini` is absent; leave the original file untouched.
- [x] Update Explorer integration labels/registry keys, startup registration name, tray/taskbar identity and session shortcut labels. Existing Grids registry entries are intentionally not deleted.
- [x] Point update checks and LatLat release asset naming to `dengxuebin/LatLat`.
- [x] Update the local build script and Windows CI executable names.
- [x] Add a tag-triggered release workflow that builds `latlat.exe`, publishes `latlat-v<version>-x64.zip` and generates `SHA256SUMS.txt` for the updater.
- [ ] Replace the inherited application icon with LatLat branding.

## Stage 2 — Flexible pane layout system

**Status: Planned**

The inherited Grids layout is columns-first: columns share full-height tracks, while rows can be independently divided within each column. LatLat is intended to go beyond that model.

- [ ] Design a freeform workspace in which panes can be positioned and resized independently.
- [ ] Support unequal pane sizes and deliberate offsets rather than requiring every pane to align to shared full-height columns.
- [ ] Add useful alignment guides, snapping and safe resize constraints.
- [ ] Prevent accidental pane overlap or inaccessible panes while preserving the ability to create intentionally asymmetric layouts.
- [ ] Save, name, switch and restore layouts.
- [ ] Make layout persistence robust across window resizing and monitor/DPI changes.

## Stage 3 — Complete theme system

**Status: Planned**

- [ ] Replace the current small set of light/dark palettes and selection accents with full application themes.
- [ ] Provide built-in themes such as One Dark, Nord and Dracula.
- [ ] Support custom theme files, import and export.
- [ ] Define all relevant UI colours consistently: backgrounds, surfaces, borders, text, muted text, selection, focus, warnings and status states.
- [ ] Keep readable contrast and Windows high-contrast accessibility support.

## Stage 4 — Navigation and pane usability

**Status: Planned**

- [ ] Add a visible Refresh icon beside the address bar, with tooltip `Refresh (F5)`.
- [ ] Keep F5 as the keyboard shortcut and refresh the active pane.
- [ ] Review toolbar spacing and responsive behaviour at narrow pane widths.
- [ ] Preserve familiar Explorer interactions and native Windows file operations.

## Stage 5 — Compatibility and quality

**Status: Planned**

- [ ] Verify copy, move, rename, drag-and-drop, context menus, undo and shell integration.
- [ ] Verify Everything integration when Everything is installed and running.
- [ ] Add regression tests for layout persistence, settings migration and multi-monitor behaviour.
- [ ] Establish repeatable Windows x64 build and release checks.

## Versioning policy

LatLat will use its own three-part version sequence, beginning with `0.1.0` for the first LatLat-branded development release. Versions before `1.0.0` are pre-release development versions; `1.0.0` will indicate the first stable LatLat release.

The Rust package and generated binary are now named `latlat` at version `0.1.0`. New named sessions use `.latlat`; the reader continues to accept legacy `.grids` and `.qdr` sessions. The inherited application icon and a dedicated release-publication workflow remain to be completed.
