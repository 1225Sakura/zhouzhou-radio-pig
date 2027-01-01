//! 舟粥电台 v2 核心。
//! 语义来源：E:\dy\舟粥电台 v1.0.4 的 使用/server/lib/reducer.mjs 与其 tests/reducer.test.mjs。
//! 这里按我们自己的状态机逐条重写，不是 zhouzhou-native 的领域模型。

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

pub const UNDOABLE: [&str; 14] = [
    "request_in",
    "request_auto",
    "request_approve",
    "request_reject",
    "queue_add",
    "queue_remove",
    "queue_move",
    "queue_rename",
    "song_start",
    "song_finish",
    "song_skip",
    "song_resing",
    "blindbox_draw",
    "settings_update",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Idle,
    Singing,
    #[serde(rename = "break")]
    Break,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    Song,
    Blindbox,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Badge {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub level: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub item_id: String,
    pub kind: ItemKind,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub nick: Option<String>,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub at: i64,
    #[serde(default)]
    pub song_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub request_id: String,
    #[serde(default)]
    pub nick: Option<String>,
    #[serde(default)]
    pub badge: Option<Badge>,
    pub kind: ItemKind,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub ts: i64,
    #[serde(default)]
    pub full: bool,
    #[serde(default)]
    pub at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dup: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sung {
    pub item_id: String,
    pub title: String,
    #[serde(default)]
    pub nick: Option<String>,
    #[serde(default)]
    pub started_at: Option<i64>,
    #[serde(default)]
    pub ms: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongTimer {
    #[serde(default)]
    pub started_at: Option<i64>,
    #[serde(default)]
    pub paused_acc: i64,
    #[serde(default)]
    pub pause_start: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Total {
    #[serde(default)]
    pub acc: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakState {
    #[serde(default)]
    pub started_at: Option<i64>,
    #[serde(default = "default_resume_to")]
    pub resume_to: Status,
}
fn default_resume_to() -> Status {
    Status::Idle
}
impl Default for BreakState {
    fn default() -> Self {
        Self {
            started_at: None,
            resume_to: Status::Idle,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pool {
    #[serde(default)]
    pub drawn: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reveal {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub at: i64,
    #[serde(default)]
    pub roll: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub started_at: Option<i64>,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub ended_at: Option<i64>,
    #[serde(default)]
    pub status: Status,
    #[serde(default)]
    pub x: i64,
    #[serde(rename = "N", default)]
    pub n: i64,
    #[serde(default)]
    pub queue: Vec<Item>,
    #[serde(default)]
    pub pending: Vec<Request>,
    #[serde(default)]
    pub current: Option<Item>,
    #[serde(default)]
    pub sung: Vec<Sung>,
    #[serde(default)]
    pub song: SongTimer,
    #[serde(default)]
    pub total: Total,
    #[serde(rename = "break", default)]
    pub break_state: BreakState,
    #[serde(default)]
    pub pool: Pool,
    #[serde(default)]
    pub reveal: Option<Reveal>,
    #[serde(default)]
    pub last_seq: i64,
    #[serde(default)]
    pub undone: Vec<i64>,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub settings: Value,
}

impl State {
    pub fn initial(settings: Value) -> Self {
        Self {
            session_id: None,
            started_at: None,
            hidden: false,
            ended_at: None,
            status: Status::Idle,
            x: 0,
            n: 0,
            queue: Vec::new(),
            pending: Vec::new(),
            current: None,
            sung: Vec::new(),
            song: SongTimer::default(),
            total: Total::default(),
            break_state: BreakState::default(),
            pool: Pool::default(),
            reveal: None,
            last_seq: 0,
            undone: Vec::new(),
            locked: false,
            settings,
        }
    }
    pub fn current_item_id(&self) -> Option<&str> {
        self.current.as_ref().map(|i| i.item_id.as_str())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Event {
    pub seq: i64,
    pub t: i64,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub p: Value,
}
impl Event {
    pub fn new(seq: i64, t: i64, kind: impl Into<String>, p: Value) -> Self {
        Self {
            seq,
            t,
            kind: kind.into(),
            p,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NewEvent {
    #[serde(rename = "type")]
    pub kind: String,
    pub p: Value,
}
impl NewEvent {
    fn new(kind: &str, p: Value) -> Self {
        Self {
            kind: kind.to_string(),
            p,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionOutcome {
    pub ok: bool,
    #[serde(default)]
    pub events: Vec<NewEvent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
impl ActionOutcome {
    fn ok(events: Vec<NewEvent>) -> Self {
        Self {
            ok: true,
            events,
            error: None,
            name: None,
        }
    }
    fn err(error: &str) -> Self {
        Self {
            ok: false,
            events: Vec::new(),
            error: Some(error.to_string()),
            name: None,
        }
    }
}

fn text(v: Option<&Value>) -> Option<String> {
    match v {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        Some(Value::Bool(b)) => Some(b.to_string()),
        _ => None,
    }
}
fn num_i64(v: Option<&Value>) -> Option<i64> {
    match v {
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|x| x as i64)),
        Some(Value::String(s)) => s.parse::<f64>().ok().map(|x| x as i64),
        Some(Value::Bool(true)) => Some(1),
        _ => None,
    }
}
fn num_f64(v: Option<&Value>) -> f64 {
    num_i64(v).map(|x| x as f64).unwrap_or(0.0)
}
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => {
            n.as_f64().unwrap_or(0.0) != 0.0 && !n.as_f64().unwrap_or(0.0).is_nan()
        }
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}
fn js_trim(v: Option<&Value>) -> String {
    text(v).unwrap_or_default().trim().to_string()
}
fn short_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
fn field<'a>(e: &'a Event, k: &str) -> Option<&'a Value> {
    e.p.get(k)
}

fn make_item(
    item_id: String,
    kind: ItemKind,
    value: String,
    nick: Option<String>,
    source: &str,
    at: i64,
) -> Item {
    Item {
        item_id,
        kind,
        title: if kind == ItemKind::Song {
            value.clone()
        } else {
            String::new()
        },
        value,
        nick,
        source: source.to_string(),
        at,
        song_id: None,
    }
}

fn song_ms_at(s: &State, now: i64) -> i64 {
    let Some(start) = s.song.started_at else {
        return 0;
    };
    let end = s.song.pause_start.unwrap_or(now);
    (end - start - s.song.paused_acc).max(0)
}

fn approve(s: &mut State, request_id: &str, item_id: String, t: i64) -> bool {
    let Some(i) = s.pending.iter().position(|r| r.request_id == request_id) else {
        return false;
    };
    let r = s.pending.remove(i);
    s.queue
        .push(make_item(item_id, r.kind, r.value, r.nick, "danmaku", t));
    s.n += 1;
    s.current = s.queue.first().cloned();
    true
}
fn return_to_pool(s: &mut State, song_id: &Option<String>) {
    if let Some(id) = song_id {
        s.pool.drawn.retain(|d| d != id);
    }
}

fn parse_request(e: &Event, request_auto: bool) -> Request {
    let p = &e.p;
    let kind = if text(p.get("kind")).as_deref() == Some("blindbox") {
        ItemKind::Blindbox
    } else {
        ItemKind::Song
    };
    let badge = p.get("badge").filter(|b| !b.is_null()).map(|b| Badge {
        name: text(b.get("name")).unwrap_or_default(),
        level: num_f64(b.get("level")),
    });
    Request {
        request_id: text(p.get("requestId")).unwrap_or_default(),
        nick: text(p.get("nick")),
        badge,
        kind,
        value: text(p.get("value")).unwrap_or_default(),
        source: text(p.get("source")).unwrap_or_default(),
        ts: num_i64(p.get("ts")).unwrap_or(0),
        full: if request_auto {
            false
        } else {
            truthy(p.get("full"))
        },
        at: e.t,
        dup: if !request_auto && truthy(p.get("dup")) {
            Some(true)
        } else {
            None
        },
    }
}

/// 回放事件，与 v1.0.4 reducer.fold 同语义。
pub fn fold(events: &[Event], settings: Value) -> State {
    let mut undone_seen = HashSet::new();
    let mut undone_order = Vec::new();
    for e in events {
        if e.kind == "undo" {
            if let Some(seq) = e.p.get("targetSeq").and_then(Value::as_i64) {
                if undone_seen.insert(seq) {
                    undone_order.push(seq);
                }
            }
        }
    }
    let mut s = State::initial(settings);
    for e in events {
        if e.seq > s.last_seq {
            s.last_seq = e.seq;
        }
        if undone_seen.contains(&e.seq) {
            if e.kind == "request_auto" {
                let as_in = Event {
                    seq: e.seq,
                    t: e.t,
                    kind: "request_in".to_string(),
                    p: e.p.clone(),
                };
                apply(&mut s, &as_in);
            }
            continue;
        }
        apply(&mut s, e);
    }
    s.undone = undone_order;
    s
}

fn apply(s: &mut State, e: &Event) {
    let t = e.t;
    match e.kind.as_str() {
        "session_new" => {
            if let Some(id) = text(field(e, "sessionId")) {
                s.session_id = Some(id);
            }
            s.started_at = None;
            s.ended_at = None;
        }
        "overlay_hidden" => {
            s.hidden = truthy(field(e, "hidden"));
        }
        "session_start" => {
            if s.started_at.unwrap_or(0) == 0 {
                s.started_at = Some(num_i64(field(e, "at")).unwrap_or(t));
            }
            s.ended_at = None;
            s.locked = false;
        }
        "session_end" => {
            if s.started_at.unwrap_or(0) != 0 && s.ended_at.unwrap_or(0) == 0 {
                s.ended_at = Some(num_i64(field(e, "at")).unwrap_or(t));
            }
            s.locked = true;
        }
        "request_in" => {
            let r = parse_request(e, false);
            s.pending.push(r);
        }
        "request_auto" => {
            let r = parse_request(e, true);
            s.pending.push(r);
            let id = text(field(e, "requestId")).unwrap_or_default();
            approve(s, &id, format!("q_{}", e.seq), t);
        }
        "request_approve" => {
            let id = text(field(e, "requestId")).unwrap_or_default();
            approve(s, &id, format!("q_{}", e.seq), t);
        }
        "request_reject" => {
            let id = text(field(e, "requestId")).unwrap_or_default();
            s.pending.retain(|r| r.request_id != id);
        }
        "queue_add" => {
            let id = field(e, "itemId")
                .and_then(Value::as_str)
                .filter(|x| !x.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| format!("q_{}", e.seq));
            let kind = if text(field(e, "kind")).as_deref() == Some("blindbox") {
                ItemKind::Blindbox
            } else {
                ItemKind::Song
            };
            let value = js_trim(field(e, "value"));
            s.queue.push(make_item(
                id,
                kind,
                value,
                text(field(e, "nick")),
                "manual",
                t,
            ));
            s.n += 1;
            s.current = s.queue.first().cloned();
        }
        "queue_rename" => {
            let id = text(field(e, "itemId")).unwrap_or_default();
            let title = short_chars(&text(field(e, "title")).unwrap_or_default(), 60);
            if let Some(i) = s.queue.iter().position(|q| q.item_id == id) {
                s.queue[i].title = title.clone();
                if s.queue[i].kind == ItemKind::Song {
                    s.queue[i].value = title;
                }
            }
        }
        "queue_remove" => {
            let id = text(field(e, "itemId")).unwrap_or_default();
            let was_current = s.current.as_ref().is_some_and(|c| c.item_id == id);
            let before = s.queue.len();
            s.queue.retain(|q| q.item_id != id);
            if s.queue.len() < before {
                s.n = (s.n - 1).max(0);
            }
            if was_current {
                if s.status == Status::Singing {
                    s.total.acc += song_ms_at(s, t);
                }
                s.status = Status::Idle;
                s.song = SongTimer::default();
            }
            s.current = s.queue.first().cloned();
        }
        "queue_move" => {
            let id = text(field(e, "itemId")).unwrap_or_default();
            if let Some(i) = s.queue.iter().position(|q| q.item_id == id) {
                let it = s.queue.remove(i);
                let raw = num_i64(field(e, "toIndex")).unwrap_or(0);
                let at = raw.max(0).min(s.queue.len() as i64) as usize;
                s.queue.insert(at, it);
            }
            s.current = s.queue.first().cloned();
        }
        "song_start" => {
            if s.current.is_none() {
                return;
            }
            s.status = Status::Singing;
            s.x += 1;
            s.song = SongTimer {
                started_at: Some(t),
                paused_acc: 0,
                pause_start: None,
            };
        }
        "song_finish" => {
            let Some(cur) = s.current.clone() else { return };
            let ms = song_ms_at(s, t);
            s.sung.push(Sung {
                item_id: cur.item_id,
                title: cur.title,
                nick: cur.nick,
                started_at: s.song.started_at,
                ms,
            });
            s.total.acc += ms;
            s.queue.remove(0);
            s.current = s.queue.first().cloned();
            s.status = Status::Idle;
            s.song = SongTimer::default();
        }
        "song_skip" => {
            let Some(cur) = s.current.clone() else { return };
            return_to_pool(s, &cur.song_id);
            s.queue.remove(0);
            s.current = s.queue.first().cloned();
            s.n = (s.n - 1).max(0);
            s.status = Status::Idle;
            s.song = SongTimer::default();
        }
        "song_resing" => {
            let Some(cur) = s.current.clone() else { return };
            if s.status == Status::Singing {
                s.total.acc += song_ms_at(s, t);
            }
            return_to_pool(s, &cur.song_id);
            s.song = SongTimer {
                started_at: Some(t),
                paused_acc: 0,
                pause_start: None,
            };
            s.status = Status::Singing;
        }
        "blindbox_draw" => {
            if let Some(cur) = s.current.as_mut() {
                cur.title = text(field(e, "title")).unwrap_or_default();
                cur.song_id = text(field(e, "songId"));
            }
            if let Some(id) = text(field(e, "songId")) {
                if !s.pool.drawn.contains(&id) {
                    s.pool.drawn.push(id);
                }
            }
            let roll = field(e, "roll")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            s.reveal = Some(Reveal {
                title: text(field(e, "title")).unwrap_or_default(),
                tag: text(field(e, "tag")).unwrap_or_default(),
                at: t,
                roll,
            });
        }
        "break_start" => {
            s.break_state = BreakState {
                started_at: Some(t),
                resume_to: if s.status == Status::Singing {
                    Status::Singing
                } else {
                    Status::Idle
                },
            };
            s.song.pause_start = Some(t);
            s.status = Status::Break;
        }
        "break_end" => {
            if let Some(ps) = s.song.pause_start.take() {
                s.song.paused_acc += t - ps;
            }
            s.status = s.break_state.resume_to;
            s.break_state.started_at = None;
        }
        "session_restore" => {}
        "settings_update" => {
            let patch = field(e, "patch")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_else(Map::new);
            let mut out = s.settings.as_object().cloned().unwrap_or_default();
            for (k, v) in patch {
                out.insert(k, v);
            }
            s.settings = Value::Object(out);
        }
        _ => {}
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Timers {
    pub song_ms: i64,
    pub total_ms: i64,
    pub wall_ms: i64,
    pub break_ms: i64,
    pub is_empty: bool,
}

pub fn derive_timers(s: &State, mut now: i64) -> Timers {
    if let Some(ended) = s.ended_at {
        if now > ended {
            now = ended;
        }
    }
    let song_ms = song_ms_at(s, now);
    let singing_now = s.status == Status::Singing;
    let frozen_singing = s.status == Status::Break && s.break_state.resume_to == Status::Singing;
    let live = singing_now || frozen_singing;
    Timers {
        song_ms: if live { song_ms } else { 0 },
        total_ms: s.total.acc + if live { song_ms } else { 0 },
        wall_ms: s.started_at.map(|start| (now - start).max(0)).unwrap_or(0),
        break_ms: s
            .break_state
            .started_at
            .map(|start| (now - start).max(0))
            .unwrap_or(0),
        is_empty: s.status == Status::Idle && s.queue.is_empty(),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawOutcome {
    pub song_id: String,
    pub title: String,
    pub roll: Vec<String>,
}

/// 抽出盲盒的回调；返回抽中的 songId/title 与滚动用的 roll。
pub type DrawCallback<'a> = dyn Fn(&str, &[String]) -> Result<DrawOutcome, String> + 'a;

/// 按 v1.0.4 reducer.applyAction 的规则生成事件；不会自己改状态。
pub fn apply_action(
    s: &State,
    events: &[Event],
    name: &str,
    args: &Value,
    draw: Option<&DrawCallback<'_>>,
) -> ActionOutcome {
    let arg_str = |k: &str| text(args.get(k)).unwrap_or_default();
    match name {
        "renameItem" => {
            let v = arg_str("title").trim().to_string();
            if v.is_empty() {
                return ActionOutcome::err("empty");
            }
            let id = arg_str("itemId");
            if !s.queue.iter().any(|q| q.item_id == id) {
                return ActionOutcome::err("not-found");
            }
            ActionOutcome::ok(vec![NewEvent::new(
                "queue_rename",
                json!({"itemId": id, "title": short_chars(&v, 60)}),
            )])
        }
        "toggleHidden" => ActionOutcome::ok(vec![NewEvent::new(
            "overlay_hidden",
            json!({"hidden": !s.hidden}),
        )]),
        "startStream" => ActionOutcome::ok(vec![NewEvent::new("session_start", json!({}))]),
        "endStream" => {
            if s.started_at.unwrap_or(0) == 0 || s.ended_at.unwrap_or(0) != 0 {
                ActionOutcome::err("not-live")
            } else {
                ActionOutcome::ok(vec![NewEvent::new("session_end", json!({}))])
            }
        }
        "F1" => {
            if s.status == Status::Break {
                ActionOutcome::err("break")
            } else if s.status == Status::Singing {
                ActionOutcome::ok(vec![NewEvent::new(
                    "song_finish",
                    json!({"itemId": s.current.as_ref().map(|c| c.item_id.clone())}),
                )])
            } else if let Some(cur) = &s.current {
                let mut out = Vec::new();
                if s.started_at.unwrap_or(0) == 0 || s.ended_at.unwrap_or(0) != 0 {
                    out.push(NewEvent::new("session_start", json!({})));
                }
                out.push(NewEvent::new("song_start", json!({"itemId": cur.item_id})));
                ActionOutcome::ok(out)
            } else {
                ActionOutcome::err("queue-empty")
            }
        }
        "F2" => ActionOutcome::ok(vec![NewEvent::new(
            if s.status == Status::Break {
                "break_end"
            } else {
                "break_start"
            },
            json!({}),
        )]),
        "F3" => {
            if s.status != Status::Idle {
                return ActionOutcome::err("not-idle");
            }
            let Some(cur) = &s.current else {
                return ActionOutcome::err("not-blindbox");
            };
            if cur.kind != ItemKind::Blindbox {
                return ActionOutcome::err("not-blindbox");
            }
            if cur.song_id.is_some() {
                return ActionOutcome::err("already-drawn");
            }
            let Some(draw) = draw else {
                return ActionOutcome::err("no-match");
            };
            let r = match draw(&cur.value, &s.pool.drawn) {
                Ok(r) => r,
                Err(reason) => {
                    return ActionOutcome::err(if reason.is_empty() {
                        "no-match"
                    } else {
                        &reason
                    })
                }
            };
            ActionOutcome::ok(vec![NewEvent::new(
                "blindbox_draw",
                json!({"itemId": cur.item_id, "tag": cur.value, "songId": r.song_id, "title": r.title, "roll": r.roll}),
            )])
        }
        "F4" => {
            if s.status == Status::Break {
                return ActionOutcome::err("break");
            }
            let levels = s
                .settings
                .get("undoLevels")
                .and_then(|v| num_i64(Some(v)))
                .unwrap_or(1)
                .max(0) as usize;
            let mut trailing = 0usize;
            for e in events.iter().rev() {
                if e.kind == "undo" {
                    trailing += 1;
                } else {
                    break;
                }
            }
            if trailing >= levels {
                return ActionOutcome::err("nothing-to-undo");
            }
            let mut i = events.len() as isize - 1 - trailing as isize;
            while i >= 0 {
                let e = &events[i as usize];
                if e.kind == "undo" {
                    break;
                }
                if UNDOABLE.contains(&e.kind.as_str()) && !s.undone.contains(&e.seq) {
                    return ActionOutcome::ok(vec![NewEvent::new(
                        "undo",
                        json!({"targetSeq": e.seq}),
                    )]);
                }
                i -= 1;
            }
            ActionOutcome::err("nothing-to-undo")
        }
        "F5" => {
            if s.status == Status::Singing {
                ActionOutcome::ok(vec![NewEvent::new(
                    "song_resing",
                    json!({"itemId": s.current.as_ref().map(|c| c.item_id.clone())}),
                )])
            } else if s.status == Status::Idle && s.current.is_some() {
                ActionOutcome::ok(vec![NewEvent::new(
                    "song_skip",
                    json!({"itemId": s.current.as_ref().unwrap().item_id}),
                )])
            } else {
                ActionOutcome::err(if s.status == Status::Break {
                    "break"
                } else {
                    "queue-empty"
                })
            }
        }
        "F6" | "approve" => {
            let wanted = text(args.get("requestId"));
            let req = match wanted {
                Some(w) => s.pending.iter().find(|p| p.request_id == w),
                None => s.pending.first(),
            };
            match req {
                Some(r) => ActionOutcome::ok(vec![NewEvent::new(
                    "request_approve",
                    json!({"requestId": r.request_id}),
                )]),
                None => ActionOutcome::err("no-pending"),
            }
        }
        "F7" | "reject" => {
            let wanted = text(args.get("requestId"));
            let req = match wanted {
                Some(w) => s.pending.iter().find(|p| p.request_id == w),
                None => s.pending.first(),
            };
            match req {
                Some(r) => ActionOutcome::ok(vec![NewEvent::new(
                    "request_reject",
                    json!({"requestId": r.request_id}),
                )]),
                None => ActionOutcome::err("no-pending"),
            }
        }
        "addSong" | "addBlindbox" => {
            let v = arg_str("value").trim().to_string();
            if v.is_empty() {
                return ActionOutcome::err("empty");
            }
            let kind = if name == "addBlindbox" {
                "blindbox"
            } else {
                "song"
            };
            ActionOutcome::ok(vec![NewEvent::new(
                "queue_add",
                json!({"kind": kind, "value": short_chars(&v, 40)}),
            )])
        }
        "removeItem" => ActionOutcome::ok(vec![NewEvent::new(
            "queue_remove",
            json!({"itemId": arg_str("itemId")}),
        )]),
        "moveItem" => ActionOutcome::ok(vec![NewEvent::new(
            "queue_move",
            json!({"itemId": arg_str("itemId"), "toIndex": num_i64(args.get("toIndex")).unwrap_or(0)}),
        )]),
        "endSession" => ActionOutcome::ok(vec![NewEvent::new("session_end", json!({}))]),
        "updateSettings" => ActionOutcome::ok(vec![NewEvent::new(
            "settings_update",
            json!({"patch": args.get("patch").cloned().unwrap_or_else(|| json!({}))}),
        )]),
        _ => ActionOutcome {
            ok: false,
            events: Vec::new(),
            error: Some("unknown-action".to_string()),
            name: Some(name.to_string()),
        },
    }
}

pub fn mmss(ms: i64) -> String {
    let t = ms.max(0) / 1000;
    format!("{:02}:{:02}", t / 60, t % 60)
}
pub fn clock(ms: i64) -> String {
    let t = ms.max(0) / 1000;
    let h = t / 3600;
    let m = t % 3600 / 60;
    let s = t % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}
pub fn hms(ms: i64) -> String {
    let t = ms.max(0) / 1000;
    format!("{:02}时{:02}分{:02}秒", t / 3600, t % 3600 / 60, t % 60)
}

pub mod auto_start;
pub mod blindbox;
