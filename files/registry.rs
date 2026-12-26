//! Windows registry read helpers for Quickmacros Pro.

pub const APP_KEY: &str = "Software\\Quickmacros\\Quickmacros Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Quickmacros Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Quickmacros Pro") },
        RegValue { name: "Version",     value: String::from("v3.8.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Quickmacros Pro") },
        RegValue { name: "Publisher",       value: String::from("Quickmacros") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Quickmacros Pro\\uninstall.exe\"") },
    ]
}
