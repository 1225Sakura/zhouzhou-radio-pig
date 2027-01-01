//! Windows 当前用户登录自启：HKCU\Software\Microsoft\Windows\CurrentVersion\Run。
//! 只有用户点击开关时才写注册表；应用正常启动不会擅自改动启动项。
use std::path::Path;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, NO_ERROR};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_NOEXPAND,
    RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
};

pub const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const DEFAULT_VALUE_NAME: &str = "ZhouzhouRadioV2";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutoStart {
    value_name: String,
}

impl AutoStart {
    pub fn new(value_name: impl Into<String>) -> Result<Self, String> {
        let value_name = value_name.into();
        if value_name.trim().is_empty() {
            return Err("启动项名称不能为空".into());
        }
        if value_name.contains('\0') {
            return Err("启动项名称不能包含 NUL".into());
        }
        if value_name.encode_utf16().count() > 255 {
            return Err("启动项名称过长".into());
        }
        Ok(Self { value_name })
    }

    pub fn system() -> Self {
        Self::new(DEFAULT_VALUE_NAME).expect("default startup value name is valid")
    }

    /// 读取当前用户 Run 值。缺失表示关闭；存在则返回完整命令行。
    pub fn status(&self) -> Result<Option<String>, String> {
        read_run_value(&self.value_name)
    }

    pub fn is_enabled(&self) -> Result<bool, String> {
        Ok(self.status()?.is_some())
    }

    /// 打开/关闭登录自启；命令由 exe 路径生成并带 --autostart 标记。
    pub fn set_enabled(&self, enabled: bool, exe: &Path) -> Result<(), String> {
        if enabled {
            let command = command_for_exe(exe)?;
            self.enable_command(&command)
        } else {
            self.disable()
        }
    }

    pub fn enable_command(&self, command: &str) -> Result<(), String> {
        let command = command.trim();
        if command.is_empty() {
            return Err("登录自启命令不能为空".into());
        }
        if command.contains('\0') {
            return Err("登录自启命令不能包含 NUL".into());
        }
        let subkey = wide_null(RUN_SUBKEY);
        let value_name = wide_null(&self.value_name);
        let mut key = HKEY::default();
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                None,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                None,
                &mut key,
                None,
            )
        };
        if status != NO_ERROR {
            return Err(win32_error("RegCreateKeyExW", status.0));
        }
        let guard = KeyGuard(key);
        let command_wide = wide_null(command);
        let bytes = unsafe {
            std::slice::from_raw_parts(
                command_wide.as_ptr().cast::<u8>(),
                command_wide.len() * std::mem::size_of::<u16>(),
            )
        };
        let status = unsafe {
            RegSetValueExW(
                guard.0,
                PCWSTR(value_name.as_ptr()),
                None,
                REG_SZ,
                Some(bytes),
            )
        };
        if status == NO_ERROR {
            Ok(())
        } else {
            Err(win32_error("RegSetValueExW", status.0))
        }
    }

    /// 删除 Run 值；值不存在也视为关闭成功。
    pub fn disable(&self) -> Result<(), String> {
        let subkey = wide_null(RUN_SUBKEY);
        let value_name = wide_null(&self.value_name);
        let mut key = HKEY::default();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                None,
                KEY_SET_VALUE,
                &mut key,
            )
        };
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        if status != NO_ERROR {
            return Err(win32_error("RegOpenKeyExW", status.0));
        }
        let guard = KeyGuard(key);
        let status = unsafe { RegDeleteValueW(guard.0, PCWSTR(value_name.as_ptr())) };
        if status == NO_ERROR || status == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            Err(win32_error("RegDeleteValueW", status.0))
        }
    }
}

/// 生成 Run 值命令。路径加双引号，带空格/中文也能正确启动。
pub fn command_for_exe(exe: &Path) -> Result<String, String> {
    if exe.as_os_str().is_empty() {
        return Err("当前程序路径为空".into());
    }
    let shown = exe.to_string_lossy();
    if shown.contains('"') || shown.contains('\0') {
        return Err("当前程序路径包含不能写入启动命令的字符".into());
    }
    Ok(format!("\"{shown}\" --autostart"))
}

struct KeyGuard(HKEY);
impl Drop for KeyGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn wide_null(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn win32_error(context: &str, code: u32) -> String {
    format!("{context} 失败（Win32 错误 {code}）")
}

fn read_run_value(value_name: &str) -> Result<Option<String>, String> {
    let subkey = wide_null(RUN_SUBKEY);
    let name = wide_null(value_name);
    let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND;
    let mut value_type = REG_SZ;
    let mut bytes = 0u32;
    let first = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(name.as_ptr()),
            flags,
            Some(&mut value_type),
            None,
            Some(&mut bytes),
        )
    };
    if first == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if first != NO_ERROR && first != ERROR_MORE_DATA {
        return Err(win32_error("RegGetValueW", first.0));
    }
    let units = (bytes as usize).div_ceil(2).max(1);
    let mut buffer = vec![0u16; units];
    let mut actual = bytes;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(name.as_ptr()),
            flags,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut actual),
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != NO_ERROR {
        return Err(win32_error("RegGetValueW", status.0));
    }
    let used = (actual as usize / 2).min(buffer.len());
    while buffer.last() == Some(&0) {
        buffer.pop();
    }
    let _ = used;
    let text = String::from_utf16_lossy(&buffer);
    if text.is_empty() {
        Ok(None)
    } else {
        Ok(Some(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_quotes_exe_paths_with_spaces_and_chinese() {
        let exe = Path::new(r"C:\Program Files\舟粥电台\zhouzhou-v2.exe");
        assert_eq!(
            command_for_exe(exe).unwrap(),
            r#""C:\Program Files\舟粥电台\zhouzhou-v2.exe" --autostart"#
        );
        assert!(command_for_exe(Path::new("")).is_err());
        let bad = Path::new("C:\\bad\"name\\x.exe");
        assert!(command_for_exe(bad).is_err());
    }

    #[test]
    fn isolated_run_value_roundtrip() {
        let name = format!(
            "ZhouzhouRadioV2-test-{}-{}",
            std::process::id(),
            zhouzhou_store::now_ms()
        );
        let autostart = AutoStart::new(name).unwrap();
        let cleanup = Cleanup(autostart.clone());
        assert!(cleanup.0.status().unwrap().is_none());
        assert!(!cleanup.0.is_enabled().unwrap());
        let command = r#""C:\Program Files\舟粥电台\zhouzhou-v2.exe" --autostart"#;
        cleanup.0.enable_command(command).unwrap();
        assert_eq!(cleanup.0.status().unwrap().as_deref(), Some(command));
        assert!(cleanup.0.is_enabled().unwrap());
        cleanup.0.disable().unwrap();
        assert!(cleanup.0.status().unwrap().is_none());
        // disable is idempotent
        cleanup.0.disable().unwrap();
    }

    #[test]
    fn rejects_empty_or_nul_command() {
        let autostart =
            AutoStart::new(format!("ZhouzhouRadioV2-test-valid-{}", std::process::id())).unwrap();
        assert!(autostart.enable_command("   ").is_err());
        assert!(autostart.enable_command("bad\0cmd").is_err());
    }

    struct Cleanup(AutoStart);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = self.0.disable();
        }
    }
}
