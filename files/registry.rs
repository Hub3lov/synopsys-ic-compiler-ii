//! Windows registry read helpers for Synopsys Ic Compiler Ii.

pub const APP_KEY: &str = "Software\\Synopsys\\Synopsys Ic Compiler Ii";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Synopsys Ic Compiler Ii";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Synopsys Ic Compiler Ii") },
        RegValue { name: "Version",     value: String::from("v2.6.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Synopsys Ic Compiler Ii") },
        RegValue { name: "Publisher",       value: String::from("Synopsys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Synopsys Ic Compiler Ii\\uninstall.exe\"") },
    ]
}
