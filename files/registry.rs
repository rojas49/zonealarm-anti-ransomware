//! Windows registry read helpers for Zonealarm Anti Ransomware.

pub const APP_KEY: &str = "Software\\Zonealarm\\Zonealarm Anti Ransomware";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Zonealarm Anti Ransomware";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Zonealarm Anti Ransomware") },
        RegValue { name: "Version",     value: String::from("v2.2.7") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Zonealarm Anti Ransomware") },
        RegValue { name: "Publisher",       value: String::from("Zonealarm") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Zonealarm Anti Ransomware\\uninstall.exe\"") },
    ]
}
