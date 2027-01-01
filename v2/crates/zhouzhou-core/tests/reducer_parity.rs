//! 从我们自己的 v1.0.4 开发/tests/reducer.test.mjs 逐条翻译的回归。
use serde_json::{json, Value};
use zhouzhou_core::*;

fn ev(events: &mut Vec<Event>, t: i64, kind: &str, p: Value) {
    let seq = events.len() as i64 + 1;
    events.push(Event::new(seq, t, kind, p));
}
fn settings() -> Value {
    json!({"statusTexts":{"idle":"待唱","singing":"唱歌中","break":"中场休息","empty":"当前无歌曲排队"},"undoLevels":1})
}
fn fold_s(events: &[Event]) -> State {
    fold(events, settings())
}

type Draw<'a> = dyn Fn(&str, &[String]) -> Result<DrawOutcome, String> + 'a;

fn commit(
    events: &mut Vec<Event>,
    state: &State,
    name: &str,
    args: &Value,
    draw: Option<&Draw<'_>>,
) -> ActionOutcome {
    let r = apply_action(state, events, name, args, draw);
    if r.ok {
        for e in &r.events {
            let t = 1_000_000_000_000i64 + events.len() as i64;
            ev(events, t, &e.kind, e.p.clone());
        }
    }
    r
}

#[test]
fn fold_basic_and_play() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({"sessionId":"a"}));
    ev(
        &mut e,
        1000,
        "queue_add",
        json!({"kind":"song","value":"晴天"}),
    );
    ev(&mut e, 2000, "song_start", json!({"itemId":"q_2"}));
    let s = fold_s(&e);
    assert_eq!((s.x, s.n), (1, 1));
    assert_eq!(s.status, Status::Singing);
    assert_eq!(s.current.as_ref().unwrap().title, "晴天");
    assert_eq!(s.queue.len(), 1);
}

#[test]
fn timers_work_rest_pause_and_resume() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(&mut e, 10, "queue_add", json!({"kind":"song","value":"A"}));
    ev(&mut e, 1000, "song_start", json!({"itemId":"q_2"}));
    let s = fold_s(&e);
    assert_eq!(derive_timers(&s, 11000).song_ms, 10000);
    assert_eq!(derive_timers(&s, 11000).total_ms, 10000);
    ev(&mut e, 11000, "break_start", json!({}));
    let s = fold_s(&e);
    assert_eq!(s.status, Status::Break);
    assert_eq!(s.break_state.resume_to, Status::Singing);
    assert_eq!(derive_timers(&s, 41000).song_ms, 10000);
    assert_eq!(derive_timers(&s, 41000).total_ms, 10000);
    assert_eq!(derive_timers(&s, 41000).break_ms, 30000);
    ev(&mut e, 41000, "break_end", json!({}));
    let s = fold_s(&e);
    assert_eq!(s.status, Status::Singing);
    assert_eq!(derive_timers(&s, 46000).song_ms, 15000);
}

#[test]
fn f4_undo_song_start() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(&mut e, 10, "queue_add", json!({"kind":"song","value":"A"}));
    let mut s = fold_s(&e);
    assert!(commit(&mut e, &s, "F1", &json!({}), None).ok);
    s = fold_s(&e);
    assert_eq!(s.x, 1);
    assert!(commit(&mut e, &s, "F4", &json!({}), None).ok);
    s = fold_s(&e);
    assert_eq!(s.x, 0);
    assert_eq!(s.status, Status::Idle);
    assert_eq!(s.current.as_ref().unwrap().title, "A");
    assert_eq!(s.undone, vec![4]);
    assert_eq!(
        commit(&mut e, &s, "F4", &json!({}), None).error.as_deref(),
        Some("nothing-to-undo")
    );
}

#[test]
fn f5_resing_and_blindbox_pool() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(
        &mut e,
        10,
        "queue_add",
        json!({"kind":"blindbox","value":"流行"}),
    );
    ev(
        &mut e,
        20,
        "blindbox_draw",
        json!({"itemId":"q_2","tag":"流行","songId":"s1","title":"晴天","roll":["x","晴天"]}),
    );
    let mut s = fold_s(&e);
    assert_eq!(s.pool.drawn, vec!["s1"]);
    commit(&mut e, &s, "F1", &json!({}), None);
    s = fold_s(&e);
    assert_eq!(s.x, 1);
    commit(&mut e, &s, "F5", &json!({}), None);
    s = fold_s(&e);
    assert_eq!(s.x, 1);
    assert_eq!(s.status, Status::Singing);
    assert!(s.pool.drawn.is_empty());
}

#[test]
fn f3_already_drawn() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(
        &mut e,
        10,
        "queue_add",
        json!({"kind":"blindbox","value":"流行"}),
    );
    let mut s = fold_s(&e);
    let draw = |_: &str, _: &[String]| {
        Ok(DrawOutcome {
            song_id: "s1".into(),
            title: "晴天".into(),
            roll: vec!["a".into(), "b".into(), "晴天".into()],
        })
    };
    commit(&mut e, &s, "F3", &json!({}), Some(&draw));
    s = fold_s(&e);
    assert_eq!(s.current.as_ref().unwrap().song_id.as_deref(), Some("s1"));
    assert_eq!(
        apply_action(&s, &e, "F3", &json!({}), Some(&draw))
            .error
            .as_deref(),
        Some("already-drawn")
    );
}

#[test]
fn f5_skip_on_idle_returns_blindbox_to_pool() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(
        &mut e,
        10,
        "queue_add",
        json!({"kind":"blindbox","value":"流行"}),
    );
    ev(&mut e, 20, "queue_add", json!({"kind":"song","value":"B"}));
    ev(
        &mut e,
        30,
        "blindbox_draw",
        json!({"itemId":"q_2","tag":"流行","songId":"s1","title":"晴天","roll":[]}),
    );
    let mut s = fold_s(&e);
    assert!(commit(&mut e, &s, "F5", &json!({}), None).ok);
    s = fold_s(&e);
    assert_eq!(s.current.as_ref().unwrap().title, "B");
    assert_eq!(s.x, 0);
    assert!(s.pool.drawn.is_empty());
}

#[test]
fn queue_finish_idle_empty_then_new_song_restores_queue() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(&mut e, 10, "queue_add", json!({"kind":"song","value":"A"}));
    let mut s = fold_s(&e);
    assert!(!derive_timers(&s, 0).is_empty);
    commit(&mut e, &s, "F1", &json!({}), None);
    s = fold_s(&e);
    commit(&mut e, &s, "F1", &json!({}), None);
    s = fold_s(&e);
    assert_eq!(s.status, Status::Idle);
    assert!(derive_timers(&s, 0).is_empty);
    assert_eq!((s.x, s.n, s.sung.len()), (1, 1, 1));
    commit(&mut e, &s, "addSong", &json!({"value":"B"}), None);
    s = fold_s(&e);
    assert_eq!((s.n, s.x), (2, 1));
    assert!(!derive_timers(&s, 0).is_empty);
    assert_eq!(s.status, Status::Idle);
}

#[test]
fn pending_approve_reject() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(
        &mut e,
        10,
        "request_in",
        json!({"requestId":"r1","nick":"A","badge":null,"kind":"song","value":"A1","source":"userscript","ts":10}),
    );
    ev(
        &mut e,
        20,
        "request_in",
        json!({"requestId":"r2","nick":"B","badge":{"name":"X","level":3},"kind":"song","value":"B1","source":"userscript","ts":20}),
    );
    let mut s = fold_s(&e);
    assert_eq!(s.pending.len(), 2);
    commit(&mut e, &s, "F6", &json!({}), None);
    s = fold_s(&e);
    assert_eq!(s.pending.len(), 1);
    assert_eq!(s.queue[0].value, "A1");
    assert_eq!(s.n, 1);
    commit(&mut e, &s, "F7", &json!({}), None);
    s = fold_s(&e);
    assert_eq!(s.pending.len(), 0);
    assert_eq!(s.queue.len(), 1);
    assert_eq!(
        commit(&mut e, &s, "F7", &json!({}), None).error.as_deref(),
        Some("no-pending")
    );
}

#[test]
fn request_auto_undo_returns_to_pending() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(
        &mut e,
        10,
        "request_auto",
        json!({"requestId":"r1","nick":"A","badge":{"name":"X","level":9},"kind":"song","value":"A1","source":"dyhub","ts":10}),
    );
    let mut s = fold_s(&e);
    assert_eq!((s.queue.len(), s.n, s.pending.len()), (1, 1, 0));
    commit(&mut e, &s, "F4", &json!({}), None);
    s = fold_s(&e);
    assert_eq!((s.queue.len(), s.pending.len()), (0, 1));
}

#[test]
fn error_paths_empty_and_break() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(&mut e, 10, "queue_add", json!({"kind":"song","value":"A"}));
    let mut s = fold_s(&e);
    assert_eq!(
        apply_action(&s, &e, "F3", &json!({}), None)
            .error
            .as_deref(),
        Some("not-blindbox")
    );
    commit(&mut e, &s, "F2", &json!({}), None);
    s = fold_s(&e);
    assert_eq!(
        apply_action(&s, &e, "F1", &json!({}), None)
            .error
            .as_deref(),
        Some("break")
    );
    commit(&mut e, &s, "F2", &json!({}), None);
    s = fold_s(&e);
    let id = s.current.as_ref().unwrap().item_id.clone();
    commit(&mut e, &s, "removeItem", &json!({"itemId":id}), None);
    s = fold_s(&e);
    assert_eq!(
        apply_action(&s, &e, "F1", &json!({}), None)
            .error
            .as_deref(),
        Some("queue-empty")
    );
    assert_eq!(
        apply_action(&s, &e, "F5", &json!({}), None)
            .error
            .as_deref(),
        Some("queue-empty")
    );
}

#[test]
fn blindbox_draw_and_failure() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(
        &mut e,
        10,
        "queue_add",
        json!({"kind":"blindbox","value":"流行"}),
    );
    let mut s = fold_s(&e);
    let no = |_: &str, _: &[String]| Err("no-match".to_string());
    assert_eq!(
        apply_action(&s, &e, "F3", &json!({}), Some(&no))
            .error
            .as_deref(),
        Some("no-match")
    );
    let draw = |_: &str, _: &[String]| {
        Ok(DrawOutcome {
            song_id: "s1".into(),
            title: "晴天".into(),
            roll: vec!["a".into(), "b".into(), "晴天".into()],
        })
    };
    let r = apply_action(&s, &e, "F3", &json!({}), Some(&draw));
    assert!(r.ok);
    assert_eq!(r.events[0].kind, "blindbox_draw");
    ev(&mut e, 20, &r.events[0].kind, r.events[0].p.clone());
    s = fold_s(&e);
    assert_eq!(s.current.as_ref().unwrap().title, "晴天");
    assert_eq!(s.reveal.as_ref().unwrap().roll, vec!["a", "b", "晴天"]);
}

#[test]
fn total_includes_current_and_remove_archives() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(&mut e, 10, "queue_add", json!({"kind":"song","value":"A"}));
    ev(&mut e, 20, "queue_add", json!({"kind":"song","value":"B"}));
    ev(&mut e, 1000, "song_start", json!({"itemId":"q_2"}));
    ev(&mut e, 11000, "song_finish", json!({"itemId":"q_2"}));
    ev(&mut e, 12000, "song_start", json!({"itemId":"q_3"}));
    let mut s = fold_s(&e);
    assert_eq!(s.sung[0].ms, 10000);
    assert_eq!(derive_timers(&s, 19000).total_ms, 17000);
    commit(&mut e, &s, "removeItem", &json!({"itemId":"q_3"}), None);
    s = fold_s(&e);
    assert_eq!(s.status, Status::Idle);
    assert!(s.total.acc >= 17000 - 1);
}

#[test]
fn n_remove_and_skip_decrement_but_reject_never_counts() {
    let mut e = vec![];
    ev(&mut e, 0, "session_new", json!({}));
    ev(&mut e, 10, "queue_add", json!({"kind":"song","value":"A"}));
    ev(&mut e, 20, "queue_add", json!({"kind":"song","value":"B"}));
    ev(&mut e, 30, "queue_add", json!({"kind":"song","value":"C"}));
    let mut s = fold_s(&e);
    assert_eq!(s.n, 3);
    commit(&mut e, &s, "removeItem", &json!({"itemId":"q_3"}), None);
    s = fold_s(&e);
    assert_eq!(s.n, 2);
    assert_eq!(s.current.as_ref().unwrap().title, "A");
    commit(&mut e, &s, "F5", &json!({}), None);
    s = fold_s(&e);
    assert_eq!(s.n, 1);
    assert_eq!(s.current.as_ref().unwrap().title, "C");
    ev(
        &mut e,
        100,
        "request_in",
        json!({"requestId":"r9","nick":"X","badge":null,"kind":"song","value":"Z","source":"dyhub","ts":100}),
    );
    ev(&mut e, 110, "request_reject", json!({"requestId":"r9"}));
    s = fold_s(&e);
    assert_eq!(s.n, 1);
}

#[test]
fn wall_clock_and_formatting() {
    let mut e = vec![];
    ev(&mut e, 1_000_000, "session_new", json!({"sessionId":"s"}));
    ev(
        &mut e,
        1_000_010,
        "queue_add",
        json!({"kind":"song","value":"A"}),
    );
    assert_eq!(derive_timers(&fold_s(&e), 1_005_000).wall_ms, 0);
    ev(&mut e, 1_000_500, "session_start", json!({}));
    ev(&mut e, 1_001_000, "song_start", json!({"itemId":"q_2"}));
    ev(&mut e, 1_006_000, "break_start", json!({}));
    let s = fold_s(&e);
    let t = derive_timers(&s, 1_026_000);
    assert_eq!(t.wall_ms, 25500);
    assert_eq!(t.total_ms, 5000);
    ev(&mut e, 1_010_000, "session_end", json!({}));
    let s2 = fold_s(&e);
    assert_eq!(derive_timers(&s2, 1_099_999).wall_ms, 9500);
    assert_eq!(derive_timers(&s2, 1_099_999).total_ms, 5000);
    assert_eq!(clock(3_725_000), "01:02:05");
    assert_eq!(clock(65_000), "01:05");
    assert_eq!(mmss(65_000), "01:05");
    assert_eq!(hms(3_723_000), "01时02分03秒");
}
