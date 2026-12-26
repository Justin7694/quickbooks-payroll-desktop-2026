//! Windows registry read helpers for Quickbooks Payroll Desktop 2026.

pub const APP_KEY: &str = "Software\\Quickbooks\\Quickbooks Payroll Desktop 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Quickbooks Payroll Desktop 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Quickbooks Payroll Desktop 2026") },
        RegValue { name: "Version",     value: String::from("v3.6.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Quickbooks Payroll Desktop 2026") },
        RegValue { name: "Publisher",       value: String::from("Quickbooks") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Quickbooks Payroll Desktop 2026\\uninstall.exe\"") },
    ]
}
