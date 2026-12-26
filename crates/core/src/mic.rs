//! Which microphones to switch off, and which to switch on again.

#[derive(Clone, Debug, PartialEq)]
pub struct Mic {
    pub id: String,
    pub muted: bool,
}

/// Nobody can be heard: there are microphones, and all of them are off.
pub fn silent(all: &[Mic]) -> bool {
    !all.is_empty() && all.iter().all(|m| m.muted)
}

/// Programs choose their microphone themselves, so silence means all of them.
#[derive(Debug, Default)]
pub struct Silence {
    /// We were asked for silence, and nobody has ended it elsewhere.
    on: bool,
    /// Those we switched off. One that was off before stays off.
    ours: Vec<String>,
    seen: Vec<String>,
}

impl Silence {
    /// What to change: the id, and whether it is to be muted.
    pub fn toggle(&mut self, all: &[Mic]) -> Vec<(String, bool)> {
        self.ours.retain(|id| all.iter().any(|m| m.id == *id && m.muted));
        self.seen = all.iter().map(|m| m.id.clone()).collect();
        self.on = !silent(all);
        if self.on {
            let live: Vec<_> = all.iter().filter(|m| !m.muted).map(|m| m.id.clone()).collect();
            self.ours.extend(live.iter().cloned());
            return live.into_iter().map(|id| (id, true)).collect();
        }
        // After a restart nobody remembers which ones they were. Whoever asks to be heard has to be.
        let back = if self.ours.is_empty() { self.seen.clone() } else { std::mem::take(&mut self.ours) };
        back.into_iter().map(|id| (id, false)).collect()
    }
    /// Something changed. A microphone that is plugged in during the silence keeps it, too.
    pub fn look(&mut self, all: &[Mic]) -> Vec<(String, bool)> {
        let (new, known): (Vec<&Mic>, Vec<&Mic>) = all.iter().filter(|m| !m.muted).partition(|m| !self.seen.contains(&m.id));
        // Switched on in another place: that was meant.
        self.on &= known.is_empty();
        self.seen = all.iter().map(|m| m.id.clone()).collect();
        if !self.on {
            return vec![];
        }
        self.ours.extend(new.iter().map(|m| m.id.clone()));
        new.into_iter().map(|m| (m.id.clone(), true)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mics(v: &[(&str, bool)]) -> Vec<Mic> {
        v.iter().map(|m| Mic { id: m.0.into(), muted: m.1 }).collect()
    }
    fn apply(all: &mut [Mic], change: impl FnOnce(&[Mic]) -> Vec<(String, bool)>) {
        for (id, muted) in change(all) {
            all.iter_mut().find(|m| m.id == id).unwrap().muted = muted;
        }
    }
    fn state(all: &[Mic]) -> Vec<bool> {
        all.iter().map(|m| m.muted).collect()
    }
    #[test]
    fn all_go_and_only_those_come_back() {
        let mut s = Silence::default();
        let mut all = mics(&[("desk", false), ("webcam", true), ("headset", false)]);
        apply(&mut all, |a| s.look(a));
        assert_eq!(state(&all), [false, true, false], "looking changes nothing");
        apply(&mut all, |a| s.toggle(a));
        assert!(silent(&all));
        apply(&mut all, |a| s.toggle(a));
        assert_eq!(state(&all), [false, true, false], "the webcam was off before");
    }
    #[test]
    fn a_new_one_keeps_the_silence() {
        let mut s = Silence::default();
        let mut all = mics(&[("desk", false)]);
        apply(&mut all, |a| s.toggle(a));
        all.push(Mic { id: "headset".into(), muted: false });
        apply(&mut all, |a| s.look(a));
        assert!(silent(&all));
        apply(&mut all, |a| s.toggle(a));
        assert_eq!(state(&all), [false, false]);
        // And without silence it is left alone.
        all.push(Mic { id: "third".into(), muted: false });
        assert!(s.look(&all).is_empty());
    }
    #[test]
    fn switched_on_elsewhere() {
        let mut s = Silence::default();
        let mut all = mics(&[("desk", false), ("headset", false)]);
        apply(&mut all, |a| s.toggle(a));
        all[0].muted = false;
        assert!(s.look(&all).is_empty(), "we do not fight over it");
        assert!(!silent(&all));
        apply(&mut all, |a| s.toggle(a));
        assert!(silent(&all));
        apply(&mut all, |a| s.toggle(a));
        assert_eq!(state(&all), [false, false], "the other one is not forgotten");
    }
    #[test]
    fn after_a_restart() {
        let mut all = mics(&[("desk", true), ("headset", true)]);
        let mut s = Silence::default();
        apply(&mut all, |a| s.toggle(a));
        assert_eq!(state(&all), [false, false]);
        assert!(Silence::default().toggle(&[]).is_empty() && !silent(&[]));
    }
}
