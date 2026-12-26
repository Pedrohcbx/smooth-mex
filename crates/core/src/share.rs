//! What Claude may see of this computer, if the user wants it to. Smooth writes it, `companion/src/mcp` reads it, and
//! `companion/test/share` has an example that both sides try. No command lines, folders, window titles or contents of anything.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DAY: i64 = 24 * 3600;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Amount {
    pub used: u64,
    pub total: u64,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub name: String,
    /// °C.
    pub temp: f32,
    /// Percent.
    pub load: f32,
    pub used: u64,
    pub total: u64,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Disk {
    pub letter: String,
    pub free: u64,
    pub total: u64,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Program {
    pub name: String,
    /// Percent of the whole processor.
    pub cpu: f32,
    pub memory: u64,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Programs {
    pub at: i64,
    pub list: Vec<Program>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Alert {
    pub at: i64,
    /// `gpu`, `disk`, `memory` or `process`.
    pub kind: String,
    pub what: String,
    pub value: f32,
}
/// A program that starts with Windows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Startup {
    pub name: String,
    pub file: String,
    pub on: bool,
}

/// `now.json`
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Now {
    pub v: u32,
    pub at: i64,
    /// Percent, over the last minute.
    pub cpu: f32,
    pub memory: Amount,
    pub gpu: Option<Card>,
    pub disks: Vec<Disk>,
    /// Bytes per second, over the last minute.
    pub down: f32,
    pub up: f32,
    pub processes: Programs,
    pub alerts: Vec<Alert>,
    pub startup: Vec<Startup>,
}
/// A line of `history.jsonl`. Everything in percent, but the temperature and the network.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    pub t: i64,
    pub cpu: f32,
    pub mem: f32,
    pub gpu: Option<f32>,
    pub temp: Option<f32>,
    pub down: f32,
    pub up: f32,
    pub disk: BTreeMap<String, f32>,
}

pub fn round(v: f32) -> f32 {
    if v.is_finite() {
        (v * 10.0).round() / 10.0
    } else {
        0.0
    }
}
fn part(used: u64, total: u64) -> f32 {
    if total > 0 {
        round((used as f64 * 100.0 / total as f64) as f32)
    } else {
        0.0
    }
}
impl Now {
    pub fn sample(&self) -> Sample {
        Sample {
            t: self.at,
            cpu: self.cpu,
            mem: part(self.memory.used, self.memory.total),
            gpu: self.gpu.as_ref().map(|g| g.load),
            temp: self.gpu.as_ref().map(|g| g.temp),
            down: self.down,
            up: self.up,
            disk: self.disks.iter().map(|d| (d.letter.clone(), part(d.total.saturating_sub(d.free), d.total))).collect(),
        }
    }
    /// Alerts are kept for a day.
    pub fn told(&mut self, new: impl IntoIterator<Item = Alert>) {
        self.alerts.extend(new);
        self.alerts.retain(|a| (0..DAY).contains(&(self.at - a.at)));
        let n = self.alerts.len().saturating_sub(100);
        self.alerts.drain(..n);
    }
}

/// The history without what is older than a day, or cannot be read.
pub fn trim(history: &str, now: i64) -> String {
    let keep = |l: &&str| serde_json::from_str::<Sample>(l).is_ok_and(|s| (0..DAY).contains(&(now - s.t)));
    history.lines().filter(keep).flat_map(|l| [l, "\n"]).collect()
}

/// The file name of the program in a command line, and nothing else of it: arguments may hold anything.
pub fn program(command: &str) -> String {
    let c = command.trim();
    let path = match c.strip_prefix('"') {
        Some(r) => r.split('"').next().unwrap_or(""),
        None => match c.to_ascii_lowercase().find(".exe") {
            Some(n) => &c[..n + 4],
            None => c.split_whitespace().next().unwrap_or(""),
        },
    };
    path.rsplit(['\\', '/']).next().unwrap_or("").chars().take(80).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_is_written_as_the_other_side_reads_it() {
        let text = include_str!("../../../companion/test/share/now.json").trim();
        let now: Now = serde_json::from_str(text).unwrap();
        assert_eq!(serde_json::to_string(&now).unwrap(), text);
        for l in include_str!("../../../companion/test/share/history.jsonl").lines() {
            assert_eq!(serde_json::to_string(&serde_json::from_str::<Sample>(l).unwrap()).unwrap(), l);
        }
        let s = now.sample();
        assert_eq!((s.t, s.cpu, s.mem, s.gpu, s.disk["C"]), (1766700000, 12.5, 25.0, Some(37.0), 90.0));
    }
    #[test]
    fn the_history_is_a_day_long() {
        let at = |t| serde_json::to_string(&Sample { t, ..Default::default() }).unwrap();
        let text = format!("{}\nnonsense\n{}\n{}\n{{\"t\":", at(10), at(DAY), at(DAY * 3));
        assert_eq!(trim(&text, DAY + 20), format!("{}\n", at(DAY)));
        assert_eq!(trim("", 0), "");
    }
    #[test]
    fn alerts_are_forgotten() {
        let a = |at| Alert { at, ..Default::default() };
        let mut n = Now { at: DAY + 100, alerts: vec![a(50), a(200)], ..Default::default() };
        n.told((0..200).map(|i| a(DAY - i)));
        assert_eq!(n.alerts.len(), 100);
        n.at = DAY * 3;
        n.told([]);
        assert!(n.alerts.is_empty());
    }
    #[test]
    fn only_the_name_of_a_program() {
        for (c, p) in [
            (r#""C:\Program Files\Steam\steam.exe" -silent"#, "steam.exe"),
            (r"C:\Program Files\App\App.EXE --token=abc", "App.EXE"),
            ("rundll32 x.dll,Start", "rundll32"),
            (r"%windir%\system32\SecurityHealthSystray.exe", "SecurityHealthSystray.exe"),
            ("\"", ""),
            ("", ""),
            ("İİİ.exe secret", "İİİ.exe"),
        ] {
            assert_eq!(program(c), p);
        }
    }
}
