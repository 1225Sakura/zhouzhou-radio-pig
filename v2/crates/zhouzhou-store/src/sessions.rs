//! 我们自己的 v1.0.4 JSONL 会话存储：最近活动续接、归档、上一场、忽略、恢复。
use chrono::{Local, TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use zhouzhou_core::{fold, Event, NewEvent, State};

fn sessions_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("sessions")
}
fn archive_dir(data_dir: &Path) -> PathBuf {
    sessions_dir(data_dir).join("archive")
}
fn dismissed_path(data_dir: &Path) -> PathBuf {
    sessions_dir(data_dir).join(".last-dismissed")
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub sung: usize,
    pub total_ms: i64,
    pub started_at: Option<i64>,
    pub ended_at: Option<i64>,
    pub wall_ms: i64,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub session_id: String,
    pub path: PathBuf,
    pub events: Vec<Event>,
}
#[derive(Clone, Debug)]
pub struct LastSession {
    pub session_id: String,
    pub path: PathBuf,
    pub events: Vec<Event>,
    pub summary: Summary,
}
#[derive(Clone, Debug)]
pub struct SessionStore {
    pub data_dir: PathBuf,
    pub current: Session,
    pub last: Option<LastSession>,
}

fn meaningful(s: &Summary) -> bool {
    s.sung > 0 || s.total_ms > 0
}
fn read_dismissed(data_dir: &Path) -> String {
    fs::read_to_string(dismissed_path(data_dir))
        .unwrap_or_default()
        .trim()
        .to_string()
}
fn mark_dismissed(data_dir: &Path, id: &str) -> Result<(), String> {
    fs::create_dir_all(sessions_dir(data_dir)).map_err(|e| e.to_string())?;
    fs::write(dismissed_path(data_dir), id).map_err(|e| e.to_string())
}
fn append_line(path: &Path, e: &Event) -> Result<(), String> {
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    let line = serde_json::to_string(e).map_err(|e| e.to_string())?;
    writeln!(f, "{line}").map_err(|e| e.to_string())
}

pub fn new_session_id(now_ms: i64) -> String {
    Local
        .timestamp_millis_opt(now_ms)
        .single()
        .unwrap_or_else(Local::now)
        .format("%Y-%m-%d_%H%M%S")
        .to_string()
}
/// 同一秒内 reset/restore 时，v1 的秒级 id 会撞文件名；v2 加后缀避免覆盖存档。
fn unique_session_id(data_dir: &Path, now_ms: i64) -> String {
    let base = new_session_id(now_ms);
    let s = sessions_dir(data_dir);
    let a = archive_dir(data_dir);
    let used =
        |id: &str| s.join(format!("{id}.jsonl")).exists() || a.join(format!("{id}.jsonl")).exists();
    if !used(&base) {
        return base;
    }
    for i in 2..1000 {
        let cand = format!("{base}_{i}");
        if !used(&cand) {
            return cand;
        }
    }
    format!("{base}_{}", now_ms)
}

pub fn read_all(path: &Path) -> Vec<Event> {
    fs::read_to_string(path)
        .map(|txt| {
            txt.lines()
                .filter_map(|l| serde_json::from_str::<Event>(l).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// 与 v1.0.4 eventLog.summarize 一致：已唱次数按 song_start 条数，纯唱时长按未撤销事件折叠。
pub fn summarize(events: &[Event]) -> Summary {
    let sung = events.iter().filter(|e| e.kind == "song_start").count();
    let total_ms = fold_total_ms(events);
    let started_at = events
        .iter()
        .find(|e| e.kind == "session_start")
        .map(|e| e.t);
    let ended_at = events
        .iter()
        .rev()
        .find(|e| e.kind == "session_end")
        .map(|e| e.t);
    let wall_ms = started_at
        .map(|s| (ended_at.unwrap_or_else(|| events.last().map(|e| e.t).unwrap_or(s)) - s).max(0))
        .unwrap_or(0);
    Summary {
        sung,
        total_ms,
        started_at,
        ended_at,
        wall_ms,
    }
}
pub fn fold_total_ms(events: &[Event]) -> i64 {
    let undone: HashSet<i64> = events
        .iter()
        .filter(|e| e.kind == "undo")
        .filter_map(|e| e.p.get("targetSeq").and_then(Value::as_i64))
        .collect();
    let (mut acc, mut started, mut pause_start, mut paused_acc) = (0i64, None, None, 0i64);
    for e in events {
        if undone.contains(&e.seq) {
            continue;
        }
        match e.kind.as_str() {
            "song_start" => {
                started = Some(e.t);
                paused_acc = 0;
                pause_start = None;
            }
            "song_finish" => {
                if let Some(s) = started {
                    acc += ((pause_start.unwrap_or(e.t)) - s - paused_acc).max(0);
                }
                started = None;
            }
            "song_resing" => {
                if let Some(s) = started {
                    acc += ((pause_start.unwrap_or(e.t)) - s - paused_acc).max(0);
                }
                started = Some(e.t);
                paused_acc = 0;
                pause_start = None;
            }
            "break_start" => {
                pause_start = Some(e.t);
            }
            "break_end" => {
                if let Some(p) = pause_start.take() {
                    paused_acc += e.t - p;
                }
            }
            _ => {}
        }
    }
    acc
}

impl SessionStore {
    /// 启动规则（从旧 v1.0.4）：最近场次未结束且 2 小时内活动 → 续接；
    /// 否则归档它，并从归档找最近一场有内容的场次作为“上一场”（被忽略的除外）。
    pub fn init(data_dir: &Path, now: i64) -> Result<Self, String> {
        let sessions = sessions_dir(data_dir);
        let archive = archive_dir(data_dir);
        fs::create_dir_all(&archive).map_err(|e| e.to_string())?;
        let dismissed = read_dismissed(data_dir);
        let mut files: Vec<PathBuf> = fs::read_dir(&sessions)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
            .collect();
        files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
        let mut last: Option<LastSession> = None;
        if let Some(latest) = files.last() {
            let events = read_all(latest);
            if !events.is_empty() {
                let file_id = latest
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                let session_id = events[0]
                    .p
                    .get("sessionId")
                    .and_then(Value::as_str)
                    .unwrap_or(&file_id)
                    .to_string();
                let fresh = events
                    .last()
                    .is_some_and(|e| e.kind != "session_end" && now - e.t < 2 * 3600 * 1000);
                if fresh {
                    let current = Session {
                        session_id,
                        path: latest.clone(),
                        events,
                    };
                    let mut arch: Vec<PathBuf> = fs::read_dir(&archive)
                        .map_err(|e| e.to_string())?
                        .filter_map(|e| e.ok())
                        .map(|e| e.path())
                        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
                        .collect();
                    arch.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
                    for af in arch.iter().rev() {
                        let evs = read_all(af);
                        if evs.len() > 1 {
                            let sm = summarize(&evs);
                            let sid = evs[0]
                                .p
                                .get("sessionId")
                                .and_then(Value::as_str)
                                .map(str::to_string)
                                .unwrap_or_else(|| {
                                    af.file_stem()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                        .to_string()
                                });
                            if sid != dismissed && meaningful(&sm) {
                                last = Some(LastSession {
                                    session_id: sid,
                                    path: af.clone(),
                                    events: evs,
                                    summary: sm,
                                });
                            }
                            break;
                        }
                    }
                    return Ok(Self {
                        data_dir: data_dir.to_path_buf(),
                        current,
                        last,
                    });
                }
                let archived = archive.join(latest.file_name().unwrap());
                fs::rename(latest, &archived).ok();
                let sm = summarize(&events);
                if session_id != dismissed && meaningful(&sm) {
                    last = Some(LastSession {
                        session_id,
                        path: archived,
                        events,
                        summary: sm,
                    });
                }
            }
            for extra in &files[..files.len().saturating_sub(1)] {
                if let Some(name) = extra.file_name() {
                    fs::rename(extra, archive.join(name)).ok();
                }
            }
        }
        let session_id = unique_session_id(data_dir, now);
        let path = sessions.join(format!("{session_id}.jsonl"));
        let first = Event::new(
            1,
            now,
            "session_new",
            json!({"sessionId": session_id, "startedAt": now}),
        );
        fs::create_dir_all(&sessions).map_err(|e| e.to_string())?;
        append_line(&path, &first)?;
        Ok(Self {
            data_dir: data_dir.to_path_buf(),
            current: Session {
                session_id,
                path,
                events: vec![first],
            },
            last,
        })
    }

    pub fn append(&mut self, kind: &str, p: Value, t: i64) -> Result<Event, String> {
        let seq = self.current.events.len() as i64 + 1;
        let e = Event::new(seq, t, kind, p);
        append_line(&self.current.path, &e)?;
        self.current.events.push(e.clone());
        Ok(e)
    }
    pub fn append_all(&mut self, list: &[NewEvent], t: i64) -> Result<Vec<Event>, String> {
        let mut out = Vec::new();
        for n in list {
            out.push(self.append(&n.kind, n.p.clone(), t)?);
        }
        Ok(out)
    }
    pub fn fold_current(&self, settings: Value) -> State {
        fold(&self.current.events, settings)
    }

    pub fn dismiss_last(&mut self) {
        if let Some(l) = self.last.take() {
            let _ = mark_dismissed(&self.data_dir, &l.session_id);
        }
    }

    pub fn reset(&mut self, now: i64, keep_last: bool) -> Result<(), String> {
        let summary = summarize(&self.current.events);
        let old_id = self.current.session_id.clone();
        let archived = archive_dir(&self.data_dir).join(format!("{old_id}.jsonl"));
        fs::create_dir_all(archive_dir(&self.data_dir)).map_err(|e| e.to_string())?;
        fs::rename(&self.current.path, &archived).ok();
        self.last = if meaningful(&summary) {
            Some(LastSession {
                session_id: old_id.clone(),
                path: archived,
                events: self.current.events.clone(),
                summary,
            })
        } else {
            None
        };
        if !keep_last {
            mark_dismissed(&self.data_dir, &old_id)?;
            self.last = None;
        }
        let session_id = unique_session_id(&self.data_dir, now);
        let path = sessions_dir(&self.data_dir).join(format!("{session_id}.jsonl"));
        let first = Event::new(
            1,
            now,
            "session_new",
            json!({"sessionId": session_id, "startedAt": now}),
        );
        append_line(&path, &first)?;
        self.current = Session {
            session_id,
            path,
            events: vec![first],
        };
        Ok(())
    }

    pub fn restore(&mut self, now: i64) -> Result<(), String> {
        let Some(last) = self.last.take() else {
            return Err("nothing-to-restore".to_string());
        };
        let archive = archive_dir(&self.data_dir);
        fs::create_dir_all(&archive).map_err(|e| e.to_string())?;
        fs::rename(
            &self.current.path,
            archive.join(format!("{}.jsonl", self.current.session_id)),
        )
        .ok();
        let session_id = unique_session_id(&self.data_dir, now);
        let path = sessions_dir(&self.data_dir).join(format!("{session_id}.jsonl"));
        fs::copy(&last.path, &path).map_err(|e| e.to_string())?;
        let mut events = read_all(&path);
        let e = Event::new(
            events.len() as i64 + 1,
            now,
            "session_restore",
            json!({"fromSessionId": last.session_id}),
        );
        append_line(&path, &e)?;
        events.push(e);
        self.current = Session {
            session_id,
            path,
            events,
        };
        let _ = mark_dismissed(&self.data_dir, &last.session_id);
        self.last = None;
        Ok(())
    }

    pub fn list_archived(&self) -> Vec<String> {
        let mut out: Vec<String> = fs::read_dir(archive_dir(&self.data_dir))
            .map(|it| {
                it.filter_map(|e| e.ok())
                    .filter_map(|e| {
                        e.file_name()
                            .to_string_lossy()
                            .ends_with(".jsonl")
                            .then(|| e.file_name().to_string_lossy().to_string())
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.sort();
        out
    }
}
