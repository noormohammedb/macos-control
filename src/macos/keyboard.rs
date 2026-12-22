//! Built-in keyboard backlight via private `CoreBrightness.framework`.

use std::ffi::CStr;

use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};

use super::open_framework;

const CORE_BRIGHTNESS: &CStr =
    c"/System/Library/PrivateFrameworks/CoreBrightness.framework/CoreBrightness";
pub const BUILTIN_ID: u64 = 1;

pub fn get() -> Result<f32, String> {
    let client = client()?;
    Ok(read_brightness(&client))
}

pub fn set(level: f32) -> Result<f32, String> {
    let client = client()?;
    // SAFETY: Matches `-(BOOL)setBrightness:(float)forKeyboard:(unsigned long long)`.
    let ok: bool = unsafe { msg_send![&*client, setBrightness: level, forKeyboard: BUILTIN_ID] };
    if !ok {
        return Err("setBrightness:forKeyboard: failed".into());
    }
    Ok(read_brightness(&client))
}

fn read_brightness(client: &AnyObject) -> f32 {
    // SAFETY: Matches `-(float)brightnessForKeyboard:(unsigned long long)`.
    unsafe { msg_send![client, brightnessForKeyboard: BUILTIN_ID] }
}

fn client() -> Result<Retained<AnyObject>, String> {
    open_framework(CORE_BRIGHTNESS)?;
    let cls = AnyClass::get(c"KeyboardBrightnessClient")
        .ok_or("KeyboardBrightnessClient class not found")?;
    // SAFETY: Matches `+[NSObject new]`.
    let client: Option<Retained<AnyObject>> = unsafe { msg_send![cls, new] };
    client.ok_or_else(|| "KeyboardBrightnessClient init failed".into())
}
