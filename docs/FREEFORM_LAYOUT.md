# Freeform pane layout design

## Decision

LatLat should move from the inherited columns-first ratios to a **recursive binary split tree** (BSP-style workspace). It is a better fit than storing unrelated floating-point rectangles: every split produces two adjoining regions, so the layout remains tiled without overlaps or gaps when a divider moves.

This is a staged design and implementation note. The recursive tree model, versioned session serialization, pixel geometry, splitter hit-testing and drag handling are now connected to the executable. `Ctrl+Alt+Num+` splits the active pane left-right; `Ctrl+Alt+Num*` splits it top-bottom. Existing Explorer view windows are retained when a new pane is added. The feature is still under CI and Windows interaction validation; pane closing/merging, alignment snapping and full mixed-DPI verification remain outstanding.

## Model

A workspace is a tree:

- `Leaf(slot)` represents one Explorer pane.
- `Split(axis, ratio, first, second)` divides its parent rectangle into two adjoining child rectangles.
- `axis` is horizontal or vertical; `ratio` is a normalized integer split point (basis points, 0–10,000), not a pixel position.

The root occupies the full content area. Rectangles are derived recursively from the current client size and DPI; they are not persisted as screen pixels. A T-junction is a normal result of nested splits: one side of a split can be further divided while the other side remains a single pane.

## Interaction

1. Split any pane horizontally or vertically. The new pane takes the adjacent half; the current pane remains in its original side. The first implementation exposes this as `Ctrl+Alt+Num+` (left-right) and `Ctrl+Alt+Num*` (top-bottom).
2. Drag a split boundary to change that split node's ratio. Only the two subtrees on either side of that boundary move.
3. Double-click a boundary to equalize that split.
4. Drag a pane onto another pane to swap their leaf slots; do not recreate their Explorer views unless the operation explicitly changes the destination.
5. Add panes by splitting a selected leaf. The tree core can collapse a leaf into its sibling subtree, but the close/merge-pane UI action is not implemented yet.
6. Provide alignment guides and snapping as an optional aid, not as a constraint that forces shared full-height columns.

The minimum size is enforced recursively. A split ratio cannot be moved past the point where either child subtree would make one of its leaves narrower or shorter than the minimum pane size at the current DPI.

## Migration and persistence

- Keep legacy `cols`, `colr` and `rowr` parsing. When an old session has no tree, convert its columns and per-column rows into an equivalent split tree.
- New LatLat sessions save a versioned `layout_tree` representation. The tree stores split axes, integer ratios and leaf slot IDs; it never stores monitor pixel coordinates.
- `latlat.ini` and named `.latlat` sessions now write the versioned tree as `layout_tree=v1:<tree>`; split ratios are normalized and no monitor pixel positions are stored.
- `Session::swap_slots`, `reorder`, tabs and pane removal must preserve the tree-to-slot mapping.
- Invalid, duplicated, out-of-range or over-deep trees must be rejected safely and fall back to the last valid layout or a single-pane default; never silently produce overlapping panes.

## Implementation sequence

1. Add a pure tree model with validation, rectangle derivation, split, collapse, move-divider and legacy-grid conversion tests.
2. Make `Session` read and write the versioned tree while retaining the current grid fields for backward compatibility.
3. Replace geometry lookup, pane placement, splitter hit-testing and drag handling with tree-derived rectangles.
4. Adapt layout presets and keyboard commands to build a tree (presets remain quick starting points, not the only layouts).
5. Test add/remove/reorder, tabs, save/load, 1–16 panes, narrow panes, monitor/DPI changes, high contrast and session migration.
6. Only then make tree layouts the default and consider removing the legacy grid writer; keep the old reader indefinitely for old sessions.

## Acceptance criteria

- A left pane can be half-height while the right pane remains full-height, and the converse.
- A pane can be split within another split region to create T-junctions without moving unrelated panes.
- Dragging a divider changes only its own split subtree and never creates a hole or overlap.
- Reopening a session on a different window size or DPI preserves the relative arrangement.
- Old `.grids`, `.qdr` and LatLat grid sessions open with the same visible pane arrangement.
- Every visible pane remains keyboard reachable and has a stable slot for its path, tabs, view settings and per-pane preferences.
