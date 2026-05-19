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
    pub magic: u32,
    pub frame_num: u32,
    pub buttons: u64,

    pub lpad_x: i16,
    pub lpad_y: i16,
    pub rpad_x: i16,
    pub rpad_y: i16,

    pub accel_x: i16,
    pub accel_y: i16,
    pub accel_z: i16,

    pub gyro_pitch: i16,
    pub gyro_roll: i16,
    pub gyro_yaw: i16,

    pub pose_quat_w: i16,
    pub pose_quat_x: i16,
    pub pose_quat_y: i16,
    pub pose_quat_z: i16,

    pub ltrig: u16,
    pub rtrig: u16,

    pub lthumb_x: i16,
    pub lthumb_y: i16,
    pub rthumb_x: i16,
    pub rthumb_y: i16,

    pub lpad_force: u16,
    pub rpad_force: u16,

    pub lthumb_cap: u16,
    pub rthumb_cap: u16,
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
