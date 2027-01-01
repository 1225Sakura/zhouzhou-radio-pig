//! 舟粥电台 v2 的 Slint 首屏（我们自己的 UI 文案/字段，不取参考仓库页面）。
//! 首次向导在运行前决定迁移/空白；之后才打开控制台，热键等仍在后续接入。
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use serde_json::json;
use slint::{ComponentHandle, ModelRc, VecModel};
use zhouzhou_core::{derive_timers, hms, mmss, Status};
use zhouzhou_runtime::first_run;
use zhouzhou_runtime::AppRuntime;
use zhouzhou_store::default_data_dir;

mod autostart;
mod hotkeys;
mod wizard;

slint::slint! {
    #[edition = "1.19"]
    import "../../../assets/fonts/FusionPixel12pxProportionalZhHans.ttf";
    import { HorizontalBox, VerticalBox } from "std-widgets.slint";
    import { DesignTokens } from "design-tokens.slint";
    import { Label, DisplayLabel, CaptionLabel, SectionTitle, ActionButton, NavItem, InputField, StatusChip, PixelCard, QueueRowItem, PendingRowItem, SungRowItem } from "widgets.slint";

    export struct QueueRow {
        id: string,
        position: string,
        title: string,
        meta: string,
        current: bool,
        can-up: bool,
        can-down: bool,
    }
    export struct PendingRow {
        request-id: string,
        nick: string,
        title: string,
        meta: string,
        first: bool,
    }
    export struct SungRow {
        position: string,
        title: string,
        meta: string,
    }

    component PlaceholderPanel inherits Rectangle {
        in property <string> title;
        in property <string> note;
        background: DesignTokens.surface;
        border-width: 1px;
        border-color: DesignTokens.line;
        border-radius: DesignTokens.radius-lg;
        VerticalBox {
            alignment: center; padding: 36px; spacing: 12px;
            HorizontalBox {
                alignment: center;
                Image {
                    width: 48px; height: 48px;
                    source: @image-url("icons/sparkles.svg");
                    colorize: DesignTokens.pink;
                }
            }
            DisplayLabel { text: root.title; horizontal-alignment: center; font-size: 24px; }
            Label { text: root.note; color: DesignTokens.sub; font-size: 13px; horizontal-alignment: center; wrap: word-wrap; }
        }
    }

    export component MainWindow inherits Window {
        title: "舟粥电台 · 像素糖果台";
        preferred-width: 1380px;
        preferred-height: 900px;
        min-width: 1100px;
        min-height: 760px;
        background: DesignTokens.canvas;
        default-font-family: DesignTokens.font-body;

        in property <string> status-text: "待开播";
        in property <string> status-tone: "idle";
        in property <string> session-text;
        in property <string> current-title: "队列还是空的";
        in property <string> current-meta: "添加歌曲，或等待观众点歌。";
        in property <string> timer-text: "00:00";
        in property <string> total-text: "已唱 0 首 · 纯唱 00:00:00";
        in property <string> f1-label: "开始演唱";
        in property <string> f2-label: "休息";
        in property <string> f3-label: "盲盒";
        in property <string> f4-label: "撤销";
        in property <string> f5-label: "跳过";
        in property <string> stream-label: "开始直播";
        in property <string> stream-action: "startStream";
        in property <string> notice-text;
        in property <string> autostart-label: "登录自启：关";
        in property <int> queue-count;
        in property <int> pending-count;
        in property <int> sung-count;
        in property <int> library-count;
        in property <string> queue-count-text: "0 首";
        in property <string> pending-count-text: "0 条";
        in property <string> library-count-text: "0 首";
        in property <string> library-text: "曲库为空";
        in property <string> hotkeys-text;
        in property <string> version-text;
        in property <[QueueRow]> queue-rows: [];
        in property <[PendingRow]> pending-rows: [];
        in property <[SungRow]> sung-rows: [];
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
        callback queue-move(string, int);
        callback queue-remove(string);
        callback pending-approve(string);
        callback pending-reject(string);

        private property <string> page-title: root.page == 0 ? "总览" : root.page == 1 ? "点歌队列" : root.page == 2 ? "弹幕事件" : root.page == 3 ? "直播管理" : root.page == 4 ? "点歌统计" : root.page == 5 ? "叠层编辑" : root.page == 6 ? "直播设置" : root.page == 7 ? "点歌规则" : root.page == 8 ? "快捷键" : root.page == 9 ? "本地曲库" : "关于与更新";
        private property <string> page-note: root.page == 2 ? "弹幕来源、识别与事件追溯将在下一阶段接入。当前直播运行状态和点歌操作不受影响。" : root.page == 3 ? "场次创建、归档、导出与恢复将在下一阶段接入。" : root.page == 4 ? "点歌统计、观众排行和场次复盘将在下一阶段接入。" : root.page == 5 ? "叠层预览与编辑将在下一阶段接入。当前仍可继续控制播放和队列。" : root.page == 6 ? "直播间、自动开播和弹幕连接配置将在下一阶段接入。" : root.page == 7 ? "自动通过、粉丝团、队列上限和重复点歌规则将在下一阶段接入。" : root.page == 10 ? "版本、更新检查和第三方许可信息将在这里展示。D7A 更新检查已实现待重新接入。" : "";

        HorizontalBox {
            x: 0px; y: 0px;
            width: parent.width;
            height: parent.height;
            Rectangle {
                width: 220px;
                background: DesignTokens.rail;
                VerticalBox {
                    x: 0px; y: 0px; width: parent.width; height: parent.height;
                    alignment: start; padding: 14px; spacing: 5px;

                    HorizontalBox {
                        spacing: 10px; vertical-stretch: 0;
                        Image {
                            width: 38px; height: 38px;
                            source: @image-url("icons/app-icon-64.png");
                        }
                        VerticalBox {
                            alignment: start; spacing: 0px;
                            DisplayLabel { text: "舟粥电台"; font-size: 24px; }
                            CaptionLabel { text: "像素糖果台"; font-size: 11px; color: DesignTokens.pink; }
                        }
                    }
                    Rectangle { height: 8px; }
                    CaptionLabel { text: "主播台"; color: DesignTokens.muted; font-size: 11px; }
                    NavItem { label: "总览"; icon: @image-url("icons/sing.svg"); selected: root.page == 0; clicked => { root.page = 0; } }
                    NavItem { label: "点歌队列"; icon: @image-url("icons/list.svg"); count: root.queue-count-text; selected: root.page == 1; clicked => { root.page = 1; } }
                    NavItem { label: "弹幕事件"; icon: @image-url("icons/sparkles.svg"); selected: root.page == 2; clicked => { root.page = 2; } }
                    NavItem { label: "直播管理"; icon: @image-url("icons/clock.svg"); selected: root.page == 3; clicked => { root.page = 3; } }
                    NavItem { label: "点歌统计"; icon: @image-url("icons/star.svg"); selected: root.page == 4; clicked => { root.page = 4; } }

                    CaptionLabel { text: "配置"; color: DesignTokens.muted; font-size: 11px; }
                    NavItem { label: "叠层编辑"; icon: @image-url("icons/frame.svg"); selected: root.page == 5; clicked => { root.page = 5; } }
                    NavItem { label: "直播设置"; icon: @image-url("icons/link.svg"); selected: root.page == 6; clicked => { root.page = 6; } }
                    NavItem { label: "点歌规则"; icon: @image-url("icons/check.svg"); selected: root.page == 7; clicked => { root.page = 7; } }
                    NavItem { label: "快捷键"; icon: @image-url("icons/edit.svg"); selected: root.page == 8; clicked => { root.page = 8; } }
                    NavItem { label: "本地曲库"; icon: @image-url("icons/note.svg"); count: root.library-count-text; selected: root.page == 9; clicked => { root.page = 9; } }
                    NavItem { label: "关于与更新"; icon: @image-url("icons/heart.svg"); selected: root.page == 10; clicked => { root.page = 10; } }

                    Rectangle { vertical-stretch: 1; min-height: 6px; }
                    ActionButton { label: root.autostart-label; icon: @image-url("icons/heart.svg"); quiet: true; fill: true; clicked => { root.toggle-autostart(); } }
                    Label { text: root.version-text; color: DesignTokens.muted; font-size: 11px; }
                }
            }

            VerticalBox {
                width: root.width - 220px;
                horizontal-stretch: 1;
                vertical-stretch: 1;
                alignment: start;
                padding: 20px;
                spacing: 14px;

                HorizontalBox {
                    vertical-stretch: 0;
                    spacing: 12px;
                    DisplayLabel { text: root.page-title; font-size: 24px; }
                    Label { text: root.session-text; color: DesignTokens.muted; font-size: 11px; font-family: DesignTokens.font-mono; }
                    Rectangle { horizontal-stretch: 1; }
                    StatusChip { label: root.status-text; tone: root.status-tone; }
                }

                if (root.page == 0 || root.page == 1) : HorizontalBox {
                    horizontal-stretch: 1;
                    vertical-stretch: 1;
                    spacing: 14px;
                    alignment: start;

                    VerticalBox {
                        horizontal-stretch: 1;
                        vertical-stretch: 0;
                        spacing: 14px;
                        alignment: start;

                        if (root.page == 0) : PixelCard {
                            vertical-stretch: 0;
                            VerticalBox {
                                alignment: start; padding: 16px; spacing: 9px;
                                HorizontalBox {
                                    spacing: 8px;
                                    Label { text: "当前播放"; color: DesignTokens.sub; font-size: 12px; }
                                    Rectangle { horizontal-stretch: 1; }
                                    Label { text: root.timer-text; color: DesignTokens.accent; font-family: DesignTokens.font-display; font-size: 30px; vertical-alignment: center; }
                                }
                                Label { text: root.current-title; color: DesignTokens.ink; font-size: 26px; font-weight: 800; vertical-alignment: center; overflow: elide; }
                                Label { text: root.current-meta; color: DesignTokens.sub; font-size: 12px; wrap: word-wrap; }
                                Rectangle { height: 1px; background: DesignTokens.line; }
                                HorizontalBox {
                                    spacing: 8px;
                                    ActionButton { label: root.f1-label; key-label: "F1"; icon: @image-url("icons/play.svg"); primary: true; clicked => { root.act("F1"); } }
                                    ActionButton { label: root.f2-label; key-label: "F2"; icon: @image-url("icons/coffee.svg"); clicked => { root.act("F2"); } }
                                    ActionButton { label: root.f5-label; key-label: "F5"; icon: @image-url("icons/skip.svg"); clicked => { root.act("F5"); } }
                                    ActionButton { label: root.f3-label; key-label: "F3"; icon: @image-url("icons/dice.svg"); clicked => { root.act("F3"); } }
                                    ActionButton { label: root.f4-label; key-label: "F4"; icon: @image-url("icons/undo.svg"); quiet: true; clicked => { root.act("F4"); } }
                                    Rectangle { horizontal-stretch: 1; }
                                    if (root.stream-action == "startStream") : ActionButton { label: root.stream-label; icon: @image-url("icons/play.svg"); quiet: true; clicked => { root.act("startStream"); } }
                                    if (root.stream-action == "endStream") : ActionButton { label: root.stream-label; icon: @image-url("icons/cross.svg"); quiet: true; clicked => { root.act("endStream"); } }
                                }
                            }
                        }

                        PixelCard {
                            vertical-stretch: 0;
                            VerticalBox {
                                alignment: start; padding: 14px; spacing: 9px;
                                HorizontalBox {
                                    spacing: 8px;
                                    SectionTitle { text: "点歌队列"; }
                                    Label { text: root.queue-count-text; color: DesignTokens.muted; font-size: 11px; font-family: DesignTokens.font-mono; }
                                    Rectangle { horizontal-stretch: 1; }
                                    CaptionLabel { text: "F1 开始 / 完成"; }
                                }
                                HorizontalBox {
                                    spacing: 8px;
                                    InputField { text <=> root.song-input; placeholder: "输入歌名，或从曲库搜索"; }
                                    ActionButton { label: "加入队列"; icon: @image-url("icons/plus.svg"); primary: true; width: 106px; clicked => { root.add-song(root.song-input); } }
                                    InputField { text <=> root.tag-input; placeholder: "盲盒标签，如 流行"; width: 166px; }
                                    ActionButton { label: "盲盒"; icon: @image-url("icons/dice.svg"); width: 84px; clicked => { root.add-blindbox(root.tag-input); } }
                                }
                                if (root.queue-count == 0) : Rectangle {
                                    height: 98px;
                                    border-radius: DesignTokens.radius-md;
                                    background: DesignTokens.surface-alt;
                                    VerticalBox {
                                        alignment: center; spacing: 7px;
                                        HorizontalBox { alignment: center; Image { width: 28px; height: 28px; source: @image-url("icons/dice.svg"); colorize: DesignTokens.pink; } }
                                        Label { text: "队列还是空的"; color: DesignTokens.sub; font-size: 12px; horizontal-alignment: center; }
                                        CaptionLabel { text: "在上面的输入框里输入歌名，或把盲盒标签交给我们。"; horizontal-alignment: center; }
                                    }
                                }
                                if (root.queue-count > 0) : VerticalBox {
                                    alignment: start; spacing: 2px;
                                    for row in root.queue-rows : QueueRowItem {
                                        position: row.position;
                                        title: row.title;
                                        meta: row.meta;
                                        current: row.current;
                                        can-up: row.can-up;
                                        can-down: row.can-down;
                                        move-up => { root.queue-move(row.id, -1); }
                                        move-down => { root.queue-move(row.id, 1); }
                                        remove => { root.queue-remove(row.id); }
                                    }
                                    if (root.queue-count > 4) : CaptionLabel { text: "……还有更多歌曲在队列中"; color: DesignTokens.muted; font-size: 11px; }
                                }
                            }
                        }

                        if (root.page == 0) : PixelCard {
                            vertical-stretch: 0;
                            VerticalBox {
                                alignment: start; padding: 14px; spacing: 6px;
                                HorizontalBox {
                                    spacing: 8px;
                                    SectionTitle { text: "最近已唱"; }
                                    Rectangle { horizontal-stretch: 1; }
                                    Label { text: root.total-text; color: DesignTokens.muted; font-size: 11px; font-family: DesignTokens.font-mono; }
                                }
                                if (root.sung-count == 0) : Rectangle {
                                    height: 48px;
                                    VerticalBox { alignment: center; Label { text: "本场还没有唱完的歌。"; color: DesignTokens.muted; font-size: 12px; horizontal-alignment: center; } }
                                }
                                if (root.sung-count > 0) : VerticalBox {
                                    alignment: start; spacing: 0px;
                                    for row in root.sung-rows : SungRowItem { position: row.position; title: row.title; meta: row.meta; }
                                }
                            }
                        }
                    }

                    VerticalBox {
                        width: 320px;
                        vertical-stretch: 0;
                        spacing: 14px;
                        alignment: start;

                        PixelCard {
                            vertical-stretch: 0;
                            VerticalBox {
                                alignment: start; padding: 14px; spacing: 8px;
                                HorizontalBox {
                                    spacing: 8px;
                                    SectionTitle { text: "待审核"; }
                                    Label { text: root.pending-count-text; color: DesignTokens.pink; font-size: 11px; font-family: DesignTokens.font-mono; }
                                    Rectangle { horizontal-stretch: 1; }
                                    CaptionLabel { text: "F6 / F7"; }
                                }
                                if (root.pending-count == 0) : Rectangle {
                                    height: 94px;
                                    border-radius: DesignTokens.radius-md;
                                    background: DesignTokens.surface-alt;
                                    VerticalBox {
                                        alignment: center; spacing: 7px;
                                        HorizontalBox { alignment: center; Image { width: 26px; height: 26px; source: @image-url("icons/heart.svg"); colorize: DesignTokens.pink; } }
                                        Label { text: "暂时没有新的点歌"; color: DesignTokens.sub; font-size: 12px; horizontal-alignment: center; }
                                        CaptionLabel { text: "有人点歌时会在这里出现。"; horizontal-alignment: center; }
                                    }
                                }
                                if (root.pending-count > 0) : VerticalBox {
                                    alignment: start; spacing: 6px;
                                    for p in root.pending-rows : PendingRowItem {
                                        nick: p.nick;
                                        title: p.title;
                                        meta: p.meta;
                                        first: p.first;
                                        approve => { root.pending-approve(p.request-id); }
                                        reject => { root.pending-reject(p.request-id); }
                                    }
                                }
                            }
                        }

                        PixelCard {
                            vertical-stretch: 0;
                            VerticalBox {
                                alignment: start; padding: 14px; spacing: 10px;
                                SectionTitle { text: "直播链路"; }
                                HorizontalBox {
                                    spacing: 8px;
                                    Image { width: 16px; height: 16px; source: @image-url("icons/sing.svg"); colorize: DesignTokens.accent; }
                                    Label { text: "直播状态"; font-size: 12px; horizontal-stretch: 1; }
                                    Label { text: root.status-text; color: DesignTokens.accent; font-size: 12px; font-weight: 700; }
                                }
                                HorizontalBox {
                                    spacing: 8px;
                                    Image { width: 16px; height: 16px; source: @image-url("icons/note.svg"); colorize: DesignTokens.muted; }
                                    Label { text: "弹幕连接"; color: DesignTokens.sub; font-size: 12px; horizontal-stretch: 1; }
                                    Label { text: "待接入"; color: DesignTokens.muted; font-size: 11px; }
                                }
                                HorizontalBox {
                                    spacing: 8px;
                                    Image { width: 16px; height: 16px; source: @image-url("icons/frame.svg"); colorize: DesignTokens.muted; }
                                    Label { text: "OBS 叠层"; color: DesignTokens.sub; font-size: 12px; horizontal-stretch: 1; }
                                    Label { text: "待接入"; color: DesignTokens.muted; font-size: 11px; }
                                }
                                Rectangle { height: 1px; background: DesignTokens.line; }
                                HorizontalBox {
                                    spacing: 8px;
                                    Image { width: 16px; height: 16px; source: @image-url("icons/sparkles.svg"); colorize: DesignTokens.pink; }
                                    CaptionLabel { text: "当前先完成控制台；OBS / DyHub 会在下一阶段接入。"; wrap: word-wrap; horizontal-stretch: 1; }
                                }
                            }
                        }
                    }
                }

                if (root.page == 8) : PixelCard {
                    vertical-stretch: 0;
                    VerticalBox {
                        alignment: start; padding: 18px; spacing: 10px;
                        SectionTitle { text: "当前已生效的快捷键"; }
                        CaptionLabel { text: "按键来自 settings 里的 defaultHotkeys / hotkeys；应用内改键将在设置层接入。"; wrap: word-wrap; }
                        Rectangle { height: 1px; background: DesignTokens.line; }
                        Label { text: root.hotkeys-text; color: DesignTokens.ink; font-size: 13px; wrap: word-wrap; }
                    }
                }

                if (root.page == 9) : PixelCard {
                    vertical-stretch: 0;
                    VerticalBox {
                        alignment: start; padding: 18px; spacing: 10px;
                        HorizontalBox {
                            spacing: 8px;
                            SectionTitle { text: "本地曲库"; }
                            Label { text: root.library-count-text; color: DesignTokens.muted; font-size: 11px; font-family: DesignTokens.font-mono; horizontal-stretch: 0; }
                            Rectangle { horizontal-stretch: 1; }
                        }
                        HorizontalBox {
                            spacing: 8px;
                            InputField { text <=> root.library-title-input; placeholder: "歌名"; }
                            InputField { text <=> root.library-tags-input; placeholder: "标签（逗号分隔）"; }
                            ActionButton { label: "加入曲库"; icon: @image-url("icons/plus.svg"); primary: true; width: 104px; clicked => { root.add-library(root.library-title-input, root.library-tags-input); } }
                        }
                        CaptionLabel { text: "标签用逗号、中文逗号或顿号分隔；盲盒会按标签模糊匹配。"; wrap: word-wrap; }
                        Rectangle { height: 1px; background: DesignTokens.line; }
                        Label { text: root.library-text; color: DesignTokens.ink; font-size: 13px; wrap: word-wrap; }
                    }
                }

                if ((root.page >= 2 && root.page <= 7) || root.page == 10) : PlaceholderPanel {
                    horizontal-stretch: 1;
                    vertical-stretch: 0;
                    height: 300px;
                    title: root.page-title;
                    note: root.page-note;
                }

                if (root.notice-text != "") : Rectangle {
                    vertical-stretch: 0;
                    height: 30px;
                    border-radius: DesignTokens.radius-md;
                    background: DesignTokens.accent-soft;
                    HorizontalBox {
                        padding-left: 12px; padding-right: 12px; spacing: 8px; alignment: start;
                        Image { width: 16px; height: 16px; source: @image-url("icons/sparkles.svg"); colorize: DesignTokens.accent; }
                        Label { text: root.notice-text; color: DesignTokens.accent; font-size: 12px; vertical-alignment: center; horizontal-stretch: 1; overflow: elide; }
                    }
                }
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

fn status_tone(rt: &AppRuntime) -> &'static str {
    let s = &rt.state;
    if s.started_at.is_none() || s.ended_at.is_some() {
        "idle"
    } else if s.status == Status::Break {
        "break"
    } else if s.status == Status::Singing {
        "live"
    } else if s.current.is_some() {
        "accent"
    } else {
        "idle"
    }
}

fn hotkeys_text(settings: &serde_json::Value) -> String {
    let defaults = settings.get("defaultHotkeys").and_then(|v| v.as_object());
    let custom = settings.get("hotkeys").and_then(|v| v.as_object());
    const NAMES: [(&str, &str); 8] = [
        ("startNext", "开始 / 下一首"),
        ("break", "休息 / 继续"),
        ("draw", "盲盒抽"),
        ("undo", "撤销"),
        ("resingOrSkip", "重唱 / 跳过"),
        ("approve", "通过"),
        ("reject", "拒绝"),
        ("toggleHidden", "隐藏叠层"),
    ];
    NAMES
        .iter()
        .map(|(key, label)| {
            let value = custom
                .and_then(|o| o.get(*key))
                .or_else(|| defaults.and_then(|o| o.get(*key)))
                .and_then(|v| v.as_str())
                .unwrap_or("未设置");
            format!("{label}    {value}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn refresh_ui(ui: &MainWindow, rt: &AppRuntime, now: i64) {
    let s = &rt.state;
    let t = derive_timers(s, now);

    ui.set_status_text(status_text(rt).into());
    ui.set_status_tone(status_tone(rt).into());
    ui.set_session_text(
        s.session_id
            .as_deref()
            .map(|id| format!("场次 {id}"))
            .unwrap_or_default()
            .into(),
    );
    ui.set_timer_text(mmss(t.song_ms).into());
    ui.set_total_text(
        format!(
            "已唱 {} 首 · 纯唱 {} · 本场 {}",
            s.sung.len(),
            hms(t.total_ms),
            hms(t.wall_ms)
        )
        .into(),
    );

    if let Some(cur) = &s.current {
        if cur.kind == zhouzhou_core::ItemKind::Blindbox && cur.song_id.is_none() {
            ui.set_current_title(queue_item_label(cur).into());
            ui.set_current_meta(format!("盲盒标签：{} · 按 F3 抽取", cur.value).into());
        } else {
            ui.set_current_title(queue_item_label(cur).into());
            let who = match &cur.nick {
                Some(nick) if cur.source != "manual" => format!("{nick} 点歌"),
                _ => "手动添加".to_string(),
            };
            ui.set_current_meta(
                if cur.kind == zhouzhou_core::ItemKind::Blindbox {
                    format!("盲盒抽中 · {who}")
                } else {
                    who
                }
                .into(),
            );
        }
    } else {
        ui.set_current_title("队列还是空的".into());
        ui.set_current_meta("在下方输入歌名，或在右侧处理待审核点歌。".into());
    }

    ui.set_f1_label(
        (if s.status == Status::Singing {
            "完成本首"
        } else if s.status == Status::Break {
            "休息中"
        } else {
            "开始演唱"
        })
        .into(),
    );
    ui.set_f2_label(
        (if s.status == Status::Break {
            "继续"
        } else {
            "休息"
        })
        .into(),
    );
    ui.set_f3_label("盲盒".into());
    ui.set_f4_label("撤销".into());
    ui.set_f5_label(
        (if s.status == Status::Singing {
            "重唱"
        } else {
            "跳过"
        })
        .into(),
    );
    let (stream_label, stream_action) =
        if s.started_at.unwrap_or(0) == 0 || s.ended_at.unwrap_or(0) != 0 {
            ("开始直播", "startStream")
        } else {
            ("结束直播", "endStream")
        };
    ui.set_stream_label(stream_label.into());
    ui.set_stream_action(stream_action.into());

    ui.set_queue_count(s.queue.len() as i32);
    ui.set_pending_count(s.pending.len() as i32);
    ui.set_sung_count(s.sung.len() as i32);
    ui.set_queue_count_text(format!("{} 首", s.queue.len()).into());
    ui.set_pending_count_text(format!("{} 条", s.pending.len()).into());

    let queue_rows: Vec<QueueRow> = s
        .queue
        .iter()
        .enumerate()
        .take(4)
        .map(|(index, item)| {
            let mut meta = Vec::new();
            if let Some(nick) = &item.nick {
                if item.source != "manual" {
                    meta.push(format!("{nick} 点歌"));
                } else {
                    meta.push("手动添加".to_string());
                }
            } else {
                meta.push("手动添加".to_string());
            }
            if item.kind == zhouzhou_core::ItemKind::Blindbox {
                if item.song_id.is_none() {
                    meta.push(format!("盲盒标签：{}", item.value));
                } else {
                    meta.push("盲盒已抽".to_string());
                }
            }
            QueueRow {
                id: item.item_id.clone().into(),
                position: format!("{:02}", index + 1).into(),
                title: queue_item_label(item).into(),
                meta: meta.join(" · ").into(),
                current: s
                    .current
                    .as_ref()
                    .map(|cur| cur.item_id == item.item_id)
                    .unwrap_or(false),
                can_up: index > 0,
                can_down: index + 1 < s.queue.len(),
            }
        })
        .collect();
    ui.set_queue_rows(ModelRc::new(VecModel::from(queue_rows)));

    let pending_rows: Vec<PendingRow> = s
        .pending
        .iter()
        .enumerate()
        .take(3)
        .map(|(index, request)| {
            let title = if request.kind == zhouzhou_core::ItemKind::Blindbox {
                format!("盲盒 · {}", request.value)
            } else {
                request.value.clone()
            };
            let kind = if request.kind == zhouzhou_core::ItemKind::Blindbox {
                "盲盒点歌"
            } else {
                "点歌"
            };
            let mut meta = vec![kind.to_string()];
            if request.dup == Some(true) {
                meta.push("重复点歌".to_string());
            }
            if !request.source.is_empty() {
                meta.push(format!("来源：{}", request.source));
            }
            PendingRow {
                request_id: request.request_id.clone().into(),
                nick: request
                    .nick
                    .clone()
                    .unwrap_or_else(|| "匿名观众".to_string())
                    .into(),
                title: title.into(),
                meta: meta.join(" · ").into(),
                first: index == 0,
            }
        })
        .collect();
    ui.set_pending_rows(ModelRc::new(VecModel::from(pending_rows)));

    let sung_rows: Vec<SungRow> = s
        .sung
        .iter()
        .rev()
        .take(3)
        .enumerate()
        .map(|(index, sung)| SungRow {
            position: format!("{:02}", index + 1).into(),
            title: sung.title.clone().into(),
            meta: format!(
                "{} · {}",
                sung.nick.clone().unwrap_or_else(|| "手动".to_string()),
                hms(sung.ms)
            )
            .into(),
        })
        .collect();
    ui.set_sung_rows(ModelRc::new(VecModel::from(sung_rows)));

    let songs = rt
        .library
        .get("songs")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    let total_library = songs.len();
    ui.set_library_count(total_library as i32);
    ui.set_library_count_text(format!("{total_library} 首").into());
    if total_library == 0 {
        ui.set_library_text("曲库为空。添加一两首歌，或者把常唱的标签先写下来。".into());
    } else {
        let mut preview = String::new();
        for (index, song) in songs.iter().take(8).enumerate() {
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
            preview.push_str(&format!("{}. {title}", index + 1));
            if !tags.is_empty() {
                preview.push_str(&format!("  ·  {tags}"));
            }
            preview.push('\n');
        }
        if total_library > 8 {
            preview.push_str(&format!("……还有 {} 首\n", total_library - 8));
        }
        ui.set_library_text(preview.into());
    }

    ui.set_hotkeys_text(hotkeys_text(&rt.settings).into());
    ui.set_version_text(format!("v{} · 未签名", env!("CARGO_PKG_VERSION")).into());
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
        "登录自启：开"
    } else {
        "登录自启：关"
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

    let ui_queue_move = ui.as_weak();
    let rt_queue_move = Rc::clone(&runtime);
    ui.on_queue_move(move |id, direction| {
        let now = zhouzhou_store::now_ms() as i64;
        let result = {
            let mut rt = rt_queue_move.borrow_mut();
            let Some(index) = rt
                .state
                .queue
                .iter()
                .position(|item| item.item_id == id.as_str())
            else {
                return;
            };
            let target = index as i64 + direction as i64;
            if target < 0 || target as usize >= rt.state.queue.len() {
                return;
            }
            let outcome = rt.action(
                "moveItem",
                json!({"itemId": id.as_str(), "toIndex": target}),
                now,
            );
            (outcome.ok, outcome.error)
        };
        if let Some(ui) = ui_queue_move.upgrade() {
            match result {
                (false, Some(error)) => ui.set_notice_text(chinese_error(&error).into()),
                _ => ui.set_notice_text("".into()),
            }
            refresh_ui(&ui, &rt_queue_move.borrow(), now);
        }
    });

    let ui_queue_remove = ui.as_weak();
    let rt_queue_remove = Rc::clone(&runtime);
    ui.on_queue_remove(move |id| {
        let now = zhouzhou_store::now_ms() as i64;
        let (ok, error) = {
            let mut rt = rt_queue_remove.borrow_mut();
            let outcome = rt.action("removeItem", json!({"itemId": id.as_str()}), now);
            (outcome.ok, outcome.error)
        };
        if let Some(ui) = ui_queue_remove.upgrade() {
            match error {
                Some(error) if !ok => ui.set_notice_text(chinese_error(&error).into()),
                _ => ui.set_notice_text("".into()),
            }
            refresh_ui(&ui, &rt_queue_remove.borrow(), now);
        }
    });

    let ui_pending_approve = ui.as_weak();
    let rt_pending_approve = Rc::clone(&runtime);
    ui.on_pending_approve(move |request_id| {
        let now = zhouzhou_store::now_ms() as i64;
        let (ok, error) = {
            let mut rt = rt_pending_approve.borrow_mut();
            let outcome = rt.action("approve", json!({"requestId": request_id.as_str()}), now);
            (outcome.ok, outcome.error)
        };
        if let Some(ui) = ui_pending_approve.upgrade() {
            match error {
                Some(error) if !ok => ui.set_notice_text(chinese_error(&error).into()),
                _ => ui.set_notice_text("".into()),
            }
            refresh_ui(&ui, &rt_pending_approve.borrow(), now);
        }
    });

    let ui_pending_reject = ui.as_weak();
    let rt_pending_reject = Rc::clone(&runtime);
    ui.on_pending_reject(move |request_id| {
        let now = zhouzhou_store::now_ms() as i64;
        let (ok, error) = {
            let mut rt = rt_pending_reject.borrow_mut();
            let outcome = rt.action("reject", json!({"requestId": request_id.as_str()}), now);
            (outcome.ok, outcome.error)
        };
        if let Some(ui) = ui_pending_reject.upgrade() {
            match error {
                Some(error) if !ok => ui.set_notice_text(chinese_error(&error).into()),
                _ => ui.set_notice_text("".into()),
            }
            refresh_ui(&ui, &rt_pending_reject.borrow(), now);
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
