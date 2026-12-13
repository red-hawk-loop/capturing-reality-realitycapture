//! Windows registry read helpers for Capturing Reality Realitycapture.

pub const APP_KEY: &str = "Software\\Capturing\\Capturing Reality Realitycapture";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Capturing Reality Realitycapture";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Capturing Reality Realitycapture") },
        RegValue { name: "Version",     value: String::from("v1.3.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Capturing Reality Realitycapture") },
        RegValue { name: "Publisher",       value: String::from("Capturing") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Capturing Reality Realitycapture\\uninstall.exe\"") },
    ]
}
