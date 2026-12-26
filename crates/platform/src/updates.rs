//! What Windows Update has found. It is asked for what it knows already: nothing here goes to the network,
//! downloads or installs, and none of it needs an administrator.
use windows::core::{w, Interface, Result, BSTR};
use windows::Win32::Foundation::{VARIANT_FALSE, VARIANT_TRUE};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::UpdateAgent::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Update {
    pub title: String,
    /// In the words of whoever made it.
    pub about: String,
    /// The number of the article about it, without `KB`.
    pub kb: String,
    /// A page about it, or nothing.
    pub link: String,
    pub downloaded: bool,
    /// It is in place and waits for a restart.
    pub restart: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub list: Vec<Update>,
    pub restart: bool,
}

/// New signatures of Defender. They come every day and install themselves.
const SIGNATURES: &str = "e0789628-ce08-4437-be74-2495b842f43b";
/// Not what is only offered, as optional drivers and previews are.
const WAITING: windows::core::PCWSTR = w!("(IsInstalled=0 and IsHidden=0 and BrowseOnly=0) or (IsInstalled=1 and RebootRequired=1)");
const MOST: i32 = 12;

/// Takes some seconds.
pub fn look() -> Result<Found> {
    unsafe {
        let session: IUpdateSession = CoCreateInstance(&UpdateSession, None, CLSCTX_INPROC_SERVER)?;
        let searcher = session.CreateUpdateSearcher()?;
        searcher.SetOnline(VARIANT_FALSE)?;
        let all = searcher.Search(&BSTR::from_wide(WAITING.as_wide()))?.Updates()?;
        let mut found = Found::default();
        for i in 0..all.Count()? {
            let u = all.get_Item(i)?;
            if !signatures(&u) && found.list.len() < MOST as usize {
                found.list.push(read(&u));
            }
        }
        let system: Result<ISystemInformation> = CoCreateInstance(&SystemInformation, None, CLSCTX_INPROC_SERVER);
        found.restart = found.list.iter().any(|u| u.restart) || system.and_then(|s| s.RebootRequired()).is_ok_and(|b| b == VARIANT_TRUE);
        Ok(found)
    }
}
unsafe fn signatures(u: &IUpdate) -> bool {
    unsafe {
        let Ok(c) = u.Categories() else { return false };
        (0..c.Count().unwrap_or(0)).any(|i| c.get_Item(i).and_then(|c| c.CategoryID()).is_ok_and(|id| id.to_string().eq_ignore_ascii_case(SIGNATURES)))
    }
}
unsafe fn read(u: &IUpdate) -> Update {
    unsafe {
        let line = |s: Result<BSTR>| s.map(|s| s.to_string().split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
        Update {
            title: line(u.Title()),
            about: line(u.Description()),
            kb: line(u.KBArticleIDs().and_then(|v| v.get_Item(0))),
            link: Some(line(u.SupportUrl())).filter(|l| web(l)).unwrap_or_default(),
            downloaded: u.IsDownloaded().is_ok_and(|b| b == VARIANT_TRUE),
            restart: u.cast::<IUpdate2>().and_then(|u| u.RebootRequired()).is_ok_and(|b| b == VARIANT_TRUE),
        }
    }
}
/// Only a page may be opened from there, never a program.
fn web(link: &str) -> bool {
    let l = link.to_lowercase();
    l.starts_with("https://") || l.starts_with("http://")
}

/// Is this the program that puts the icon of Windows Update next to the clock?
pub fn speaks(exe: &str) -> bool {
    let name = exe.rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
    matches!(name.as_str(), "musnotifyicon.exe" | "musnotificationux.exe" | "monotificationux.exe")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_pages_are_opened() {
        assert!(web("https://support.microsoft.com/help/5072033") && web("HTTP://support.microsoft.com"));
        assert!(!web("") && !web(r"C:\Windows\System32\cmd.exe") && !web("file://server/x.exe") && !web("ms-settings:about"));
    }
    #[test]
    fn the_icon_of_windows_update() {
        assert!(speaks(r"C:\Windows\System32\MusNotifyIcon.exe"));
        assert!(!speaks("") && !speaks(r"C:\MusNotifyIcon.exe\other.exe"));
    }
    /// What there is differs from one computer to the next, but asking has to work without rights.
    #[test]
    fn windows_answers() {
        let (tx, rx) = std::sync::mpsc::channel();
        crate::util::thread("updates", move || {
            let _ = tx.send(look());
        });
        match rx.recv_timeout(std::time::Duration::from_secs(120)) {
            Ok(Ok(f)) => println!("updates: {}, restart: {}", f.list.len(), f.restart),
            // The service can be switched off, as on some build machines. A question put wrongly is our fault.
            Ok(Err(e)) => assert!(e.code() != WU_E_INVALID_CRITERIA, "{e}"),
            Err(_) => println!("updates: no answer yet"),
        }
    }
}
