//! Windows registry read helpers for Melodyne 5.

pub const APP_KEY: &str = "Software\\Melodyne\\Melodyne 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Melodyne 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Melodyne 5") },
        RegValue { name: "Version",     value: String::from("v3.0.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Melodyne 5") },
        RegValue { name: "Publisher",       value: String::from("Melodyne") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Melodyne 5\\uninstall.exe\"") },
    ]
}
