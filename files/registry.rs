//! Windows registry read helpers for Fontbase Awesome Pro 3.

pub const APP_KEY: &str = "Software\\Fontbase\\Fontbase Awesome Pro 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fontbase Awesome Pro 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fontbase Awesome Pro 3") },
        RegValue { name: "Version",     value: String::from("v4.5.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fontbase Awesome Pro 3") },
        RegValue { name: "Publisher",       value: String::from("Fontbase") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fontbase Awesome Pro 3\\uninstall.exe\"") },
    ]
}
