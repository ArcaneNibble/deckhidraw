//! Raw access to Valve Steam Deck gamepad inputs
//!
//! This project is unofficial! This project is _not_ affiliated with Valve Corporation.
//!
//! This uses [hidraw](https://docs.kernel.org/hid/hidraw.html) to access inputs,
//! which bypasses any input remapping that might be performed by Steam.
//! This allows access to _all_ inputs, all in a single packet,
//! without having to integrate with any Steam APIs or to even have Steam open at all.
//! This is also not subject to limitations of Xbox-style gamepads.
//!
//! This code can be compiled for any platform, but finding the device node
//! will always fail on not-Linux.

#[cfg(target_os = "linux")]
use std::fs;
#[cfg(target_os = "linux")]
use std::path::Path;
use std::path::PathBuf;
use std::{io, mem::MaybeUninit};

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct InputReport {
    /// Always a fixed value of [INPUT_REPORT_MAGIC]
    pub magic: u32,
    /// Increments by 1 for each packet
    pub frame_num: u32,
    /// Digital buttons (1 bit = pressed)
    pub buttons: u64,

    /// Position of the finger on the capacitive touch pads
    ///
    /// x-axis increases going right, [-32 Ki, 32 Ki]
    ///
    /// y-axis increases going up, [-32 Ki, 32 Ki]
    pub lpad_x: i16,
    pub lpad_y: i16,
    pub rpad_x: i16,
    pub rpad_y: i16,

    /// Accelerometer X
    ///
    /// 1 G = 16384
    ///
    /// x-axis is + when standing up on left side
    pub accel_x: i16,
    /// Accelerometer Y
    ///
    /// y-axis is + when standing up on bottom edge
    pub accel_y: i16,
    /// Accelerometer Z
    ///
    /// z-axis is + when face up flat
    pub accel_z: i16,

    /// Gyro pitch
    ///
    /// 16.4 LSBs = 1 degree per second
    ///
    /// + is towards the player
    pub gyro_pitch: i16,
    /// Gyro roll
    ///
    /// + is flipping over towards the right
    pub gyro_roll: i16,
    /// Gyro yaw
    ///
    /// + is spinning towards the left
    pub gyro_yaw: i16,

    /// Sensor automatically-computed quaternion
    ///
    /// Range of [0, 32 Ki]
    pub pose_quat_w: i16,
    pub pose_quat_x: i16,
    pub pose_quat_y: i16,
    pub pose_quat_z: i16,

    /// Depth of the analog triggers, [0, 32 Ki]
    pub ltrig: u16,
    pub rtrig: u16,

    /// Position of the thumb sticks
    ///
    /// x-axis increases going right, [-32 Ki, 32 Ki]
    ///
    /// y-axis increases going up, [-32 Ki, 32 Ki]
    pub lthumb_x: i16,
    pub lthumb_y: i16,
    pub rthumb_x: i16,
    pub rthumb_y: i16,

    /// Force/strain sensors beneath the capacitive touch pads
    ///
    /// Range of [0, 32 Ki]
    pub lpad_force: u16,
    pub rpad_force: u16,

    /// Capacitive touch sensor on the thumb stick caps
    ///
    /// Range of [-10ish, 500ish]
    pub lthumb_cap: i16,
    pub rthumb_cap: i16,
}
impl From<[u8; 64]> for InputReport {
    fn from(value: [u8; 64]) -> Self {
        unsafe {
            let mut ret = MaybeUninit::zeroed();
            (ret.as_mut_ptr() as *mut u8)
                .copy_from_nonoverlapping(value.as_ptr(), std::mem::size_of::<Self>());
            ret.assume_init()
        }
    }
}

pub const INPUT_REPORT_MAGIC: u32 = 0x40090001;

#[cfg(target_os = "linux")]
fn is_deck_hidraw<P: AsRef<Path>>(p: P) -> io::Result<bool> {
    use std::collections::HashMap;

    let device_uevent_path = p.as_ref().join("device/uevent");
    let uevent_data = fs::read(device_uevent_path)?;

    let mut uevent_map = HashMap::new();
    for line in uevent_data.split(|&c| c == b'\n') {
        let line = line.trim_ascii();
        if line.len() > 0 {
            let mut line_split = line.splitn(2, |&c| c == b'=');
            let key = line_split.next().unwrap();
            let val = line_split.next().unwrap_or_default();
            uevent_map.insert(key, val);
        }
    }

    Ok(uevent_map.get(b"MODALIAS".as_slice())
        == Some(&b"hid:b0003g0103v000028DEp00001205".as_slice()))
}

#[cfg(target_os = "linux")]
pub fn find_deck_hidraw() -> io::Result<Option<PathBuf>> {
    let mut found_deck_hidraw = None;
    for hidraw_instance in fs::read_dir("/sys/class/hidraw")? {
        let hidraw_instance = hidraw_instance?;
        match is_deck_hidraw(hidraw_instance.path()) {
            Ok(true) => {
                found_deck_hidraw = Some(hidraw_instance);
                break;
            }
            _ => {}
        }
    }

    Ok(found_deck_hidraw.map(|inst| Path::new("/dev").join(inst.file_name())))
}

#[cfg(not(target_os = "linux"))]
pub fn find_deck_hidraw() -> io::Result<Option<PathBuf>> {
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::mem;

    const _INPUT_CORRECT_SIZE: () = assert!(mem::size_of::<InputReport>() == 64);
}
