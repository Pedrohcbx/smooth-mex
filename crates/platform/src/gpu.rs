//! Load, memory and temperature of an NVIDIA graphics card, from the library its driver brings along.
//! It only answers questions: no driver of ours, no administrator, nothing is set.
use std::ffi::{c_char, c_void, CStr};
use std::mem::transmute_copy;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::*;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Gpu {
    pub name: String,
    /// 0–1.
    pub load: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    /// In degrees Celsius.
    pub temp: Option<f32>,
}

type Device = *mut c_void;
type Plain = unsafe extern "C" fn() -> i32;
#[repr(C)]
#[derive(Default)]
struct Rates {
    gpu: u32,
    memory: u32,
}
#[repr(C)]
#[derive(Default)]
struct Memory {
    total: u64,
    free: u64,
    used: u64,
}

/// The library, unloaded when this goes away.
struct Library(HMODULE);
impl Library {
    fn open() -> Option<Library> {
        // Only from the folder of Windows, where nobody but an administrator can put anything.
        unsafe { LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok().map(Library) }
    }
    /// # Safety
    /// `F` must be the type of that function.
    unsafe fn get<F: Copy>(&self, name: PCSTR) -> Option<F> {
        const { assert!(size_of::<F>() == size_of::<usize>()) };
        unsafe { GetProcAddress(self.0, name).map(|f| transmute_copy(&f)) }
    }
}
impl Drop for Library {
    fn drop(&mut self) {
        unsafe {
            let _ = FreeLibrary(self.0);
        }
    }
}

/// The first card. Kept only as long as somebody looks at the numbers.
pub struct Card {
    device: Device,
    name: String,
    rates: unsafe extern "C" fn(Device, *mut Rates) -> i32,
    memory: unsafe extern "C" fn(Device, *mut Memory) -> i32,
    heat: unsafe extern "C" fn(Device, u32, *mut u32) -> i32,
    end: Plain,
    _lib: Library,
}
impl Card {
    /// `None` without a card of NVIDIA, or without its driver.
    pub fn open() -> Option<Card> {
        unsafe {
            let lib = Library::open()?;
            let start: Plain = lib.get(s!("nvmlInit_v2"))?;
            let end: Plain = lib.get(s!("nvmlShutdown"))?;
            let find: unsafe extern "C" fn(u32, *mut Device) -> i32 = lib.get(s!("nvmlDeviceGetHandleByIndex_v2"))?;
            let name: unsafe extern "C" fn(Device, *mut c_char, u32) -> i32 = lib.get(s!("nvmlDeviceGetName"))?;
            let rates = lib.get(s!("nvmlDeviceGetUtilizationRates"))?;
            let memory = lib.get(s!("nvmlDeviceGetMemoryInfo"))?;
            let heat = lib.get(s!("nvmlDeviceGetTemperature"))?;
            if start() != 0 {
                return None;
            }
            // From here on it is ended when `card` goes.
            let mut card = Card { device: std::ptr::null_mut(), name: String::new(), rates, memory, heat, end, _lib: lib };
            if find(0, &mut card.device) != 0 {
                return None;
            }
            let mut b = [0 as c_char; 96];
            if name(card.device, b.as_mut_ptr(), b.len() as u32 - 1) == 0 {
                let full = CStr::from_ptr(b.as_ptr()).to_string_lossy().into_owned();
                card.name = full.strip_prefix("NVIDIA ").unwrap_or(&full).to_string();
            }
            Some(card)
        }
    }
    /// `None` when the card does not answer any more, for example after its driver was updated.
    pub fn read(&self) -> Option<Gpu> {
        let (mut r, mut m, mut t) = (Rates::default(), Memory::default(), 0u32);
        unsafe {
            if (self.rates)(self.device, &mut r) != 0 || (self.memory)(self.device, &mut m) != 0 {
                return None;
            }
            // 0 is the sensor of the chip, the only one there is.
            let temp = ((self.heat)(self.device, 0, &mut t) == 0).then_some(t as f32);
            Some(Gpu { name: self.name.clone(), load: (r.gpu as f32 / 100.0).min(1.0), mem_used: m.used, mem_total: m.total, temp })
        }
    }
}
impl Drop for Card {
    fn drop(&mut self) {
        unsafe {
            (self.end)();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Most computers that run this have no such card. Then there is nothing to see, and nothing goes wrong.
    #[test]
    fn a_card_answers_or_there_is_none() {
        for _ in 0..2 {
            if let Some(g) = Card::open().and_then(|c| c.read()) {
                assert!(g.load <= 1.0 && g.mem_used <= g.mem_total);
            }
        }
    }
}
