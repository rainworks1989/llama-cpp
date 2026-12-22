//! Windows registry read helpers for Llama Cpp.

pub const APP_KEY: &str = "Software\\Llama\\Llama Cpp";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Llama Cpp";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Llama Cpp") },
        RegValue { name: "Version",     value: String::from("v3.9.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Llama Cpp") },
        RegValue { name: "Publisher",       value: String::from("Llama") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Llama Cpp\\uninstall.exe\"") },
    ]
}
