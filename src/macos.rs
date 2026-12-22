//! macOS hardware controls via dynamically loaded private frameworks.

pub mod display;
pub mod keyboard;

use std::ffi::{CStr, c_void};
use std::mem;

fn dlerror_string() -> String {
    // SAFETY: `dlerror` returns NULL or a valid NUL-terminated string.
    let err = unsafe { libc::dlerror() };
    if err.is_null() {
        "unknown dlerror".into()
    } else {
        unsafe { CStr::from_ptr(err) }.to_string_lossy().into_owned()
    }
}

pub(crate) fn open_framework(path: &CStr) -> Result<*mut c_void, String> {
    // SAFETY: `path` is NUL-terminated; handle is intentionally leaked so Obj-C classes stay loaded.
    let h = unsafe { libc::dlopen(path.as_ptr(), libc::RTLD_NOW) };
    (!h.is_null())
        .then_some(h)
        .ok_or_else(|| format!("dlopen {path:?}: {}", dlerror_string()))
}

pub(crate) fn load_symbol<T: Copy>(framework: &CStr, symbol: &CStr) -> Result<T, String> {
    let h = open_framework(framework)?;
    // SAFETY: `h` is non-null and `symbol` is NUL-terminated.
    let sym = unsafe { libc::dlsym(h, symbol.as_ptr()) };
    if sym.is_null() {
        return Err(format!("dlsym {symbol:?}: {}", dlerror_string()));
    }
    // SAFETY: Caller supplies the exact C function pointer type `T`.
    Ok(unsafe { mem::transmute_copy(&sym) })
}
