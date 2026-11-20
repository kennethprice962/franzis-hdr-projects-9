//! Windows registry read helpers for Franzis Hdr Projects 9.

pub const APP_KEY: &str = "Software\\Franzis\\Franzis Hdr Projects 9";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Franzis Hdr Projects 9";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Franzis Hdr Projects 9") },
        RegValue { name: "Version",     value: String::from("v1.9.2") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Franzis Hdr Projects 9") },
        RegValue { name: "Publisher",       value: String::from("Franzis") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Franzis Hdr Projects 9\\uninstall.exe\"") },
    ]
}
