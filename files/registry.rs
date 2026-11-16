//! Windows registry read helpers for Fl Studio 24 Producer.

pub const APP_KEY: &str = "Software\\Fl\\Fl Studio 24 Producer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fl Studio 24 Producer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fl Studio 24 Producer") },
        RegValue { name: "Version",     value: String::from("v3.7.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fl Studio 24 Producer") },
        RegValue { name: "Publisher",       value: String::from("Fl") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fl Studio 24 Producer\\uninstall.exe\"") },
    ]
}
