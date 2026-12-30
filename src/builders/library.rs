use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const PAGE_SIZE: usize = 12;

pub const JOB_TICKS: u32 = 100;

pub const NAME_CHARS: usize = 14;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Shelf {

    pub last: u32,
    pub entries: BTreeMap<String, Entry>,

    pub books: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub number: u32,
    pub name: String,
}

impl Shelf {

    pub fn store(&mut self, name: &str) -> u32 {
        self.last += 1;
        let entry = Entry {
            number: self.last,
            name: name.to_string(),
        };
        self.entries.insert(self.key_for(name), entry);
        self.last
    }

    fn key_for(&self, name: &str) -> String {
        let base = if name.is_empty() { "unnamed" } else { name };
        let numbered = (0..).map(|n| format!("{base}_{n}.bpt"));
        std::iter::once(format!("{base}.bpt"))
            .chain(numbered)
            .find(|key| !self.entries.contains_key(key))
            .unwrap_or_default()
    }

    fn book(&mut self, owner: &str) -> &mut BTreeSet<String> {
        let all = &self.entries;
        self.books
            .entry(owner.to_string())
            .or_insert_with(|| all.keys().cloned().collect())
    }

    fn add(&mut self, owner: &str, number: u32) {
        let key = self.entries.iter().find(|(_, e)| e.number == number);
        if let Some(key) = key.map(|(key, _)| key.clone()) {
            self.book(owner).insert(key);
        }
    }

    fn after(&mut self, owner: &str, after: Option<&str>) -> Vec<String> {
        let later = |key: &&String| after.is_none_or(|after| key.as_str() > after);
        let book = self.book(owner).iter();
        book.filter(later).take(PAGE_SIZE).cloned().collect()
    }

    fn before(&mut self, owner: &str, before: &str) -> Vec<String> {
        let book = self.book(owner).iter().rev();
        let earlier = book.filter(|key| key.as_str() < before);
        let mut page: Vec<_> = earlier.take(PAGE_SIZE).cloned().collect();
        page.reverse();
        page
    }
}

type Line = (String, String);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Library {

    pub owner: String,

    pub locked: bool,
    pub page: Vec<Line>,
    pub selected: Option<usize>,

    pub progress_in: u32,

    pub progress_out: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {

    Stored,

    Written(Option<Entry>),
}

impl Library {
    fn show(&mut self, shelf: &Shelf, keys: Vec<String>) {
        let line = |key: String| {
            let name = shelf.entries.get(&key)?.name.clone();
            Some((key, name))
        };
        self.page = keys.into_iter().filter_map(line).collect();
        self.selected = None;
    }

    pub fn open(&mut self, shelf: &mut Shelf) {
        let keys = shelf.after(&self.owner, None);
        self.show(shelf, keys);
    }

    pub fn next_page(&mut self, shelf: &mut Shelf) {
        let last = self.page.last().map(|(key, _)| key.clone());
        let keys = shelf.after(&self.owner, last.as_deref());
        self.show(shelf, keys);
    }

    pub fn previous_page(&mut self, shelf: &mut Shelf) {
        let keys = match self.page.first() {
            Some((first, _)) => shelf.before(&self.owner, first),
            None => Vec::new(),
        };
        if keys.is_empty() {
            self.open(shelf);
        } else {
            self.show(shelf, keys);
        }
    }

    pub fn select(&mut self, line: usize) {
        if line < self.page.len() {
            self.selected = Some(line);
        }
    }

    pub fn delete_selected(&mut self, shelf: &mut Shelf) {
        let Some((key, _)) = self.selected.and_then(|line| self.page.get(line)) else {
            return;
        };
        shelf.book(&self.owner).remove(key);
        let first = self.page[0].0.clone();
        let before = shelf.before(&self.owner, &first).pop();
        let keys = shelf.after(&self.owner, before.as_deref());
        self.show(shelf, keys);
    }

    pub fn tick(
        &mut self,
        slots: (Option<u32>, [bool; 3]),
        shelf: impl FnOnce() -> Shelf,
    ) -> Vec<Act> {
        let (input, [stored, blank, written]) = slots;
        let count = |ticks: u32, running: bool| match running {
            true => (ticks + 1).min(JOB_TICKS),
            false => 0,
        };
        self.progress_in = count(self.progress_in, input.is_some());
        self.progress_out = count(self.progress_out, blank);
        let reads = input.filter(|_| self.progress_in == JOB_TICKS && !stored);
        let writes = self.progress_out == JOB_TICKS && !written;
        let mut acts = Vec::new();
        if reads.is_none() && !writes {
            return acts;
        }
        let shelf = shelf();
        if writes {
            let line = self.selected.and_then(|line| self.page.get(line));
            let entry = line.and_then(|(key, _)| shelf.entries.get(key));
            acts.push(Act::Written(entry.cloned()));
            self.progress_out = 0;
        }
        if reads.is_some() {
            acts.push(Act::Stored);
            self.progress_in = 0;
        }
        acts
    }

    pub fn keep(&mut self, shelf: &mut Shelf, number: u32) {
        shelf.add(&self.owner, number);
        self.open(shelf);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Previous,
    Next,
    Delete,
    Lock,
}

impl Button {
    pub const ALL: [Button; 4] = [Button::Previous, Button::Next, Button::Delete, Button::Lock];

    pub fn place(self) -> [f32; 4] {
        match self {
            Button::Previous => [100.0, 23.0, 20.0, 20.0],
            Button::Next => [122.0, 23.0, 20.0, 20.0],
            Button::Delete => [100.0, 114.0, 25.0, 20.0],
            Button::Lock => [127.0, 114.0, 40.0, 20.0],
        }
    }
}

pub fn click([x, y]: [f32; 2]) -> Option<i32> {
    let inside = |b: &Button| {
        let [left, top, width, height] = b.place();
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    };
    if let Some(button) = Button::ALL.iter().position(inside) {
        return Some(button as i32);
    }
    let line = ((y - 24.0) / 9.0).floor();
    let on_page = (8.0..=88.0).contains(&x) && (0.0..PAGE_SIZE as f32).contains(&line);
    on_page.then(|| Button::ALL.len() as i32 + line as i32)
}
