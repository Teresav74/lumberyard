//! Windows registry read helpers for Lumberyard.

pub const APP_KEY: &str = "Software\\Lumberyard\\Lumberyard";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lumberyard";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lumberyard") },
        RegValue { name: "Version",     value: String::from("v3.2.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lumberyard") },
        RegValue { name: "Publisher",       value: String::from("Lumberyard") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lumberyard\\uninstall.exe\"") },
    ]
}
