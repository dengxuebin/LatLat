#!/usr/bin/env python3
"""Apply the pinned Trimp portable_standard patch to a clean sniplite checkout."""
from __future__ import annotations
import argparse
import shutil
import sys
from pathlib import Path

BASE_COMMIT = "7f5091422ee90d7b1c79917d38185f585f0d0da8"

def replace(root: Path, rel: str, old: str, new: str, expected: int) -> None:
    path = root / rel
    if not path.is_file():
        raise FileNotFoundError(f"Required upstream file missing: {rel}")
    text = path.read_text(encoding="utf-8")
    count = text.count(old)
    if count == 0 and new in text:
        return
    if count != expected:
        raise RuntimeError(f"{rel}: expected {expected} occurrence(s), found {count}: {old[:90]!r}")
    backup = path.with_suffix(path.suffix + ".trimp-upstream.bak")
    if not backup.exists():
        shutil.copy2(path, backup)
    path.write_text(text.replace(old, new), encoding="utf-8", newline="")

def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("source", type=Path)
    root = ap.parse_args().source.resolve()
    if not (root / "build.zig").is_file() or not (root / "src/version.zig").is_file():
        print("Not a sniplite source tree", file=sys.stderr)
        return 2
    build = (root / "build.zig").read_text(encoding="utf-8")
    if "const Edition = enum { installer, portable_full, portable_standard, portable_extreme };" not in build:
        print("Pinned sniplite build graph changed; refusing unsafe patch", file=sys.stderr)
        return 3

    patches = [
      ("build.zig", ".ocr = edition == .installer or edition == .portable_full,", ".ocr = edition == .installer or edition == .portable_full or edition == .portable_standard,", 1),
      ("build.zig", 'const file = if (edition == .installer) "sniplite.exe" else b.fmt("sniplite_{s}_{s}.exe", .{ version.number, @tagName(edition) });', 'const file = if (edition == .installer) "sniplite.exe" else if (edition == .portable_standard) b.fmt("trimp_{s}_portable_standard.exe", .{version.number}) else b.fmt("sniplite_{s}_{s}.exe", .{ version.number, @tagName(edition) });', 1),
      ("build.zig", 'const app = b.addExecutable(.{\n        .name = "sniplite",', 'const app = b.addExecutable(.{\n        .name = if (edition == .portable_standard) "trimp" else "sniplite",', 1),
      ("build.zig", 'if (edition == .installer) "sniplite" else b.fmt("sniplite {s}", .{@tagName(edition)})', 'switch (edition) { .portable_standard => "Trimp", .installer => "sniplite", else => b.fmt("sniplite {s}", .{@tagName(edition)}) }', 1),
      ("src/version.zig", "pub const major = 2;", "pub const major = 0;", 1),
      ("src/version.zig", "pub const minor = 0;", "pub const minor = 2;", 1),
      ("src/version.zig", 'pub const number = if (patch == 0) std.fmt.comptimePrint("{d}.{d}", .{ major, minor }) else std.fmt.comptimePrint("{d}.{d}.{d}", .{ major, minor, patch });', 'pub const number = std.fmt.comptimePrint("{d}.{d}.{d}", .{ major, minor, patch });', 1),
      ("src/core/config.zig", 'pub const product = "sniplite " ++ version;', 'pub const product = "Trimp " ++ version;', 1),
      ("src/core/config.zig", "ocr_engine: u8 = 0,", "ocr_engine: u8 = 1,", 1),
      ("src/core/config.zig", 'const prefix = if (rule < 2) "sniplite_"', 'const prefix = if (rule < 2) "trimp_"', 1),
      ("src/platform/windows/win_config.c", "sniplite.ini", "trimp.ini", 9),
      ("src/platform/windows/win_config.c", r"\\sniplite", r"\\Trimp", 2),
      ("src/platform/windows/win_config.c", "sniplite-next.path", "trimp-next.path", 2),
      ("src/platform/windows/win_config.c", "sniplite-next.ini", "trimp-next.ini", 1),
      ("src/platform/windows/win_main.c", 'L"sniplite"', 'L"Trimp"', 3),
      ("src/platform/windows/win_main.c", "sniplite_next", "trimp_next", 1),
      ("src/platform/windows/win_main.c", "sniplite-next", "trimp", 2),
      ("src/platform/windows/win_main.c", "sniplite.lnk", "trimp.lnk", 2),
      ("src/platform/windows/win_preferences.c", 'L"sniplite"', 'L"Trimp"', 1),
      ("src/platform/windows/win_preferences.c", "sniplite_next.prefs", "trimp.prefs", 1),
      ("src/platform/windows/win_http.c", 'WinHttpOpen(L"sniplite"', 'WinHttpOpen(L"Trimp"', 2),
      ("src/platform/windows/sniplite.rc", 'CAPTION "sniplite"', 'CAPTION "Trimp"', 1),
      ("src/platform/windows/sniplite.rc", 'VALUE "ProductName", "sniplite"', 'VALUE "ProductName", "Trimp"', 1),
    ]
    for rel, old, new, n in patches:
        replace(root, rel, old, new, n)

    core = root / "src/core/labels.tsv"
    old = core.read_text(encoding="utf-8")
    updated = old.replace("sniplite.ini", "trimp.ini")
    rows = []
    for row in updated.splitlines(keepends=True):
        if row.split("\t", 1)[0] == "hotkey_priority_hint":
            row = row.replace("sniplite", "Trimp")
        rows.append(row)
    result = "".join(rows)
    if result != old:
        backup = core.with_suffix(core.suffix + ".trimp-upstream.bak")
        if not backup.exists(): shutil.copy2(core, backup)
        core.write_text(result, encoding="utf-8", newline="")

    win = root / "src/platform/windows/labels.tsv"
    old = win.read_text(encoding="utf-8")
    rows = []
    for row in old.splitlines(keepends=True):
        if "\t" in row:
            key, values = row.split("\t", 1)
            if key in ("sniplite Preferences", "Invalid arguments. Run sniplite --help."):
                values = values.replace("sniplite", "Trimp")
                row = key + "\t" + values
        rows.append(row)
    result = "".join(rows)
    if result != old:
        backup = win.with_suffix(win.suffix + ".trimp-upstream.bak")
        if not backup.exists(): shutil.copy2(win, backup)
        win.write_text(result, encoding="utf-8", newline="")

    # Copy Trimp-only UI, config, and Windows GGUF OCR integration over the
    # pristine pinned sniplite source after its portable_standard branding patch.
    overlays = (
        "include/snip_core.h",
        "src/core/config.zig",
        "src/core/ini.zig",
        "src/core/labels.tsv",
        "src/edition_test.zig",
        "src/capture/ocr_http.zig",
        "src/main.zig",
        "src/record_controls_test.zig",
        "src/ui/views/preferences.zig",
        "src/platform/windows/win_platform.h",
        "src/platform/windows/win_offline.c",
        "src/platform/windows/win_ocr.c",
        "src/platform/windows/ocr/online.h",
        "src/platform/windows/win_preferences.c",
    )
    overlay_root = Path(__file__).resolve().parent / "overlay"
    for rel in overlays:
        source = overlay_root / rel
        destination = root / rel
        if not source.is_file() or not destination.is_file():
            raise FileNotFoundError(f"Missing Trimp overlay source or destination: {rel}")
        shutil.copy2(source, destination)

    (root / ".trimp-patched").write_text(BASE_COMMIT + "\nTrimp portable_standard 0.2.0\n", encoding="ascii")
    print("Trimp portable_standard source patch applied.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
