//! Files put aside to be dragged somewhere else later. Only their paths are kept: nothing here copies, moves or deletes a file.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shelved {
    pub id: u64,
    pub path: String,
    /// It was not there at the last look. It may come back, with a drive that is plugged in again.
    #[serde(skip)]
    pub gone: bool,
}

/// The files, the last ones put there first.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Shelf {
    pub items: Vec<Shelved>,
    next: u64,
}

impl Shelf {
    pub const MOST: usize = 100;

    /// Put files on top, in the order they came. One that is there already moves up. Returns how many found no room:
    /// what was put here before is never pushed out unasked.
    pub fn add(&mut self, paths: &[String]) -> usize {
        let mut new: Vec<Shelved> = vec![];
        let mut left = 0;
        for p in paths.iter().filter(|p| !p.trim().is_empty()) {
            if new.iter().any(|n| same(&n.path, p)) {
                continue;
            }
            let id = match self.items.iter().position(|i| same(&i.path, p)) {
                Some(i) => self.items.remove(i).id,
                None if self.items.len() + new.len() >= Self::MOST => {
                    left += 1;
                    continue;
                }
                None => self.fresh(),
            };
            new.push(Shelved { id, path: p.clone(), gone: false });
        }
        self.items.splice(0..0, new);
        left
    }
    /// The file may have been edited by hand, so its number is not trusted.
    fn fresh(&mut self) -> u64 {
        let top = self.items.iter().map(|i| i.id).max().unwrap_or(0);
        self.next = self.next.max(top).saturating_add(1);
        self.next
    }
    pub fn get(&self, id: u64) -> Option<&Shelved> {
        self.items.iter().find(|i| i.id == id)
    }
    pub fn remove(&mut self, id: u64) {
        self.items.retain(|i| i.id != id);
    }
    pub fn clear(&mut self) {
        self.items.clear();
    }
    pub fn paths(&self) -> Vec<String> {
        self.items.iter().map(|i| i.path.clone()).collect()
    }
    /// What can be taken: that one, or everything, without what is gone.
    pub fn take(&self, id: Option<u64>) -> Vec<String> {
        self.items.iter().filter(|i| !i.gone && id.is_none_or(|id| i.id == id)).map(|i| i.path.clone()).collect()
    }
    /// Somebody looked at `asked`, and `missing` were not there. Whatever came in the meantime stays as it is.
    /// `true` if that changes anything.
    pub fn looked(&mut self, asked: &[String], missing: &[String]) -> bool {
        let mut changed = false;
        for i in self.items.iter_mut().filter(|i| asked.contains(&i.path)) {
            let gone = missing.contains(&i.path);
            changed |= gone != i.gone;
            i.gone = gone;
        }
        changed
    }
}

/// Windows does not tell capital letters apart, nor the two slashes.
fn same(a: &str, b: &str) -> bool {
    let plain = |p: &str| p.replace('/', "\\").trim_end_matches('\\').to_lowercase();
    plain(a) == plain(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn v(p: &[&str]) -> Vec<String> {
        p.iter().map(|p| p.to_string()).collect()
    }

    #[test]
    fn the_last_ones_come_first_and_nothing_is_there_twice() {
        let mut s = Shelf::default();
        assert_eq!(s.add(&v(&[r"C:\a.txt", r"C:\b.txt", r"c:\A.TXT", " "])), 0);
        assert_eq!(s.paths(), v(&[r"C:\a.txt", r"C:\b.txt"]));
        let b = s.items[1].id;
        s.add(&v(&[r"D:\Photos", "c:/B.txt"]));
        assert_eq!(s.paths(), v(&[r"D:\Photos", "c:/B.txt", r"C:\a.txt"]));
        assert_eq!(s.items[1].id, b, "the same thing, higher up");
        s.add(&v(&["D:\\Photos\\"]));
        assert_eq!(s.items.len(), 3);
        s.remove(b);
        assert_eq!((s.items.len(), s.get(b)), (2, None));
        s.clear();
        assert!(s.paths().is_empty());
    }
    #[test]
    fn a_full_shelf_keeps_what_it_has() {
        let mut s = Shelf::default();
        let many: Vec<String> = (0..Shelf::MOST + 5).map(|i| format!("C:\\{i}")).collect();
        assert_eq!(s.add(&many), 5);
        assert_eq!(s.add(&v(&[r"C:\new", r"C:\7"])), 1);
        assert_eq!((s.items.len(), s.items[0].path.as_str()), (Shelf::MOST, r"C:\7"));
    }
    #[test]
    fn what_is_gone_is_not_taken_and_may_come_back() {
        let mut s = Shelf::default();
        s.add(&v(&["E:\\a", "E:\\b"]));
        let asked = s.paths();
        s.add(&v(&["E:\\later"]));
        assert!(s.looked(&asked, &v(&["E:\\b", "E:\\later"])));
        assert!(!s.looked(&asked, &v(&["E:\\b"])));
        let b = s.items[2].id;
        assert_eq!((s.take(None), s.take(Some(b))), (v(&["E:\\later", "E:\\a"]), vec![]));
        assert!(s.looked(&asked, &[]));
        assert_eq!(s.take(Some(b)), v(&["E:\\b"]));
        // Putting it there again says that it exists.
        s.looked(&asked, &asked);
        s.add(&v(&["E:\\b"]));
        assert_eq!(s.take(None), v(&["E:\\b", "E:\\later"]));
    }
    #[test]
    fn survives_a_restart_and_odd_files() {
        let mut s = Shelf::default();
        s.add(&v(&["C:\\a", "C:\\b"]));
        s.looked(&v(&["C:\\a"]), &v(&["C:\\a"]));
        let mut s: Shelf = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(s.take(None).len(), 2, "whether they are there is found out again");
        s.add(&v(&["C:\\c"]));
        assert_eq!(s.items[0].id, 3);
        let mut odd: Shelf = serde_json::from_str(r#"{"items":[{"id":7,"path":"C:\\x"}]}"#).unwrap();
        odd.add(&v(&["C:\\y"]));
        assert_eq!(odd.items[0].id, 8);
        assert!(serde_json::from_str::<Shelf>("{}").unwrap().items.is_empty());
    }
}
