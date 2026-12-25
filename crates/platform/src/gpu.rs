//! The graphics card, as the driver of NVIDIA describes it. Its library comes with the driver and is taken from the system's
//! folder only; without it there is simply no graphics card to show. Nothing is changed on the card.
use std::ffi::{c_char, c_int, c_uint, c_void};
use std::time::{Duration, Instant};
use windows::core::{s, w, PCSTR};
use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::System::LibraryLoader::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gpu {
    pub name: String,
    /// °C.
    pub temp: f32,
    /// 0–1.
    pub load: f32,
    pub mem_used: u64,
    pub mem_total: u64,
}

type Device = *mut c_void;
#[repr(C)]
#[derive(Default)]
struct Utilization {
    gpu: c_uint,
    memory: c_uint,
}
#[repr(C)]
#[derive(Default)]
struct Memory {
    total: u64,
    free: u64,
    used: u64,
}

struct Nvml {
    lib: HMODULE,
    device: Device,
    name: String,
    temperature: unsafe extern "C" fn(Device, c_int, *mut c_uint) -> c_int,
    load: unsafe extern "C" fn(Device, *mut Utilization) -> c_int,
    memory: unsafe extern "C" fn(Device, *mut Memory) -> c_int,
    shutdown: unsafe extern "C" fn() -> c_int,
}
impl Drop for Nvml {
    fn drop(&mut self) {
        unsafe {
            (self.shutdown)();
            let _ = FreeLibrary(self.lib);
        }
    }
}
impl Nvml {
    fn open() -> Option<Nvml> {
        unsafe {
            let lib = LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let r = Self::start(lib);
            if r.is_none() {
                let _ = FreeLibrary(lib);
            }
            r
        }
    }
    /// The signatures are those of `nvml.h`.
    unsafe fn start(lib: HMODULE) -> Option<Nvml> {
        unsafe {
            let get = |name: PCSTR| GetProcAddress(lib, name);
            let init: unsafe extern "C" fn() -> c_int = std::mem::transmute(get(s!("nvmlInit_v2"))?);
            let shutdown: unsafe extern "C" fn() -> c_int = std::mem::transmute(get(s!("nvmlShutdown"))?);
            let first: unsafe extern "C" fn(c_uint, *mut Device) -> c_int = std::mem::transmute(get(s!("nvmlDeviceGetHandleByIndex_v2"))?);
            let name: unsafe extern "C" fn(Device, *mut c_char, c_uint) -> c_int = std::mem::transmute(get(s!("nvmlDeviceGetName"))?);
            let temperature = std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(Device, c_int, *mut c_uint) -> c_int>(get(s!("nvmlDeviceGetTemperature"))?);
            let load = std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(Device, *mut Utilization) -> c_int>(get(s!("nvmlDeviceGetUtilizationRates"))?);
            let memory = std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(Device, *mut Memory) -> c_int>(get(s!("nvmlDeviceGetMemoryInfo"))?);
            if init() != 0 {
                return None;
            }
            let (mut device, mut text) = (std::ptr::null_mut(), [0u8; 96]);
            if first(0, &mut device) != 0 {
                shutdown();
                return None;
            }
            let known = name(device, text.as_mut_ptr().cast(), text.len() as c_uint) == 0;
            let end = text.iter().position(|b| *b == 0).unwrap_or(0);
            let name = if known { String::from_utf8_lossy(&text[..end]).into_owned() } else { String::new() };
            Some(Nvml { lib, device, name, temperature, load, memory, shutdown })
        }
    }
    fn read(&self) -> Option<Gpu> {
        let (mut t, mut u, mut m) = (0, Utilization::default(), Memory::default());
        unsafe {
            if (self.temperature)(self.device, 0, &mut t) != 0 {
                return None;
            }
            // Some cards do not tell these.
            let _ = (self.load)(self.device, &mut u);
            let _ = (self.memory)(self.device, &mut m);
        }
        Some(Gpu { name: self.name.clone(), temp: t as f32, load: u.gpu.min(100) as f32 / 100.0, mem_used: m.used, mem_total: m.total })
    }
}

/// Opens the library when it is first needed. Without one it does not try all the time.
#[derive(Default)]
pub struct Reader {
    open: Option<Nvml>,
    failed: Option<Instant>,
}
impl Reader {
    pub fn read(&mut self) -> Option<Gpu> {
        if self.open.is_none() {
            if self.failed.is_some_and(|t| t.elapsed() < Duration::from_secs(600)) {
                return None;
            }
            self.open = Nvml::open();
        }
        let g = self.open.as_ref().and_then(|n| n.read());
        // The driver may have been replaced.
        (self.open, self.failed) = if g.is_some() { (self.open.take(), None) } else { (None, Some(Instant::now())) };
        g
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_computer_without_one_is_fine() {
        let mut r = Reader::default();
        for _ in 0..2 {
            if let Some(g) = r.read() {
                assert!((0.0..=1.0).contains(&g.load) && g.temp < 150.0 && g.mem_used <= g.mem_total, "{g:?}");
            }
        }
    }
}
