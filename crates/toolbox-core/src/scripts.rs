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
            "sc delete easyusbflt\n",
            "sc delete easyusbflt\n",
            "timeout 1\n",
            "del C:\\Windows\\System32\\drivers\\easyusbflt.sys\n",
            "timeout 5\n",
            "shutdown /l\n"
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

    use crate::scripts::{script_content, script_names, ScriptKind};

    const STUDENT_PATH: &str = r"C:\Program Files (x86)\Os-Easy\os-easy multicast teaching system\";

    #[test]
    fn script_names_have_expected_order() {
        assert_eq!(
            script_names(),
            ["k.bat", "d.bat", "temp.bat", "kv2.bat", "net.bat", "usb.bat"]
        );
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
    fn net_and_usb_scripts_contain_expected_commands() {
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

        let usb = script_content(
            ScriptKind::Usb,
            Path::new(STUDENT_PATH),
            "Student.exe",
            false,
            false,
        );
        assert_eq!(usb.matches("sc delete easyusbflt").count(), 2, "{usb}");
    }
}
