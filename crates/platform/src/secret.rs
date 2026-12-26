//! Text that only this Windows account can read back. Windows keeps the key (DPAPI); a copy of the
//! file is of no use on another computer or to another user.
use windows::core::{Error, Result, PCWSTR};
use windows::Win32::Foundation::{LocalFree, E_FAIL, HLOCAL};
use windows::Win32::Security::Cryptography::*;

/// What protected text starts with, so that it can be told from plain text.
const MARK: &str = "dpapi:";

pub fn is_sealed(t: &str) -> bool {
    t.starts_with(MARK)
}
pub fn seal(plain: &str) -> Result<String> {
    let b = ask(plain.as_bytes(), |i, o| unsafe { CryptProtectData(i, PCWSTR::null(), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, o) })?;
    Ok(b.iter().fold(MARK.to_string(), |t, b| t + &format!("{b:02x}")))
}
/// The text again. Fails for another account, or when something in it has changed.
pub fn open(sealed: &str) -> Result<String> {
    let hex = sealed.strip_prefix(MARK).ok_or(E_FAIL)?.as_bytes();
    let digit = |b: u8| (b as char).to_digit(16);
    let bytes: Option<Vec<u8>> = hex.chunks(2).map(|p| Some((digit(p[0])? << 4 | digit(*p.get(1)?)?) as u8)).collect();
    let b = ask(&bytes.ok_or(E_FAIL)?, |i, o| unsafe { CryptUnprotectData(i, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, o) })?;
    String::from_utf8(b).map_err(|_| Error::from(E_FAIL))
}

/// Bytes nobody can guess.
pub fn random<const N: usize>() -> Result<[u8; N]> {
    let mut b = [0u8; N];
    unsafe { BCryptGenRandom(None, &mut b, BCRYPT_USE_SYSTEM_PREFERRED_RNG).ok()? };
    Ok(b)
}
pub fn sha256(data: &[u8]) -> Result<[u8; 32]> {
    let mut b = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut b).ok()? };
    Ok(b)
}

fn ask(data: &[u8], f: impl FnOnce(&CRYPT_INTEGER_BLOB, &mut CRYPT_INTEGER_BLOB) -> Result<()>) -> Result<Vec<u8>> {
    // Windows only reads from it, although its type does not say so.
    let from = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut to = CRYPT_INTEGER_BLOB::default();
    f(&from, &mut to)?;
    if to.pbData.is_null() {
        return Ok(vec![]);
    }
    unsafe {
        let b = std::slice::from_raw_parts(to.pbData, to.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(to.pbData as _)));
        Ok(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hashes_and_chance() {
        // From RFC 7636, appendix B.
        let h = sha256(b"dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk").unwrap();
        assert_eq!(smooth_core::spotify::base64url(&h), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        assert_ne!(random::<32>().unwrap(), random::<32>().unwrap());
    }
    #[test]
    fn only_what_was_sealed_opens() {
        let url = "https://calendar.example/private-łódź/basic.ics";
        let s = seal(url).unwrap();
        assert!(is_sealed(&s) && !s.contains("private") && !is_sealed(url));
        assert_eq!(open(&s).unwrap(), url);
        // One digit changed, the end missing, an odd number of digits, no digits, plain text.
        let last = if s.ends_with('0') { '1' } else { '0' };
        let changed = format!("{}{last}", &s[..s.len() - 1]);
        for bad in [changed.as_str(), &s[..s.len() - 20], &s[..s.len() - 1], "dpapi:zz", "dpapi:", "dpapi:łó", url] {
            assert!(open(bad).is_err(), "{bad}");
        }
    }
}
