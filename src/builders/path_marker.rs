use rekkit_core::grid::BlockPos;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SEARCH_SIZE: f64 = 64.0;

pub type PathMarkers = BTreeMap<BlockPos, PathMarker>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathMarker {

    pub pos: BlockPos,

    pub links: [Option<BlockPos>; 2],

    pub searching: bool,
}

impl PathMarker {
    pub fn new(pos: BlockPos) -> Self {
        Self {
            pos,
            links: [None; 2],
            searching: false,
        }
    }

    pub fn is_fully_connected(&self) -> bool {
        self.links[0].is_some() && self.links[1].is_some()
    }

    pub fn click(&mut self) {
        if !self.is_fully_connected() {
            self.searching = !self.searching;
        }
    }

    fn connect(&mut self, other: BlockPos) {
        if let Some(slot) = self.links.iter_mut().find(|l| l.is_none()) {
            *slot = Some(other);
        }
    }
}

pub fn nearest(markers: &PathMarkers, from: &PathMarker) -> Option<BlockPos> {
    let mut best: Option<(f64, BlockPos)> = None;
    for t in markers.values() {
        if t.pos == from.pos || from.links.contains(&Some(t.pos)) || t.is_fully_connected() {
            continue;
        }
        let d = distance(from.pos, t.pos);
        if d > SEARCH_SIZE || best.is_some_and(|(b, _)| d >= b) {
            continue;
        }
        best = Some((d, t.pos));
    }
    best.map(|(_, p)| p)
}

fn distance(a: BlockPos, b: BlockPos) -> f64 {
    let (dx, dy, dz) = (
        f64::from(a.0 - b.0),
        f64::from(a.1 - b.1),
        f64::from(a.2 - b.2),
    );
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub fn tick(markers: &mut PathMarkers, at: BlockPos) -> Option<(BlockPos, BlockPos)> {
    let from = markers.get(&at)?;
    if !from.searching || from.is_fully_connected() {
        return None;
    }
    let target = nearest(markers, from)?;
    if let Some(m) = markers.get_mut(&at) {
        m.connect(target);
        m.searching = false;
    }
    if let Some(t) = markers.get_mut(&target) {
        t.connect(at);
    }
    Some((at, target))
}

pub fn get_path(markers: &PathMarkers, start: BlockPos) -> Vec<BlockPos> {
    let mut seen = BTreeSet::new();
    let mut path = Vec::new();
    let mut next = markers.get(&start);
    while let Some(m) = next {
        seen.insert(m.pos);
        path.push(m.pos);
        next = m
            .links
            .iter()
            .flatten()
            .filter(|p| !seen.contains(*p))
            .find_map(|p| markers.get(p));
    }
    path
}

pub fn break_marker(markers: &mut PathMarkers, at: BlockPos) -> Vec<(BlockPos, BlockPos)> {
    let Some(gone) = markers.remove(&at) else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    for other in gone.links.iter().flatten() {
        lines.push((at, *other));
        if let Some(m) = markers.get_mut(other) {
            for slot in m.links.iter_mut() {
                if *slot == Some(at) {
                    *slot = None;
                }
            }
        }
    }
    lines
}
