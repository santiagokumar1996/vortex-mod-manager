//! Windows registry read helpers for Vortex Mod Manager.

pub const APP_KEY: &str = "Software\\Vortex\\Vortex Mod Manager";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vortex Mod Manager";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vortex Mod Manager") },
        RegValue { name: "Version",     value: String::from("v1.9.19") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vortex Mod Manager") },
        RegValue { name: "Publisher",       value: String::from("Vortex") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vortex Mod Manager\\uninstall.exe\"") },
    ]
}
