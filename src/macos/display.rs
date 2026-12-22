//! Built-in display brightness via `CoreGraphics` and private `DisplayServices.framework`.

use std::ffi::CStr;

use super::load_symbol;

const DISPLAY_SERVICES: &CStr =
    c"/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices";

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGGetOnlineDisplayList(max: u32, displays: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayIsBuiltin(display: u32) -> i32;
    // Needed when re-enabling external display fallback:
    // fn CGMainDisplayID() -> u32;
}

pub fn get() -> Result<(u32, f32), String> {
    let id = builtin_display_id()?;
    Ok((id, read_brightness(id)?))
}

pub fn set(level: f32) -> Result<(u32, f32), String> {
    let set: unsafe extern "C" fn(u32, f32) -> i32 =
        load_symbol(DISPLAY_SERVICES, c"DisplayServicesSetBrightness")?;
    let id = builtin_display_id()?;

    // SAFETY: `id` is an online built-in display and caller validated `level` in 0.0..=1.0.
    match unsafe { set(id, level) } {
        0 => Ok((id, read_brightness(id)?)),
        rc => Err(format!("DisplayServicesSetBrightness error {rc}")),
    }
}

fn online_displays() -> Result<Vec<u32>, String> {
    let (mut ids, mut count) = ([0u32; 16], 0u32);
    // SAFETY: `ids` has capacity 16 and `count` is valid for writes.
    let err = unsafe { CGGetOnlineDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut count) };
    (err == 0)
        .then(|| ids[..count as usize].to_vec())
        .ok_or_else(|| format!("CGGetOnlineDisplayList failed: {err}"))
}

fn builtin_display_id() -> Result<u32, String> {
    online_displays()?
        .into_iter()
        // SAFETY: `id` is an online display ID from `CGGetOnlineDisplayList`.
        .find(|&id| unsafe { CGDisplayIsBuiltin(id) } != 0)
        .ok_or_else(|| "no built-in display found".into())
}

fn read_brightness(id: u32) -> Result<f32, String> {
    let get: unsafe extern "C" fn(u32, *mut f32) -> i32 =
        load_symbol(DISPLAY_SERVICES, c"DisplayServicesGetBrightness")?;
    let mut level = 0.0f32;
    // SAFETY: `DisplayServicesGetBrightness` writes to `level` and returns 0 on success.
    match unsafe { get(id, &mut level) } {
        0 => Ok(level),
        rc => Err(format!("DisplayServicesGetBrightness error {rc}")),
    }
}

// External display support (disabled for now):
//
// pub struct DisplayReading {
//     pub id: u32,
//     pub builtin: bool,
//     pub brightness: Result<f32, i32>,
// }
//
// pub fn get_all() -> Result<Vec<DisplayReading>, String> {
//     let get: unsafe extern "C" fn(u32, *mut f32) -> i32 =
//         load_symbol(DISPLAY_SERVICES, c"DisplayServicesGetBrightness")?;
//     Ok(online_displays()?
//         .into_iter()
//         .map(|id| {
//             let builtin = unsafe { CGDisplayIsBuiltin(id) } != 0;
//             let mut level = 0.0f32;
//             let rc = unsafe { get(id, &mut level) };
//             DisplayReading {
//                 id,
//                 builtin,
//                 brightness: if rc == 0 { Ok(level) } else { Err(rc) },
//             }
//         })
//         .collect())
// }
