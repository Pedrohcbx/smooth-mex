//! Game controllers, as far as Windows numbers them: those for Xbox and what behaves like one.
use smooth_core::gear::Charge;
use windows::Win32::UI::Input::XboxController::*;

/// The battery of each controller that is there. Reads no buttons.
pub fn list() -> Vec<Option<Charge>> {
    (0..4)
        .filter_map(|n| {
            let mut b = XINPUT_BATTERY_INFORMATION::default();
            // 0: it worked. Everything else means there is none with this number.
            if unsafe { XInputGetBatteryInformation(n, BATTERY_DEVTYPE_GAMEPAD, &mut b) } != 0 || b.BatteryType == BATTERY_TYPE_DISCONNECTED {
                return None;
            }
            Some(match (b.BatteryType, b.BatteryLevel) {
                (BATTERY_TYPE_WIRED | BATTERY_TYPE_UNKNOWN, _) => None,
                (_, BATTERY_LEVEL_EMPTY) => Some(Charge::Empty),
                (_, BATTERY_LEVEL_LOW) => Some(Charge::Low),
                (_, BATTERY_LEVEL_MEDIUM) => Some(Charge::Medium),
                (_, BATTERY_LEVEL_FULL) => Some(Charge::Full),
                _ => None,
            })
        })
        .collect()
}
