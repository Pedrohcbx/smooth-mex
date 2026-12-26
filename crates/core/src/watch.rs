//! Things of this computer worth a word: a graphics card that stays hot, a disk that is nearly full. Each has a limit, a
//! time it has to stay beyond it, and a time before it is told again.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// The temperature of the graphics card in °C.
    Gpu,
    /// How full a disk is, in percent.
    Disk,
    /// How much memory is in use, in percent.
    Memory,
    /// What one process in the background takes, in percent of one core.
    Process,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    /// 0: never.
    pub limit: u32,
    pub minutes: u32,
    /// Hours before it is told again.
    pub again: u32,
}
impl Default for Rule {
    fn default() -> Self {
        Self { limit: 0, minutes: 5, again: 6 }
    }
}
impl Rule {
    const fn new(limit: u32, minutes: u32, again: u32) -> Self {
        Self { limit, minutes, again }
    }
    /// A limit of 0 may stay; nothing else may be so low that it is always told.
    fn repair(&mut self, low: u32, high: u32) {
        if self.limit != 0 {
            self.limit = self.limit.clamp(low, high);
        }
        self.minutes = self.minutes.clamp(1, 240);
        self.again = self.again.clamp(1, 168);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub gpu: Rule,
    pub disk: Rule,
    pub memory: Rule,
    pub process: Rule,
}
impl Default for Rules {
    fn default() -> Self {
        Self { gpu: Rule::new(85, 5, 1), disk: Rule::new(90, 1, 24), memory: Rule::new(90, 5, 6), process: Rule::new(90, 10, 6) }
    }
}
impl Rules {
    pub fn of(&self, k: Kind) -> &Rule {
        match k {
            Kind::Gpu => &self.gpu,
            Kind::Disk => &self.disk,
            Kind::Memory => &self.memory,
            Kind::Process => &self.process,
        }
    }
    pub fn any(&self) -> bool {
        [Kind::Gpu, Kind::Disk, Kind::Memory, Kind::Process].iter().any(|k| self.of(*k).limit > 0)
    }
    pub fn repair(&mut self) {
        self.gpu.repair(40, 110);
        self.disk.repair(50, 99);
        self.memory.repair(50, 99);
        self.process.repair(20, 100);
    }
}

/// One look at one thing. `what` tells apart those of a kind: the letter of a disk, the path of a program.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub kind: Kind,
    pub what: String,
    pub value: f32,
}

#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    since: Option<i64>,
    last: i64,
    told: Option<i64>,
}

#[derive(Debug, Default)]
pub struct Watch {
    seen: HashMap<(Kind, String), Seen>,
}

/// After such a break nobody knows what it was like in between: the computer slept, for example.
const GAP: i64 = 200;

impl Watch {
    /// What has just been beyond its limit for long enough. `now` in seconds.
    pub fn look(&mut self, now: i64, rules: &Rules, all: &[Reading]) -> Vec<Reading> {
        let mut news = vec![];
        for r in all {
            let rule = rules.of(r.kind);
            let s = self.seen.entry((r.kind, r.what.clone())).or_default();
            if !(0..=GAP).contains(&(now - s.last)) {
                s.since = None;
            }
            s.last = now;
            if rule.limit == 0 || !r.value.is_finite() || r.value < rule.limit as f32 {
                s.since = None;
                continue;
            }
            let since = *s.since.get_or_insert(now);
            let rested = s.told.is_none_or(|t| now - t >= rule.again as i64 * 3600 || t > now);
            if now - since >= rule.minutes as i64 * 60 && rested {
                s.told = Some(now);
                news.push(r.clone());
            }
        }
        // What was told is remembered for as long as it matters; programs come and go.
        self.seen.retain(|k, s| now - s.last <= GAP || s.told.is_some_and(|t| now - t < rules.of(k.0).again as i64 * 3600));
        news
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn gpu(value: f32) -> Vec<Reading> {
        vec![Reading { kind: Kind::Gpu, what: String::new(), value }]
    }
    /// The minutes at which something was told.
    fn told(rules: &Rules, minutes: std::ops::Range<i64>, value: impl Fn(i64) -> f32) -> Vec<i64> {
        let mut w = Watch::default();
        minutes.filter(|m| !w.look(1_000_000 + m * 60, rules, &gpu(value(*m))).is_empty()).collect()
    }
    #[test]
    fn only_what_lasts_is_told_and_not_too_often() {
        let r = Rules::default();
        assert_eq!(told(&r, 0..180, |_| 90.0), [5, 65, 125], "after five minutes, then once an hour");
        assert_eq!(told(&r, 0..180, |_| 84.0), [0i64; 0]);
        assert_eq!(told(&r, 0..180, |m| if m % 5 == 4 { 70.0 } else { 95.0 }), [0i64; 0], "it cools down in between");
        assert_eq!(told(&r, 0..60, |m| if m < 20 { 60.0 } else { 88.0 }), [25]);
        assert_eq!(told(&r, 0..60, |_| f32::NAN), [0i64; 0]);
        let off = Rules { gpu: Rule { limit: 0, ..r.gpu }, ..r };
        assert_eq!(told(&off, 0..60, |_| 100.0), [0i64; 0]);
    }
    #[test]
    fn a_break_starts_the_time_again() {
        let (mut w, r) = (Watch::default(), Rules::default());
        for m in 0..4 {
            assert!(w.look(m * 60, &r, &gpu(90.0)).is_empty());
        }
        // An hour of sleep is not an hour of heat.
        assert!(w.look(3 * 60 + 3600, &r, &gpu(90.0)).is_empty());
        assert!(w.look(4 * 60 + 3600, &r, &gpu(90.0)).is_empty());
        // The clock was put back.
        assert!(w.look(60, &r, &gpu(90.0)).is_empty());
    }
    #[test]
    fn things_of_a_kind_are_apart_and_forgotten() {
        let (mut w, r) = (Watch::default(), Rules::default());
        let p = |what: &str, value| Reading { kind: Kind::Process, what: what.into(), value };
        for m in 0..=10 {
            let news = w.look(m * 60, &r, &[p("a", 100.0), p("b", if m == 5 { 0.0 } else { 100.0 })]);
            assert_eq!(news.iter().map(|n| n.what.as_str()).collect::<String>(), if m == 10 { "a" } else { "" });
        }
        w.look(3600, &r, &[]);
        assert_eq!(w.seen.len(), 1, "the one that was told");
        w.look(20 * 3600, &r, &[]);
        assert!(w.seen.is_empty());
    }
    #[test]
    fn limits_make_sense() {
        let mut r = Rules { memory: Rule { limit: 3, minutes: 0, again: 0 }, gpu: Rule { limit: 0, ..Default::default() }, ..Default::default() };
        r.repair();
        assert_eq!((r.memory, r.gpu.limit, r.any()), (Rule { limit: 50, minutes: 1, again: 1 }, 0, true));
    }
}
