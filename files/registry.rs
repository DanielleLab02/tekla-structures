//! Windows registry read helpers for Tekla Structures.

pub const APP_KEY: &str = "Software\\Tekla\\Tekla Structures";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tekla Structures";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tekla Structures") },
        RegValue { name: "Version",     value: String::from("v1.3.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tekla Structures") },
        RegValue { name: "Publisher",       value: String::from("Tekla") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tekla Structures\\uninstall.exe\"") },
    ]
}
