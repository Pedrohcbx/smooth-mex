//! Programs that start with Windows, from the places Task Manager shows. Only read.
use crate::util::{reg_bytes, reg_text, reg_values};
use smooth_core::share::{program, Startup};
use std::path::PathBuf;
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
/// Task Manager's switches for them.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";

fn on(root: HKEY, kind: &str, name: &str) -> bool {
    reg_bytes(root, &format!(r"{APPROVED}\{kind}"), name).is_none_or(|b| b.first().is_none_or(|b| b & 1 == 0))
}

pub fn list() -> Vec<Startup> {
    let mut out = vec![];
    for (root, path, kind) in [(HKEY_CURRENT_USER, RUN, "Run"), (HKEY_LOCAL_MACHINE, RUN, "Run"), (HKEY_LOCAL_MACHINE, RUN32, "Run32")] {
        for name in reg_values(root, path) {
            let file = program(&reg_text(root, path, &name).unwrap_or_default());
            out.push(Startup { on: on(root, kind, &name), name, file });
        }
    }
    for (root, var) in [(HKEY_CURRENT_USER, "APPDATA"), (HKEY_LOCAL_MACHINE, "ProgramData")] {
        let Some(base) = std::env::var_os(var) else { continue };
        let dir = PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs\Startup");
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let file = e.file_name().to_string_lossy().into_owned();
            if !file.eq_ignore_ascii_case("desktop.ini") {
                out.push(Startup { name: crate::util::file_stem(&file), on: on(root, "StartupFolder", &file), file });
            }
        }
    }
    for s in &mut out {
        s.name = s.name.chars().take(80).collect();
    }
    out.sort_by_key(|s| s.name.to_lowercase());
    out.truncate(100);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::{reg_delete_tree, reg_set_text};
    #[test]
    fn the_names_of_values() {
        let key = r"Software\SmoothTest\Values";
        reg_set_text(HKEY_CURRENT_USER, key, "one", "1").unwrap();
        reg_set_text(HKEY_CURRENT_USER, key, "two two", "2").unwrap();
        let v = reg_values(HKEY_CURRENT_USER, key);
        reg_delete_tree(HKEY_CURRENT_USER, r"Software\SmoothTest");
        assert_eq!(v, ["one", "two two"]);
        assert!(reg_values(HKEY_CURRENT_USER, key).is_empty());
        assert!(list().iter().all(|s| !s.file.contains(['\\', '/', '"'])));
    }
}
