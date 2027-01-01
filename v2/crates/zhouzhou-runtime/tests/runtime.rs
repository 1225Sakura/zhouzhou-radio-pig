use serde_json::{json, Value};
use tempfile::tempdir;
use zhouzhou_runtime::AppRuntime;

fn temp() -> tempfile::TempDir {
    tempdir().unwrap()
}
fn act(rt: &mut AppRuntime, name: &str, args: Value, now: i64) {
    let r = rt.action(name, args, now);
    assert!(r.ok, "{name} failed: {:?}", r.error);
}

#[test]
fn open_new_data_creates_state_settings_and_library() {
    let d = temp();
    let rt = AppRuntime::open(d.path(), 1_000_000).unwrap();
    assert_eq!(
        rt.state.session_id.as_deref(),
        Some(rt.sessions.current.session_id.as_str())
    );
    assert_eq!(rt.state.status, zhouzhou_core::Status::Idle);
    assert_eq!(rt.settings["port"], 8787);
    assert!(rt.library["songs"].is_array());
    assert!(d.path().join("settings.json").is_file());
    assert!(d.path().join("library.json").is_file());
    assert!(rt.sessions.current.path.is_file());
}

#[test]
fn end_then_addsong_opens_new_session_and_blocks_same_live_auto_start() {
    let d = temp();
    let mut rt = AppRuntime::open(d.path(), 1_000_000).unwrap();
    let old = rt.sessions.current.session_id.clone();
    act(&mut rt, "startStream", json!({}), 1_000_000);
    act(&mut rt, "addSong", json!({"value":"A"}), 1_000_100);
    act(&mut rt, "F1", json!({}), 1_000_200);
    act(&mut rt, "F1", json!({}), 1_000_300);
    act(&mut rt, "endStream", json!({}), 1_000_500);
    assert_eq!(rt.state.ended_at, Some(1_000_500));
    assert_eq!(rt.settings["autoStartBlockedAt"], 1_000_500);
    assert_eq!(rt.state.sung.len(), 1);
    assert!(
        !rt.auto_start(
            Some(&json!({"status":"live","startedAt":999_000})),
            1_001_000
        )
        .unwrap(),
        "same live cannot auto restart after manual end"
    );

    act(&mut rt, "addSong", json!({"value":"B"}), 1_002_000);
    assert_ne!(rt.sessions.current.session_id, old);
    assert_eq!((rt.state.x, rt.state.n, rt.state.sung.len()), (0, 1, 0));
    assert_eq!(rt.state.started_at, None);
    assert_eq!(rt.state.ended_at, None);
    assert_eq!(rt.state.current.as_ref().unwrap().title, "B");
    assert!(rt.sessions.last.is_some());
    assert!(
        !rt.auto_start(
            Some(&json!({"status":"live","startedAt":999_000})),
            1_003_000
        )
        .unwrap(),
        "persisted blockedAt blocks same live even after reset"
    );
    assert!(
        rt.auto_start(
            Some(&json!({"status":"live","startedAt":1_004_000})),
            1_004_100
        )
        .unwrap(),
        "new live starts"
    );
    assert!(rt.state.started_at.is_some());
    let snap = rt.snapshot(1_004_500);
    assert!(snap["timers"].is_object());
    assert!(snap["state"].is_object());
}

#[test]
fn update_settings_persists_and_reload_sees_it() {
    let d = temp();
    let mut rt = AppRuntime::open(d.path(), 1_000_000).unwrap();
    act(
        &mut rt,
        "updateSettings",
        json!({"patch":{"queueMax":2}}),
        1_000_100,
    );
    assert_eq!(rt.settings["queueMax"], 2);
    assert_eq!(rt.state.settings["queueMax"], 2);
    let disk: Value =
        serde_json::from_slice(&std::fs::read(d.path().join("settings.json")).unwrap()).unwrap();
    assert_eq!(disk["queueMax"], 2);
    let rt2 = AppRuntime::open(d.path(), 1_000_200).unwrap();
    assert_eq!(rt2.settings["queueMax"], 2);
}

#[test]
fn blindbox_draw_uses_our_library_and_rules() {
    let d = temp();
    let mut rt = AppRuntime::open(d.path(), 1_000_000).unwrap();
    rt.set_library(json!({"songs":[{"id":"s1","title":"晴天","tags":["流行"]}]}))
        .unwrap();
    act(&mut rt, "addBlindbox", json!({"value":"流行"}), 1_000_100);
    act(&mut rt, "F3", json!({}), 1_000_200);
    assert_eq!(rt.state.current.as_ref().unwrap().title, "晴天");
    assert_eq!(rt.state.pool.drawn, vec!["s1"]);
    let e = rt.action("F3", json!({}), 1_000_300);
    assert!(!e.ok);
    assert_eq!(e.error.as_deref(), Some("already-drawn"));
}

#[test]
fn explicit_reset_discards_restore_prompt_v1() {
    let d = temp();
    let mut rt = AppRuntime::open(d.path(), 1_000_000).unwrap();
    act(&mut rt, "startStream", json!({}), 1_000_000);
    act(&mut rt, "addSong", json!({"value":"A"}), 1_000_100);
    act(&mut rt, "F1", json!({}), 1_000_200);
    act(&mut rt, "F1", json!({}), 1_000_300);
    act(&mut rt, "endStream", json!({}), 1_000_400);
    act(&mut rt, "reset", json!({}), 1_000_500); // explicit reset keeps last? v1 reset() default keepLast=false => no banner
    assert!(
        rt.sessions.last.is_none(),
        "v1 reset command discards restore prompt"
    );
}

#[test]
fn dismiss_last_and_restore_work() {
    let d = temp();
    let mut rt = AppRuntime::open(d.path(), 1_000_000).unwrap();
    act(&mut rt, "startStream", json!({}), 1_000_000);
    act(&mut rt, "addSong", json!({"value":"A"}), 1_000_100);
    act(&mut rt, "F1", json!({}), 1_000_200);
    act(&mut rt, "F1", json!({}), 1_000_300);
    act(&mut rt, "endStream", json!({}), 1_000_400);
    act(&mut rt, "addSong", json!({"value":"B"}), 1_000_500); // ended -> reset keep_last true
    assert!(rt.sessions.last.is_some());
    act(&mut rt, "restore", json!({}), 1_000_600);
    assert_eq!(rt.state.sung.len(), 1);
    assert!(rt.sessions.last.is_none());
    assert_eq!(
        rt.sessions.current.events.last().unwrap().kind,
        "session_restore"
    );
    act(&mut rt, "dismissRestore", json!({}), 1_000_700);
    assert!(rt.sessions.last.is_none());
}

#[test]
fn library_add_and_bulk_persist_unique_ids() {
    let d = temp();
    let mut rt = AppRuntime::open(d.path(), 1_000_000).unwrap();
    assert_eq!(rt.library["songs"].as_array().unwrap().len(), 0);
    let id1 = rt
        .add_library_song("晴天", vec!["流行".into(), " 周杰伦 ".into()])
        .unwrap();
    let id2 = rt.add_library_song("晴天", vec![]).unwrap();
    assert!(id1.starts_with("s_"));
    assert_ne!(id1, id2, "same title must still get a unique song id");
    assert_eq!(rt.library["songs"][0]["tags"], json!(["流行", "周杰伦"]));
    assert_eq!(rt.library["songs"][0]["artist"], "");
    assert_eq!(rt.library["songs"][0]["cue"], "");

    let added = rt
        .add_library_bulk("听海 | 流行伤感，张惠妹\n\n海阔天空\n")
        .unwrap();
    assert_eq!(added, 2);
    let songs = rt.library["songs"].as_array().unwrap();
    assert_eq!(songs.len(), 4);
    assert_eq!(songs[2]["title"], "听海");
    assert_eq!(songs[2]["tags"], json!(["流行伤感", "张惠妹"]));
    assert_eq!(songs[3]["title"], "海阔天空");
    assert_eq!(songs[3]["tags"], json!([]));
    let mut ids: Vec<&str> = songs.iter().map(|x| x["id"].as_str().unwrap()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 4);

    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(d.path().join("library.json")).unwrap())
            .unwrap();
    assert_eq!(saved["songs"].as_array().unwrap().len(), 4);
    let reopened = AppRuntime::open(d.path(), 1_000_100).unwrap();
    assert_eq!(reopened.library["songs"].as_array().unwrap().len(), 4);

    assert!(rt.add_library_song("   ", vec![]).is_err());
    assert!(rt.add_library_bulk(" \n ").is_err());
    assert_eq!(rt.library["songs"].as_array().unwrap().len(), 4);
}
