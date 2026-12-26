//! "Dentist tomorrow 3pm" / "Dentista amanhã 15:30" → a title, a day and maybe a time.
use crate::date::Date;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub title: String,
    pub day: Date,
    /// Minutes after midnight. `None` means a thing to do, not an appointment.
    pub minutes: Option<i64>,
}

/// Short Portuguese names are left out: "ter" and "dom" are words of their own.
const DAYS: [&[&str]; 7] = [
    &["monday", "mon", "segunda", "segunda-feira"],
    &["tuesday", "tue", "terça", "terca", "terça-feira", "terca-feira"],
    &["wednesday", "wed", "quarta", "quarta-feira"],
    &["thursday", "thu", "quinta", "quinta-feira"],
    &["friday", "fri", "sexta", "sexta-feira"],
    &["saturday", "sat", "sábado", "sabado"],
    &["sunday", "sun", "domingo"],
];

fn time(tok: &str) -> Option<i64> {
    let t = tok.to_lowercase();
    let (body, pm) = if let Some(b) = t.strip_suffix("pm") {
        (b.to_string(), Some(true))
    } else if let Some(b) = t.strip_suffix("am") {
        (b.to_string(), Some(false))
    } else {
        (t, None)
    };
    let (h, m) = match body.split_once([':', '.']) {
        Some((h, m)) if m.len() == 2 => (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?),
        Some(_) => return None,
        None if pm.is_some() => (body.parse().ok()?, 0),
        None => return None,
    };
    let h = match pm {
        Some(p) if (1..=12).contains(&h) => h % 12 + if p { 12 } else { 0 },
        Some(_) => return None,
        None => h,
    };
    ((0..24).contains(&h) && (0..60).contains(&m)).then(|| h * 60 + m)
}

/// `15h` and `15h30`. Only after "às", or "study 2h" would be an appointment.
fn hour(tok: &str) -> Option<i64> {
    let (h, m) = tok.split_once('h')?;
    time(&format!("{h}:{}", if m.is_empty() { "00" } else { m }))
}

pub fn parse(text: &str, today: Date) -> Option<Entry> {
    let mut day = today;
    let mut minutes = None;
    let mut words: Vec<&str> = Vec::new();
    let toks: Vec<&str> = text.split_whitespace().collect();
    let mut i = 0;
    while i < toks.len() {
        let raw = toks[i];
        let low = raw.trim_matches([',', ';']).to_lowercase();
        i += 1;
        if minutes.is_none() {
            // "3 pm"
            if let Some(next) = toks.get(i).map(|t| t.to_lowercase()).filter(|t| t == "pm" || t == "am") {
                if let Some(m) = time(&format!("{low}{next}")) {
                    minutes = Some(m);
                    i += 1;
                    drop_joiner(&mut words);
                    continue;
                }
            }
            let after = words.last().is_some_and(|w| ["às", "as"].contains(&w.to_lowercase().as_str()));
            if let Some(m) = time(&low).or_else(|| hour(&low).filter(|_| after)) {
                minutes = Some(m);
                drop_joiner(&mut words);
                continue;
            }
        }
        if day == today {
            let hit = match low.as_str() {
                "today" | "hoje" => Some(today),
                "tomorrow" => Some(today.add(1)),
                "amanhã" | "amanha" => {
                    let after = words.len() >= 2 && words[words.len() - 2..].join(" ").to_lowercase() == "depois de";
                    words.truncate(words.len() - if after { 2 } else { 0 });
                    Some(today.add(if after { 2 } else { 1 }))
                }
                _ => DAYS.iter().position(|n| n.contains(&low.as_str())).map(|wd| {
                    let ahead = (wd as i64 - today.weekday() as i64).rem_euclid(7);
                    today.add(if ahead == 0 { 7 } else { ahead })
                }),
            };
            if let Some(d) = hit {
                day = d;
                drop_joiner(&mut words);
                continue;
            }
        }
        words.push(raw);
    }
    let title = words.join(" ").trim_matches([',', ' ']).to_string();
    (!title.is_empty()).then_some(Entry { title, day, minutes })
}

fn drop_joiner(words: &mut Vec<&str>) {
    if words.last().is_some_and(|w| ["at", "on", "às", "as", "em", "no", "na", "@"].contains(&w.to_lowercase().as_str())) {
        words.pop();
    }
}

/// "Call Ana in 20 min" / "Ligar para a Ana daqui a 2 horas" → a title and seconds.
pub fn after(text: &str) -> Option<(String, i64)> {
    let toks: Vec<&str> = text.split_whitespace().collect();
    let low = |i: usize| toks.get(i).map_or(String::new(), |t| t.to_lowercase());
    (0..toks.len()).find_map(|i| {
        let from = match low(i).as_str() {
            "in" | "em" => i + 1,
            "daqui" if ["a", "à"].contains(&low(i + 1).as_str()) => i + 2,
            _ => return None,
        };
        // "20 min" before "20min".
        [from + 2, from + 1].into_iter().find_map(|to| {
            let long = toks.get(from..to)?.join(" ");
            let secs = duration(&long).filter(|_| long.starts_with(|c: char| c.is_ascii_digit()) && long.contains(char::is_alphabetic))?;
            let title = [&toks[..i], &toks[to..]].concat().join(" ");
            (!title.is_empty()).then_some((title, secs))
        })
    })
}

/// `25`, `10m`, `1h 30m`, `90s`, `1:30` → seconds.
pub fn duration(text: &str) -> Option<i64> {
    let t = text.trim().to_lowercase();
    if let Ok(m) = t.parse::<i64>() {
        return (1..=1440).contains(&m).then(|| m * 60);
    }
    if let Some((m, s)) = t.split_once(':') {
        let v = m.trim().parse::<i64>().ok()?.checked_mul(60)?.checked_add(s.trim().parse().ok()?)?;
        return (v > 0 && v <= DAY_MAX).then_some(v);
    }
    let (mut total, mut num) = (0i64, String::new());
    let mut unit = String::new();
    let mut flush = |num: &mut String, unit: &mut String| -> Option<()> {
        if num.is_empty() && unit.is_empty() {
            return Some(());
        }
        let k = match unit.as_str() {
            "h" | "hr" | "hour" | "hours" | "hora" | "horas" => 3600,
            "m" | "min" | "mins" | "minutes" | "minuto" | "minutos" => 60,
            "s" | "sec" | "secs" | "seg" | "segundo" | "segundos" => 1,
            _ => return None,
        };
        total = total.checked_add(num.parse::<i64>().ok()?.checked_mul(k)?)?;
        num.clear();
        unit.clear();
        Some(())
    };
    for c in t.chars() {
        if c.is_ascii_digit() {
            if !unit.is_empty() {
                flush(&mut num, &mut unit)?;
            }
            num.push(c);
        } else if c.is_alphabetic() {
            unit.push(c);
        }
    }
    flush(&mut num, &mut unit)?;
    (total > 0 && total <= DAY_MAX).then_some(total)
}
const DAY_MAX: i64 = 86_400;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn understands() {
        let t = Date::new(2026, 12, 24); // Thursday
        let p = |s: &str| parse(s, t).map(|e| (e.title, e.day, e.minutes));
        assert_eq!(p("Dentist 3pm"), Some(("Dentist".into(), t, Some(900))));
        assert_eq!(p("Dentist at 3 pm tomorrow"), Some(("Dentist".into(), t.add(1), Some(900))));
        assert_eq!(p("Dentista amanhã às 15:30"), Some(("Dentista".into(), t.add(1), Some(930))));
        assert_eq!(p("Call Sam on Friday"), Some(("Call Sam".into(), t.add(1), None)));
        assert_eq!(p("Almoço na quinta-feira 12.00"), Some(("Almoço".into(), t.add(7), Some(720))));
        assert_eq!(p("Reunião depois de amanhã às 15h30"), Some(("Reunião".into(), t.add(2), Some(930))));
        assert_eq!(p("Academia no sábado às 9h"), Some(("Academia".into(), t.add(2), Some(540))));
        assert_eq!(p("Study 2h"), Some(("Study 2h".into(), t, None)));
        assert_eq!(p("Buy 2 tickets"), Some(("Buy 2 tickets".into(), t, None)));
        assert_eq!(p("Lunch 999999999999999999:00"), Some(("Lunch 999999999999999999:00".into(), t, None)));
        assert_eq!(p("15:00"), None);
        assert_eq!(p("  "), None);
    }
    #[test]
    fn from_now() {
        let a = |s: &str| after(s);
        assert_eq!(a("Call Ana in 20 min"), Some(("Call Ana".into(), 1200)));
        assert_eq!(a("Ligar para a Ana daqui a 2 horas"), Some(("Ligar para a Ana".into(), 7200)));
        assert_eq!(a("em 10min tirar o bolo"), Some(("tirar o bolo".into(), 600)));
        assert_eq!(a("Leave in 1h 30m"), Some(("Leave".into(), 5400)));
        for s in ["in 20 min", "Meet in 20", "Study 2h", "Lunch in Rome", "Check in", "daqui a", "", "x in 99999999999999999999 h"] {
            assert_eq!(a(s), None, "{s}");
        }
    }
    #[test]
    fn durations() {
        for (s, v) in [("25", 1500), ("10m", 600), ("1h 30m", 5400), ("1h30", 0), ("90s", 90), ("1:30", 90), ("5 min", 300), ("2 horas", 7200), ("0", 0), ("abc", 0), ("99999999999999999999h", 0)] {
            assert_eq!(duration(s).unwrap_or(0), v, "{s}");
        }
    }
}
