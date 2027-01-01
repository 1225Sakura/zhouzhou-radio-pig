//! 舟粥电台 v2 应用运行时：把我们的 config + session 记录 + core 动作串起来。
//! 规则来自我们自己的 v1.0.4 server.mjs/handleAction（不是参考产品）。
pub mod first_run;

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use zhouzhou_core::auto_start::should_auto_start;
use zhouzhou_core::blindbox::{draw, Song};
use zhouzhou_core::{apply_action, derive_timers, DrawCallback, DrawOutcome, State, Timers};
use zhouzhou_store::config::{
    load_or_init_library, load_or_init_settings, save_library, save_settings,
};
use zhouzhou_store::sessions::SessionStore;

const NEW_SESSION_ACTIONS: [&str; 5] = ["startStream", "F1", "addSong", "addBlindbox", "approve"];

pub struct AppRuntime {
    pub data_dir: PathBuf,
    pub settings: Value,
    pub library: Value,
    pub sessions: SessionStore,
    pub state: State,
}

fn os_rand(n: usize) -> usize {
    if n <= 1 {
        return 0;
    }
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).ok();
    (u64::from_le_bytes(b) % n as u64) as usize
}
fn songs_from_library(v: &Value) -> Vec<Song> {
    v.get("songs")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| serde_json::from_value::<Song>(x.clone()).ok())
                .collect()
        })
        .unwrap_or_default()
}

fn base36(mut n: u64) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 {
        return "0".to_string();
    }
    let mut out = Vec::new();
    while n > 0 {
        out.push(DIGITS[(n % 36) as usize] as char);
        n /= 36;
    }
    out.iter().rev().collect()
}

/// 与 v1 nextId 同样的可读结构，便于调试；不用外部随机也能保证同进程/重启后不重复。
fn make_song_id(count: usize) -> String {
    let now = zhouzhou_store::now_ms();
    let random = (os_rand(1usize << 30) as u64) ^ ((std::process::id() as u64) << 8);
    format!("s_{}_{}_{}", count + 1, base36(now), base36(random))
}
fn next_song_id(library: &Value) -> String {
    let count = library
        .get("songs")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    make_song_id(count)
}

impl AppRuntime {
    /// 启动：加载设置/曲库，按 v1.0.4 eventLog 规则续接/新旧场次，再折出当前状态。
    pub fn open(data_dir: &Path, now: i64) -> Result<Self, String> {
        let settings = load_or_init_settings(data_dir).map_err(|e| e.to_string())?;
        let library = load_or_init_library(data_dir).map_err(|e| e.to_string())?;
        let sessions = SessionStore::init(data_dir, now)?;
        let state = sessions.fold_current(settings.clone());
        Ok(Self {
            data_dir: data_dir.to_path_buf(),
            settings,
            library,
            sessions,
            state,
        })
    }

    fn refresh(&mut self) {
        self.state = self.sessions.fold_current(self.settings.clone());
    }

    pub fn timers(&self, now: i64) -> Timers {
        derive_timers(&self.state, now)
    }

    /// UI 用的最小快照：状态、计时、上一场摘要。
    pub fn snapshot(&self, now: i64) -> Value {
        let last = self.sessions.last.as_ref().map(|l| {
            let mut v = serde_json::to_value(&l.summary).unwrap_or_else(|_| json!({}));
            if let Some(o) = v.as_object_mut() {
                o.insert("sessionId".into(), Value::String(l.session_id.clone()));
            }
            v
        });
        json!({"state": self.state, "timers": self.timers(now), "last": last})
    }

    /// 通用动作：处理 v1.0.4 的特殊 reset/restore/dismissRestore、结束后的新一场重置、
    /// 追加事件、settings_update 与 endStream 的 autoStartBlockedAt。
    pub fn action(&mut self, name: &str, args: Value, now: i64) -> zhouzhou_core::ActionOutcome {
        match name {
            "reset" => {
                if let Err(e) = self.sessions.reset(now, false) {
                    return err_out(&e);
                }
                self.refresh();
                return ok_out();
            }
            "restore" => {
                if let Err(e) = self.sessions.restore(now) {
                    return err_out(&e);
                }
                self.refresh();
                return ok_out();
            }
            "dismissRestore" => {
                self.sessions.dismiss_last();
                return ok_out();
            }
            _ => {}
        }
        let ended = self.state.ended_at.unwrap_or(0) != 0;
        if ended && NEW_SESSION_ACTIONS.contains(&name) {
            if let Err(e) = self.sessions.reset(now, true) {
                return err_out(&e);
            }
            self.refresh();
        }
        let songs = songs_from_library(&self.library);
        let draw_cb = |tag: &str, drawn: &[String]| -> Result<DrawOutcome, String> {
            let r = draw(&songs, tag, drawn, os_rand).map_err(str::to_string)?;
            Ok(DrawOutcome {
                song_id: r.song.id,
                title: r.song.title,
                roll: r.roll,
            })
        };
        let draw_opt: Option<&DrawCallback<'_>> = Some(&draw_cb);
        let outcome = apply_action(
            &self.state,
            &self.sessions.current.events,
            name,
            &args,
            draw_opt,
        );
        if !outcome.ok {
            return outcome;
        }
        if let Err(e) = self.sessions.append_all(&outcome.events, now) {
            return err_out(&e);
        }
        self.refresh();
        if name == "updateSettings" {
            self.settings = self.state.settings.clone();
            if let Err(e) = save_settings(&self.data_dir, &self.settings) {
                return err_out(&e.to_string());
            }
        }
        if name == "endStream" || name == "endSession" {
            if let Some(o) = self.settings.as_object_mut() {
                o.insert("autoStartBlockedAt".into(), json!(now));
            }
            if let Err(e) = save_settings(&self.data_dir, &self.settings) {
                return err_out(&e.to_string());
            }
            self.refresh();
        }
        outcome
    }

    pub fn set_library(&mut self, library: Value) -> Result<(), String> {
        save_library(&self.data_dir, &library).map_err(|e| e.to_string())?;
        self.library = library;
        Ok(())
    }

    /// 自动开播：仅在 v1 规则允许时；若是旧场已结束，先 reset(keepLast) 再 startStream。
    pub fn auto_start(&mut self, dyhub: Option<&Value>, now: i64) -> Result<bool, String> {
        if !should_auto_start(&self.state, dyhub, &self.settings) {
            return Ok(false);
        }
        if self.state.ended_at.unwrap_or(0) != 0 {
            self.sessions.reset(now, true)?;
            self.refresh();
        }
        let r = self.action("startStream", json!({}), now);
        if r.ok {
            Ok(true)
        } else {
            Err(r.error.unwrap_or_else(|| "action-failed".into()))
        }
    }

    /// 向曲库添加一首歌，沿用 v1 library.json 的字段；写完才更新内存并返回新 id。
    pub fn add_library_song(&mut self, title: &str, tags: Vec<String>) -> Result<String, String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("empty-title".to_string());
        }
        let tags: Vec<String> = tags
            .into_iter()
            .map(|tag| tag.trim().to_string())
            .filter(|tag| !tag.is_empty())
            .collect();
        let mut lib = self.library.clone();
        let id = next_song_id(&lib);
        let songs = lib
            .get_mut("songs")
            .and_then(Value::as_array_mut)
            .ok_or_else(|| "library.json 缺少 songs 数组".to_string())?;
        songs.push(json!({
            "id": id, "title": title, "tags": tags,
            "artist": "", "lyricist": "", "composer": "", "cue": ""
        }));
        save_library(&self.data_dir, &lib).map_err(|e| e.to_string())?;
        self.library = lib;
        Ok(id)
    }

    /// 批量导入：每行“歌名 | 标签1, 标签2”，跳过空行，空标签也可。
    pub fn add_library_bulk(&mut self, text: &str) -> Result<usize, String> {
        let parsed = zhouzhou_core::blindbox::parse_bulk(text, 0);
        if parsed.is_empty() {
            return Err("empty".to_string());
        }
        let mut lib = self.library.clone();
        let base_count = lib
            .get("songs")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0);
        let added = parsed.len();
        let songs = lib
            .get_mut("songs")
            .and_then(Value::as_array_mut)
            .ok_or_else(|| "library.json 缺少 songs 数组".to_string())?;
        for (offset, song) in parsed.into_iter().enumerate() {
            let id = make_song_id(base_count + offset);
            songs.push(json!({
                "id": id, "title": song.title, "tags": song.tags,
                "artist": "", "lyricist": "", "composer": "", "cue": ""
            }));
        }
        save_library(&self.data_dir, &lib).map_err(|e| e.to_string())?;
        self.library = lib;
        Ok(added)
    }
}

fn ok_out() -> zhouzhou_core::ActionOutcome {
    zhouzhou_core::ActionOutcome {
        ok: true,
        events: vec![],
        error: None,
        name: None,
    }
}
fn err_out(e: &str) -> zhouzhou_core::ActionOutcome {
    zhouzhou_core::ActionOutcome {
        ok: false,
        events: vec![],
        error: Some(e.to_string()),
        name: None,
    }
}
