//! 舟粥电台 v2 的 Slint 首屏（我们自己的 UI 文案/字段，不取参考仓库页面）。
//! 首次向导在运行前决定迁移/空白；之后才打开控制台，热键等仍在后续接入。
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use serde_json::json;
use slint::ComponentHandle;
use zhouzhou_core::{derive_timers, hms, mmss, Status};
use zhouzhou_runtime::first_run;
use zhouzhou_runtime::AppRuntime;
use zhouzhou_store::default_data_dir;

mod autostart;
mod hotkeys;
mod wizard;

slint::slint! {
    #[edition = "1.19"]
    import { HorizontalBox, VerticalBox } from "std-widgets.slint";

    // Text 在纵向布局里默认会吃掉多余高度；统一用紧凑 Label，避免卡片被拉开。
    component Label inherits Text {
        vertical-stretch: 0;
    }

    // 自有按钮/输入样式：不依赖 Slint 默认主题，保证 Windows 软件渲染下始终可读。
    component ActionButton inherits Rectangle {
        in property <string> label;
        callback clicked;
        height: 36px;
        horizontal-stretch: 1;
        border-radius: 10px;
        background: #ffe0ec;
        border-width: 1px;
        border-color: #f0b1ca;
        Label {
            text: root.label;
            color: #6b3451;
            font-size: 14px;
            font-weight: 600;
            horizontal-alignment: center;
            vertical-alignment: center;
        }
        TouchArea {
            clicked => { root.clicked(); }
            mouse-cursor: pointer;
        }
    }

    component TabButton inherits Rectangle {
        in property <string> label;
        in property <bool> selected: false;
        callback clicked;
        height: 34px;
        horizontal-stretch: 1;
        border-radius: 10px;
        background: root.selected ? #c95589 : #ffe0ec;
        border-width: 1px;
        border-color: root.selected ? #b64377 : #f0b1ca;
        Label {
            text: root.label;
            color: root.selected ? #ffffff : #6b3451;
            font-size: 13px;
            font-weight: 600;
            horizontal-alignment: center;
            vertical-alignment: center;
        }
        TouchArea {
            clicked => { root.clicked(); }
            mouse-cursor: pointer;
        }
    }

    component InputField inherits Rectangle {
        in-out property <string> text;
        in property <string> placeholder;
        height: 36px;
        horizontal-stretch: 1;
        background: #ffffff;
        border-radius: 10px;
        border-width: 1px;
        border-color: #e8bfd2;
        // Placeholder must be behind TextInput; otherwise the empty-field hint eats focus clicks.
        if (root.text == "") : Label {
            x: 12px;
            y: 0px;
            width: parent.width - 24px;
            height: parent.height;
            text: root.placeholder;
            color: #b699aa;
            font-size: 13px;
            vertical-alignment: center;
            wrap: word-wrap;
        }
        ti := TextInput {
            x: 10px;
            y: 0px;
            width: parent.width - 20px;
            height: parent.height;
            text <=> root.text;
            color: #4b2d42;
            font-size: 14px;
            vertical-alignment: center;
        }
        // Slint TextInput focus switch via click is unreliable under software renderer;
        // the transparent TouchArea explicitly focuses the field, while text editing still works.
        TouchArea {
            x: 0px; y: 0px;
            width: parent.width;
            height: parent.height;
            mouse-cursor: MouseCursor.text;
            clicked => { ti.focus(); }
        }
    }

    export component MainWindow inherits Window {
        title: "舟粥电台 · 控制台 v2";
        width: 590px; height: 760px;
        background: #fff5fa;
        default-font-family: "Microsoft YaHei";

        in property <string> status-text: "未开播";
        in property <string> title-text: "当前无歌曲排队";
        in property <string> credit-text: "";
        in property <string> timer-text: "00:00";
        in property <string> total-text: "已唱 0 首 · 纯唱 00时00分00秒 · 总时长 00时00分00秒";
        in property <string> queue-text: "";
        in property <string> pending-text: "暂无待确认";
        in property <string> notice-text: "";
        in property <string> autostart-label: "登录自启：已关闭（点击开启）";
        in property <string> library-text: "曲库为空";
        in-out property <int> page: 0;
        in-out property <string> song-input;
        in-out property <string> tag-input;
        in-out property <string> library-title-input;
        in-out property <string> library-tags-input;
        callback act(string);
        callback toggle-autostart;
        callback add-song(string);
        callback add-blindbox(string);
        callback add-library(string, string);

        VerticalBox { alignment: start;
            padding: 22px; spacing: 8px;
            HorizontalBox {
                vertical-stretch: 0;
                spacing: 10px;
                Label { text: "舟粥电台"; font-size: 28px; font-weight: 800; color: #553349; vertical-alignment: center; }
                Label { text: "v2 · 原生控制台"; font-size: 13px; color: #92768a; vertical-alignment: center; }
                Rectangle { horizontal-stretch: 1; }
                Label { text: root.status-text; font-size: 16px; font-weight: 700; color: #c64f82; vertical-alignment: center; }
            }
            HorizontalBox {
                vertical-stretch: 0;
                spacing: 8px;
                TabButton { label: "控制"; selected: root.page == 0; clicked => { root.page = 0; } }
                TabButton { label: "点歌与曲库"; selected: root.page == 1; clicked => { root.page = 1; } }
            }

            if (root.page == 0) : VerticalBox { alignment: start;
                vertical-stretch: 0;
                spacing: 8px;
                Rectangle {
                    vertical-stretch: 0;
                    background: #ffffff; border-radius: 20px; border-width: 1px; border-color: #f6cbdc;
                    VerticalBox { alignment: start;
                        padding: 14px; spacing: 4px;
                        Label { text: root.title-text; font-size: 28px; font-weight: 800; color: #4b2d42; wrap: word-wrap; }
                        Label { text: root.credit-text; font-size: 14px; color: #8c6d81; }
                        Label { text: root.timer-text; font-size: 36px; font-weight: 700; color: #a33f72; horizontal-alignment: center; }
                        Label { text: root.total-text; font-size: 12px; color: #766277; horizontal-alignment: center; }
                    }
                }
                Rectangle {
                    vertical-stretch: 0;
                    background: #ffffff; border-radius: 18px; border-width: 1px; border-color: #f1dbe7;
                    VerticalBox { alignment: start;
                        padding: 11px; spacing: 4px;
                        Label { text: "点播队列"; font-size: 15px; font-weight: 700; color: #5a3c51; }
                        Label { text: root.queue-text; font-size: 13px; color: #4d3c4d; wrap: word-wrap; }
                    }
                }
                Label { text: root.pending-text; font-size: 13px; color: #75516b; wrap: word-wrap; }
                HorizontalBox {
                    spacing: 8px;
                    ActionButton { label: "开始 / 下一首 F1"; clicked => { root.act("F1"); } }
                    ActionButton { label: "休息 / 继续 F2"; clicked => { root.act("F2"); } }
                    ActionButton { label: "盲盒抽 F3"; clicked => { root.act("F3"); } }
                    ActionButton { label: "撤销 F4"; clicked => { root.act("F4"); } }
                }
                HorizontalBox {
                    spacing: 8px;
                    ActionButton { label: "跳过 / 重唱 F5"; clicked => { root.act("F5"); } }
                    ActionButton { label: "通过 F6"; clicked => { root.act("F6"); } }
                    ActionButton { label: "拒绝 F7"; clicked => { root.act("F7"); } }
                    ActionButton { label: "隐藏叠层 F9"; clicked => { root.act("toggleHidden"); } }
                }
                HorizontalBox {
                    spacing: 8px;
                    ActionButton { label: "开始开播（新一场）"; clicked => { root.act("startStream"); } }
                    ActionButton { label: "结束开播"; clicked => { root.act("endStream"); } }
                    ActionButton { label: "重置本场"; clicked => { root.act("reset"); } }
                }
                HorizontalBox {
                    spacing: 8px;
                    ActionButton { label: root.autostart-label; clicked => { root.toggle-autostart(); } }
                }
                Label { text: root.notice-text; font-size: 13px; color: #a23c62; wrap: word-wrap; }
            }

            if (root.page == 1) : VerticalBox { alignment: start;
                vertical-stretch: 0;
                spacing: 10px;
                Rectangle {
                    vertical-stretch: 0;
                    background: #ffffff; border-radius: 18px; border-width: 1px; border-color: #f6cbdc;
                    VerticalBox { alignment: start;
                        padding: 16px; spacing: 9px;
                        Label { text: "手动点歌"; font-size: 18px; font-weight: 700; color: #5a3c51; }
                        HorizontalBox {
                            spacing: 8px;
                            InputField { text <=> root.song-input; placeholder: "歌名，例如 晴天"; }
                            ActionButton { label: "加入队列"; width: 110px; clicked => { root.add-song(root.song-input); } }
                        }
                        HorizontalBox {
                            spacing: 8px;
                            InputField { text <=> root.tag-input; placeholder: "盲盒标签，例如 流行"; }
                            ActionButton { label: "加入盲盒"; width: 110px; clicked => { root.add-blindbox(root.tag-input); } }
                        }
                        Label { text: "手动歌直接进入队列（不需要在曲库里）；盲盒按标签从曲库中抽取。"; font-size: 12px; color: #907485; wrap: word-wrap; }
                    }
                }
                Rectangle {
                    vertical-stretch: 0;
                    background: #ffffff; border-radius: 18px; border-width: 1px; border-color: #f1dbe7;
                    VerticalBox { alignment: start;
                        padding: 16px; spacing: 9px;
                        Label { text: "曲库"; font-size: 18px; font-weight: 700; color: #5a3c51; }
                        HorizontalBox {
                            spacing: 8px;
                            InputField { text <=> root.library-title-input; placeholder: "歌名"; }
                            InputField { text <=> root.library-tags-input; placeholder: "标签（逗号分隔）"; }
                            ActionButton { label: "加入曲库"; width: 110px; clicked => { root.add-library(root.library-title-input, root.library-tags-input); } }
                        }
                        Label { text: "标签用逗号、中文逗号或顿号分隔；盲盒按标签模糊匹配。"; font-size: 12px; color: #907485; wrap: word-wrap; }
                        Rectangle { height: 1px; background: #f1dbe7; }
                        Label { text: root.library-text; font-size: 13px; color: #4d3c4d; wrap: word-wrap; }
                    }
                }
                Label { text: root.notice-text; font-size: 13px; color: #a23c62; wrap: word-wrap; }
            }
        }
    }
}
fn chinese_error(error: &str) -> String {
    match error {
        "queue-empty" => "队列为空",
        "no-pending" => "没有待确认",
        "not-live" => "还没开始开播",
        "break" => "休息中，先按 F2 继续",
        "not-blindbox" => "当前不是盲盒",
        "already-drawn" => "这个盲盒已经抽过了",
        "not-idle" => "正在唱，先按 F1 唱完",
        "no-match" => "曲库里没有匹配该标签的歌",
        "nothing-to-undo" => "没有可撤销的操作",
        "empty" => "内容为空",
        "nothing-to-restore" => "没有可恢复的上一场",
        "empty-title" => "曲库里的歌名不能为空",
        "exhausted" => "这个标签的歌已经抽完了",
        "not-found" => "找不到这一项",
        other => other,
    }
    .to_string()
}
fn status_text(rt: &AppRuntime) -> String {
    let s = &rt.state;
    let texts = rt.settings.get("statusTexts");
    let get = |key: &str, fallback: &str| {
        texts
            .and_then(|x| x.get(key))
            .and_then(|x| x.as_str())
            .unwrap_or(fallback)
            .to_string()
    };
    if s.started_at.is_none() {
        return get("prestream", "未开播");
    }
    if s.ended_at.is_some() {
        return get("ended", "已结束");
    }
    if s.status == Status::Idle && s.queue.is_empty() {
        return get("empty", "当前无歌曲排队");
    }
    match s.status {
        Status::Idle => get("idle", "待唱"),
        Status::Singing => get("singing", "唱歌中"),
        Status::Break => get("break", "中场休息"),
    }
}

fn queue_item_label(item: &zhouzhou_core::Item) -> String {
    if item.kind == zhouzhou_core::ItemKind::Blindbox && item.song_id.is_none() {
        if item.value.is_empty() {
            "盲盒".to_string()
        } else {
            format!("盲盒 · {}", item.value)
        }
    } else if item.title.is_empty() {
        item.value.clone()
    } else {
        item.title.clone()
    }
}

fn refresh_ui(ui: &MainWindow, rt: &AppRuntime, now: i64) {
    let s = &rt.state;
    let t = derive_timers(s, now);
    ui.set_status_text(status_text(rt).into());
    if let Some(cur) = &s.current {
        if cur.kind == zhouzhou_core::ItemKind::Blindbox && cur.song_id.is_none() {
            ui.set_title_text(format!("{}（按 F3 抽）", queue_item_label(cur)).into());
            ui.set_credit_text("盲盒".into());
        } else {
            ui.set_title_text(queue_item_label(cur).into());
            let mut meta = Vec::new();
            if let Some(n) = &cur.nick {
                if cur.source != "manual" {
                    meta.push(format!("{n} 点"));
                }
            }
            ui.set_credit_text(meta.join(" · ").into());
        }
    } else {
        ui.set_title_text("当前无歌曲排队".into());
        ui.set_credit_text("".into());
    }
    ui.set_timer_text(mmss(t.song_ms).into());
    ui.set_total_text(
        format!(
            "已唱 {} 首 · 纯唱 {} · 总时长 {}",
            s.sung.len(),
            hms(t.total_ms),
            hms(t.wall_ms)
        )
        .into(),
    );
    let lines: Vec<String> = s
        .queue
        .iter()
        .take(3)
        .enumerate()
        .map(|(i, q)| {
            format!(
                "{} {}  {}",
                if i == 0 { "▶" } else { " " },
                queue_item_label(q),
                q.nick.clone().unwrap_or_default()
            )
        })
        .collect();
    let queue_text = if lines.is_empty() {
        "当前无歌曲排队".to_string()
    } else {
        let mut text = lines.join("\n");
        if s.queue.len() > 3 {
            text.push_str(&format!("\n… 还有 {} 首", s.queue.len() - 3));
        }
        text
    };
    ui.set_queue_text(queue_text.into());
    let pending = if s.pending.is_empty() {
        "暂无待确认".to_string()
    } else {
        let p = &s.pending[0];
        format!(
            "待确认 {} 条 · 最早：{} {}",
            s.pending.len(),
            p.nick.clone().unwrap_or_default(),
            p.value
        )
    };
    ui.set_pending_text(pending.into());

    let songs = rt
        .library
        .get("songs")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    let total = songs.len();
    if total == 0 {
        ui.set_library_text("曲库为空".into());
    } else {
        let mut preview = format!("曲库共 {total} 首：");
        for (index, song) in songs.iter().take(6).enumerate() {
            let title = song.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let tags = song
                .get("tags")
                .and_then(|v| v.as_array())
                .map(|tags| {
                    tags.iter()
                        .filter_map(|t| t.as_str())
                        .collect::<Vec<_>>()
                        .join(" / ")
                })
                .unwrap_or_default();
            preview.push_str(&format!("\n{}. {title}", index + 1));
            if !tags.is_empty() {
                preview.push_str(&format!("  ·  {tags}"));
            }
        }
        if total > 6 {
            preview.push_str(&format!("\n… 还有 {} 首", total - 6));
        }
        ui.set_library_text(preview.into());
    }
}

fn read_data_dir(args: &[String]) -> std::path::PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--data-dir") {
        if let Some(p) = args.get(i + 1) {
            return p.into();
        }
    }
    default_data_dir()
}

fn read_legacy_arg(args: &[String]) -> Option<PathBuf> {
    if let Some(i) = args.iter().position(|a| a == "--legacy-data") {
        if let Some(p) = args.get(i + 1) {
            return Some(PathBuf::from(p));
        }
    }
    std::env::var("ZHOUZHOU_LEGACY_DATA")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
}

fn startup_value_name() -> String {
    std::env::var("ZHOUZHOU_STARTUP_VALUE_NAME")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| autostart::DEFAULT_VALUE_NAME.to_string())
}

fn autostart_label(enabled: bool) -> &'static str {
    if enabled {
        "登录自启：已开启（点击关闭）"
    } else {
        "登录自启：已关闭（点击开启）"
    }
}

fn run_console(runtime: AppRuntime) -> Result<(), Box<dyn std::error::Error>> {
    let now = zhouzhou_store::now_ms() as i64;
    let runtime = Rc::new(RefCell::new(runtime));
    let ui = MainWindow::new()?;
    refresh_ui(&ui, &runtime.borrow(), now);

    let mut startup_notices = Vec::new();
    let startup = match autostart::AutoStart::new(startup_value_name()) {
        Ok(value) => value,
        Err(error) => {
            startup_notices.push(format!("登录自启名称无效：{error}"));
            autostart::AutoStart::system()
        }
    };
    let startup = Rc::new(startup);
    let startup_enabled = match startup.is_enabled() {
        Ok(enabled) => enabled,
        Err(error) => {
            startup_notices.push(format!("读取登录自启状态失败：{error}"));
            false
        }
    };
    ui.set_autostart_label(autostart_label(startup_enabled).into());

    let (hotkey_service, hotkey_warnings) =
        hotkeys::HotkeyService::start(&runtime.borrow().settings);
    if !hotkey_warnings.is_empty() {
        startup_notices.push(format!("全局热键：{}", hotkey_warnings.join("；")));
    }
    if !startup_notices.is_empty() {
        ui.set_notice_text(startup_notices.join("；").into());
    }

    let ui_toggle = ui.as_weak();
    let startup_toggle = Rc::clone(&startup);
    ui.on_toggle_autostart(move || {
        let Some(ui) = ui_toggle.upgrade() else {
            return;
        };
        let currently = match startup_toggle.is_enabled() {
            Ok(value) => value,
            Err(error) => {
                ui.set_notice_text(format!("读取登录自启状态失败：{error}").into());
                return;
            }
        };
        let want = !currently;
        let result = std::env::current_exe()
            .map_err(|error| format!("找不到当前程序路径：{error}"))
            .and_then(|exe| startup_toggle.set_enabled(want, &exe));
        match result {
            Ok(()) => {
                ui.set_autostart_label(autostart_label(want).into());
                ui.set_notice_text(
                    if want {
                        "已开启登录自启：下次登录 Windows 会自动启动舟粥电台。"
                    } else {
                        "已关闭登录自启。"
                    }
                    .into(),
                );
            }
            Err(error) => {
                ui.set_notice_text(format!("登录自启设置失败：{error}").into());
            }
        }
    });

    let ui_handle = ui.as_weak();
    let rt_handle = Rc::clone(&runtime);
    ui.on_act(move |name| {
        let now = zhouzhou_store::now_ms() as i64;
        let (ok, error) = {
            let mut rt = rt_handle.borrow_mut();
            let r = rt.action(name.as_str(), json!({}), now);
            (r.ok, r.error)
        };
        if let Some(ui) = ui_handle.upgrade() {
            match error {
                Some(e) if !ok => ui.set_notice_text(chinese_error(&e).into()),
                _ => ui.set_notice_text("".into()),
            }
            refresh_ui(&ui, &rt_handle.borrow(), now);
        }
    });

    let ui_add_song = ui.as_weak();
    let rt_add_song = Rc::clone(&runtime);
    ui.on_add_song(move |value| {
        let now = zhouzhou_store::now_ms() as i64;
        let text = value.as_str().trim().to_string();
        if text.is_empty() {
            if let Some(ui) = ui_add_song.upgrade() {
                ui.set_notice_text("请先在歌名框输入内容。".into());
            }
            return;
        }
        let (ok, error) = {
            let mut rt = rt_add_song.borrow_mut();
            let outcome = rt.action("addSong", json!({ "value": text }), now);
            (outcome.ok, outcome.error)
        };
        if let Some(ui) = ui_add_song.upgrade() {
            if ok {
                ui.set_song_input("".into());
                ui.set_notice_text("".into());
            } else if let Some(error) = error {
                ui.set_notice_text(chinese_error(&error).into());
            }
            refresh_ui(&ui, &rt_add_song.borrow(), now);
        }
    });

    let ui_add_blindbox = ui.as_weak();
    let rt_add_blindbox = Rc::clone(&runtime);
    ui.on_add_blindbox(move |value| {
        let now = zhouzhou_store::now_ms() as i64;
        let text = value.as_str().trim().to_string();
        if text.is_empty() {
            if let Some(ui) = ui_add_blindbox.upgrade() {
                ui.set_notice_text("请先输入盲盒标签，例如 流行。".into());
            }
            return;
        }
        let (ok, error) = {
            let mut rt = rt_add_blindbox.borrow_mut();
            let outcome = rt.action("addBlindbox", json!({ "value": text }), now);
            (outcome.ok, outcome.error)
        };
        if let Some(ui) = ui_add_blindbox.upgrade() {
            if ok {
                ui.set_tag_input("".into());
                ui.set_notice_text("".into());
            } else if let Some(error) = error {
                ui.set_notice_text(chinese_error(&error).into());
            }
            refresh_ui(&ui, &rt_add_blindbox.borrow(), now);
        }
    });

    let ui_add_library = ui.as_weak();
    let rt_add_library = Rc::clone(&runtime);
    ui.on_add_library(move |title, tags| {
        let now = zhouzhou_store::now_ms() as i64;
        let title_text = title.as_str().trim().to_string();
        if title_text.is_empty() {
            if let Some(ui) = ui_add_library.upgrade() {
                ui.set_notice_text("请先填写曲库歌名。".into());
            }
            return;
        }
        let tag_list: Vec<String> = tags
            .as_str()
            .split([',', '，', '、'])
            .map(|tag| tag.trim().to_string())
            .filter(|tag| !tag.is_empty())
            .collect();
        let result = rt_add_library
            .borrow_mut()
            .add_library_song(&title_text, tag_list);
        if let Some(ui) = ui_add_library.upgrade() {
            match result {
                Ok(_) => {
                    ui.set_library_title_input("".into());
                    ui.set_library_tags_input("".into());
                    ui.set_notice_text(format!("已加入曲库：{title_text}").into());
                }
                Err(error) => ui.set_notice_text(chinese_error(&error).into()),
            }
            refresh_ui(&ui, &rt_add_library.borrow(), now);
        }
    });

    let ui_timer = ui.as_weak();
    let rt_timer = Rc::clone(&runtime);
    let hotkey_service = hotkey_service;
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(80),
        move || {
            if let Some(ui) = ui_timer.upgrade() {
                let now = zhouzhou_store::now_ms() as i64;
                let actions = hotkey_service.drain_actions();
                let handled = !actions.is_empty();
                let mut last_error = None;
                let mut rt = rt_timer.borrow_mut();
                for action in actions {
                    let outcome = rt.action(&action, json!({}), now);
                    if !outcome.ok {
                        last_error = outcome.error;
                    }
                }
                if let Some(error) = last_error {
                    ui.set_notice_text(chinese_error(&error).into());
                } else if handled {
                    ui.set_notice_text("".into());
                }
                refresh_ui(&ui, &rt, now);
            }
        },
    );
    ui.run()?;
    let _ = timer;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let data_dir = read_data_dir(&args);
    let legacy_arg = read_legacy_arg(&args);
    let app_root = first_run::app_root_for_data_dir(&data_dir);
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| app_root.clone());
    let cwd = std::env::current_dir().unwrap_or_else(|_| app_root.clone());
    let detection = first_run::detect(&app_root, &data_dir, legacy_arg.as_deref(), &exe_dir, &cwd);
    let runtime = if detection.needs_wizard {
        match wizard::run_wizard(detection, &app_root, &data_dir)? {
            Some(rt) => rt,
            None => return Ok(()),
        }
    } else {
        AppRuntime::open(&data_dir, zhouzhou_store::now_ms() as i64)
            .map_err(std::io::Error::other)?
    };
    run_console(runtime)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_rt() -> (tempfile::TempDir, AppRuntime) {
        let d = tempfile::tempdir().unwrap();
        let rt = AppRuntime::open(d.path(), 1_000_000).unwrap();
        (d, rt)
    }

    #[test]
    fn empty_queue_label_is_our_v1_text() {
        let (_d, rt) = make_rt();
        assert_eq!(status_text(&rt), "未开播");
    }

    #[test]
    fn status_text_follows_our_stream_lifecycle() {
        let (_d, mut rt) = make_rt();
        assert!(rt.action("startStream", json!({}), 1_000_000).ok);
        assert_ne!(status_text(&rt), "未开播");
        assert!(rt.action("endStream", json!({}), 1_000_100).ok);
        assert_eq!(status_text(&rt), "已结束");
    }

    #[test]
    fn error_text_maps_our_codes() {
        assert_eq!(chinese_error("queue-empty"), "队列为空");
    }
}
