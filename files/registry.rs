//! Windows registry read helpers for Universal Audio Ssl 4000 E Channel Strip.

pub const APP_KEY: &str = "Software\\Universal\\Universal Audio Ssl 4000 E Channel Strip";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Universal Audio Ssl 4000 E Channel Strip";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Universal Audio Ssl 4000 E Channel Strip") },
        RegValue { name: "Version",     value: String::from("v2.9.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Universal Audio Ssl 4000 E Channel Strip") },
        RegValue { name: "Publisher",       value: String::from("Universal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Universal Audio Ssl 4000 E Channel Strip\\uninstall.exe\"") },
    ]
}
