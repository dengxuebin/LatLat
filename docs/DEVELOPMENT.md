# Development Setup

LatLat is developed in this repository. The original Grids repository is kept as an upstream reference so that useful fixes can be reviewed and selectively adopted.

## Clone LatLat

```bash
git clone https://github.com/dengxuebin/LatLat.git
cd LatLat
```

## Add the original Grids repository as upstream

Run these commands from the LatLat working directory:

```bash
git remote add upstream https://github.com/efww/grids.git
git fetch upstream
git remote -v
```

The expected remotes are:

- `origin` — `https://github.com/dengxuebin/LatLat.git` (our project)
- `upstream` — `https://github.com/efww/grids.git` (the original project)

If an `upstream` remote already exists, update it instead of adding a duplicate:

```bash
git remote set-url upstream https://github.com/efww/grids.git
git fetch upstream
```

Do not merge upstream changes blindly. Review the upstream commits and diffs first, then cherry-pick or merge only the changes that are compatible with LatLat's architecture and goals.

## Current baseline

The initial LatLat repository was imported from Grids at commit:

`68cf1761539bbcd473d67cc10a74c395721f62f8` (Grids 0.7.10).

The import retains the Git history. The `latlat/identity-migration` branch introduces the LatLat executable name and version, app/window identifiers, Windows integration labels, settings filename and updater endpoint. Settings are written to `latlat.ini`; if that file is absent, the program reads legacy `grids.ini` without changing it. Existing `.grids` and `.qdr` session files remain readable, while newly saved sessions use `.latlat`. The inherited application icon is still temporary. A tag-triggered workflow now publishes the updater-compatible release assets when a tag matches the Cargo package version. See [the roadmap](../ROADMAP.md).

## Build environment

The current codebase is a Rust application using the Windows API. Use the checked-in `build.cmd` as the baseline build entry point and consult `Cargo.toml` for the dependency and target details. A successful local build has not yet been certified as a LatLat-branded release.
