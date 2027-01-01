//! 首次运行向导的数据逻辑：旧数据检测、链接房间号提取、迁移或空白开始、完成标记。
//! 关键顺序：先由用户决定迁移/空白，再创建新数据目录；避免先写空目录导致迁移拒绝覆盖。
use crate::AppRuntime;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use zhouzhou_store::{atomic_write_json, MigrationPlan};

pub const SETUP_MARKER: &str = "setup-v2.json";
/// v1.0.4 在仓库/发行包内的数据相对路径。
pub const LEGACY_REL_PATH: &str = "使用/server/data";

#[derive(Clone, Debug, PartialEq)]
pub struct FirstRunDetection {
    pub needs_wizard: bool,
    pub legacy_path: Option<PathBuf>,
    pub room_id: String,
    pub room_name: String,
}

pub fn setup_marker_path(app_root: &Path) -> PathBuf {
    app_root.join(SETUP_MARKER)
}

/// 由显式数据目录推出应用根；正式默认时即 %LOCALAPPDATA%\舟粥电台。
pub fn app_root_for_data_dir(data_dir: &Path) -> PathBuf {
    data_dir
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf()
}

fn has_existing_data(data_dir: &Path) -> bool {
    if ["settings.json", "settings.default.json", "library.json"]
        .iter()
        .any(|f| data_dir.join(f).is_file())
    {
        return true;
    }
    // 只有会话目录也算已有数据（比如中途失败留下的迁移结果），不能偷偷当作全新空白目录。
    data_dir
        .join("sessions")
        .read_dir()
        .map(|mut it| it.next().is_some())
        .unwrap_or(false)
}

/// 是否应该显示首次向导：没有完成标记，且目标数据目录没有已有数据。
pub fn needs_wizard(app_root: &Path, data_dir: &Path) -> bool {
    !setup_marker_path(app_root).is_file() && !has_existing_data(data_dir)
}

pub fn is_legacy_data_dir(path: &Path) -> bool {
    path.join("settings.json").is_file()
}

/// 从可执行文件/工作目录向上找旧版 使用/server/data；explicit 优先。
/// 这条规则让开发目录和同盘解压的旧 v1 包都能被自动识别，不做全盘扫描。
pub fn find_legacy_data(
    explicit: Option<&Path>,
    exe_dir: &Path,
    current_dir: &Path,
) -> Option<PathBuf> {
    // 显式路径即使无效也带回向导，方便用户看到并修正自己的路径；只有为空时才自动探测。
    if let Some(p) = explicit.filter(|p| !p.as_os_str().is_empty()) {
        return Some(p.to_path_buf());
    }
    for root in [exe_dir, current_dir] {
        for ancestor in root.ancestors().take(12) {
            for rel in [LEGACY_REL_PATH, "server/data"] {
                let candidate = ancestor.join(rel);
                if is_legacy_data_dir(&candidate) {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

/// 给向导预填旧设置里的房间信息；旧设置无效时返回空串，不阻止用户手动填写。
pub fn legacy_anchor_preview(legacy: &Path) -> (String, String) {
    let Ok(txt) = fs::read_to_string(legacy.join("settings.json")) else {
        return (String::new(), String::new());
    };
    let Ok(v) = serde_json::from_str::<Value>(&txt) else {
        return (String::new(), String::new());
    };
    let anchor = v.get("anchor");
    (
        anchor
            .and_then(|a| a.get("roomId"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        anchor
            .and_then(|a| a.get("name"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    )
}

pub fn detect(
    app_root: &Path,
    data_dir: &Path,
    explicit_legacy: Option<&Path>,
    exe_dir: &Path,
    current_dir: &Path,
) -> FirstRunDetection {
    if !needs_wizard(app_root, data_dir) {
        return FirstRunDetection {
            needs_wizard: false,
            legacy_path: None,
            room_id: String::new(),
            room_name: String::new(),
        };
    }
    let legacy_path = find_legacy_data(explicit_legacy, exe_dir, current_dir);
    let (room_id, room_name) = legacy_path
        .as_deref()
        .map(legacy_anchor_preview)
        .unwrap_or_default();
    FirstRunDetection {
        needs_wizard: true,
        legacy_path,
        room_id,
        room_name,
    }
}

/// 与 v1 setup.ps1 相同：从链接/分享文本里取前 10–16 位连续数字作为房间号。
pub fn extract_room_id(input: &str) -> Option<String> {
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let run = &chars[start..i];
            if run.len() >= 10 {
                let take = run.len().min(16);
                return Some(run[..take].iter().collect());
            }
        } else {
            i += 1;
        }
    }
    None
}

fn validate_room_input(input: &str) -> Result<Option<String>, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    extract_room_id(trimmed).map(Some).ok_or_else(|| {
        "直播间链接/ID 里没有找到 10–16 位数字；请粘贴手机抖音的直播分享链接或直接填写房间号。"
            .to_string()
    })
}

fn apply_anchor_if_any(
    rt: &mut AppRuntime,
    room: Option<String>,
    name_input: &str,
    now: i64,
) -> Result<(), String> {
    let Some(room_id) = room else {
        return Ok(());
    };
    let mut anchor = rt
        .settings
        .get("anchor")
        .cloned()
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    let old_room = anchor
        .get("roomId")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    anchor["roomId"] = json!(room_id);
    let typed_name = name_input.trim();
    if !typed_name.is_empty() {
        anchor["name"] = json!(typed_name);
    } else if anchor
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .is_empty()
        || old_room != room_id
    {
        anchor["name"] = json!("我的直播间");
    }
    if old_room != room_id {
        // 换直播间时清除旧账号关联，与 v1 的 -Reset 语义一致。
        anchor["uid"] = json!("");
        if let Some(o) = anchor.as_object_mut() {
            o.remove("roomIdInternal");
        }
    }
    let r = rt.action(
        "updateSettings",
        json!({ "patch": { "anchor": anchor } }),
        now,
    );
    if r.ok {
        Ok(())
    } else {
        Err(r.error.unwrap_or_else(|| "保存直播间设置失败".to_string()))
    }
}

fn write_setup_marker(
    app_root: &Path,
    data_dir: &Path,
    mode: &str,
    legacy_source: Option<&Path>,
    now: i64,
) -> Result<(), String> {
    fs::create_dir_all(app_root).map_err(|e| format!("创建应用目录失败：{e}"))?;
    let marker = json!({
        "schema": 1,
        "setupAtMs": now,
        "mode": mode,
        "legacySource": legacy_source.map(|p| p.display().to_string()),
        "dataDir": data_dir.display().to_string(),
    });
    atomic_write_json(&setup_marker_path(app_root), &marker)
        .map_err(|e| format!("写入首次设置完成标记失败：{e}"))
}

/// 空白开始：创建默认设置/曲库/新场次，应用房间号，最后写完成标记。
pub fn complete_fresh(
    app_root: &Path,
    data_dir: &Path,
    room_input: &str,
    name_input: &str,
    now: i64,
) -> Result<AppRuntime, String> {
    let room = validate_room_input(room_input)?;
    let mut rt = AppRuntime::open(data_dir, now)?;
    apply_anchor_if_any(&mut rt, room, name_input, now)?;
    write_setup_marker(app_root, data_dir, "fresh", None, now)?;
    Ok(rt)
}

/// 迁移旧 v1.0.4 数据后打开运行时；旧目录只读，目标已有内容会拒绝。
/// 房间号会先用旧设置预填；用户改成另一个链接时按新房间更新。
pub fn complete_migration(
    source: &Path,
    app_root: &Path,
    data_dir: &Path,
    room_input: &str,
    name_input: &str,
    now: i64,
) -> Result<AppRuntime, String> {
    let room = validate_room_input(room_input)?;
    if !is_legacy_data_dir(source) {
        return Err(format!(
            "没有在 {} 找到 v1.0.4 的 settings.json",
            source.display()
        ));
    }
    let plan = MigrationPlan::for_data_dir(data_dir);
    zhouzhou_store::migrate_legacy_with_plan(source, &plan).map_err(|e| e.to_string())?;
    let mut rt = AppRuntime::open(data_dir, now)?;
    apply_anchor_if_any(&mut rt, room, name_input, now)?;
    write_setup_marker(app_root, data_dir, "migrated", Some(source), now)?;
    Ok(rt)
}
