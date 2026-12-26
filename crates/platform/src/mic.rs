//! Microphones, switched off where Windows keeps them, so that no program hears anything.
use crate::util::take;
use crate::Post;
use smooth_core::mic::{silent, Mic as One, Silence};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::mpsc::{channel, Sender};
use windows::core::*;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::Endpoints::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mic {
    /// Is there one at all?
    pub there: bool,
    pub muted: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Refresh,
    Toggle,
}

/// Hears about one microphone. Programs that adjust its level by themselves do so all the time; only the switch is of interest.
#[implement(IAudioEndpointVolumeCallback)]
struct Switch(Sender<Cmd>, AtomicU8);
impl IAudioEndpointVolumeCallback_Impl for Switch_Impl {
    fn OnNotify(&self, d: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        let now = unsafe { d.as_ref() }.map_or(2, |d| d.bMuted.as_bool() as u8);
        if self.1.swap(now, Relaxed) != now {
            let _ = self.0.send(Cmd::Refresh);
        }
        Ok(())
    }
}
#[implement(IMMNotificationClient)]
struct Plugs(Sender<Cmd>);
impl IMMNotificationClient_Impl for Plugs_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        let _ = self.0.send(Cmd::Refresh);
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, _: ERole, _: &PCWSTR) -> Result<()> {
        if flow == eCapture {
            let _ = self.0.send(Cmd::Refresh);
        }
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

/// Microphones and headsets, and whatever else Windows uses as one. A line input that records the computer is left alone.
fn devices(e: &IMMDeviceEnumerator) -> Result<Vec<(String, IMMDevice)>> {
    unsafe {
        let main: Vec<String> = [eConsole, eCommunications].into_iter().filter_map(|r| e.GetDefaultAudioEndpoint(eCapture, r).ok()?.GetId().ok()).map(take).collect();
        let c = e.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        let mut out = vec![];
        for i in 0..c.GetCount()? {
            let d = c.Item(i)?;
            let id = take(d.GetId()?);
            let form = d.OpenPropertyStore(STGM_READ).and_then(|p| p.GetValue(&PKEY_AudioEndpoint_FormFactor)).ok().and_then(|v| u32::try_from(&v).ok()).unwrap_or(0) as i32;
            if main.contains(&id) || [Microphone.0, Headset.0, Handset.0].contains(&form) {
                out.push((id, d));
            }
        }
        Ok(out)
    }
}

struct Open {
    id: String,
    volume: IAudioEndpointVolume,
    ear: IAudioEndpointVolumeCallback,
}
impl Drop for Open {
    fn drop(&mut self) {
        unsafe {
            let _ = self.volume.UnregisterControlChangeNotify(&self.ear);
        }
    }
}
fn read(open: &[Open]) -> Vec<One> {
    open.iter().map(|o| One { id: o.id.clone(), muted: unsafe { o.volume.GetMute() }.is_ok_and(|m| m.as_bool()) }).collect()
}

/// Runs until the sender is dropped. `true` with an answer to `Toggle`, which comes even if nothing could be changed.
pub fn start(post: Post<(Mic, bool)>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    let own = tx.clone();
    crate::util::thread("microphone", move || unsafe {
        let Ok(e) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return };
        let plugs: IMMNotificationClient = Plugs(own.clone()).into();
        let _ = e.RegisterEndpointNotificationCallback(&plugs);
        let mut open: Vec<Open> = vec![];
        let mut silence = Silence::default();
        let mut last = Mic::default();
        let mut toggles = 0;
        loop {
            let now = devices(&e).unwrap_or_default();
            open.retain(|o| now.iter().any(|d| d.0 == o.id));
            for (id, d) in now {
                if open.iter().any(|o| o.id == id) {
                    continue;
                }
                if let Ok(volume) = d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                    let ear: IAudioEndpointVolumeCallback = Switch(own.clone(), AtomicU8::new(2)).into();
                    let _ = volume.RegisterControlChangeNotify(&ear);
                    open.push(Open { id, volume, ear });
                }
            }
            let mut change = silence.look(&read(&open));
            if toggles % 2 == 1 {
                change = silence.toggle(&read(&open));
            }
            for (id, muted) in change {
                if let Some(o) = open.iter().find(|o| o.id == id) {
                    let _ = o.volume.SetMute(muted, std::ptr::null());
                }
            }
            // What is said is what Windows says, not what was asked for.
            let all = read(&open);
            let mic = Mic { there: !all.is_empty(), muted: silent(&all) };
            if mic != last || toggles > 0 {
                last = mic;
                post((mic, toggles > 0));
            }
            let Ok(first) = rx.recv() else { break };
            toggles = std::iter::once(first).chain(rx.try_iter()).filter(|c| *c == Cmd::Toggle).count();
        }
        let _ = e.UnregisterEndpointNotificationCallback(&plugs);
    });
    tx
}
