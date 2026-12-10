//! Windows registry read helpers for Siemens Simcenter Star Ccm Plus.

pub const APP_KEY: &str = "Software\\Siemens\\Siemens Simcenter Star Ccm Plus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Siemens Simcenter Star Ccm Plus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Siemens Simcenter Star Ccm Plus") },
        RegValue { name: "Version",     value: String::from("v2.7.28") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Siemens Simcenter Star Ccm Plus") },
        RegValue { name: "Publisher",       value: String::from("Siemens") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Siemens Simcenter Star Ccm Plus\\uninstall.exe\"") },
    ]
}
