//! The question before the very first start: instead of the Windows taskbar, or beside it?
//! Asked by Windows' own dialog, before anything of ours is on the screen.
use crate::app::file;
use smooth_core::config::Config;
use smooth_core::i18n::tr;
use smooth_core::APP;
use std::path::PathBuf;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::UI::Controls::*;

/// Brings the taskbar back without any help from this program, which may be gone.
pub const RESCUE: &str = "restaurar-barra.cmd";

pub enum Start {
    Full,
    Trial,
    /// The question was closed.
    No,
}

/// Next to the program, where it is put together with it.
pub fn rescue() -> PathBuf {
    std::env::current_exe().unwrap_or_default().with_file_name(RESCUE)
}

/// Asks until the answer was "full mode" once. That answer is kept, so a copy that comes back after
/// a crash, or with Windows, does not ask.
pub fn ask() -> Start {
    let path = file("config.toml");
    let mut cfg = Config::load(&path);
    if cfg.general.full_mode {
        return Start::Full;
    }
    const FULL: i32 = 101;
    const TRIAL: i32 = 102;
    // The second line of a choice is smaller.
    let full = format!("{}\n{}", tr("Full mode"), tr("Replaces the Windows taskbar, and Start, Alt+Tab and Win+V open Smooth"));
    let trial = format!("{}\n{}", tr("Test mode"), tr("Lies over the middle of the Windows taskbar, which stays. No keys are taken"));
    match dialog(&[(FULL, &full), (TRIAL, &trial)], TRIAL) {
        Some(FULL) => {
            cfg.general.full_mode = true;
            // If this cannot be written, the question comes again next time.
            let _ = cfg.save(&path);
            Start::Full
        }
        Some(TRIAL) => Start::Trial,
        _ => Start::No,
    }
}

/// `None` when Windows cannot show it.
fn dialog(choices: &[(i32, &str)], usual: i32) -> Option<i32> {
    let rescue = rescue();
    let way = tr("If the taskbar is ever missing, press Ctrl+Shift+Esc, choose Run new task and start this file:");
    let mut text = format!("{way}\n\n{}", rescue.display());
    if !rescue.exists() {
        text += &format!("\n\n{}", tr("It is not there yet. Put it next to smooth.exe before you choose the full mode."));
    }
    let (title, main, text) = (HSTRING::from(APP), HSTRING::from(tr("How should Smooth start?")), HSTRING::from(text));
    let labels: Vec<HSTRING> = choices.iter().map(|c| HSTRING::from(c.1)).collect();
    let buttons: Vec<TASKDIALOG_BUTTON> = choices.iter().zip(&labels).map(|(c, l)| TASKDIALOG_BUTTON { nButtonID: c.0, pszButtonText: PCWSTR(l.as_ptr()) }).collect();
    let how = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        dwFlags: TDF_USE_COMMAND_LINKS | TDF_ALLOW_DIALOG_CANCELLATION | TDF_SIZE_TO_CONTENT,
        dwCommonButtons: TDCBF_CANCEL_BUTTON,
        pszWindowTitle: PCWSTR(title.as_ptr()),
        pszMainInstruction: PCWSTR(main.as_ptr()),
        pszContent: PCWSTR(text.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: usual,
        ..Default::default()
    };
    let mut answer = 0;
    unsafe { TaskDialogIndirect(&how, Some(&mut answer), None, None) }.ok().map(|_| answer)
}
