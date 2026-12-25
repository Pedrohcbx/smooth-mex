//! Which sound belongs to the app that plays.

/// Windows names a player by its app id, and a sound by the program it comes from. `app` is that id, `target` the program behind the
/// app's shortcut if it is known, and `exes` are the paths of the programs with a sound. Without a match there is none: turning down
/// another program than the one on show would be worse than not offering it.
pub fn sound_of(app: &str, target: &str, exes: &[&str]) -> Option<usize> {
    let find = |f: &dyn Fn(&str) -> bool| exes.iter().position(|e| !e.is_empty() && f(e));
    if app.is_empty() {
        return None;
    }
    if let Some(i) = find(&|e| e.eq_ignore_ascii_case(target) || e.eq_ignore_ascii_case(app)) {
        return Some(i);
    }
    // From the Store: `Name_publisher!App` runs from `…\Name_1.2.3.0_x64__publisher\`.
    if let Some((family, _)) = app.split_once('!') {
        let (name, publisher) = family.rsplit_once('_')?;
        let (name, publisher) = (format!("{name}_").to_lowercase(), format!("_{publisher}").to_lowercase());
        return find(&|e| e.to_lowercase().split('\\').any(|d| d.starts_with(&name) && d.ends_with(&publisher)));
    }
    let named = |n: &str| find(&|e| stem(e).eq_ignore_ascii_case(n));
    // `Spotify.exe`, or else `MSEdge.UserData.Profile1` and `com.squirrel.Discord.Discord`.
    named(stem(app)).or_else(|| app.split('.').filter(|p| !p.is_empty()).find_map(named))
}
/// Is this a browser? What plays there may be any page, and its title is nobody's business. `app` and `target` are as in `sound_of`.
/// An id that says nothing, as Firefox has, counts as one until its shortcut is known.
pub fn is_browser(app: &str, target: &str) -> bool {
    const NAMES: [&str; 13] = ["chrome", "chromium", "msedge", "firefox", "opera", "brave", "vivaldi", "iexplore", "librewolf", "waterfox", "floorp", "thorium", "duckduckgo"];
    let named = |s: &str| s.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| matches!(w, "arc" | "zen") || NAMES.iter().any(|n| w.starts_with(n)));
    let says_nothing = app.len() == 16 && app.bytes().all(|b| b.is_ascii_hexdigit());
    named(stem(app)) || named(stem(target)) || says_nothing && target.is_empty()
}
/// The name of a program without its folder and `.exe`.
fn stem(path: &str) -> &str {
    let name = path.rsplit('\\').next().unwrap_or(path);
    match name.len().checked_sub(4).and_then(|i| name.split_at_checked(i)) {
        Some((n, end)) if end.eq_ignore_ascii_case(".exe") => n,
        _ => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DESKTOP: &str = r"C:\Users\a\AppData\Roaming\Spotify\Spotify.exe";
    const STORE: &str = r"C:\Program Files\WindowsApps\SpotifyAB.SpotifyMusic_1.250.1.0_x64__zpdnekdrzrea0\Spotify.exe";
    const EDGE: &str = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
    const FIREFOX: &str = r"C:\Program Files\Mozilla Firefox\firefox.exe";
    const GAME: &str = r"D:\Games\Game.exe";

    #[test]
    fn spotify_from_its_site_and_from_the_store() {
        assert_eq!(sound_of("Spotify.exe", "", &["", GAME, DESKTOP]), Some(2));
        assert_eq!(sound_of("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "", &[GAME, STORE]), Some(1));
        // Somebody else's package of the same name is another app.
        assert_eq!(sound_of("SpotifyAB.SpotifyMusic_other!Spotify", "", &[GAME, STORE]), None);
        assert_eq!(sound_of("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "", &[GAME, EDGE]), None);
    }
    #[test]
    fn browsers_and_others() {
        assert_eq!(sound_of("MSEdge", "", &[GAME, EDGE]), Some(1));
        assert_eq!(sound_of("MSEdge.UserData.Profile1", "", &[GAME, EDGE]), Some(1));
        assert_eq!(sound_of("com.squirrel.Discord.Discord", "", &[r"C:\a\app-1.0\Discord.exe"]), Some(0));
        // An id that says nothing is known by its shortcut.
        assert_eq!(sound_of("308046B0AF4A39CB", FIREFOX, &[GAME, FIREFOX]), Some(1));
        assert_eq!(sound_of(DESKTOP, "", &[GAME, DESKTOP]), Some(1));
    }
    #[test]
    fn browsers_are_told_from_players() {
        for b in ["MSEdge", "Chrome.UserData.Profile1", "MSEdge._crx_abc", EDGE, "OperaSoftware.OperaWebBrowser.1", "TheBrowserCompany.Arc_ttt1ap7aakyb4!Arc", "308046B0AF4A39CB"] {
            assert!(is_browser(b, ""), "{b}");
        }
        assert!(is_browser("308046B0AF4A39CB", FIREFOX) && !is_browser("308046B0AF4A39CB", GAME));
        for p in ["Spotify.exe", "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", DESKTOP, "vlc.exe", "foobar2000.exe", "AppleInc.AppleMusicWin_nzyj5cx40ttqa!App", ""] {
            assert!(!is_browser(p, ""), "{p}");
        }
    }
    #[test]
    fn never_somebody_elses_sound() {
        assert_eq!(sound_of("308046B0AF4A39CB", "", &[GAME]), None);
        assert_eq!(sound_of("Spotify.exe", "", &["", GAME, EDGE]), None);
        assert_eq!(sound_of("", "", &["", GAME]), None);
        for odd in ["!", "_!", "a!b", ".", "..", "\\", ".exe", "żółć", "é.exe"] {
            assert_eq!(sound_of(odd, "", &["", GAME]), None, "{odd}");
        }
    }
}
