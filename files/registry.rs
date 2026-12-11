//! Windows registry read helpers for Jetbrains Fleet 1 30.

pub const APP_KEY: &str = "Software\\Jetbrains\\Jetbrains Fleet 1 30";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Jetbrains Fleet 1 30";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Jetbrains Fleet 1 30") },
        RegValue { name: "Version",     value: String::from("v3.0.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Jetbrains Fleet 1 30") },
        RegValue { name: "Publisher",       value: String::from("Jetbrains") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Jetbrains Fleet 1 30\\uninstall.exe\"") },
    ]
}
