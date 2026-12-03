use std::path::Path;

pub const SCRIPT_DIR: &str = r"C:\Users\Administrator\prod";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptKind {
    K,
    Kv2,
    D,
    Net,
    Usb,
    Temp,
}

pub fn script_names() -> [&'static str; 6] {
    [
        "k.bat", "d.bat", "temp.bat", "kv2.bat", "net.bat", "usb.bat",
    ]
}

pub fn script_file_name(kind: ScriptKind) -> &'static str {
    match kind {
        ScriptKind::K => "k.bat",
        ScriptKind::Kv2 => "kv2.bat",
        ScriptKind::D => "d.bat",
        ScriptKind::Net => "net.bat",
        ScriptKind::Usb => "usb.bat",
        ScriptKind::Temp => "temp.bat",
    }
}

pub fn script_content(
    kind: ScriptKind,
    student_path: &Path,
    student_exe: &str,
    del_multi_client: bool,
    logout: bool,
) -> String {
    let path = student_path.display();
    match kind {
        ScriptKind::D => {
            let mut text = format!(
                "@ECHO OFF\ntitle OsEasyToolBox-Helper\ncd /D \"{path}\"\ntimeout 1\n\
                 del /F /S OeNetLimitSetup.exe\n\
                 del /F /S OeNetLimit.sys\n\
                 del /F /S OeNetLimit.inf\n\
                 del /F /S LockKeyboard.dll\n\
                 del /F /S LoadDriver.exe\n\
                 del /F /S oenetlimitx64.cat\n\
                 del /F /S BlackSlient.exe\n\
                 cd x86\n\
                 del /F /S LISSNetInfoSniffer.exe\n\
                 cd ..\n"
            );
            if del_multi_client {
                text.push_str("del /F /S MultiClient.exe\n");
            }
            if logout {
                text.push_str("timeout 5\nshutdown /l\n");
            }
            text.push_str("exit\n");
            text
        }
        ScriptKind::Net => format!(
            "@ECHO OFF\ntitle OsEasyToolBoxUnlockNetHeler\n\n\
             sc stop MMPC\n\
             :a\n\
             taskkill /f /t /im {student_exe}\n\
             taskkill /f /t /im DeviceControl_x64.exe\n\
             goto a\n"
        ),
        ScriptKind::Usb => concat!(
            "@ECHO OFF\n",
            "title OsEasyToolBoxUnlockUSBHeler\n\n",
            "rem easyusbflt is registered as the USB class upper filter. Remove that\n",
            "rem registration before touching the driver, otherwise PnP keeps trying\n",
            "rem to load a missing filter and a Windows To Go boot disk fails with\n",
            "rem 0x7B (INACCESSIBLE_BOOT_DEVICE).\n",
            "reg delete \"HKLM\\SYSTEM\\CurrentControlSet\\Control\\Class\\{36FC9E60-C465-11CF-8056-444553540000}\" /v UpperFilters /f >nul 2>&1\n\n",
            "rem Only delete the driver file once the filter value is really gone.\n",
            "reg query \"HKLM\\SYSTEM\\CurrentControlSet\\Control\\Class\\{36FC9E60-C465-11CF-8056-444553540000}\" /v UpperFilters >nul 2>&1\n",
            "if errorlevel 1 del /F /Q \"C:\\Windows\\System32\\drivers\\easyusbflt.sys\" >nul 2>&1\n\n",
            "sc stop easyusbflt >nul 2>&1\n",
            "sc delete easyusbflt >nul 2>&1\n",
            "timeout 5\n",
            "shutdown /r /t 5\n"
        )
        .to_string(),
        ScriptKind::K => format!(
            "@ECHO OFF\ntitle OsEasyToolBoxKiller\n:awa\n\
             taskkill /f /t /im {student_exe}\ngoto awa\n"
        ),
        ScriptKind::Kv2 => format!(
            "@ECHO OFF\ntitle OsEasyToolBoxKillerV2\n:awa\n\
             for %%p in (Ctsc_Multi.exe,DeviceControl_x64.exe,HRMon.exe,MultiClient.exe,\
             OActiveII-Client.exe,OEClient.exe,OELogSystem.exe,OEUpdate.exe,OEProtect.exe,\
             ProcessProtect.exe,RunClient.exe,ServerOSS.exe,{student_exe},wfilesvr.exe,\
             tvnserver.exe,updatefilesvr.exe,ScreenRender.exe) do taskkill /f /IM %%p\n\
             goto awa\n"
        ),
        ScriptKind::Temp => "@ECHO OFF\nexit\n".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::scripts::{script_content, script_file_name, script_names, ScriptKind};

    const STUDENT_PATH: &str = r"C:\Program Files (x86)\Os-Easy\os-easy multicast teaching system\";

    #[test]
    fn script_names_have_expected_order() {
        assert_eq!(
            script_names(),
            ["k.bat", "d.bat", "temp.bat", "kv2.bat", "net.bat", "usb.bat"]
        );
    }

    #[test]
    fn script_file_name_matches_every_known_script() {
        let names = [
            script_file_name(ScriptKind::K),
            script_file_name(ScriptKind::Kv2),
            script_file_name(ScriptKind::D),
            script_file_name(ScriptKind::Net),
            script_file_name(ScriptKind::Usb),
            script_file_name(ScriptKind::Temp),
        ];
        for name in names {
            assert!(script_names().contains(&name), "{name}");
        }
    }

    #[test]
    fn d_script_quotes_student_path_and_includes_optional_logout() {
        let content = script_content(
            ScriptKind::D,
            Path::new(STUDENT_PATH),
            "MmcStudent.exe",
            true,
            true,
        );
        assert!(
            content.contains(
                r#"cd /D "C:\Program Files (x86)\Os-Easy\os-easy multicast teaching system\""#
            ),
            "{content}"
        );
        assert!(content.contains("del /F /S LockKeyboard.dll"), "{content}");
        assert!(content.contains("del /F /S MultiClient.exe"), "{content}");
        assert!(content.contains("shutdown /l"), "{content}");

        let no_logout = script_content(
            ScriptKind::D,
            Path::new(STUDENT_PATH),
            "MmcStudent.exe",
            false,
            false,
        );
        assert!(!no_logout.contains("shutdown"), "{no_logout}");
        assert!(!no_logout.contains("MultiClient.exe"), "{no_logout}");
    }

    #[test]
    fn net_script_contains_expected_commands() {
        let net = script_content(
            ScriptKind::Net,
            Path::new(STUDENT_PATH),
            "MmcStudent.exe",
            false,
            false,
        );
        assert!(net.contains("taskkill /f /t /im MmcStudent.exe"), "{net}");
        assert!(net.contains(":a"), "{net}");
        assert!(net.contains("goto a"), "{net}");
    }

    #[test]
    fn usb_script_removes_class_filter_before_deleting_driver() {
        let usb = script_content(
            ScriptKind::Usb,
            Path::new(STUDENT_PATH),
            "Student.exe",
            false,
            false,
        );

        assert!(
            usb.contains(
                r#"reg delete "HKLM\SYSTEM\CurrentControlSet\Control\Class\{36FC9E60-C465-11CF-8056-444553540000}" /v UpperFilters /f"#
            ),
            "{usb}"
        );
        assert!(usb.contains("reg query"), "{usb}");
        assert!(usb.contains("if errorlevel 1"), "{usb}");
        assert!(usb.contains("sc delete easyusbflt"), "{usb}");
        assert!(usb.contains("shutdown /r"), "{usb}");
        assert!(!usb.contains("shutdown /l"), "{usb}");

        // Removing the class filter must happen before the driver file is deleted.
        // Otherwise PnP keeps trying to load a missing filter, and a Windows To Go
        // boot disk becomes inaccessible (0x7B INACCESSIBLE_BOOT_DEVICE).
        assert!(usb.find("reg delete") < usb.find("easyusbflt.sys"), "{usb}");
        assert!(usb.find("reg query") < usb.find("easyusbflt.sys"), "{usb}");
    }
}
