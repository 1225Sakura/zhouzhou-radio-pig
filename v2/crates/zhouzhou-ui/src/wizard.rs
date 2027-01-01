//! 首次运行向导窗口（我们自己的文案/流程）：迁移旧 v1.0.4 数据或空白开始，再填直播间。
//! 完成回调里按顺序做迁移/打开运行时/写标记；全部成功后才关闭向导进入主窗口。
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use slint::ComponentHandle;
use zhouzhou_runtime::first_run::{
    complete_fresh, complete_migration, is_legacy_data_dir, legacy_anchor_preview,
    FirstRunDetection,
};
use zhouzhou_runtime::AppRuntime;

slint::slint! {
    #[edition = "1.19"]
    import { HorizontalBox, VerticalBox } from "std-widgets.slint";

    component ActionButton inherits Rectangle {
        in property <string> label;
        in property <bool> primary: false;
        in property <bool> active: true;
        callback clicked;
        height: 44px;
        horizontal-stretch: 1;
        opacity: root.active ? 1.0 : 0.4;
        border-radius: 12px;
        background: root.primary ? #c95589 : #ffe0ec;
        border-width: 1px;
        border-color: root.primary ? #b64377 : #f0b1ca;
        Text {
            text: root.label;
            color: root.primary ? #ffffff : #6b3451;
            font-size: 14px;
            font-weight: 600;
            horizontal-alignment: center;
            vertical-alignment: center;
        }
        ta := TouchArea {
            enabled <=> root.active;
            clicked => { root.clicked(); }
            mouse-cursor: pointer;
        }
    }

    component FieldInput inherits Rectangle {
        in-out property <string> text;
        in property <string> placeholder;
        height: 44px;
        background: #ffffff;
        border-radius: 10px;
        border-width: 1px;
        border-color: #e8bfd2;
        // Placeholder must be behind TextInput; otherwise the empty-field hint eats focus clicks.
        if (root.text == "") : Text {
            x: 14px;
            y: 0px;
            width: parent.width - 28px;
            height: parent.height;
            text: root.placeholder;
            color: #b699aa;
            font-size: 13px;
            vertical-alignment: center;
            wrap: word-wrap;
        }
        ti := TextInput {
            x: 12px;
            y: 0px;
            width: parent.width - 24px;
            height: parent.height;
            color: #4b2d42;
            font-size: 14px;
            vertical-alignment: center;
            text <=> root.text;
        }
        TouchArea {
            x: 0px; y: 0px;
            width: parent.width;
            height: parent.height;
            mouse-cursor: MouseCursor.text;
            clicked => { ti.focus(); }
        }
    }

    export component WizardWindow inherits Window {
        title: "舟粥电台 · 首次设置";
        width: 720px; height: 930px;
        background: #fff5fa;
        default-font-family: "Microsoft YaHei";

        in-out property <string> legacy-path;
        in property <bool> legacy-ready;
        in property <string> legacy-status;
        in-out property <string> room-input;
        in-out property <string> name-input;
        in property <string> error-text;
        callback recheck(string);
        callback choose-migrate(string, string, string);
        callback choose-fresh(string, string);

        VerticalBox {
            padding: 26px; spacing: 12px;
            Text { text: "欢迎使用舟粥电台"; font-size: 30px; font-weight: 800; color: #553349; }
            Text { text: "这是新的 Windows 原生版。先把旧数据和新直播间设置好，之后就可以开播了。"; font-size: 14px; color: #7b5f70; wrap: word-wrap; }

            Rectangle {
                background: #ffffff; border-radius: 18px; border-width: 1px; border-color: #f6cbdc;
                VerticalBox {
                    padding: 18px; spacing: 9px;
                    Text { text: "1 · 旧数据迁移"; font-size: 18px; font-weight: 700; color: #5a3c51; }
                    Text { text: root.legacy-status; font-size: 13px; color: #6f5a68; wrap: word-wrap; }
                    FieldInput {
                        text <=> root.legacy-path;
                        placeholder: "旧版 v1.0.4 的数据目录（包含 settings.json）";
                    }
                    ActionButton {
                        label: "重新检测这个目录";
                        clicked => { root.recheck(root.legacy-path); }
                    }
                    Text { text: "迁移会先完整备份，旧目录保持只读；新数据目录已有内容时会拒绝覆盖。"; font-size: 12px; color: #907485; wrap: word-wrap; }
                }
            }

            Rectangle {
                background: #ffffff; border-radius: 18px; border-width: 1px; border-color: #f1dbe7;
                VerticalBox {
                    padding: 18px; spacing: 9px;
                    Text { text: "2 · 直播间"; font-size: 18px; font-weight: 700; color: #5a3c51; }
                    Text { text: "粘贴手机抖音的直播分享链接，或直接填写 10–16 位房间号。留空也可以先进入，之后再补。"; font-size: 13px; color: #6f5a68; wrap: word-wrap; }
                    FieldInput {
                        text <=> root.room-input;
                        placeholder: "https://live.douyin.com/… 或房间号";
                    }
                    FieldInput {
                        text <=> root.name-input;
                        placeholder: "直播间名称（可留空，默认“我的直播间”）";
                    }
                }
            }

            Text { text: root.error-text; font-size: 13px; color: #a23c62; wrap: word-wrap; }

            HorizontalBox {
                spacing: 10px;
                ActionButton {
                    label: "迁移旧数据并进入";
                    primary: true;
                    active: root.legacy-ready;
                    clicked => { root.choose-migrate(root.legacy-path, root.room-input, root.name-input); }
                }
                ActionButton {
                    label: "从空白开始";
                    clicked => { root.choose-fresh(root.room-input, root.name-input); }
                }
            }
            Text { text: "迁移按钮只在检测到旧数据后可用。如果没有自动找到，请手动填写旧版 server\\data 的完整路径再点“重新检测”。"; font-size: 12px; color: #a08494; wrap: word-wrap; }
        }
    }
}

fn describe_legacy(path: &Path) -> (bool, String, String, String) {
    if is_legacy_data_dir(path) {
        let (room, name) = legacy_anchor_preview(path);
        (
            true,
            format!("已找到旧版数据：{}", path.display()),
            room,
            name,
        )
    } else {
        (
            false,
            format!(
                "这个目录里没有 settings.json：{}。请检查是否选到了旧版 server\\data。",
                path.display()
            ),
            String::new(),
            String::new(),
        )
    }
}

pub fn run_wizard(
    detection: FirstRunDetection,
    app_root: &Path,
    data_dir: &Path,
) -> Result<Option<AppRuntime>, Box<dyn std::error::Error>> {
    let ui = WizardWindow::new()?;
    if let Some(p) = &detection.legacy_path {
        let (ready, status, room, name) = describe_legacy(p);
        ui.set_legacy_path(p.display().to_string().into());
        ui.set_legacy_ready(ready);
        ui.set_legacy_status(status.into());
        ui.set_room_input(room.into());
        ui.set_name_input(name.into());
    } else {
        ui.set_legacy_ready(false);
        ui.set_legacy_status(
            "没有自动找到旧版 v1.0.4 数据。可以从空白开始，或在下面手动填写旧数据目录后点“重新检测”。"
                .into(),
        );
    }

    let ui_recheck = ui.as_weak();
    ui.on_recheck(move |path| {
        if let Some(ui) = ui_recheck.upgrade() {
            let p = PathBuf::from(path.as_str());
            let (ready, status, room, name) = describe_legacy(&p);
            ui.set_legacy_ready(ready);
            ui.set_legacy_status(status.into());
            if ready {
                if ui.get_room_input().is_empty() && !room.is_empty() {
                    ui.set_room_input(room.into());
                }
                if ui.get_name_input().is_empty() && !name.is_empty() {
                    ui.set_name_input(name.into());
                }
            }
            ui.set_error_text("".into());
        }
    });

    let completed: Rc<RefCell<Option<AppRuntime>>> = Rc::new(RefCell::new(None));
    let ui_migrate = ui.as_weak();
    let completed_migrate = Rc::clone(&completed);
    let app_root_migrate = app_root.to_path_buf();
    let data_dir_migrate = data_dir.to_path_buf();
    ui.on_choose_migrate(move |legacy, room, name| {
        let now = zhouzhou_store::now_ms() as i64;
        let source = PathBuf::from(legacy.as_str());
        match complete_migration(
            &source,
            &app_root_migrate,
            &data_dir_migrate,
            room.as_str(),
            name.as_str(),
            now,
        ) {
            Ok(rt) => {
                *completed_migrate.borrow_mut() = Some(rt);
                if let Some(ui) = ui_migrate.upgrade() {
                    let _ = ui.hide();
                }
            }
            Err(e) => {
                if let Some(ui) = ui_migrate.upgrade() {
                    ui.set_error_text(format!("迁移没有完成：{e}").into());
                }
            }
        }
    });

    let ui_fresh = ui.as_weak();
    let completed_fresh = Rc::clone(&completed);
    let app_root_fresh = app_root.to_path_buf();
    let data_dir_fresh = data_dir.to_path_buf();
    ui.on_choose_fresh(move |room, name| {
        let now = zhouzhou_store::now_ms() as i64;
        match complete_fresh(
            &app_root_fresh,
            &data_dir_fresh,
            room.as_str(),
            name.as_str(),
            now,
        ) {
            Ok(rt) => {
                *completed_fresh.borrow_mut() = Some(rt);
                if let Some(ui) = ui_fresh.upgrade() {
                    let _ = ui.hide();
                }
            }
            Err(e) => {
                if let Some(ui) = ui_fresh.upgrade() {
                    ui.set_error_text(format!("设置没有完成：{e}").into());
                }
            }
        }
    });

    ui.run()?;
    let result = completed.borrow_mut().take();
    Ok(result)
}
