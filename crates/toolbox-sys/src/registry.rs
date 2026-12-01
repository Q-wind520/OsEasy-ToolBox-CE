use toolbox_core::{Result, ToolError};
use windows::core::HSTRING;
use windows::Win32::Foundation::WIN32_ERROR;
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegSetValueExW, HKEY_LOCAL_MACHINE, KEY_SET_VALUE, REG_SZ,
};

pub fn write_registry_string(key: &str, value_name: &str, value: &str) -> Result<()> {
    let subkey = HSTRING::from(key);
    let name = HSTRING::from(value_name);
    let mut wide: Vec<u16> = value.encode_utf16().collect();
    wide.push(0);
    let bytes: Vec<u8> = wide.iter().flat_map(|u| u.to_le_bytes()).collect();

    unsafe {
        // SAFETY: subkey/name 是有效 HSTRING，hkey 由 RegOpenKeyExW 写入并在离开前关闭。
        let mut hkey = windows::Win32::System::Registry::HKEY::default();
        let opened = RegOpenKeyExW(HKEY_LOCAL_MACHINE, &subkey, None, KEY_SET_VALUE, &mut hkey);
        if opened != WIN32_ERROR(0) {
            return Err(ToolError::Win32 {
                op: "RegOpenKeyExW",
                code: opened.0 as i32,
            });
        }
        let written = RegSetValueExW(hkey, &name, None, REG_SZ, Some(&bytes));
        let _ = RegCloseKey(hkey);
        if written != WIN32_ERROR(0) {
            return Err(ToolError::Win32 {
                op: "RegSetValueExW",
                code: written.0 as i32,
            });
        }
    }
    Ok(())
}
