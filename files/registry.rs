//! Windows registry read helpers for Reallusion Skingen Plugin.

pub const APP_KEY: &str = "Software\\Reallusion\\Reallusion Skingen Plugin";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Reallusion Skingen Plugin";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Reallusion Skingen Plugin") },
        RegValue { name: "Version",     value: String::from("v2.5.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Reallusion Skingen Plugin") },
        RegValue { name: "Publisher",       value: String::from("Reallusion") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Reallusion Skingen Plugin\\uninstall.exe\"") },
    ]
}
