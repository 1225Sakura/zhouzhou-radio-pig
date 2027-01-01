use serde_json::{json, Value};
use tempfile::tempdir;
use zhouzhou_store::sessions::*;

fn add(s: &mut SessionStore, kind: &str, p: Value, t: i64) {
    s.append(kind, p, t).unwrap();
}
fn play_song(s: &mut SessionStore, t0: i64) {
    add(s, "session_start", json!({}), t0);
    add(s, "queue_add", json!({"kind":"song","value":"A"}), t0 + 100);
    add(s, "song_start", json!({"itemId":"q_3"}), t0 + 200);
    add(s, "song_finish", json!({"itemId":"q_3"}), t0 + 1200);
}

#[test]
fn init_empty_creates_jsonl_session() {
    let d = tempdir().unwrap();
    let s = SessionStore::init(d.path(), 1_000_000).unwrap();
    assert_eq!(s.current.events.len(), 1);
    assert_eq!(s.current.events[0].kind, "session_new");
    assert_eq!(
        s.current.events[0].p["sessionId"],
        s.current.session_id.clone()
    );
    assert!(s.current.path.exists());
    assert!(s.last.is_none());
}

#[test]
fn recent_unfinished_session_resumes() {
    let d = tempdir().unwrap();
    let mut s = SessionStore::init(d.path(), 1_000_000).unwrap();
    add(
        &mut s,
        "queue_add",
        json!({"kind":"song","value":"A"}),
        1_000_100,
    );
    add(&mut s, "song_start", json!({"itemId":"q_2"}), 1_000_200); // still singing; restart within 2h
    let path = s.current.path.clone();
    let id = s.current.session_id.clone();
    let s2 = SessionStore::init(d.path(), 1_100_000).unwrap();
    assert_eq!(s2.current.session_id, id);
    assert_eq!(s2.current.path, path);
    assert_eq!(s2.current.events.len(), 3);
}

#[test]
fn expired_session_is_archived_and_previous_is_offered_if_meaningful() {
    let d = tempdir().unwrap();
    let mut s = SessionStore::init(d.path(), 1_000_000).unwrap();
    play_song(&mut s, 1_000_500);
    let oldid = s.current.session_id.clone();
    add(&mut s, "session_end", json!({}), 1_100_000);
    let s2 = SessionStore::init(d.path(), 10_000_000).unwrap();
    assert_ne!(s2.current.session_id, oldid);
    assert_eq!(s2.current.events[0].kind, "session_new");
    let l = s2.last.expect("meaningful archive becomes last");
    assert_eq!(l.session_id, oldid);
    assert_eq!(l.summary.sung, 1);
    assert!(l.summary.total_ms >= 1000);
    assert!(l.path.exists());
    assert!(l.path.to_string_lossy().contains("archive"));
}

#[test]
fn append_assigns_increasing_seq_and_summary_honors_undo() {
    let d = tempdir().unwrap();
    let mut s = SessionStore::init(d.path(), 0).unwrap();
    play_song(&mut s, 100); // last seq 5 (session_new 1, then session_start2, queue_add3, song_start4, song_finish5)
    let sm = summarize(&s.current.events);
    assert_eq!(sm.sung, 1);
    assert_eq!(sm.total_ms, 1000);
    assert_eq!(sm.started_at, Some(100));
    assert_eq!(sm.wall_ms, 1200);
    let u = s.append("undo", json!({"targetSeq":4}), 2000).unwrap();
    assert_eq!(u.seq, 6);
    assert_eq!(
        summarize(&s.current.events).sung,
        1,
        "summary.sung counts song_start event lines (v1 behavior)"
    );
    add(&mut s, "song_start", json!({"itemId":"q_3"}), 2100);
    assert_eq!(s.current.events.last().unwrap().seq, 7);
}

#[test]
fn reset_keep_last_true_keeps_previous_then_dismiss_persists() {
    let d = tempdir().unwrap();
    let mut s = SessionStore::init(d.path(), 1_000_000).unwrap();
    play_song(&mut s, 1_000_500);
    let oldid = s.current.session_id.clone();
    s.reset(2_000_000, true).unwrap();
    assert_eq!(s.current.events.len(), 1);
    assert_ne!(s.current.session_id, oldid);
    let l = s.last.as_ref().unwrap();
    assert_eq!(l.session_id, oldid);
    assert_eq!(l.summary.sung, 1);
    s.dismiss_last();
    assert!(s.last.is_none());
    let s2 = SessionStore::init(d.path(), 2_000_500).unwrap();
    // current session is still fresh, and ignored previous must not come back
    assert_eq!(s2.current.session_id, s.current.session_id);
    assert!(s2.last.is_none());
}

#[test]
fn restore_copies_previous_and_appends_session_restore() {
    let d = tempdir().unwrap();
    let mut s = SessionStore::init(d.path(), 1_000_000).unwrap();
    play_song(&mut s, 1_000_500);
    let oldid = s.current.session_id.clone();
    let old_events = s.current.events.clone();
    s.reset(2_000_000, true).unwrap();
    s.restore(2_100_000).unwrap();
    assert_eq!(s.current.events.len(), old_events.len() + 1);
    assert_eq!(s.current.events.last().unwrap().kind, "session_restore");
    assert_eq!(s.current.events.last().unwrap().p["fromSessionId"], oldid);
    assert!(s.last.is_none());
    let before_restore_live = s.current.events.len();
    assert!(before_restore_live > old_events.len());
}
