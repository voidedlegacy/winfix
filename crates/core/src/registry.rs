//! Thin wrapper over HKCU registry access.

use std::io;

/// Read a DWORD under HKCU. `Ok(None)` = key or value doesn't exist.
#[cfg(windows)]
pub fn read_dword(key: &str, value: &str) -> io::Result<Option<u32>> {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let result = hkcu
        .open_subkey(key)
        .and_then(|k| k.get_value::<u32, _>(value));

    match result {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Non-Windows stub so `cargo check` and rust-analyzer work on the Mac.
#[cfg(not(windows))]
pub fn read_dword(_key: &str, _value: &str) -> io::Result<Option<u32>> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "registry is Windows-only"))
}
