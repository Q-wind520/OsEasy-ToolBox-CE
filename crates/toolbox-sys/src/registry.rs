use toolbox_core::{Result, ToolError};
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, WIN32_ERROR};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW, HKEY, HKEY_LOCAL_MACHINE,
    KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
};

/// Creates the key when it is missing and writes a `REG_SZ` value. `RegOpenKeyExW`
/// cannot create, and a clean system has no `sethc.exe` IFEO key, so creation is
/// required for the sticky-key hijack to work at all.
fn write_string_under(root: HKEY, subkey: &str, value_name: &str, value: &str) -> Result<()> {
    let subkey = HSTRING::from(subkey);
    let name = HSTRING::from(value_name);
    let mut wide: Vec<u16> = value.encode_utf16().collect();
    wide.push(0);
    let bytes: Vec<u8> = wide.iter().flat_map(|u| u.to_le_bytes()).collect();

    unsafe {
        // SAFETY: 子键由 RegCreateKeyExW 创建或打开，句柄在返回前关闭。
        let mut hkey = HKEY::default();
        let created = RegCreateKeyExW(
            root,
            &subkey,
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut hkey,
            None,
        );
        if created != WIN32_ERROR(0) {
            return Err(ToolError::Win32 {
                op: "RegCreateKeyExW",
                code: created.0 as i32,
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

/// Deletes a key and its subkeys. A key that does not exist is treated as
/// success so unregistering twice is idempotent.
fn delete_tree_under(root: HKEY, subkey: &str) -> Result<()> {
    let subkey = HSTRING::from(subkey);
    unsafe {
        // SAFETY: 子键是有效的 HSTRING，root 是预定义根键。
        let deleted = RegDeleteTreeW(root, &subkey);
        if deleted != WIN32_ERROR(0) && deleted != ERROR_FILE_NOT_FOUND {
            return Err(ToolError::Win32 {
                op: "RegDeleteTreeW",
                code: deleted.0 as i32,
            });
        }
    }
    Ok(())
}

pub fn write_registry_string(subkey: &str, value_name: &str, value: &str) -> Result<()> {
    write_string_under(HKEY_LOCAL_MACHINE, subkey, value_name, value)
}

pub fn delete_registry_tree(subkey: &str) -> Result<()> {
    delete_tree_under(HKEY_LOCAL_MACHINE, subkey)
}

#[cfg(test)]
mod tests {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, WIN32_ERROR};
    use windows::Win32::System::Registry::{
        RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_SZ,
    };

    use crate::registry::{delete_tree_under, write_string_under};

    #[test]
    fn create_write_and_delete_a_current_user_key() {
        let subkey = r"Software\OsEasyToolboxTest\sethc.exe";
        let _ = delete_tree_under(HKEY_CURRENT_USER, subkey);

        match write_string_under(HKEY_CURRENT_USER, subkey, "Debugger", r"C:\x\k.bat") {
            Ok(()) => {}
            Err(error) => panic!("write failed: {error}"),
        }

        let name = HSTRING::from(subkey);
        let value = HSTRING::from("Debugger");
        let mut buffer = [0u16; 64];
        let mut size = (buffer.len() * std::mem::size_of::<u16>()) as u32;
        let read = unsafe {
            // SAFETY: buffer 足够大，size 指明字节容量。
            RegGetValueW(
                HKEY_CURRENT_USER,
                &name,
                &value,
                RRF_RT_REG_SZ,
                None,
                Some(buffer.as_mut_ptr() as *mut _),
                Some(&mut size),
            )
        };
        assert_eq!(read, WIN32_ERROR(0), "value was not written");

        match delete_tree_under(HKEY_CURRENT_USER, subkey) {
            Ok(()) => {}
            Err(error) => panic!("delete failed: {error}"),
        }

        let mut hkey = HKEY::default();
        let opened = unsafe {
            // SAFETY: HKEY_CURRENT_USER 是预定义根键，name 是有效 HSTRING。
            RegOpenKeyExW(HKEY_CURRENT_USER, &name, None, KEY_READ, &mut hkey)
        };
        if opened != ERROR_FILE_NOT_FOUND {
            let _ = unsafe { windows::Win32::System::Registry::RegCloseKey(hkey) };
        }
        assert_eq!(opened, ERROR_FILE_NOT_FOUND, "key still exists");
    }

    #[test]
    fn deleting_a_missing_key_is_idempotent() {
        let subkey = r"Software\OsEasyToolboxTest\missing";
        let _ = delete_tree_under(HKEY_CURRENT_USER, subkey);
        match delete_tree_under(HKEY_CURRENT_USER, subkey) {
            Ok(()) => {}
            Err(error) => panic!("second delete failed: {error}"),
        }
    }
}
