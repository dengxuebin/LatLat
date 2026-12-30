## 0.1.1 - Filter modes share Everything

- Everything mode searches the current pane folder recursively, as before.
- Current mode uses Everything's parent: search function to search only immediate children; subfolders are not traversed.
- Both modes share Everything filename matching and file-type syntax. Legacy semicolon-separated file-type queries are accepted and normalized to Everything's OR operator.
- Preserve the working embedded-result double-click behavior (Windows default Open) and native Windows Shell context menu (right-click, Apps key and Shift+F10).
- The standalone whole-PC Everything popup keeps its independent scope and compact context menu.

# Changelog

All notable LatLat project changes are recorded here.

## 2026-12-27 — Application identity migration (branch: `latlat/identity-migration`)

- Renamed the Cargo package and Windows executable to `latlat`; started the independent version sequence at `0.1.0`.
- Updated window classes, single-instance namespace, tray/taskbar labels, Explorer integration names, startup registration and session shortcut labels.
- Switched the updater feed and release package/executable naming to the LatLat repository.
- Changed settings writes to `latlat.ini`; when it is absent, an existing `grids.ini` is read as a fallback and left untouched.
- New saved sessions use `.latlat`; existing `.grids` and `.qdr` sessions remain readable.
- Updated the Windows build script and CI smoke-test names. The inherited icon remains temporary; a dedicated LatLat icon and release-publishing workflow are still pending.

## 2026-12-27 — Repository bootstrap

- Created the public `dengxuebin/LatLat` project repository.
- Imported the Grids 0.7.10 codebase and its Git commit history from upstream commit `68cf1761539bbcd473d67cc10a74c395721f62f8`.
- Retained the original MIT license and copyright notices.
- Added LatLat project documentation, development setup and roadmap.
- This bootstrap initially established documentation only; the identity migration is recorded above.
