//! Windows registry read helpers for Gpt Researcher.

pub const APP_KEY: &str = "Software\\Gpt\\Gpt Researcher";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gpt Researcher";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gpt Researcher") },
        RegValue { name: "Version",     value: String::from("v2.1.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gpt Researcher") },
        RegValue { name: "Publisher",       value: String::from("Gpt") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gpt Researcher\\uninstall.exe\"") },
    ]
}
