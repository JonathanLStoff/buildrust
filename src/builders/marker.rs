use crate::factory::quarry_area::Area;
use rekkit_core::grid::BlockPos;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MAX_SIZE: i32 = 64;

pub type Links = [Option<BlockPos>; 3];

pub type Changes = BTreeMap<BlockPos, Marker>;

pub trait Around {

    fn loaded(&self, pos: BlockPos) -> bool;

    fn marker_at(&self, pos: BlockPos) -> Option<Marker>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marker {

    pub pos: BlockPos,

    pub origin: Option<BlockPos>,

    pub links: Links,
}

impl Marker {

    pub fn new(pos: BlockPos) -> Self {
        Self {
            pos,
            origin: None,
            links: [None; 3],
        }
    }
}

struct Edit<'a, W> {
    world: &'a W,
    changed: Changes,
}

impl<'a, W: Around> Edit<'a, W> {
    fn new(world: &'a W) -> Self {
        Self {
            world,
            changed: Changes::new(),
        }
    }

    fn get(&self, pos: BlockPos) -> Option<Marker> {
        match self.changed.get(&pos) {
            Some(m) => Some(m.clone()),
            None if self.world.loaded(pos) => self.world.marker_at(pos),
            None => None,
        }
    }

    fn put(&mut self, m: Marker) {
        self.changed.insert(m.pos, m);
    }

    fn links_at(&self, origin: BlockPos) -> Links {
        self.get(origin).map_or([None; 3], |m| m.links)
    }

    fn links_of(&self, m: &Marker) -> Links {
        m.origin.map_or([None; 3], |o| self.links_at(o))
    }

    fn links_around(&self, pos: BlockPos) -> Links {
        self.get(pos).map_or([None; 3], |m| self.links_of(&m))
    }

    fn finish(self) -> Changes {
        self.changed
    }
}

pub fn area<W: Around>(world: &W, pos: BlockPos) -> Area {
    let edit = Edit::new(world);
    match edit.get(pos).and_then(|m| m.origin) {
        Some(origin) => area_of(origin, edit.links_at(origin)),
        None => Area { min: pos, max: pos },
    }
}

fn area_of(origin: BlockPos, links: Links) -> Area {
    let (mut min, mut max) = (origin, origin);
    for (n, link) in links.into_iter().enumerate() {
        if let Some(p) = link {
            min = with(min, n, coord(min, n).min(coord(p, n)));
            max = with(max, n, coord(max, n).max(coord(p, n)));
        }
    }
    Area { min, max }
}

pub fn box_lines(area: Area) -> Vec<(BlockPos, BlockPos)> {
    let mut lines = Vec::with_capacity(12);
    for axis in 0..3 {
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        for bits in 0..4 {
            let mut high = [false; 3];
            high[u] = bits & 1 == 1;
            high[v] = bits & 2 == 2;
            let from = corner(area, high);
            high[axis] = true;
            lines.push((from, corner(area, high)));
        }
    }
    lines
}

pub fn signal_lines<W: Around>(
    world: &W,
    pos: BlockPos,
    powered: bool,
) -> Vec<(BlockPos, BlockPos)> {
    if !powered {
        return Vec::new();
    }
    let links = Edit::new(world).links_around(pos);
    let mut lines = Vec::new();
    for (n, link) in links.into_iter().enumerate() {
        if link.is_none() {
            lines.push((pos, step(pos, n, MAX_SIZE - 1)));
            lines.push((step(pos, n, 1 - MAX_SIZE), pos));
        }
    }
    lines
}

pub fn try_connection<W: Around>(world: &W, pos: BlockPos) -> Changes {
    let mut edit = Edit::new(world);
    for n in 0..3 {
        if edit.links_around(pos)[n].is_none() {
            set_vect(&mut edit, pos, n);
        }
    }
    edit.finish()
}

fn set_vect<W: Around>(edit: &mut Edit<'_, W>, pos: BlockPos, n: usize) {
    for j in 1..MAX_SIZE {
        for d in [j, -j] {
            let other = step(pos, n, d);
            if link_to(edit, pos, other, n) {
                return;
            }
        }
    }
}

fn link_to<W: Around>(edit: &mut Edit<'_, W>, pos: BlockPos, other: BlockPos, n: usize) -> bool {
    let (Some(this), Some(that)) = (edit.get(pos), edit.get(other)) else {
        return false;
    };
    if this.origin.is_some() && that.origin.is_some() {
        return false;
    }

    let origin = this.origin.or(that.origin).unwrap_or(pos);

    let endpoint = if that.origin.is_some() { pos } else { other };
    let joined = |m: Marker| Marker {
        origin: Some(origin),
        ..m
    };
    edit.put(joined(this));
    edit.put(joined(that));

    if let Some(mut root) = edit.get(origin) {
        root.links[n] = Some(endpoint);
        edit.put(root);
    }
    true
}

pub fn destroy<W: Around>(world: &W, pos: BlockPos) -> Changes {
    let edit = Edit::new(world);
    let Some(origin) = edit.get(pos).and_then(|m| m.origin) else {
        return Changes::new();
    };
    std::iter::once(origin)
        .chain(edit.links_at(origin).into_iter().flatten())
        .filter(|p| *p != pos)
        .filter_map(|p| edit.get(p))
        .map(|m| (m.pos, Marker::new(m.pos)))
        .collect()
}

pub fn remove_from_world<W: Around>(world: &W, pos: BlockPos) -> Vec<BlockPos> {
    let edit = Edit::new(world);
    match edit.get(pos).and_then(|m| m.origin) {
        Some(origin) => std::iter::once(origin)
            .chain(edit.links_at(origin).into_iter().flatten())
            .collect(),
        None => vec![pos],
    }
}

fn corner(area: Area, high: [bool; 3]) -> BlockPos {
    let pick = |n: usize| {
        if high[n] {
            coord(area.max, n)
        } else {
            coord(area.min, n)
        }
    };
    BlockPos::new(pick(0), pick(1), pick(2))
}

fn coord(p: BlockPos, n: usize) -> i32 {
    [p.0, p.1, p.2][n]
}

fn with(p: BlockPos, n: usize, v: i32) -> BlockPos {
    let mut c = [p.0, p.1, p.2];
    c[n] = v;
    BlockPos::new(c[0], c[1], c[2])
}

fn step(p: BlockPos, n: usize, d: i32) -> BlockPos {
    with(p, n, coord(p, n) + d)
}
