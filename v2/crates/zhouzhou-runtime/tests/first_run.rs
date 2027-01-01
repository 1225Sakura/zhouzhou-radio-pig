use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use tempfile::tempdir;
use zhouzhou_runtime::first_run::*;

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, text).unwrap();
}
fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else {
                out.push((
                    path.strip_prefix(dir)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .to_string(),
                    fs::read(&path).unwrap(),
                ));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, &mut out);
    out.sort();
    out
}
fn legacy_fixture(root: &Path, room: &str, name: &str) {
    let settings = json!({
        "port": 9999,
        "anchor": {"roomId": room, "name": name, "uid": "legacy-uid-clue", "note": "old"}
    });
    write(
        &root.join("settings.json"),
        &serde_json::to_string(&settings).unwrap(),
    );
    write(
        &root.join("library.json"),
        "{\"songs\":[{\"id\":\"s1\",\"title\":\"晴天\",\"tags\":[\"流行\"]}]}",
    );
    write(
        &root.join("sessions/archive/2026-12-29_102552.jsonl"),
        "{\"seq\":1,\"t\":1,\"type\":\"session_new\",\"p\":{\"sessionId\":\"2026-12-29_102552\"}}\n{\"seq\":2,\"t\":2,\"type\":\"queue_add\",\"p\":{\"kind\":\"song\",\"value\":\"晴天\"}}\n",
    );
}

#[test]
fn fresh_wizard_creates_our_data_and_never_repeats() {
    let t = tempdir().unwrap();
    let app_root = t.path().join("舟粥电台");
    let data = app_root.join("data");
    assert!(needs_wizard(&app_root, &data));

    let rt = complete_fresh(
        &app_root,
        &data,
        "手机抖音分享：https://live.douyin.com/123456789012?from=share",
        "粥粥的电台",
        1_000_000,
    )
    .unwrap();
    assert_eq!(rt.settings["anchor"]["roomId"], "123456789012");
    assert_eq!(rt.settings["anchor"]["name"], "粥粥的电台");
    assert!(data.join("settings.json").is_file());
    assert!(data.join("library.json").is_file());
    assert!(data.join("sessions").is_dir());
    assert!(!needs_wizard(&app_root, &data));
    let marker: Value =
        serde_json::from_str(&fs::read_to_string(setup_marker_path(&app_root)).unwrap()).unwrap();
    assert_eq!(marker["schema"], 1);
    assert_eq!(marker["mode"], "fresh");
    assert!(marker["legacySource"].is_null());

    let again = detect(&app_root, &data, None, t.path(), t.path());
    assert!(!again.needs_wizard);
    assert!(again.legacy_path.is_none());

    // blank room is allowed: wizard can be completed and filled later
    let t2 = tempdir().unwrap();
    let app2 = t2.path().join("舟粥电台");
    let data2 = app2.join("data");
    let _ = complete_fresh(&app2, &data2, "", "", 1).unwrap();
    assert!(!needs_wizard(&app2, &data2));
}

#[test]
fn migration_finish_copies_old_data_backups_manifest_and_marks_setup() {
    let t = tempdir().unwrap();
    let app_root = t.path().join("舟粥电台");
    let data = app_root.join("data");
    let legacy = t.path().join("old-v1").join("使用/server/data");
    legacy_fixture(&legacy, "222222222222", "旧房间");
    let before = snapshot(&legacy);
    let (prefill_room, prefill_name) = legacy_anchor_preview(&legacy);
    assert_eq!(prefill_room, "222222222222");
    assert_eq!(prefill_name, "旧房间");
    assert!(needs_wizard(&app_root, &data));

    let rt = complete_migration(
        &legacy,
        &app_root,
        &data,
        &prefill_room,
        &prefill_name,
        1_000_000,
    )
    .unwrap();
    assert_eq!(
        snapshot(&legacy),
        before,
        "source legacy data must stay untouched"
    );
    assert_eq!(rt.settings["port"], 9999, "old settings must be loaded");
    assert_eq!(rt.settings["anchor"]["roomId"], "222222222222");
    assert_eq!(rt.settings["anchor"]["name"], "旧房间");
    assert_eq!(rt.settings["anchor"]["uid"], "legacy-uid-clue");
    assert_eq!(rt.library["songs"][0]["title"], "晴天");

    assert!(data.join("settings.json").is_file());
    assert!(data.join("library.json").is_file());
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(app_root.join("migration-v1.json")).unwrap())
            .unwrap();
    assert_eq!(manifest["schema"], 1);
    assert_eq!(manifest["fileCount"], 3);
    let backup = Path::new(manifest["backup"].as_str().unwrap());
    assert!(backup.join("settings.json").is_file());
    assert!(backup
        .join("sessions/archive/2026-12-29_102552.jsonl")
        .is_file());

    let marker: Value =
        serde_json::from_str(&fs::read_to_string(setup_marker_path(&app_root)).unwrap()).unwrap();
    assert_eq!(marker["mode"], "migrated");
    assert_eq!(marker["legacySource"], legacy.display().to_string());
    assert!(!needs_wizard(&app_root, &data));
}

#[test]
fn migration_finish_rejects_bad_room_before_touching_target() {
    let t = tempdir().unwrap();
    let app_root = t.path().join("舟粥电台");
    let data = app_root.join("data");
    let legacy = t.path().join("old-v1");
    legacy_fixture(&legacy, "222222222222", "旧房间");
    let err = complete_migration(&legacy, &app_root, &data, "not a room id", "", 1)
        .err()
        .expect("invalid room id must fail");
    assert!(err.contains("10–16"));
    assert!(
        !data.join("settings.json").exists(),
        "must not migrate on invalid input"
    );
    assert!(!app_root.join("migration-v1.json").exists());
}

#[test]
fn legacy_detection_walks_up_our_repo_layout() {
    let t = tempdir().unwrap();
    let repo = t.path().join("舟粥电台");
    let legacy = repo.join("使用/server/data");
    write(&legacy.join("settings.json"), "{}");
    let exe_dir = repo.join("v2/target/debug");
    let current = repo.join("v2");
    fs::create_dir_all(&exe_dir).unwrap();
    fs::create_dir_all(&current).unwrap();
    assert_eq!(
        find_legacy_data(None, &exe_dir, &current),
        Some(legacy.clone())
    );
    assert_eq!(
        find_legacy_data(Some(&legacy), t.path(), t.path()),
        Some(legacy)
    );
    // a directory with a settings.json but outside v1 layout can still be explicit
    let custom = t.path().join("somewhere/old-data");
    write(&custom.join("settings.json"), "{}");
    assert_eq!(
        find_legacy_data(Some(&custom), &exe_dir, &current),
        Some(custom)
    );
}

#[test]
fn room_id_extraction_matches_our_v1_link_rule() {
    assert_eq!(
        extract_room_id("https://live.douyin.com/123456789012?from=share").as_deref(),
        Some("123456789012")
    );
    assert_eq!(
        extract_room_id(" 9876543210 ").as_deref(),
        Some("9876543210")
    );
    assert_eq!(extract_room_id("short 123456789").as_deref(), None);
    assert_eq!(
        extract_room_id("12345678901234567").as_deref(),
        Some("1234567890123456")
    );
    assert_eq!(extract_room_id("直播间 abc"), None);
}

#[test]
fn explicit_invalid_legacy_path_is_surfaced_so_user_can_correct_it() {
    let t = tempdir().unwrap();
    let repo = t.path().join("舟粥电台");
    let auto_legacy = repo.join("使用/server/data");
    write(&auto_legacy.join("settings.json"), "{}");
    let exe_dir = repo.join("v2/target/debug");
    let current = repo.join("v2");
    fs::create_dir_all(&exe_dir).unwrap();
    fs::create_dir_all(&current).unwrap();
    let invalid = t.path().join("wrong-old-folder");
    fs::create_dir_all(&invalid).unwrap();
    assert_eq!(
        find_legacy_data(Some(&invalid), &exe_dir, &current),
        Some(invalid.clone()),
        "explicit choice must not silently fall back to another old folder"
    );
    let d = detect(
        &repo.join("舟粥电台"),
        &repo.join("舟粥电台/data"),
        Some(&invalid),
        &exe_dir,
        &current,
    );
    assert!(d.needs_wizard);
    assert_eq!(d.legacy_path, Some(invalid));
    assert!(d.room_id.is_empty());
}

#[test]
fn existing_data_without_marker_is_not_wiped_by_wizard() {
    let t = tempdir().unwrap();
    let app_root = t.path().join("舟粥电台");
    let data = app_root.join("data");
    write(&data.join("settings.json"), "{}");
    assert!(!needs_wizard(&app_root, &data));
    let d = detect(&app_root, &data, None, t.path(), t.path());
    assert!(!d.needs_wizard);
}
