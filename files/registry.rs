//! Windows registry read helpers for Webex Desktop Pro.

pub const APP_KEY: &str = "Software\\Webex\\Webex Desktop Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Webex Desktop Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Webex Desktop Pro") },
        RegValue { name: "Version",     value: String::from("v4.8.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Webex Desktop Pro") },
        RegValue { name: "Publisher",       value: String::from("Webex") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Webex Desktop Pro\\uninstall.exe\"") },
    ]
}
