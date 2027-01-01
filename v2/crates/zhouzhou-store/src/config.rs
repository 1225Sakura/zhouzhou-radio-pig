//! v2 配置/曲库读取，沿用我们 v1.0.4 的 settings.json / library.json 结构。
//! 新数据目录缺配置时，从 v2 自带的 v1.0.4 默认值初始化；dyhubSecret 自动生成。
use crate::{atomic_write_json, now_ms};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

pub const SETTINGS: &str = "settings.json";
pub const SETTINGS_DEFAULT: &str = "settings.default.json";
pub const LIBRARY: &str = "library.json";
pub const EMBEDDED_DEFAULT_SETTINGS: &str = include_str!("../../../assets/settings.default.json");

#[derive(Debug)]
pub enum ConfigError {
    Io(std::io::Error),
    Json(serde_json::Error),
    Invalid(String),
}
impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "文件错误：{e}"),
            Self::Json(e) => write!(f, "配置 JSON 错误：{e}"),
            Self::Invalid(s) => write!(f, "配置无效：{s}"),
        }
    }
}
impl std::error::Error for ConfigError {}
impl From<std::io::Error> for ConfigError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<serde_json::Error> for ConfigError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

pub fn default_settings() -> Value {
    serde_json::from_str(EMBEDDED_DEFAULT_SETTINGS)
        .expect("embedded settings.default.json must parse")
}

fn load_json(path: &Path) -> Result<Option<Value>, ConfigError> {
    let txt = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let v: Value = serde_json::from_str(&txt)?;
    Ok(Some(v))
}

pub fn generate_dyhub_secret() -> String {
    let mut b = [0u8; 16];
    if getrandom::fill(&mut b).is_err() {
        let n = now_ms();
        b.copy_from_slice(&n.to_le_bytes().repeat(2));
    }
    format!(
        "bs-{}",
        b.iter().map(|x| format!("{x:02x}")).collect::<String>()
    )
}

/// 读取/初始化 settings.json：
/// - 缺 settings.default.json 时写入 v2 自带默认值；
/// - 缺 settings.json → 用默认设置；缺失/空 hotkeys → 复制 defaultHotkeys；空 dyhubSecret → 生成；
/// - 有变化或首次创建才写回，已存在有效 JSON 中其他字段不丢。
pub fn load_or_init_settings(data_dir: &Path) -> Result<Value, ConfigError> {
    fs::create_dir_all(data_dir)?;
    let defaults = default_settings();
    let def_path = data_dir.join(SETTINGS_DEFAULT);
    if !def_path.exists() {
        atomic_write_json(&def_path, &defaults)?;
    }
    let sp = data_dir.join(SETTINGS);
    let existed = sp.exists();
    let mut settings = load_json(&sp)?.unwrap_or_else(|| defaults.clone());
    if !settings.is_object() {
        return Err(ConfigError::Invalid("settings.json 顶层不是对象".into()));
    }
    let mut changed = !existed;
    if !settings.get("hotkeys").is_some_and(Value::is_object) {
        let d = settings
            .get("defaultHotkeys")
            .cloned()
            .unwrap_or_else(|| json!({}));
        settings
            .as_object_mut()
            .unwrap()
            .insert("hotkeys".into(), d);
        changed = true;
    }
    let empty_secret = settings
        .get("dyhubSecret")
        .and_then(Value::as_str)
        .is_none_or(str::is_empty);
    if empty_secret {
        settings
            .as_object_mut()
            .unwrap()
            .insert("dyhubSecret".into(), Value::String(generate_dyhub_secret()));
        changed = true;
    }
    if changed {
        atomic_write_json(&sp, &settings)?;
    }
    Ok(settings)
}

pub fn load_or_init_library(data_dir: &Path) -> Result<Value, ConfigError> {
    fs::create_dir_all(data_dir)?;
    let p = data_dir.join(LIBRARY);
    let Some(v) = load_json(&p)? else {
        let v = json!({"songs":[]});
        atomic_write_json(&p, &v)?;
        return Ok(v);
    };
    if !v.is_object() || !v.get("songs").is_some_and(Value::is_array) {
        return Err(ConfigError::Invalid("library.json 缺少 songs 数组".into()));
    }
    Ok(v)
}

pub fn save_settings(data_dir: &Path, settings: &Value) -> Result<(), ConfigError> {
    atomic_write_json(&data_dir.join(SETTINGS), settings)?;
    Ok(())
}
pub fn save_library(data_dir: &Path, library: &Value) -> Result<(), ConfigError> {
    atomic_write_json(&data_dir.join(LIBRARY), library)?;
    Ok(())
}
