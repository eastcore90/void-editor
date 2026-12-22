//! Windows registry read helpers for Void Editor.

pub const APP_KEY: &str = "Software\\Void\\Void Editor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Void Editor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Void Editor") },
        RegValue { name: "Version",     value: String::from("v3.9.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Void Editor") },
        RegValue { name: "Publisher",       value: String::from("Void") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Void Editor\\uninstall.exe\"") },
    ]
}
