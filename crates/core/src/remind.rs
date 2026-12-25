//! When an event of one's own asks for attention, and what comes next.
use crate::date::{minutes, Date};
use crate::ics::Event;
use crate::store::OwnEvent;

/// How long "later" is.
pub const SNOOZE: i64 = 600;
/// What nobody saw for this long, because the computer was off, is not brought up any more.
const STALE: i64 = 12 * 3600;

/// When it asks. One without a time of day never does.
pub fn due(e: &OwnEvent) -> Option<i64> {
    (!e.done).then_some(e.again.or((minutes(e.start) != 0).then_some(e.start))?)
}
/// The reminder that waits for an answer, the oldest first.
pub fn waiting(own: &[OwnEvent], now: i64) -> Option<usize> {
    let asks = |e: &OwnEvent| due(e).filter(|t| *t <= now && *t > now - STALE);
    own.iter().enumerate().filter_map(|(i, e)| Some((asks(e)?, i))).min().map(|x| x.1)
}
/// `secs` from now, at the full minute after that, since the clock is only looked at then.
pub fn after(now: i64, secs: i64) -> i64 {
    (now + secs + 59).div_euclid(60) * 60
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Coming {
    pub start: i64,
    pub title: String,
}
fn first(events: &[Event], own: &[OwnEvent], from: i64, now: i64, to: i64) -> Option<Coming> {
    let theirs = events.iter().filter(|e| !e.all_day && (from..=to).contains(&e.start)).map(|e| (e.start, &e.title));
    // One's own ask once it is time, see `waiting`.
    let own = own.iter().filter_map(|e| Some((due(e)?, &e.title))).filter(|e| e.0 > now && e.0 <= to);
    theirs.chain(own).min().map(|(start, title)| Coming { start, title: title.clone() })
}
/// What starts within the hour, or has just started.
pub fn soon(events: &[Event], own: &[OwnEvent], now: i64) -> Option<Coming> {
    first(events, own, now - 300, now, now + 3600)
}
/// The next thing today.
pub fn later(events: &[Event], own: &[OwnEvent], now: i64) -> Option<Coming> {
    first(events, own, now, now, Date::of(now).add(1).at(0) - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    const D: Date = Date { y: 2026, m: 12, d: 24 };
    fn own(t: &str, m: i64) -> OwnEvent {
        OwnEvent::new(t.into(), D.at(m))
    }
    fn ev(t: &str, m: i64) -> Event {
        Event { title: t.into(), place: String::new(), start: D.at(m), end: D.at(m + 30), all_day: false }
    }
    #[test]
    fn asks_until_answered() {
        let mut v = vec![own("later", 700), own("b", 610), own("a", 600), own("some time today", 0)];
        assert_eq!(waiting(&v, D.at(599)), None);
        assert_eq!(waiting(&v, D.at(600)), Some(2));
        assert_eq!(waiting(&v, D.at(615)), Some(2), "the oldest first");
        v[2].done = true;
        assert_eq!(waiting(&v, D.at(615)), Some(1));
        v[1].again = Some(D.at(625));
        assert_eq!((waiting(&v, D.at(624)), waiting(&v, D.at(625))), (None, Some(1)));
        assert_eq!(waiting(&v, D.add(2).at(0)), None, "what is long past is left alone");
    }
    #[test]
    fn later_is_a_full_minute() {
        assert_eq!((after(1000, 600), after(1020, 600)), (1620, 1620));
    }
    #[test]
    fn what_comes_next() {
        let mut own = vec![own("Call", 640), own("whole day", 0)];
        let mut all = vec![ev("Review", 660), ev("Dinner", 1140)];
        let title = |c: Option<Coming>| c.map(|c| c.title);
        assert_eq!(title(soon(&all, &own, D.at(600))).as_deref(), Some("Call"));
        assert_eq!(title(soon(&all, &own, D.at(640))).as_deref(), Some("Review"), "now it asks instead");
        assert_eq!(title(soon(&all, &own, D.at(664))).as_deref(), Some("Review"), "it has just begun");
        assert_eq!((soon(&all, &own, D.at(700)), title(later(&all, &own, D.at(700))).as_deref()), (None, Some("Dinner")));
        own[0].again = Some(D.at(720));
        assert_eq!(title(later(&all, &own, D.at(700))).as_deref(), Some("Call"));
        own[0].done = true;
        all[1].start = D.add(1).at(0);
        assert_eq!(later(&all, &own, D.at(700)), None, "tomorrow is another day");
        all[0].all_day = true;
        assert_eq!(soon(&all, &own, D.at(650)), None);
    }
}
