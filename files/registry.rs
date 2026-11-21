//! Windows registry read helpers for Pdf Xchange Editor Plus 10.

pub const APP_KEY: &str = "Software\\Pdf\\Pdf Xchange Editor Plus 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pdf Xchange Editor Plus 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pdf Xchange Editor Plus 10") },
        RegValue { name: "Version",     value: String::from("v3.7.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pdf Xchange Editor Plus 10") },
        RegValue { name: "Publisher",       value: String::from("Pdf") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pdf Xchange Editor Plus 10\\uninstall.exe\"") },
    ]
}
