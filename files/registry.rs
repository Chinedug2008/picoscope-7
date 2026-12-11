//! Windows registry read helpers for Picoscope 7.

pub const APP_KEY: &str = "Software\\Picoscope\\Picoscope 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Picoscope 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Picoscope 7") },
        RegValue { name: "Version",     value: String::from("v1.8.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Picoscope 7") },
        RegValue { name: "Publisher",       value: String::from("Picoscope") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Picoscope 7\\uninstall.exe\"") },
    ]
}
