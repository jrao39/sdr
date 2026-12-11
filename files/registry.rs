//! Windows registry read helpers for Sdr.

pub const APP_KEY: &str = "Software\\Sdr\\Sdr";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sdr";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sdr") },
        RegValue { name: "Version",     value: String::from("v2.3.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sdr") },
        RegValue { name: "Publisher",       value: String::from("Sdr") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sdr\\uninstall.exe\"") },
    ]
}
