//! Windows registry read helpers for Asus Aura Sync.

pub const APP_KEY: &str = "Software\\Asus\\Asus Aura Sync";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Asus Aura Sync";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Asus Aura Sync") },
        RegValue { name: "Version",     value: String::from("v1.1.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Asus Aura Sync") },
        RegValue { name: "Publisher",       value: String::from("Asus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Asus Aura Sync\\uninstall.exe\"") },
    ]
}
