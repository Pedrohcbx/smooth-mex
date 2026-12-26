//! Writes down how the computer is doing, for Claude to read. Only while the user has switched it on; switching it off deletes it.
use smooth_core::share::{round, trim, Alert, Amount, Card, Disk, Now, Program, Programs};
use smooth_core::store::{load, write_atomic};
use smooth_core::watch::{Kind, Reading};
use smooth_platform::gpu::Gpu;
use smooth_platform::startup;
use smooth_platform::stats::{Process, Stats};
use smooth_platform::util::{data_dir, file_stem, now};
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn folder() -> PathBuf {
    data_dir().join("claude")
}
const NOW: &str = "now.json";
const HISTORY: &str = "history.jsonl";

#[derive(Default)]
pub struct Keeper {
    now: Option<Now>,
    minutes: u32,
}
impl Keeper {
    pub fn told(&mut self, all: Vec<Reading>) {
        let Some(n) = &mut self.now else { return };
        n.told(all.into_iter().map(|r| {
            let kind = match r.kind {
                Kind::Gpu => "gpu",
                Kind::Disk => "disk",
                Kind::Memory => "memory",
                Kind::Process => "process",
            };
            Alert { at: now(), kind: kind.into(), what: if r.kind == Kind::Process { file_stem(&r.what) } else { r.what }, value: round(r.value) }
        }));
    }
    /// Once a minute. Without `all` the programs stay the ones from before.
    pub fn minute(&mut self, s: &Stats, gpu: Option<&Gpu>, all: Option<&[Process]>) {
        let dir = folder();
        let n = self.now.get_or_insert_with(|| {
            // The processor's share is not known at the first look, so what is there stays until the second one.
            Now { v: 1, ..load(&dir.join(NOW)) }
        });
        let first = self.minutes == 0;
        if self.minutes.is_multiple_of(60) {
            n.startup = startup::list();
            let old = std::fs::read_to_string(dir.join(HISTORY)).unwrap_or_default();
            let _ = write_atomic(&dir.join(HISTORY), trim(&old, now()).as_bytes());
        }
        self.minutes += 1;
        if first {
            return;
        }
        n.at = now();
        n.cpu = round(s.cpu * 100.0);
        n.memory = Amount { used: s.mem_used, total: s.mem_total };
        n.gpu = gpu.map(|g| Card { name: g.name.clone(), temp: round(g.temp), load: round(g.load * 100.0), used: g.mem_used, total: g.mem_total });
        n.disks = s.disks.iter().map(|d| Disk { letter: d.letter.into(), free: d.free, total: d.total }).collect();
        (n.down, n.up) = (round(s.down as f32), round(s.up as f32));
        if let Some(all) = all {
            n.processes = Programs { at: n.at, list: hungriest(all) };
        }
        n.told([]);
        let _ = serde_json::to_vec(n).map(|b| write_atomic(&dir.join(NOW), &b));
        let _ = add(&dir.join(HISTORY), n);
    }
    pub fn stop(&mut self) {
        *self = Self::default();
        let dir = folder();
        for f in [NOW, HISTORY] {
            let _ = std::fs::remove_file(dir.join(f));
        }
        let _ = std::fs::remove_dir(dir);
    }
}
fn add(file: &Path, n: &Now) -> std::io::Result<()> {
    let line = serde_json::to_string(&n.sample())? + "\n";
    std::fs::OpenOptions::new().append(true).create(true).open(file)?.write_all(line.as_bytes())
}
/// The first 15 by processor and by memory, by the names of their files.
fn hungriest(all: &[Process]) -> Vec<Program> {
    let mut v: Vec<&Process> = all.iter().collect();
    v.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
    let mut out: Vec<&Process> = v.iter().take(15).copied().collect();
    v.sort_by_key(|p| std::cmp::Reverse(p.memory));
    for p in v.into_iter().take(15) {
        if !out.iter().any(|o| o.exe == p.exe) {
            out.push(p);
        }
    }
    out.into_iter().map(|p| Program { name: file_stem(&p.exe).chars().take(80).collect(), cpu: round(p.cpu * 100.0), memory: p.memory }).collect()
}

/// What to tell Claude Code (a command) and Claude Desktop (its settings file) to start the server.
pub fn setup(node: &str) -> (String, String) {
    let mate = std::env::current_exe().unwrap_or_default().with_file_name("companion");
    let at = |p: PathBuf| p.to_string_lossy().into_owned();
    let args = [
        "--permission".to_string(),
        format!("--allow-fs-read={}", at(mate.join("*"))),
        format!("--allow-fs-read={}", at(folder().join("*"))),
        "--no-warnings".into(),
        at(mate.join("src").join("mcp.ts")),
        at(folder()),
    ];
    let quoted = args.iter().map(|a| if a.contains('\\') { format!("\"{a}\"") } else { a.clone() }).collect::<Vec<_>>().join(" ");
    let desktop = serde_json::json!({ "mcpServers": { "smooth": { "command": node, "args": args } } });
    (format!("claude mcp add --scope user smooth -- \"{node}\" {quoted}"), serde_json::to_string_pretty(&desktop).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_most_of_both_kinds_and_no_folders() {
        let p = |n: usize, cpu, memory| Process { exe: format!(r"C:\Users\someone\{n}.exe"), cpu, memory, most: cpu };
        let all: Vec<_> = (0..60).map(|i| p(i, i as f32 / 100.0, 1000 - i as u64)).collect();
        let v = hungriest(&all);
        assert_eq!((v.len(), v[0].name.as_str(), v[15].name.as_str()), (30, "59", "0"));
        assert!(v.iter().all(|p| !p.name.contains("someone")));
    }
    #[test]
    fn the_setup_is_whole() {
        let (code, desktop) = setup(r"C:\Program Files\nodejs\node.exe");
        assert!(code.contains(r#"-- "C:\Program Files\nodejs\node.exe" --permission "--allow-fs-read="#));
        let v: serde_json::Value = serde_json::from_str(&desktop).unwrap();
        assert_eq!(v["mcpServers"]["smooth"]["args"].as_array().unwrap().len(), 6);
    }
}
