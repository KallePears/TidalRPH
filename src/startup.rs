use std::io;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SAM_FLAGS, REG_SZ,
};

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: PCWSTR = w!("TidalRPH");

struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn check(status: WIN32_ERROR) -> io::Result<()> {
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(status.0 as i32))
    }
}

fn run_key(access: REG_SAM_FLAGS) -> io::Result<Key> {
    let mut key = HKEY::default();
    check(unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, None, access, &mut key) })?;
    Ok(Key(key))
}

pub fn enabled() -> bool {
    run_key(KEY_QUERY_VALUE).is_ok_and(|key| {
        (unsafe { RegQueryValueExW(key.0, RUN_VALUE, None, None, None, None) }) == ERROR_SUCCESS
    })
}

pub fn set(on: bool) -> io::Result<()> {
    let key = run_key(KEY_SET_VALUE)?;
    if !on {
        return match unsafe { RegDeleteValueW(key.0, RUN_VALUE) } {
            ERROR_FILE_NOT_FOUND => Ok(()),
            status => check(status),
        };
    }
    let command = format!("\"{}\" --hidden", std::env::current_exe()?.display());
    let data: Vec<u8> = command
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    check(unsafe { RegSetValueExW(key.0, RUN_VALUE, None, REG_SZ, Some(&data)) })
}
