//! Windows registry read helpers for Ma Lighting Grandma3 Onpc.

pub const APP_KEY: &str = "Software\\Ma\\Ma Lighting Grandma3 Onpc";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ma Lighting Grandma3 Onpc";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ma Lighting Grandma3 Onpc") },
        RegValue { name: "Version",     value: String::from("v1.3.27") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ma Lighting Grandma3 Onpc") },
        RegValue { name: "Publisher",       value: String::from("Ma") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ma Lighting Grandma3 Onpc\\uninstall.exe\"") },
    ]
}
