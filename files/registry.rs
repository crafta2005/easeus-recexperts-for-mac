//! Windows registry read helpers for Easeus Recexperts For Mac.

pub const APP_KEY: &str = "Software\\Easeus\\Easeus Recexperts For Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Easeus Recexperts For Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Easeus Recexperts For Mac") },
        RegValue { name: "Version",     value: String::from("v1.5.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Easeus Recexperts For Mac") },
        RegValue { name: "Publisher",       value: String::from("Easeus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Easeus Recexperts For Mac\\uninstall.exe\"") },
    ]
}
