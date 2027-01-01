use serde_json::json;
use std::fs;
use tempfile::tempdir;
use zhouzhou_store::config::*;

#[test]
fn fresh_dir_gets_embedded_v1_defaults_and_a_secret() {
    let d = tempdir().unwrap();
    let s = load_or_init_settings(d.path()).unwrap();
    assert_eq!(s["port"], 8787);
    assert_eq!(s["undoLevels"], 1);
    assert_eq!(s["statusTexts"]["singing"], "唱歌中");
    assert_eq!(s["layout"]["panel"]["w"], 68);
    assert_eq!(s["layout"]["panel"]["form"], "walkman");
    let sec = s["dyhubSecret"].as_str().unwrap();
    assert!(sec.starts_with("bs-") && sec.len() > 20);
    assert!(d.path().join("settings.json").is_file());
    assert!(d.path().join("settings.default.json").is_file());
    let s2 = load_or_init_settings(d.path()).unwrap();
    assert_eq!(
        s2["dyhubSecret"], s["dyhubSecret"],
        "same secret on next load"
    );
}

#[test]
fn existing_settings_preserved_and_missing_hotkeys_or_secret_filled() {
    let d = tempdir().unwrap();
    let custom = json!({"port":9999,"anchor":{"roomId":"100000000000001"},"layout":{"panel":{"x":13.3,"w":52}},"autoStartBlockedAt":200,"myUnknown":{"x":1},"defaultHotkeys":{"startNext":"F1"}});
    fs::write(
        d.path().join("settings.json"),
        serde_json::to_vec(&custom).unwrap(),
    )
    .unwrap();
    let s = load_or_init_settings(d.path()).unwrap();
    assert_eq!(s["port"], 9999);
    assert_eq!(s["anchor"]["roomId"], "100000000000001");
    assert_eq!(s["myUnknown"]["x"], 1);
    assert_eq!(s["layout"]["panel"]["w"], 52);
    assert_eq!(s["autoStartBlockedAt"], 200);
    assert_eq!(s["hotkeys"]["startNext"], "F1");
    assert!(s["dyhubSecret"].as_str().unwrap().starts_with("bs-"));
    save_settings(d.path(), &s).unwrap();
    assert_eq!(load_or_init_settings(d.path()).unwrap(), s);
}

#[test]
fn library_missing_created_existing_kept_invalid_rejected() {
    let d = tempdir().unwrap();
    let l = load_or_init_library(d.path()).unwrap();
    assert_eq!(l, json!({"songs":[]}));
    assert!(d.path().join("library.json").is_file());
    let lib =
        json!({"songs":[{"id":"s1","title":"晴天","tags":["流行"],"extra":1}],"extra":"keep"});
    save_library(d.path(), &lib).unwrap();
    assert_eq!(load_or_init_library(d.path()).unwrap(), lib);
    fs::write(d.path().join("library.json"), b"{\"noSongs\":true}").unwrap();
    assert!(load_or_init_library(d.path()).is_err());
}

#[test]
fn embedded_defaults_are_our_v1_not_reference() {
    let s = default_settings();
    assert_eq!(s["anchor"]["note"], "唯一直播对象：弹幕只连此账号直播间");
    assert_eq!(s["layout"]["panel"]["songFont"], "站酷快乐体");
    assert_eq!(s["layout"]["deco"][0]["img"], "heart.png");
    assert!(
        s.get("autoStartOnLive").is_none(),
        "default file captured before later optional field; load leaves it absent"
    );
}
