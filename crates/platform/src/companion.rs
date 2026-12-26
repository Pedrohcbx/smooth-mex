//! The companion: a Node.js process of our own, and the pipe to it. Only this Windows user may open the pipe, only the
//! process started here is spoken to, and it ends with us, whatever happens.
use std::io::Write;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use windows::core::{Owned, Result, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Security::Authorization::*;
use windows::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};
use windows::Win32::Security::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::JobObjects::*;
use windows::Win32::System::Pipes::*;
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::Win32::System::Threading::*;
use windows::Win32::System::IO::*;

/// Why there is no companion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    NoNode,
    /// It does not know what we ask of it.
    OldNode,
    NoFiles,
    Other,
}
impl From<windows::core::Error> for Fail {
    fn from(_: windows::core::Error) -> Self {
        Fail::Other
    }
}

/// Node.js, where its own installer puts it: in the programs of this computer, which only an administrator can change.
/// Not from `PATH`: any program could have put its own `node.exe` there.
pub fn node() -> Option<PathBuf> {
    let programs = crate::util::reg_text(HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion", "ProgramFilesDir")?;
    let installed = crate::util::reg_text(HKEY_LOCAL_MACHINE, r"SOFTWARE\Node.js", "InstallPath").map(PathBuf::from).filter(|p| p.starts_with(&programs));
    installed.into_iter().chain([Path::new(&programs).join("nodejs")]).map(|d| d.join("node.exe")).find(|p| p.is_file())
}

/// `N` random bytes, as text.
fn random<const N: usize>() -> Result<String> {
    let mut b = [0u8; N];
    unsafe { BCryptGenRandom(None, &mut b, BCRYPT_USE_SYSTEM_PREFERRED_RNG).ok()? };
    Ok(b.iter().map(|b| format!("{b:02x}")).collect())
}
/// Who we are, as Windows writes it in permissions.
fn user() -> Result<String> {
    unsafe {
        let mut t = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t)?;
        let t = Owned::new(t);
        // The structure is followed by the SID it points to.
        let mut b = [0u64; 32];
        let mut n = 0;
        GetTokenInformation(*t, TokenUser, Some(b.as_mut_ptr().cast()), size_of_val(&b) as u32, &mut n)?;
        let mut s = PWSTR::null();
        ConvertSidToStringSidW((*b.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut s)?;
        let text = s.to_string();
        LocalFree(Some(HLOCAL(s.0.cast())));
        Ok(text?)
    }
}

pub struct Pipe(Owned<HANDLE>);
// Every use has an event of its own, so reading and writing do not wait for each other.
unsafe impl Send for Pipe {}
unsafe impl Sync for Pipe {}
impl Pipe {
    fn create(name: &str) -> Result<Pipe> {
        unsafe {
            let mut sd = PSECURITY_DESCRIPTOR::default();
            ConvertStringSecurityDescriptorToSecurityDescriptorW(&HSTRING::from(format!("D:P(A;;GA;;;{})", user()?)), SDDL_REVISION_1, &mut sd, None)?;
            let sa = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: sd.0, bInheritHandle: false.into() };
            let open = PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED;
            let h = CreateNamedPipeW(&HSTRING::from(name), open, PIPE_TYPE_BYTE | PIPE_REJECT_REMOTE_CLIENTS, 1, 65536, 65536, 0, Some(&sa));
            let e = Error::from_thread();
            LocalFree(Some(HLOCAL(sd.0)));
            if h.is_invalid() {
                Err(e)
            } else {
                Ok(Pipe(Owned::new(h)))
            }
        }
    }
    /// Start something and wait for its end. `also`: give up when this process ends. How many bytes, or `None`.
    fn run(&self, ms: u32, also: Option<HANDLE>, f: impl FnOnce(*mut OVERLAPPED) -> Result<()>) -> Option<usize> {
        unsafe {
            let event = Owned::new(CreateEventW(None, true, false, PCWSTR::null()).ok()?);
            let mut o = OVERLAPPED { hEvent: *event, ..Default::default() };
            match f(&mut o) {
                Err(e) if e.code() == ERROR_PIPE_CONNECTED.to_hresult() => return Some(0),
                Err(e) if e.code() != ERROR_IO_PENDING.to_hresult() => return None,
                _ => {}
            }
            let wait: Vec<_> = [Some(*event), also].into_iter().flatten().collect();
            let done = WaitForMultipleObjects(&wait, false, ms) == WAIT_OBJECT_0;
            if !done {
                let _ = CancelIoEx(*self.0, Some(&o));
            }
            // Windows writes into `o` until it says that this is over.
            let mut n = 0;
            let r = GetOverlappedResult(*self.0, &o, &mut n, true);
            (done && r.is_ok()).then_some(n as usize)
        }
    }
    /// What has arrived. `None` when the other side is gone.
    pub fn read(&self, b: &mut [u8]) -> Option<usize> {
        self.run(INFINITE, None, |o| unsafe { ReadFile(*self.0, Some(b), None, Some(o)) }).filter(|n| *n > 0)
    }
    /// `false` when the other side is gone, or does not listen.
    pub fn write(&self, mut b: &[u8]) -> bool {
        while !b.is_empty() {
            match self.run(5000, None, |o| unsafe { WriteFile(*self.0, Some(b), None, Some(o)) }) {
                Some(n) if n > 0 => b = &b[n..],
                _ => return false,
            }
        }
        true
    }
}

/// The process, for as long as this is kept.
pub struct Companion {
    pub pipe: std::sync::Arc<Pipe>,
    /// The companion has to say it first.
    pub key: String,
    child: std::process::Child,
    /// Closing it ends everything in it. Windows closes it for us if we fall over.
    _job: Owned<HANDLE>,
}
unsafe impl Send for Companion {}
impl Companion {
    /// Start it and wait until it is connected. Not for the thread of the interface. `folder`: the one it may also write to.
    pub fn start(node: &Path, dir: &Path, folder: Option<&Path>) -> std::result::Result<Companion, Fail> {
        let main = dir.join("src").join("main.ts");
        if !main.is_file() {
            return Err(Fail::NoFiles);
        }
        let name = format!(r"\\.\pipe\smooth-{}", random::<16>()?);
        let (pipe, key) = (Pipe::create(&name)?, random::<32>()?);
        let job = unsafe { Owned::new(CreateJobObjectW(None, PCWSTR::null())?) };
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        unsafe { SetInformationJobObject(*job, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size_of_val(&limits) as u32)? };
        let mut c = Command::new(node);
        // It reads its own folder, and that is all: nothing is written, but for that one folder, and nothing started. The pipe counts as network.
        c.arg("--permission").arg("--allow-net").arg(format!("--allow-fs-read={}", dir.join("*").display()));
        if let Some(f) = folder {
            let all = f.join("*");
            c.arg(format!("--allow-fs-read={}", all.display())).arg(format!("--allow-fs-write={}", all.display()));
        }
        c.arg("--no-warnings").arg(&main);
        // Variables such as NODE_OPTIONS would change what it does.
        c.env_clear().envs(["SystemRoot", "TEMP"].iter().filter_map(|k| Some((k, std::env::var_os(k)?))));
        c.current_dir(dir).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0);
        let child = c.spawn().map_err(|_| Fail::Other)?;
        let mut me = Companion { pipe: std::sync::Arc::new(pipe), key, child, _job: job };
        let process = HANDLE(me.child.as_raw_handle());
        // It does nothing before it has read the name, so it cannot have started anything yet.
        if let Err(e) = unsafe { AssignProcessToJobObject(*me._job, process) } {
            let _ = me.child.kill();
            return Err(e.into());
        }
        // Not in the command line, where every program can read it.
        let first = smooth_core::companion::greeting(&name, &me.key, folder.and_then(Path::to_str));
        let told = me.child.stdin.take().is_some_and(|mut i| i.write_all(first.as_bytes()).is_ok());
        let there = told && me.pipe.run(10_000, Some(process), |o| unsafe { ConnectNamedPipe(*me.pipe.0, Some(o)) }).is_some();
        if !there {
            // 9: an option it does not know.
            let old = me.over(500) == Some(9);
            return Err(if old { Fail::OldNode } else { Fail::Other });
        }
        let mut pid = 0;
        unsafe { GetNamedPipeClientProcessId(*me.pipe.0, &mut pid)? };
        if pid == me.child.id() {
            Ok(me)
        } else {
            Err(Fail::Other)
        }
    }
    pub fn id(&self) -> u32 {
        self.child.id()
    }
    /// Wait for its end. With which code, if it came.
    pub fn over(&mut self, ms: u32) -> Option<i32> {
        unsafe { WaitForSingleObject(HANDLE(self.child.as_raw_handle()), ms) };
        self.child.try_wait().ok().flatten().and_then(|s| s.code())
    }
}
type Error = windows::core::Error;

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::companion::{format, parse, FromNode, Lines, Phase, ToNode};
    #[test]
    fn only_one_and_only_for_us() {
        let name = std::format!(r"\\.\pipe\smooth-{}", random::<16>().unwrap());
        let p = Pipe::create(&name).unwrap();
        assert!(Pipe::create(&name).is_err(), "nobody can put a second one beside it");
        assert!(user().unwrap().starts_with("S-1-"));
        let mut c = std::fs::OpenOptions::new().read(true).write(true).open(&name).unwrap();
        assert_eq!(p.run(1000, None, |o| unsafe { ConnectNamedPipe(*p.0, Some(o)) }), Some(0));
        assert!(p.write(b"hello"));
        let mut b = [0; 16];
        assert_eq!(std::io::Read::read(&mut c, &mut b).unwrap(), 5);
        c.write_all(b"yes").unwrap();
        assert_eq!((p.read(&mut b), &b[..3]), (Some(3), &b"yes"[..]));
        // Nobody takes it, so it gives up instead of waiting for ever.
        assert!(!p.write(&vec![0; 1 << 20]));
        drop(c);
        while p.read(&mut b).is_some() {}
        assert!(!p.write(b"gone"));
    }
    #[test]
    fn nobody_comes() {
        let p = Pipe::create(&std::format!(r"\\.\pipe\smooth-{}", random::<16>().unwrap())).unwrap();
        assert_eq!(p.run(100, None, |o| unsafe { ConnectNamedPipe(*p.0, Some(o)) }), None);
    }
    /// With the real one. `SMOOTH_NODE` is set where there is a Node.js that is new enough.
    #[test]
    fn it_starts_answers_and_ends_with_us() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(r"..\..\companion").canonicalize().unwrap();
        // The long form of a path that Windows gives here is not what Node.js expects.
        let dir = PathBuf::from(dir.to_string_lossy().trim_start_matches(r"\\?\"));
        assert_eq!(Companion::start(Path::new("node"), &dir.join("nowhere"), None).err(), Some(Fail::NoFiles));
        let Some(node) = std::env::var_os("SMOOTH_NODE") else { return };
        let mut c = Companion::start(Path::new(&node), &dir, Some(&std::env::temp_dir())).unwrap();
        let mut lines = Lines::default();
        let mut next = |c: &Companion| {
            let mut b = [0; 4096];
            loop {
                let n = c.pipe.read(&mut b).unwrap();
                if let Some(l) = lines.push(0, &b[..n]).unwrap().first() {
                    return parse(l).unwrap();
                }
            }
        };
        assert_eq!(next(&c), FromNode::Hello { key: c.key.clone() });
        assert!(c.pipe.write(&format(&ToNode::Welcome { on: vec!["test".into()] })));
        assert_eq!(next(&c), FromNode::State { name: "test".into(), state: Phase::Ready, code: None });
        assert!(c.pipe.write(&format(&ToNode::Bye)));
        assert_eq!(next(&c), FromNode::State { name: "test".into(), state: Phase::Off, code: None });
        assert_eq!(c.over(5000), Some(0));
        // And one that is not asked nicely.
        let c = Companion::start(Path::new(&node), &dir, None).unwrap();
        let p = unsafe { Owned::new(OpenProcess(PROCESS_SYNCHRONIZE, false, c.id()).unwrap()) };
        drop(c);
        assert_eq!(unsafe { WaitForSingleObject(*p, 5000) }, WAIT_OBJECT_0);
    }
}
