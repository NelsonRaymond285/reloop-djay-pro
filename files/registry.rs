//! Windows registry read helpers for Reloop Djay Pro.

pub const APP_KEY: &str = "Software\\Reloop\\Reloop Djay Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Reloop Djay Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Reloop Djay Pro") },
        RegValue { name: "Version",     value: String::from("v4.4.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Reloop Djay Pro") },
        RegValue { name: "Publisher",       value: String::from("Reloop") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Reloop Djay Pro\\uninstall.exe\"") },
    ]
}
