use serde_json::json;
use zhouzhou_core::auto_start::should_auto_start;
use zhouzhou_core::blindbox::*;
use zhouzhou_core::State;

fn lib() -> Vec<Song> {
    vec![
        Song {
            id: "s1".into(),
            title: "晴天".into(),
            tags: vec!["流行".into(), "周杰伦".into()],
        },
        Song {
            id: "s2".into(),
            title: "听海".into(),
            tags: vec!["流行伤感".into(), "张惠妹".into()],
        },
        Song {
            id: "s3".into(),
            title: "海阔天空".into(),
            tags: vec!["摇滚".into(), "Beyond".into()],
        },
    ]
}
#[test]
fn fuzzy_tag_matching_like_v1() {
    let l = lib();
    assert!(!candidates(&l, "流行伤", &[]).is_empty());
    assert_eq!(candidates(&l, "流行 伤感", &[]).len(), 2);
    assert_eq!(candidates(&l, " 流行 ", &[]).len(), 2);
    assert_eq!(candidates(&l, "pop", &[]).len(), 0);
    let pop = vec![Song {
        id: "p".into(),
        title: "P".into(),
        tags: vec!["POP".into()],
    }];
    assert_eq!(candidates(&pop, "pop", &[]).len(), 1);
    assert!(candidates(std::slice::from_ref(&l[2]), "流行伤感", &[]).is_empty());
}
#[test]
fn draw_excludes_drawn_and_generates_roll() {
    let l = lib();
    let a = draw(&l, "流行", &[], |n| n.saturating_sub(n)).unwrap();
    assert!(a.song.id == "s1" || a.song.id == "s2");
    let b = draw(&l, "流行", std::slice::from_ref(&a.song.id), |n| {
        n.saturating_sub(n)
    })
    .unwrap();
    assert_ne!(a.song.id, b.song.id);
    assert_eq!(
        draw(&l, "流行", &["s1".into(), "s2".into()], |_| 0).unwrap_err(),
        "exhausted"
    );
    assert_eq!(draw(&l, "不存在", &[], |_| 0).unwrap_err(), "no-match");
    let big: Vec<Song> = (0..6)
        .map(|i| Song {
            id: format!("b{i}"),
            title: format!("T{i}"),
            tags: vec!["x".into()],
        })
        .collect();
    let r = draw(&big, "x", &[], |_| 0).unwrap();
    assert_eq!(r.roll.len(), 3);
    assert_eq!(r.roll[2], r.song.title);
}
#[test]
fn parse_bulk_and_chinese_commas() {
    let out = parse_bulk(
        "晴天 | 流行, 周杰伦\n\n听海 | 流行伤感，张惠妹\n海阔天空\n",
        1,
    );
    assert_eq!(out.len(), 3);
    assert_eq!(out[0].tags, vec!["流行", "周杰伦"]);
    assert_eq!(out[1].tags, vec!["流行伤感", "张惠妹"]);
    assert!(out[2].tags.is_empty());
}

#[test]
fn auto_start_manual_end_and_reset_block() {
    let mut s = State::initial(json!({}));
    let live = json!({"status":"live","startedAt":100});
    assert!(should_auto_start(&s, Some(&live), &json!({})));
    s.started_at = Some(100);
    assert!(!should_auto_start(&s, Some(&live), &json!({})));
    s.ended_at = Some(200);
    assert!(!should_auto_start(&s, Some(&live), &json!({})));
    assert!(should_auto_start(
        &s,
        Some(&json!({"status":"live","startedAt":250})),
        &json!({})
    ));
    let reset = State::initial(json!({}));
    assert!(!should_auto_start(
        &reset,
        Some(&live),
        &json!({"autoStartBlockedAt":200})
    ));
    assert!(should_auto_start(
        &reset,
        Some(&json!({"status":"live","startedAt":250})),
        &json!({"autoStartBlockedAt":200})
    ));
    assert!(!should_auto_start(
        &reset,
        Some(&json!({"status":"live","startedAt":250})),
        &json!({"autoStartOnLive":false})
    ));
}
