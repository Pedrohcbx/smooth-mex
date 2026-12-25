//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

static PORTUGUESE: AtomicBool = AtomicBool::new(false);

pub fn set_portuguese(on: bool) {
    PORTUGUESE.store(on, Ordering::Relaxed);
}
pub fn portuguese() -> bool {
    PORTUGUESE.load(Ordering::Relaxed)
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("pt.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}

pub fn tr(en: &'static str) -> &'static str {
    if portuguese() {
        table().get(en).copied().unwrap_or(en)
    } else {
        en
    }
}
pub fn known(en: &str) -> bool {
    table().contains_key(en)
}

/// `n` of something, with the Portuguese forms last: `plural(5, "app", "apps", ["aplicativo", "aplicativos"])`.
pub fn plural(n: u64, one: &str, many: &str, pt: [&str; 2]) -> String {
    let [one, many] = if portuguese() { pt } else { [one, many] };
    let word = if n == 1 { one } else { many };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PT: [&str; 12] = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PT: [&str; 7] = ["segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado", "domingo"];
const SHORT_PT: [&str; 7] = ["seg.", "ter.", "qua.", "qui.", "sex.", "sáb.", "dom."];

pub fn weekday(w: usize) -> &'static str {
    if portuguese() {
        DAYS_PT[w % 7]
    } else {
        DAYS[w % 7]
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    if portuguese() {
        SHORT_PT[w % 7]
    } else {
        &DAYS[w % 7][..3]
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    if portuguese() {
        MONTHS_PT[i]
    } else {
        MONTHS[i]
    }
}
/// Portuguese names of days and months are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `quinta-feira, 24 de dezembro`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    if portuguese() {
        format!("{}, {} de {}", weekday(d.weekday()), d.d, MONTHS_PT[i])
    } else {
        format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["arquivo", "arquivos"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_portuguese(true);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "Segunda-feiraTerça-feiraQuarta-feiraQuinta-feiraSexta-feiraSábadoDomingo");
        assert_eq!([f(0), f(1), f(2), f(21)], ["0 arquivos", "1 arquivo", "2 arquivos", "21 arquivos"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "quinta-feira, 24 de dezembro");
        set_portuguese(false);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
}
