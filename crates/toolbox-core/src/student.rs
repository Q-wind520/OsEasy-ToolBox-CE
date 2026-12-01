pub fn default_student_paths() -> [&'static str; 3] {
    [
        "LissHelper.exe",
        "MultiClient.exe",
        "MouseKeyBoradControl.exe",
    ]
}

pub fn guess_version(exe_name: &str) -> Option<u16> {
    match exe_name {
        "LissHelper.exe" => Some(109),
        "MultiClient.exe" => Some(108),
        "MouseKeyBoradControl.exe" => Some(105),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::student::{default_student_paths, guess_version};

    #[test]
    fn known_student_executables_map_to_versions() {
        assert_eq!(guess_version("LissHelper.exe"), Some(109));
        assert_eq!(guess_version("MultiClient.exe"), Some(108));
        assert_eq!(guess_version("MouseKeyBoradControl.exe"), Some(105));
        assert_eq!(guess_version("Unknown.exe"), None);
    }

    #[test]
    fn default_paths_cover_all_three_version_probes() {
        assert_eq!(
            default_student_paths(),
            [
                "LissHelper.exe",
                "MultiClient.exe",
                "MouseKeyBoradControl.exe"
            ]
        );
    }
}
