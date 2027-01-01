//! Rust 原生全局热键：在独立 Win32 线程 RegisterHotKey，WM_HOTKEY 转成动作队列。
//! 动作名仍是我们 v1.0.4 的 F1..F7 / toggleHidden；业务判断全部交给 AppRuntime。
use std::collections::{HashSet, VecDeque};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde_json::Value;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_NOREPEAT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, PeekMessageW, PostThreadMessageW, TranslateMessage, MSG,
    PM_NOREMOVE, WM_HOTKEY, WM_QUIT,
};

const MOD_ALT: u32 = 0x0001;
const MOD_CTRL: u32 = 0x0002;
const MOD_SHIFT: u32 = 0x0004;
const MOD_WIN: u32 = 0x0008;
const VK_F1: u32 = 0x70;
const MAX_HOTKEYS: i32 = 16;

/// v1 设置里的键 -> 运行时动作名 + 面向用户的动作名。
const ACTIONS: [(&str, &str, &str); 8] = [
    ("startNext", "F1", "开始 / 下一首"),
    ("break", "F2", "休息 / 继续"),
    ("draw", "F3", "盲盒抽"),
    ("undo", "F4", "撤销"),
    ("resingOrSkip", "F5", "重唱 / 跳过"),
    ("approve", "F6", "通过"),
    ("reject", "F7", "拒绝"),
    ("toggleHidden", "toggleHidden", "隐藏叠层"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HotkeyChord {
    pub modifiers: u32,
    pub virtual_key: u32,
}

#[derive(Clone, Debug)]
struct Binding {
    id: i32,
    action: &'static str,
    label: &'static str,
    source: String,
    chord: HotkeyChord,
}

struct WorkerInit {
    warnings: Vec<String>,
    thread_id: u32,
}

/// F1–F24，可带 v1 设置界面使用的 ^ ! # + 修饰（Ctrl/Alt/Win/Shift）。
pub fn parse_hotkey(text: &str) -> Result<HotkeyChord, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("按键为空".into());
    }
    let mut modifiers = 0u32;
    let mut rest = trimmed;
    loop {
        let mut chars = rest.chars();
        let Some(c) = chars.next() else {
            break;
        };
        let bit = match c {
            '^' => MOD_CTRL,
            '!' => MOD_ALT,
            '#' => MOD_WIN,
            '+' => MOD_SHIFT,
            _ => break,
        };
        modifiers |= bit;
        rest = chars.as_str();
    }
    let key = rest.trim().to_ascii_uppercase();
    if !key.starts_with('F') {
        return Err("目前支持 F1–F24 功能键".into());
    }
    let number: u32 = key[1..].parse().map_err(|_| "功能键名无效".to_string())?;
    if !(1..=24).contains(&number) {
        return Err("功能键号必须在 F1–F24".into());
    }
    Ok(HotkeyChord {
        modifiers,
        virtual_key: VK_F1 + number - 1,
    })
}

fn bindings_from_settings(settings: &Value) -> (Vec<Binding>, Vec<String>) {
    let defaults = settings.get("defaultHotkeys").and_then(Value::as_object);
    let custom = settings.get("hotkeys").and_then(Value::as_object);
    let mut seen = HashSet::new();
    let mut bindings = Vec::new();
    let mut warnings = Vec::new();
    let mut next_id = 1i32;
    for (setting_key, action, label) in ACTIONS {
        let value = custom
            .and_then(|o| o.get(setting_key))
            .or_else(|| defaults.and_then(|o| o.get(setting_key)));
        let Some(source) = value.and_then(Value::as_str).map(str::trim) else {
            continue;
        };
        if source.is_empty() {
            continue;
        }
        match parse_hotkey(source) {
            Ok(chord) => {
                if !seen.insert(chord) {
                    warnings.push(format!("{label} 的热键 {source} 与其他动作重复，未注册"));
                    continue;
                }
                bindings.push(Binding {
                    id: next_id,
                    action,
                    label,
                    source: source.to_string(),
                    chord,
                });
                next_id += 1;
                if next_id > MAX_HOTKEYS {
                    break;
                }
            }
            Err(error) => warnings.push(format!("{label} 的热键 {source} 无效：{error}")),
        }
    }
    (bindings, warnings)
}

/// 管理热键线程；UI 用 drain_actions 取动作。Drop 时发 WM_QUIT 并等待线程退出。
pub struct HotkeyService {
    queue: Arc<Mutex<VecDeque<String>>>,
    thread_id: Option<u32>,
    handle: Option<JoinHandle<()>>,
}

impl HotkeyService {
    pub fn start(settings: &Value) -> (Self, Vec<String>) {
        let (bindings, mut warnings) = bindings_from_settings(settings);
        let queue: Arc<Mutex<VecDeque<String>>> = Arc::new(Mutex::new(VecDeque::new()));
        if bindings.is_empty() {
            return (
                Self {
                    queue,
                    thread_id: None,
                    handle: None,
                },
                warnings,
            );
        }
        let thread_queue = Arc::clone(&queue);
        let (init_tx, init_rx) = mpsc::channel::<WorkerInit>();
        let handle = thread::spawn(move || {
            let mut registered: Vec<(i32, String)> = Vec::new();
            let mut thread_warnings = Vec::new();
            unsafe {
                let mut message = MSG::default();
                let _ = PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE);
                for binding in &bindings {
                    let modifiers = HOT_KEY_MODIFIERS(binding.chord.modifiers | MOD_NOREPEAT.0);
                    match RegisterHotKey(None, binding.id, modifiers, binding.chord.virtual_key) {
                        Ok(()) => registered.push((binding.id, binding.action.to_string())),
                        Err(error) => thread_warnings.push(format!(
                            "{} 热键 {} 注册失败（可能被其他程序占用，错误 {}）",
                            binding.label,
                            binding.source,
                            error.code().0
                        )),
                    }
                }
                let _ = init_tx.send(WorkerInit {
                    warnings: thread_warnings,
                    thread_id: GetCurrentThreadId(),
                });
                while GetMessageW(&mut message, None, 0, 0).0 > 0 {
                    if message.message == WM_HOTKEY {
                        let id = message.wParam.0 as i32;
                        if let Some((_, action)) = registered.iter().find(|(rid, _)| *rid == id) {
                            if let Ok(mut queue) = thread_queue.lock() {
                                queue.push_back(action.clone());
                            }
                        }
                    }
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
                for (id, _) in &registered {
                    let _ = UnregisterHotKey(None, *id);
                }
            }
        });
        match init_rx.recv_timeout(Duration::from_secs(2)) {
            Ok(init) => {
                warnings.extend(init.warnings);
                (
                    Self {
                        queue,
                        thread_id: Some(init.thread_id),
                        handle: Some(handle),
                    },
                    warnings,
                )
            }
            Err(_) => {
                warnings.push("热键线程没有响应，全局热键未启用".into());
                (
                    Self {
                        queue,
                        thread_id: None,
                        handle: None,
                    },
                    warnings,
                )
            }
        }
    }

    pub fn drain_actions(&self) -> Vec<String> {
        let Ok(mut queue) = self.queue.lock() else {
            return Vec::new();
        };
        queue.drain(..).collect()
    }
}

impl Drop for HotkeyService {
    fn drop(&mut self) {
        if let Some(id) = self.thread_id.take() {
            unsafe {
                let _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_v1_function_key_syntax_and_modifiers() {
        assert_eq!(
            parse_hotkey("F1").unwrap(),
            HotkeyChord {
                modifiers: 0,
                virtual_key: 0x70
            }
        );
        assert_eq!(
            parse_hotkey("f7").unwrap(),
            HotkeyChord {
                modifiers: 0,
                virtual_key: 0x76
            }
        );
        assert_eq!(
            parse_hotkey("^F3").unwrap(),
            HotkeyChord {
                modifiers: MOD_CTRL,
                virtual_key: 0x72
            }
        );
        assert_eq!(
            parse_hotkey("^!+#F12").unwrap(),
            HotkeyChord {
                modifiers: MOD_CTRL | MOD_ALT | MOD_SHIFT | MOD_WIN,
                virtual_key: 0x7B
            }
        );
        assert_eq!(parse_hotkey("F24").unwrap().virtual_key, 0x87);
        assert!(parse_hotkey("F0").is_err());
        assert!(parse_hotkey("F25").is_err());
        assert!(parse_hotkey("Ctrl+F1").is_err());
        assert!(parse_hotkey("").is_err());
    }

    #[test]
    fn settings_merge_default_then_custom_and_report_bad_or_duplicate() {
        let settings = json!({
            "defaultHotkeys": {"startNext":"F1", "break":"F2"},
            "hotkeys": {"startNext":"^F1", "break":"F2", "draw":"F2", "undo":"not-a-key"},
        });
        let (bindings, warnings) = bindings_from_settings(&settings);
        assert_eq!(bindings.len(), 2);
        assert_eq!(bindings[0].action, "F1");
        assert_eq!(bindings[0].source, "^F1");
        assert_eq!(bindings[1].action, "F2");
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(warnings.iter().any(|x| x.contains("重复")));
        assert!(warnings.iter().any(|x| x.contains("无效")));
    }

    #[test]
    fn defaults_cover_our_v1_actions_and_toggle_hidden() {
        let settings = json!({
            "hotkeys": {
                "startNext":"F1","break":"F2","draw":"F3","undo":"F4",
                "resingOrSkip":"F5","approve":"F6","reject":"F7","toggleHidden":"F9"
            }
        });
        let (bindings, warnings) = bindings_from_settings(&settings);
        assert!(warnings.is_empty());
        assert_eq!(bindings.len(), 8);
        let actions: Vec<&str> = bindings.iter().map(|b| b.action).collect();
        assert_eq!(
            actions,
            ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "toggleHidden"]
        );
    }
}
