#![allow(dead_code)]

// The next-generation pane layout model. This is a pure, tested geometry core;
// panes are still placed by the legacy grid until the UI migration is completed.

use std::collections::HashSet;

const BASIS: u32 = 10_000;
const MAX_PANES: usize = 16;
const MAX_DEPTH: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Axis {
    Vertical,   // first child left, second child right
    Horizontal, // first child top, second child bottom
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Node {
    Leaf(u8),
    Split {
        axis: Axis,
        ratio: u16,
        first: Box<Node>,
        second: Box<Node>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LayoutTree {
    root: Node,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NormRect {
    pub(crate) left: u16,
    pub(crate) top: u16,
    pub(crate) right: u16,
    pub(crate) bottom: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PixelRect {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) right: i32,
    pub(crate) bottom: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SplitRect {
    /// Branch path from the root: 0 = first child, 1 = second child, most-significant bit first.
    pub(crate) path: u32,
    pub(crate) depth: u8,
    pub(crate) axis: Axis,
    pub(crate) parent: PixelRect,
    pub(crate) divider: PixelRect,
    pub(crate) min_first: i32,
    pub(crate) min_second: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TreeError {
    InvalidSlot,
    DuplicateSlot,
    UnknownSlot,
    TooManyPanes,
    InvalidRatio,
    CannotRemoveLastPane,
    InvalidTree,
    InvalidFormat,
}

impl LayoutTree {
    pub(crate) fn single(slot: u8) -> Result<Self, TreeError> {
        if slot as usize >= MAX_PANES {
            return Err(TreeError::InvalidSlot);
        }
        Ok(Self { root: Node::Leaf(slot) })
    }

    pub(crate) fn pane_count(&self) -> usize {
        fn count(n: &Node) -> usize {
            match n {
                Node::Leaf(_) => 1,
                Node::Split { first, second, .. } => count(first) + count(second),
            }
        }
        count(&self.root)
    }

    pub(crate) fn contains(&self, slot: u8) -> bool {
        fn has(n: &Node, slot: u8) -> bool {
            match n {
                Node::Leaf(k) => *k == slot,
                Node::Split { first, second, .. } => has(first, slot) || has(second, slot),
            }
        }
        has(&self.root, slot)
    }

    pub(crate) fn validate(&self) -> bool {
        fn visit(n: &Node, depth: usize, seen: &mut HashSet<u8>) -> bool {
            if depth > MAX_DEPTH {
                return false;
            }
            match n {
                Node::Leaf(k) => (*k as usize) < MAX_PANES && seen.insert(*k),
                Node::Split { ratio, first, second, .. } => {
                    *ratio > 0
                        && (*ratio as u32) < BASIS
                        && visit(first, depth + 1, seen)
                        && visit(second, depth + 1, seen)
                }
            }
        }
        let mut seen = HashSet::new();
        visit(&self.root, 0, &mut seen)
            && !seen.is_empty()
            && seen.len() <= MAX_PANES
            && seen.iter().all(|slot| (*slot as usize) < seen.len())
    }

    /// Split one leaf; the existing pane stays in the first region and the new slot occupies the second.
    pub(crate) fn split_leaf(&mut self, slot: u8, new_slot: u8, axis: Axis, ratio: u16) -> Result<(), TreeError> {
        if new_slot as usize >= MAX_PANES || slot as usize >= MAX_PANES {
            return Err(TreeError::InvalidSlot);
        }
        if self.contains(new_slot) {
            return Err(TreeError::DuplicateSlot);
        }
        if !self.contains(slot) {
            return Err(TreeError::UnknownSlot);
        }
        if ratio == 0 || ratio as u32 >= BASIS {
            return Err(TreeError::InvalidRatio);
        }
        if self.pane_count() >= MAX_PANES {
            return Err(TreeError::TooManyPanes);
        }
        fn replace(n: &mut Node, slot: u8, new_slot: u8, axis: Axis, ratio: u16) -> bool {
            match n {
                Node::Leaf(k) if *k == slot => {
                    *n = Node::Split {
                        axis,
                        ratio,
                        first: Box::new(Node::Leaf(slot)),
                        second: Box::new(Node::Leaf(new_slot)),
                    };
                    true
                }
                Node::Leaf(_) => false,
                Node::Split { first, second, .. } => {
                    replace(first, slot, new_slot, axis, ratio) || replace(second, slot, new_slot, axis, ratio)
                }
            }
        }
        if replace(&mut self.root, slot, new_slot, axis, ratio) && self.validate() {
            Ok(())
        } else {
            Err(TreeError::InvalidTree)
        }
    }

    /// Collapse the parent of a leaf, letting its sibling subtree occupy the whole parent rectangle.
    pub(crate) fn remove_leaf(&mut self, slot: u8) -> Result<(), TreeError> {
        if !self.contains(slot) {
            return Err(TreeError::UnknownSlot);
        }
        if self.pane_count() <= 1 {
            return Err(TreeError::CannotRemoveLastPane);
        }
        fn remove(n: Node, slot: u8) -> Result<Option<Node>, TreeError> {
            match n {
                Node::Leaf(k) => {
                    if k == slot { Ok(None) } else { Ok(Some(Node::Leaf(k))) }
                }
                Node::Split { axis, ratio, first, second } => {
                    match remove(*first, slot)? {
                        None => return Ok(Some(*second)),
                        Some(first) => match remove(*second, slot)? {
                            None => return Ok(Some(first)),
                            Some(second) => Ok(Some(Node::Split { axis, ratio, first: Box::new(first), second: Box::new(second) })),
                        },
                    }
                }
            }
        }
        let Some(root) = remove(self.root.clone(), slot)? else {
            return Err(TreeError::CannotRemoveLastPane);
        };
        self.root = root;
        fn compact(n: &mut Node, removed: u8) {
            match n {
                Node::Leaf(slot) if *slot > removed => *slot -= 1,
                Node::Leaf(_) => {}
                Node::Split { first, second, .. } => {
                    compact(first, removed);
                    compact(second, removed);
                }
            }
        }
        compact(&mut self.root, slot);
        if self.validate() { Ok(()) } else { Err(TreeError::InvalidTree) }
    }

    /// Find the nearest ancestor divider adjoining a pane in the requested direction.
    /// Positive direction means the pane is in the first child; negative means it is in the second.
    pub(crate) fn nudge_target(&self, slot: u8, axis: Axis, direction: i32) -> Option<(u32, u8)> {
        if direction == 0 || !self.contains(slot) {
            return None;
        }
        fn has(n: &Node, slot: u8) -> bool {
            match n {
                Node::Leaf(k) => *k == slot,
                Node::Split { first, second, .. } => has(first, slot) || has(second, slot),
            }
        }
        fn find(n: &Node, slot: u8, axis: Axis, direction: i32, path: u32, depth: u8) -> Option<(u32, u8)> {
            let Node::Split { axis: split_axis, first, second, .. } = n else { return None };
            let in_first = has(first, slot);
            let in_second = has(second, slot);
            if in_first {
                if let Some(found) = find(first, slot, axis, direction, path << 1, depth + 1) {
                    return Some(found);
                }
            } else if in_second {
                if let Some(found) = find(second, slot, axis, direction, (path << 1) | 1, depth + 1) {
                    return Some(found);
                }
            } else {
                return None;
            }
            ((*split_axis == axis) && ((direction > 0 && in_first) || (direction < 0 && in_second)))
                .then_some((path, depth))
        }
        find(&self.root, slot, axis, direction.signum(), 0, 0)
    }

    /// Change one split. path=false descends into the first child; path=true into the second.
    pub(crate) fn set_ratio(&mut self, path: &[bool], ratio: u16) -> Result<(), TreeError> {
        if ratio == 0 || ratio as u32 >= BASIS {
            return Err(TreeError::InvalidRatio);
        }
        fn set(n: &mut Node, path: &[bool], ratio: u16) -> bool {
            match n {
                Node::Leaf(_) => false,
                Node::Split { ratio: r, first, second, .. } if path.is_empty() => {
                    *r = ratio;
                    true
                }
                Node::Split { first, .. } if !path[0] => set(first, &path[1..], ratio),
                Node::Split { second, .. } => set(second, &path[1..], ratio),
            }
        }
        if set(&mut self.root, path, ratio) && self.validate() {
            Ok(())
        } else {
            Err(TreeError::UnknownSlot)
        }
    }

    pub(crate) fn swap_slots(&mut self, a: u8, b: u8) -> Result<(), TreeError> {
        if a as usize >= MAX_PANES || b as usize >= MAX_PANES {
            return Err(TreeError::InvalidSlot);
        }
        if !self.contains(a) || !self.contains(b) {
            return Err(TreeError::UnknownSlot);
        }
        fn swap(n: &mut Node, a: u8, b: u8) {
            match n {
                Node::Leaf(k) if *k == a => *k = b,
                Node::Leaf(k) if *k == b => *k = a,
                Node::Leaf(_) => {}
                Node::Split { first, second, .. } => { swap(first, a, b); swap(second, a, b); }
            }
        }
        swap(&mut self.root, a, b);
        Ok(())
    }

    /// Re-label leaves when session slots are reordered. order[new_slot] = old_slot.
    pub(crate) fn reorder_slots(&mut self, order: &[u8]) -> Result<(), TreeError> {
        if order.len() != MAX_PANES {
            return Err(TreeError::InvalidTree);
        }
        let mut inverse = [0u8; MAX_PANES];
        let mut seen = [false; MAX_PANES];
        for (new_slot, &old_slot) in order.iter().enumerate() {
            let old = old_slot as usize;
            if old >= MAX_PANES || seen[old] {
                return Err(TreeError::InvalidTree);
            }
            seen[old] = true;
            inverse[old] = new_slot as u8;
        }
        fn map(n: &mut Node, inverse: &[u8; MAX_PANES]) {
            match n {
                Node::Leaf(slot) => *slot = inverse[*slot as usize],
                Node::Split { first, second, .. } => {
                    map(first, inverse);
                    map(second, inverse);
                }
            }
        }
        map(&mut self.root, &inverse);
        self.validate().then_some(()).ok_or(TreeError::InvalidTree)
    }

    /// Compact, versioned by the containing session key: L<slot> or V/H<ratio>(<first>,<second>).
    pub(crate) fn encode(&self) -> String {
        fn write(n: &Node, out: &mut String) {
            match n {
                Node::Leaf(slot) => out.push_str(&format!("L{slot}")),
                Node::Split { axis, ratio, first, second } => {
                    out.push(match axis { Axis::Vertical => 'V', Axis::Horizontal => 'H' });
                    out.push_str(&ratio.to_string());
                    out.push('(');
                    write(first, out);
                    out.push(',');
                    write(second, out);
                    out.push(')');
                }
            }
        }
        let mut out = String::new();
        write(&self.root, &mut out);
        out
    }

    pub(crate) fn decode(source: &str) -> Result<Self, TreeError> {
        struct Parser<'a> { bytes: &'a [u8], at: usize }
        impl Parser<'_> {
            fn take(&mut self, want: u8) -> bool {
                if self.bytes.get(self.at) == Some(&want) { self.at += 1; true } else { false }
            }
            fn number(&mut self) -> Option<u16> {
                let start = self.at;
                while self.bytes.get(self.at).is_some_and(|b| b.is_ascii_digit()) { self.at += 1; }
                if self.at == start { return None; }
                std::str::from_utf8(&self.bytes[start..self.at]).ok()?.parse().ok()
            }
            fn node(&mut self, depth: usize) -> Option<Node> {
                if depth > MAX_DEPTH { return None; }
                match *self.bytes.get(self.at)? {
                    b'L' => {
                        self.at += 1;
                        let slot = self.number()?;
                        ((slot as usize) < MAX_PANES).then_some(Node::Leaf(slot as u8))
                    }
                    b'V' | b'H' => {
                        let axis = if self.take(b'V') { Axis::Vertical } else { self.take(b'H').then_some(Axis::Horizontal)? };
                        let ratio = self.number()?;
                        if ratio == 0 || ratio as u32 >= BASIS || !self.take(b'(') { return None; }
                        let first = self.node(depth + 1)?;
                        if !self.take(b',') { return None; }
                        let second = self.node(depth + 1)?;
                        if !self.take(b')') { return None; }
                        Some(Node::Split { axis, ratio, first: Box::new(first), second: Box::new(second) })
                    }
                    _ => None,
                }
            }
        }
        let mut parser = Parser { bytes: source.as_bytes(), at: 0 };
        let root = parser.node(0).ok_or(TreeError::InvalidFormat)?;
        if parser.at != parser.bytes.len() { return Err(TreeError::InvalidFormat); }
        let tree = Self { root };
        tree.validate().then_some(tree).ok_or(TreeError::InvalidTree)
    }

    /// Rectangles in normalized 0..10,000 coordinates. Shared split edges use the exact same coordinate.
    pub(crate) fn normalized_rects(&self) -> Vec<(u8, NormRect)> {
        fn walk(n: &Node, r: NormRect, out: &mut Vec<(u8, NormRect)>) {
            match n {
                Node::Leaf(slot) => out.push((*slot, r)),
                Node::Split { axis, ratio, first, second } => match axis {
                    Axis::Vertical => {
                        let cut = r.left as u32 + (r.right - r.left) as u32 * *ratio as u32 / BASIS;
                        let cut = cut as u16;
                        walk(first, NormRect { right: cut, ..r }, out);
                        walk(second, NormRect { left: cut, ..r }, out);
                    }
                    Axis::Horizontal => {
                        let cut = r.top as u32 + (r.bottom - r.top) as u32 * *ratio as u32 / BASIS;
                        let cut = cut as u16;
                        walk(first, NormRect { bottom: cut, ..r }, out);
                        walk(second, NormRect { top: cut, ..r }, out);
                    }
                },
            }
        }
        let mut out = Vec::with_capacity(self.pane_count());
        walk(&self.root, NormRect { left: 0, top: 0, right: BASIS as u16, bottom: BASIS as u16 }, &mut out);
        out
    }

    /// Pixel rectangles at the current client size. Returns None when a leaf would fall below its minimum size.
    pub(crate) fn pixel_rects(&self, width: i32, height: i32, min_width: i32, min_height: i32) -> Option<Vec<(u8, PixelRect)>> {
        if width <= 0 || height <= 0 {
            return None;
        }
        let rects: Vec<(u8, PixelRect)> = self.normalized_rects().into_iter().map(|(slot, r)| {
            let px = |v: u16, size: i32| (v as i64 * size as i64 / BASIS as i64) as i32;
            (slot, PixelRect {
                left: px(r.left, width), top: px(r.top, height),
                right: px(r.right, width), bottom: px(r.bottom, height),
            })
        }).collect();
        rects.iter().all(|(_, r)| r.right - r.left >= min_width && r.bottom - r.top >= min_height).then_some(rects)
    }

    /// Change a split by its compact root-to-node path (first child = 0, second child = 1).
    pub(crate) fn set_ratio_path(&mut self, path: u32, depth: u8, ratio: u16) -> Result<(), TreeError> {
        if ratio == 0 || ratio as u32 >= BASIS || depth as usize > MAX_DEPTH {
            return Err(TreeError::InvalidRatio);
        }
        fn set(n: &mut Node, path: u32, depth: u8, at: u8, ratio: u16) -> bool {
            if at == depth {
                if let Node::Split { ratio: current, .. } = n {
                    *current = ratio;
                    return true;
                }
                return false;
            }
            let Node::Split { first, second, .. } = n else { return false };
            let bit = (path >> (depth - at - 1)) & 1;
            set(if bit == 0 { first } else { second }, path, depth, at + 1, ratio)
        }
        if set(&mut self.root, path, depth, 0, ratio) && self.validate() {
            Ok(())
        } else {
            Err(TreeError::UnknownSlot)
        }
    }

    /// Pixel panes and divider hit regions, with recursive minimum-size enforcement.
    /// Coordinates are local to the supplied content rectangle; gaps are not part of either adjacent pane.
    pub(crate) fn pixel_layout(
        &self,
        width: i32,
        height: i32,
        gap: i32,
        min_width: i32,
        min_height: i32,
    ) -> Option<(Vec<(u8, PixelRect)>, Vec<SplitRect>)> {
        if width <= 0 || height <= 0 || gap < 0 || min_width <= 0 || min_height <= 0 || !self.validate() {
            return None;
        }
        fn minimum(n: &Node, gap: i32, min_w: i32, min_h: i32) -> (i32, i32) {
            match n {
                Node::Leaf(_) => (min_w, min_h),
                Node::Split { axis: Axis::Vertical, first, second, .. } => {
                    let (aw, ah) = minimum(first, gap, min_w, min_h);
                    let (bw, bh) = minimum(second, gap, min_w, min_h);
                    (aw.saturating_add(gap).saturating_add(bw), ah.max(bh))
                }
                Node::Split { axis: Axis::Horizontal, first, second, .. } => {
                    let (aw, ah) = minimum(first, gap, min_w, min_h);
                    let (bw, bh) = minimum(second, gap, min_w, min_h);
                    (aw.max(bw), ah.saturating_add(gap).saturating_add(bh))
                }
            }
        }
        fn walk(
            n: &Node,
            rect: PixelRect,
            path: u32,
            depth: u8,
            gap: i32,
            min_w: i32,
            min_h: i32,
            panes: &mut Vec<(u8, PixelRect)>,
            splits: &mut Vec<SplitRect>,
        ) -> bool {
            match n {
                Node::Leaf(slot) => {
                    panes.push((*slot, rect));
                    true
                }
                Node::Split { axis, ratio, first, second } => {
                    if depth as usize >= MAX_DEPTH {
                        return false;
                    }
                    let (first_min, second_min) = match axis {
                        Axis::Vertical => (minimum(first, gap, min_w, min_h).0, minimum(second, gap, min_w, min_h).0),
                        Axis::Horizontal => (minimum(first, gap, min_w, min_h).1, minimum(second, gap, min_w, min_h).1),
                    };
                    let length = match axis {
                        Axis::Vertical => rect.right - rect.left,
                        Axis::Horizontal => rect.bottom - rect.top,
                    };
                    let available = length - gap;
                    if available < first_min.saturating_add(second_min) {
                        return false;
                    }
                    let wanted = (available as i64 * *ratio as i64 / BASIS as i64) as i32;
                    let first_size = wanted.clamp(first_min, available - second_min);
                    let cut = match axis {
                        Axis::Vertical => rect.left + first_size,
                        Axis::Horizontal => rect.top + first_size,
                    };
                    let (first_rect, second_rect, divider) = match axis {
                        Axis::Vertical => (
                            PixelRect { right: cut, ..rect },
                            PixelRect { left: cut + gap, ..rect },
                            PixelRect { left: cut, right: cut + gap, ..rect },
                        ),
                        Axis::Horizontal => (
                            PixelRect { bottom: cut, ..rect },
                            PixelRect { top: cut + gap, ..rect },
                            PixelRect { top: cut, bottom: cut + gap, ..rect },
                        ),
                    };
                    splits.push(SplitRect {
                        path,
                        depth,
                        axis: *axis,
                        parent: rect,
                        divider,
                        min_first: first_min,
                        min_second: second_min,
                    });
                    walk(first, first_rect, path << 1, depth + 1, gap, min_w, min_h, panes, splits)
                        && walk(second, second_rect, (path << 1) | 1, depth + 1, gap, min_w, min_h, panes, splits)
                }
            }
        }
        let root = PixelRect { left: 0, top: 0, right: width, bottom: height };
        let need = minimum(&self.root, gap, min_width, min_height);
        if need.0 > width || need.1 > height {
            return None;
        }
        let mut panes = Vec::with_capacity(self.pane_count());
        let mut splits = Vec::with_capacity(self.pane_count().saturating_sub(1));
        walk(&self.root, root, 0, 0, gap, min_width, min_height, &mut panes, &mut splits)
            .then_some((panes, splits))
    }

    /// Convert the legacy columns + per-column rows into the same visible arrangement as a split tree.
    pub(crate) fn from_grid(heights: &[usize], colr: &[f64], rowr: &[Vec<f64>]) -> Option<Self> {
        if heights.is_empty() || heights.len() != colr.len() || heights.iter().any(|&h| h == 0) || heights.iter().sum::<usize>() > MAX_PANES {
            return None;
        }
        let weights = |given: Option<&[f64]>, n: usize| -> Vec<f64> {
            given.filter(|v| v.len() == n && v.iter().all(|x| x.is_finite() && *x > 0.0))
                .map(|v| v.to_vec()).unwrap_or_else(|| vec![1.0; n])
        };
        let ratio = |a: f64, sum: f64| -> u16 {
            ((a / sum * BASIS as f64).round() as i64).clamp(1, BASIS as i64 - 1) as u16
        };
        let mut slots = 0u8;
        let mut columns = Vec::with_capacity(heights.len());
        for (c, &h) in heights.iter().enumerate() {
            let row_weights = weights(rowr.get(c).map(Vec::as_slice), h);
            let mut total: f64 = row_weights.iter().sum();
            let mut tree = Node::Leaf(slots + h as u8 - 1);
            for k in (0..h - 1).rev() {
                let r = ratio(row_weights[k], total);
                tree = Node::Split { axis: Axis::Horizontal, ratio: r, first: Box::new(Node::Leaf(slots + k as u8)), second: Box::new(tree) };
                total -= row_weights[k];
            }
            columns.push(tree);
            slots += h as u8;
        }
        let col_weights = weights(Some(colr), heights.len());
        let mut total: f64 = col_weights.iter().sum();
        let mut tree = columns.pop()?;
        for k in (0..heights.len() - 1).rev() {
            let r = ratio(col_weights[k], total);
            tree = Node::Split { axis: Axis::Vertical, ratio: r, first: Box::new(columns.pop().unwrap()), second: Box::new(tree) };
            total -= col_weights[k];
        }
        let result = Self { root: tree };
        result.validate().then_some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(slot: u8, rect: NormRect) -> (u8, NormRect) { (slot, rect) }

    #[test]
    fn split_tree_creates_t_junctions_without_gaps_or_overlap() {
        let mut tree = LayoutTree::single(0).unwrap();
        tree.split_leaf(0, 1, Axis::Vertical, 5_000).unwrap();
        tree.split_leaf(1, 2, Axis::Horizontal, 4_000).unwrap();
        assert_eq!(tree.normalized_rects(), vec![
            r(0, NormRect { left: 0, top: 0, right: 5_000, bottom: 10_000 }),
            r(1, NormRect { left: 5_000, top: 0, right: 10_000, bottom: 4_000 }),
            r(2, NormRect { left: 5_000, top: 4_000, right: 10_000, bottom: 10_000 }),
        ]);
        assert!(tree.validate());
    }

    #[test]
    fn nudge_target_picks_the_nearest_adjoining_ancestor_split() {
        let mut tree = LayoutTree::single(0).unwrap();
        tree.split_leaf(0, 1, Axis::Vertical, 4_000).unwrap();
        tree.split_leaf(1, 2, Axis::Horizontal, 5_000).unwrap();
        tree.split_leaf(2, 3, Axis::Vertical, 5_000).unwrap();

        assert_eq!(tree.nudge_target(0, Axis::Vertical, 1), Some((0, 0)));
        assert_eq!(tree.nudge_target(1, Axis::Vertical, -1), Some((0, 0)));
        assert_eq!(tree.nudge_target(2, Axis::Vertical, 1), Some((3, 2)));
        assert_eq!(tree.nudge_target(3, Axis::Vertical, -1), Some((3, 2)));
        assert_eq!(tree.nudge_target(0, Axis::Horizontal, -1), None);
    }

    #[test]
    fn resizing_a_split_moves_only_its_own_subtree() {
        let mut tree = LayoutTree::single(0).unwrap();
        tree.split_leaf(0, 1, Axis::Vertical, 5_000).unwrap();
        tree.split_leaf(1, 2, Axis::Horizontal, 4_000).unwrap();
        tree.set_ratio(&[], 6_000).unwrap();
        let rects = tree.normalized_rects();
        assert_eq!(rects[0].1.right, 6_000);
        assert_eq!(rects[1].1.left, 6_000);
        assert_eq!((rects[1].1.bottom, rects[2].1.top), (4_000, 4_000));
    }

    #[test]
    fn collapsing_a_leaf_expands_its_sibling_and_swap_keeps_geometry() {
        let mut tree = LayoutTree::single(0).unwrap();
        tree.split_leaf(0, 1, Axis::Vertical, 4_000).unwrap();
        tree.split_leaf(1, 2, Axis::Horizontal, 3_000).unwrap();
        tree.swap_slots(0, 2).unwrap();
        assert_eq!(tree.normalized_rects()[0].0, 2);
        tree.remove_leaf(1).unwrap();
        assert_eq!(tree.pane_count(), 2);
        assert_eq!(tree.normalized_rects()[1].1, NormRect { left: 4_000, top: 0, right: 10_000, bottom: 10_000 });
        assert!(tree.validate());
    }

    #[test]
    fn old_grid_layout_converts_to_an_equivalent_split_tree() {
        let tree = LayoutTree::from_grid(&[2, 1], &[0.4, 0.6], &[vec![0.25, 0.75], vec![1.0]]).unwrap();
        let rects = tree.normalized_rects();
        assert_eq!(rects, vec![
            r(0, NormRect { left: 0, top: 0, right: 4_000, bottom: 2_500 }),
            r(1, NormRect { left: 0, top: 2_500, right: 4_000, bottom: 10_000 }),
            r(2, NormRect { left: 4_000, top: 0, right: 10_000, bottom: 10_000 }),
        ]);
    }

    #[test]
    fn slot_reordering_remaps_leaves_and_rejects_invalid_orders() {
        let mut tree = LayoutTree::single(0).unwrap();
        tree.split_leaf(0, 1, Axis::Vertical, 4_000).unwrap();
        tree.split_leaf(1, 2, Axis::Horizontal, 3_000).unwrap();
        let mut order: Vec<u8> = (0..MAX_PANES as u8).collect();
        order.swap(0, 1);
        tree.reorder_slots(&order).unwrap();
        assert_eq!(tree.normalized_rects().iter().map(|(slot, _)| *slot).collect::<Vec<_>>(), vec![1, 0, 2]);
        assert!(tree.validate());

        order.swap(2, 15);
        assert_eq!(tree.reorder_slots(&order), Err(TreeError::InvalidTree));
    }

    #[test]
    fn split_tree_encoding_roundtrips_and_rejects_invalid_input() {
        let mut tree = LayoutTree::single(0).unwrap();
        tree.split_leaf(0, 1, Axis::Vertical, 5_000).unwrap();
        tree.split_leaf(1, 2, Axis::Horizontal, 4_000).unwrap();
        let encoded = tree.encode();
        assert_eq!(LayoutTree::decode(&encoded).unwrap(), tree);
        for bad in ["", "L16", "L1", "V0(L0,L1)", "V5000(L0,L0)", "V5000(L0,L2)", "H5000(L0,L1)tail", "V10000(L0,L1)"] {
            assert!(LayoutTree::decode(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn splitter_geometry_has_exact_gaps_and_recursive_minimums() {
        let mut tree = LayoutTree::single(0).unwrap();
        tree.split_leaf(0, 1, Axis::Vertical, 5_000).unwrap();
        tree.split_leaf(1, 2, Axis::Horizontal, 4_000).unwrap();

        let (panes, splits) = tree.pixel_layout(1_000, 600, 8, 120, 100).unwrap();
        assert_eq!(panes, vec![
            (0, PixelRect { left: 0, top: 0, right: 496, bottom: 600 }),
            (1, PixelRect { left: 504, top: 0, right: 1_000, bottom: 236 }),
            (2, PixelRect { left: 504, top: 244, right: 1_000, bottom: 600 }),
        ]);
        assert_eq!(splits.len(), 2);
        assert_eq!(splits[0].divider, PixelRect { left: 496, top: 0, right: 504, bottom: 600 });
        assert_eq!(splits[1].divider, PixelRect { left: 504, top: 236, right: 1_000, bottom: 244 });
        assert_eq!((splits[0].path, splits[0].depth, splits[1].path, splits[1].depth), (0, 0, 1, 1));

        // The right subtree itself needs two minimum-height panes; the root also needs room for both widths.
        assert!(tree.pixel_layout(247, 600, 8, 120, 100).is_none());
        assert!(tree.pixel_layout(1_000, 207, 8, 120, 100).is_none());

        tree.set_ratio_path(1, 1, 7_000).unwrap();
        let (after, _) = tree.pixel_layout(1_000, 600, 8, 120, 100).unwrap();
        assert_eq!(after[1].1.bottom, 414);
        assert_eq!(after[2].1.top, 422);
    }

    #[test]
    fn pixel_layout_enforces_minimum_pane_size() {
        let mut tree = LayoutTree::single(0).unwrap();
        tree.split_leaf(0, 1, Axis::Vertical, 5_000).unwrap();
        assert!(tree.pixel_rects(800, 600, 120, 120).is_some());
        tree.set_ratio(&[], 1_000).unwrap();
        assert!(tree.pixel_rects(800, 600, 120, 120).is_none());
    }

    #[test]
    fn bad_slots_ratios_and_last_leaf_are_rejected() {
        let mut tree = LayoutTree::single(0).unwrap();
        assert_eq!(tree.split_leaf(0, 0, Axis::Vertical, 5_000), Err(TreeError::DuplicateSlot));
        assert_eq!(tree.split_leaf(0, 1, Axis::Vertical, 0), Err(TreeError::InvalidRatio));
        assert_eq!(tree.remove_leaf(0), Err(TreeError::CannotRemoveLastPane));
        assert_eq!(tree.set_ratio(&[], 0), Err(TreeError::InvalidRatio));
    }
}
