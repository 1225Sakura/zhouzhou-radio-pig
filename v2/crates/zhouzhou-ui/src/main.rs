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

    // 自有按钮样式：不依赖 Slint 默认主题，保证 Windows 软件渲染下文字始终可读。
    component ActionButton inherits Rectangle {
        in property <string> label;
        callback clicked;
        height: 40px;
        horizontal-stretch: 1;
        border-radius: 10px;
        background: #ffe0ec;
        border-width: 1px;
        border-color: #f0b1ca;
        Text {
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

    export component MainWindow inherits Window {
        title: "舟粥电台 · 控制台 v2";
        width: 590px; height: 962px;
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
        callback act(string);
        callback toggle-autostart;

        VerticalBox {
            padding: 22px; spacing: 12px;
            HorizontalBox {
                spacing: 10px;
                Text { text: "舟粥电台"; font-size: 28px; font-weight: 800; color: #553349; vertical-alignment: center; }
                Text { text: "v2 · 原生控制台"; font-size: 13px; color: #92768a; vertical-alignment: center; }
                Rectangle { horizontal-stretch: 1; }
                Text { text: root.status-text; font-size: 16px; font-weight: 700; color: #c64f82; vertical-alignment: center; }
            }
            Rectangle {
                background: #ffffff; border-radius: 20px; border-width: 1px; border-color: #f6cbdc;
                VerticalBox {
                    padding: 20px; spacing: 8px;
                    Text { text: root.title-text; font-size: 30px; font-weight: 800; color: #4b2d42; wrap: word-wrap; }
                    Text { text: root.credit-text; font-size: 14px; color: #8c6d81; }
                    Text { text: root.timer-text; font-size: 42px; font-weight: 700; color: #a33f72; horizontal-alignment: center; }
                    Text { text: root.total-text; font-size: 13px; color: #766277; horizontal-alignment: center; }
                }
            }
            Rectangle {
                background: #ffffff; border-radius: 18px; border-width: 1px; border-color: #f1dbe7;
                VerticalBox {
                    padding: 15px; spacing: 8px;
                    Text { text: "点播队列"; font-size: 16px; font-weight: 700; color: #5a3c51; }
                    Text { text: root.queue-text; font-size: 14px; color: #4d3c4d; wrap: word-wrap; }
                }
            }
            Text { text: root.pending-text; font-size: 14px; color: #75516b; wrap: word-wrap; }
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
            Text { text: root.notice-text; font-size: 13px; color: #a23c62; wrap: word-wrap; }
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

fn refresh_ui(ui: &MainWindow, rt: &AppRuntime, now: i64) {
    let s = &rt.state;
    let t = derive_timers(s, now);
    ui.set_status_text(status_text(rt).into());
    if let Some(cur) = &s.current {
        ui.set_title_text(cur.title.clone().into());
        let mut meta = Vec::new();
        if let Some(n) = &cur.nick {
            if cur.source != "manual" {
                meta.push(format!("{n} 点"));
            }
        }
        if cur.kind == zhouzhou_core::ItemKind::Blindbox && cur.song_id.is_none() {
            meta.push(format!("盲盒 · {}", cur.value));
        }
        ui.set_credit_text(meta.join(" · ").into());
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
        .take(5)
        .enumerate()
        .map(|(i, q)| {
            format!(
                "{} {}  {}",
                if i == 0 { "▶" } else { " " },
                q.title,
                q.nick.clone().unwrap_or_default()
            )
        })
        .collect();
    ui.set_queue_text(
        if lines.is_empty() {
            "当前无歌曲排队".to_string()
        } else {
            lines.join("\n")
        }
        .into(),
    );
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
