use std::fs;
use std::path::Path;
use tempfile::tempdir;
use zhouzhou_store::*;

fn write(p: &Path, s: &[u8]) {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).unwrap();
    }
    fs::write(p, s).unwrap();
}
fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(d: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for e in fs::read_dir(d).unwrap() {
            let e = e.unwrap();
            let p = e.path();
            if p.is_dir() {
                walk(&p, out)
            } else {
                out.push((
                    p.strip_prefix(d)
                        .unwrap_or(&p)
                        .to_string_lossy()
                        .replace('\\', "/"),
                    fs::read(&p).unwrap(),
                ))
            }
        }
    }
    let mut out = Vec::new();
    walk(root, &mut out);
    out.sort();
    out
}

#[test]
fn migration_copies_our_legacy_data_and_leaves_source_untouched() {
    let t = tempdir().unwrap();
    let legacy = t.path().join("legacy-data");
    let local = t.path().join("LocalAppData");
    write(
        &legacy.join("settings.json"),
        b"{\"anchor\":{\"roomId\":\"100000000000001\"},\"layout\":{\"panel\":{\"x\":13.3}}}",
    );
    write(
        &legacy.join("library.json"),
        "{\"songs\":[{\"id\":\"s1\",\"title\":\"晴天\",\"tags\":[\"流行\"]}]}".as_bytes(),
    );
    write(&legacy.join("settings.default.json"), b"{}");
    write(
        &legacy.join("sessions/2026-12-29_141302.jsonl"),
        b"{\"seq\":1,\"t\":1,\"type\":\"session_new\",\"p\":{}}\n",
    );
    write(
        &legacy.join("sessions/archive/old.jsonl"),
        b"{\"seq\":1,\"t\":0,\"type\":\"session_new\",\"p\":{}}\n",
    );
    write(
        &legacy.join("frames/art_x.png"),
        b"not-a-real-png-but-binary\x00",
    );
    write(&legacy.join("library.log"), b"{}\n");
    let before = snapshot(&legacy);
    let m = migrate_legacy(&legacy, &local).unwrap();
    assert_eq!(m.file_count, 7);
    assert_eq!(
        m.total_bytes,
        before.iter().map(|x| x.1.len() as u64).sum::<u64>()
    );
    let dest = data_dir_for(&local);
    assert!(dest.is_dir());
    assert_eq!(snapshot(&dest), before);
    assert_eq!(snapshot(&legacy), before, "source must be read-only");
    let backup = Path::new(&m.backup);
    assert!(backup.is_dir());
    assert!(m.backup.contains("pre-migration-"));
    assert_eq!(snapshot(backup), before);
    let manifest: MigrationManifest =
        serde_json::from_slice(&fs::read(app_root_for(&local).join(MANIFEST)).unwrap()).unwrap();
    assert_eq!(manifest, m);
    assert_eq!(manifest.schema, 1);
    assert_eq!(manifest.files.len(), 7);
    assert!(manifest
        .files
        .iter()
        .any(|f| f.path == "sessions/archive/old.jsonl" && f.sha256.len() == 64));
}

#[test]
fn migration_refuses_existing_destination_and_missing_source() {
    let t = tempdir().unwrap();
    let legacy = t.path().join("legacy");
    let local = t.path().join("LocalAppData");
    write(&legacy.join("settings.json"), b"{}");
    let data = data_dir_for(&local);
    write(&data.join("settings.json"), b"existing");
    assert!(matches!(
        migrate_legacy(&legacy, &local),
        Err(MigrationError::DestinationNotEmpty(_))
    ));
    assert_eq!(fs::read(data.join("settings.json")).unwrap(), b"existing");
    let missing = t.path().join("nope");
    assert!(matches!(
        migrate_legacy(&missing, &local),
        Err(MigrationError::MissingLegacy(_))
    ));
}

#[test]
fn app_data_root_is_our_localappdata_chinese_folder() {
    let p = Path::new("D:\\FakeLocalAppData");
    assert_eq!(data_dir_for(p), p.join("舟粥电台").join("data"));
    assert_eq!(app_root_for(p), p.join("舟粥电台"));
    assert_eq!(
        MigrationPlan::from_local_appdata(p).backup_root,
        p.join("舟粥电台").join("backups")
    );
}
