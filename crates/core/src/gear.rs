//! Headphones and controllers: what is connected, how full it is, and what has just come.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    Headphones,
    Controller,
    #[default]
    Other,
}

/// Some tell a number, controllers often only about how much.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charge {
    Percent(u8),
    Empty,
    Low,
    Medium,
    Full,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gear {
    pub name: String,
    pub kind: Kind,
    /// Many do not tell.
    pub charge: Option<Charge>,
}

/// What a Bluetooth device says it is. `class`: major and minor class of an older one; `looks`: category and
/// subcategory of the appearance of a Low Energy one.
pub fn kind(class: Option<(u32, u32)>, looks: Option<(u32, u32)>) -> Kind {
    match (class, looks) {
        (Some((4, 1 | 2 | 6)), _) | (_, Some((37, _))) => Kind::Headphones,
        (Some((5, n)), _) if matches!(n & 15, 1 | 2) => Kind::Controller,
        (_, Some((15, 3 | 4))) => Kind::Controller,
        _ => Kind::Other,
    }
}

/// `Headphones (2- USB Headset)` → `USB Headset`. What only names the sound chip says less than the word before it.
pub fn short(output: &str) -> &str {
    let Some((what, rest)) = output.split_once('(') else { return output.trim() };
    let inner = rest.rsplit_once(')').map_or(rest, |r| r.0).trim();
    let inner = inner.split_once("- ").filter(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).map_or(inner, |r| r.1);
    let low = inner.to_lowercase();
    let chip = ["realtek", "high definition audio", "usb audio device"].iter().any(|c| low.contains(c));
    if inner.is_empty() || chip && !what.trim().is_empty() {
        what.trim()
    } else {
        inner
    }
}

/// One list from three sources that know the same things by different names. `pads`: the controllers Windows
/// has numbered; `outputs`: sound outputs that are worn on the head.
pub fn merge(bluetooth: Vec<Gear>, pads: &[Option<Charge>], pad: &str, outputs: &[&str]) -> Vec<Gear> {
    let mut all: Vec<Gear> = bluetooth.into_iter().filter(|g| g.kind != Kind::Other).collect();
    let mut pads = pads.iter().copied();
    // A controller on Bluetooth is one of the numbered ones, too.
    for g in all.iter_mut().filter(|g| g.kind == Kind::Controller) {
        g.charge = g.charge.or(pads.next().flatten());
    }
    for (n, charge) in pads.enumerate() {
        let name = if n == 0 { pad.to_string() } else { format!("{pad} {}", n + 1) };
        all.push(Gear { name, kind: Kind::Controller, charge });
    }
    for o in outputs {
        let (full, name) = (o.to_lowercase(), short(o));
        // Headphones on Bluetooth have one output for music and one for calls.
        if !name.is_empty() && !all.iter().any(|g| g.kind == Kind::Headphones && full.contains(&g.name.to_lowercase())) {
            all.push(Gear { name: name.into(), kind: Kind::Headphones, charge: None });
        }
    }
    all
}

/// What is there now and was not before.
pub fn arrived<'a>(old: &[Gear], new: &'a [Gear]) -> Option<&'a Gear> {
    new.iter().find(|n| !old.iter().any(|o| o.name == n.name && o.kind == n.kind))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn gear(name: &str, kind: Kind, charge: Option<Charge>) -> Gear {
        Gear { name: name.into(), kind, charge }
    }
    #[test]
    fn what_a_device_says_it_is() {
        assert_eq!(kind(Some((4, 6)), None), Kind::Headphones);
        assert_eq!(kind(Some((4, 5)), None), Kind::Other, "a loudspeaker");
        assert_eq!(kind(Some((5, 2)), None), Kind::Controller);
        assert_eq!(kind(Some((5, 16)), None), Kind::Other, "a keyboard");
        assert_eq!((kind(None, Some((15, 4))), kind(None, Some((15, 2))), kind(None, Some((37, 1)))), (Kind::Controller, Kind::Other, Kind::Headphones));
        assert_eq!(kind(None, None), Kind::Other);
    }
    #[test]
    fn names_of_outputs() {
        for (long, name) in [
            ("Headphones (2- USB Headset)", "USB Headset"),
            ("Fones de ouvido (Realtek(R) Audio)", "Fones de ouvido"),
            ("Headset (WH-1000XM4 Hands-Free)", "WH-1000XM4 Hands-Free"),
            ("Headphones", "Headphones"),
            ("Headphones (", "Headphones"),
            ("", ""),
        ] {
            assert_eq!(short(long), name, "{long}");
        }
    }
    #[test]
    fn the_same_thing_is_listed_once() {
        let bt = vec![gear("WH-1000XM4", Kind::Headphones, Some(Charge::Percent(80))), gear("Xbox Wireless Controller", Kind::Controller, None), gear("Mouse", Kind::Other, None)];
        let v = merge(bt, &[Some(Charge::Medium), None], "Controller", &["Headphones (WH-1000XM4 Stereo)", "Headset (WH-1000XM4 Hands-Free)", "Headphones (USB Headset)"]);
        let want = [
            gear("WH-1000XM4", Kind::Headphones, Some(Charge::Percent(80))),
            gear("Xbox Wireless Controller", Kind::Controller, Some(Charge::Medium)),
            gear("Controller", Kind::Controller, None),
            gear("USB Headset", Kind::Headphones, None),
        ];
        assert_eq!(v, want);
        assert_eq!(merge(vec![], &[None, None], "Controller", &[])[1].name, "Controller 2");
    }
    #[test]
    fn only_what_is_new_is_told() {
        let (a, b) = (gear("Buds", Kind::Headphones, None), gear("Controller", Kind::Controller, None));
        let fuller = gear("Buds", Kind::Headphones, Some(Charge::Percent(50)));
        assert_eq!(arrived(std::slice::from_ref(&a), &[fuller.clone(), b.clone()]), Some(&b));
        assert_eq!(arrived(std::slice::from_ref(&a), &[fuller]), None, "its battery is not news");
        assert_eq!(arrived(&[a, b], &[]), None);
    }
}
