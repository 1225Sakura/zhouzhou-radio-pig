slint::slint! {
    #[edition = "1.19"]
    import "../../../assets/fonts/Inter.ttf";
    import { AboutSlint, ScrollView } from "std-widgets.slint";

    import { QueuePanel, QueueRow, SungRow, LibraryRow } from "queue.slint";
    export { QueueRow, SungRow, LibraryRow }

    export struct PendingRow {
        request-id: string,
        is-song: bool,
        kind: string,
        title: string,
        nick: string,
        badge: string,
        meta: string,
        flags: string,
        first: bool,
    }

    export struct DanmakuEventRow {
        label: string,
        text: string,
        decision: string,
        time: string,
        song-request: bool,
        raw: string,
        recognition: string,
        rule-hit: string,
        final-action: string,
        meta: string,
        final-status-key: string,
        is-request: bool,
        is-blocked: bool,
        is-auto-approved: bool,
        is-needs-review: bool,
        is-queued: bool,
        is-rejected: bool,
        is-connection: bool,
        search-text: string,
    }

    export struct WorkflowRow {
        item-id: string,
        has-title: bool,
        title: string,
        nick: string,
        source: string,
        status: string,
        status-key: string,
        reason: string,
        requested: string,
        updated: string,
        current: bool,
    }

    export struct StatRow {
        index: string,
        title: string,
        value: string,
        meta: string,
        accent: bool, ratio: float,
    }

    export struct FanStatRow {
        index: string,
        nick: string,
        value: string,
        meta: string,
        accent: bool,
    }

    export struct SessionRow {
        id: string,
        created: string,
        status: string,
        summary: string,
        detail: string,
        current: bool,
        ended: bool,
        can-restore: bool,
        can-delete: bool,
    }

    import { DesignTokens } from "design-tokens.slint";
    import { SongNames, SongTitle, TitleCount } from "widgets.slint";
    export { SongNames }
    import { ActionButton, NavButton, SideNavButton, PillTab, MetricCard, TextField, ToggleField, SectionTitle, Label, Hint, Card, SaveRow, Field } from "widgets.slint";
    import { OverlayEditor, DockPreview, LyricsSettingsCard } from "editor.slint";
    export { OverlayDraft, SceneRect, Sticker } from "draft.slint";

    export component ConsoleWindow inherits Window {
        in property <string> window-title: "舟粥电台 · 原生控制台";
        title: root.window-title;
        preferred-width: 1380px;
        preferred-height: 880px;
        min-width: 980px;
        min-height: 610px;
        background: DesignTokens.canvas;

        in-out property <int> tab: 0;

        callback anchor-clock(int, int, int, int);
        in-out property <string> status-key: "standby";
        in-out property <string> status-label: "待开播";
        in-out property <string> status-detail: "尚未开始直播";
        in-out property <string> session-id: "";
        in-out property <bool> has-started: false;
        in-out property <bool> is-live: false;
        in-out property <bool> is-ended: false;
        in-out property <bool> is-singing: false;
        in-out property <bool> is-break: false;
        in-out property <bool> overlay-hidden: false;
        in-out property <bool> locked: false;
        in-out property <string> queue-signature: "";
        in-out property <string> suspended-signature: "";
        in-out property <string> pending-signature: "";
        in-out property <string> workflow-signature: "";
        in-out property <string> sung-signature: "";
        in-out property <string> library-signature: "";
        in-out property <string> library-tags-signature: "";
        in-out property <string> danmaku-signature: "";
        in-out property <string> stats-signature: "";
        in-out property <string> sessions-signature: "";
        in-out property <int> pending-count: 0;
        in-out property <int> queue-count: 0;
        in-out property <int> sung-count: 0;
        in-out property <int> workflow-pending-count: 0;
        in-out property <int> workflow-accepted-count: 0;
        in-out property <int> workflow-playing-count: 0;
        in-out property <int> workflow-completed-count: 0;
        in-out property <int> workflow-failed-count: 0;
        in-out property <int> workflow-skipped-count: 0;
        in-out property <int> library-count: 0;
        in-out property <string> wall-text: "00:00";
        in-out property <string> song-text: "00:00";
        in-out property <string> total-text: "00:00";
        in-out property <string> break-text: "00:00";
        in-out property <string> start-button-label: "开始直播";
        in-out property <string> f1-label: "开始演唱";
        in-out property <string> f2-label: "进入休息";
        in-out property <string> f5-label: "跳过当前歌曲";
        in-out property <string> overlay-button-label: "隐藏叠层";
        in-out property <string> danmaku-status-label: "未配置房间";
        in-out property <string> danmaku-status-detail: "请在直播设置填写抖音/DyHub 房间号";
        in-out property <string> danmaku-room-id: "";
        in-out property <int> danmaku-accepted: 0;
        in-out property <int> danmaku-pending: 0;
        in-out property <string> danmaku-last-message: "";
        in-out property <string> danmaku-recent: "";
        in-out property <int> danmaku-event-count: 0;
        in property <[DanmakuEventRow]> all-danmaku-event;
        pure callback filter-danmaku-event([DanmakuEventRow], string, string, bool) -> [DanmakuEventRow];
        out property <[DanmakuEventRow]> danmaku-event-model: root.filter-danmaku-event(root.all-danmaku-event, root.danmaku-filter, root.danmaku-search, root.requests-only);

        in-out property <int> stats-total-requests: 0;
        in-out property <string> stats-week-label: "本周";
        in-out property <string> stats-weekly-requests: "0";
        in-out property <string> stats-weekly-sung: "0";
        in-out property <string> stats-total-requests-text: "0";
        in-out property <string> stats-total-sung: "0";
        in-out property <string> stats-session-count: "0";
        in-out property <string> stats-week-range: "";
        in-out property <string> stats-review-total: "0";
        in-out property <string> stats-review-completion: "—";
        in-out property <string> stats-review-rejected: "0";
        in-out property <string> stats-review-failed: "0";
        in-out property <string> stats-review-skipped: "0";
        in-out property <string> stats-cumulative-total: "0";
        in-out property <string> stats-cumulative-completed: "0";
        in-out property <string> stats-cumulative-open: "0";
        in-out property <string> stats-cumulative-rejected: "0";
        in-out property <string> stats-cumulative-failed: "0";
        in-out property <string> stats-cumulative-skipped: "0";
        in-out property <string> stats-cumulative-completion: "—";
        in-out property <string> stats-error: "";
        in-out property <bool> stats-has-data: true;
        in-out property <[StatRow]> stats-weekly-hottest-model;
        in-out property <[StatRow]> stats-songs-model;
        in-out property <[FanStatRow]> stats-fans-model;

        in-out property <int> session-count: 0;
        in-out property <[SessionRow]> session-model;
        in-out property <string> confirm-session-action: "";
        in-out property <string> confirm-session-id: "";
        in-out property <string> confirm-session-summary: "";

        in-out property <bool> has-current: false;
        in-out property <string> current-id: "";
        in-out property <string> current-song-id: "";
        in-out property <string> current-kind: "";
        in-out property <string> current-title: "队列还是空的";
        in-out property <string> current-meta: "添加歌曲或等待观众点歌";
        in-out property <string> current-credit: "";
        in property <string> current-artist;
        in-out property <string> current-cue: "";
        in-out property <bool> current-blindbox: false;
        in-out property <bool> current-drawn: false;

        in-out property <string> rename-queue-id: "";
        in-out property <string> rename-queue-title: "";

        function confirm-rename() {
            if SongNames.valid(root.rename-queue-title) && root.rename-queue-requested(root.rename-queue-id, root.rename-queue-title) {
                root.rename-queue-id = "";
            }
        }

        in-out property <bool> has-restore: false;
        in-out property <string> restore-summary: "";

        in-out property <string> notice: "";
        in-out property <bool> notice-error: false;
        in-out property <string> hotkey-warning: "";

        in-out property <[QueueRow]> queue-model;
        in-out property <[QueueRow]> suspended-model;
        in-out property <[PendingRow]> pending-model;
        in property <[WorkflowRow]> all-workflow;
        pure callback filter-workflow([WorkflowRow], string) -> [WorkflowRow];
        out property <[WorkflowRow]> workflow-model: root.filter-workflow(root.all-workflow, root.workflow-filter);
        in-out property <string> workflow-filter: "all";
        in-out property <[SungRow]> sung-model;
        in property <[LibraryRow]> all-library;
        pure callback filter-library([LibraryRow], string, string) -> [LibraryRow];
        out property <[LibraryRow]> library-model: root.filter-library(root.all-library, root.library-query, root.library-tag);

        in-out property <string> song-entry: "";
        in property <[string]> blindbox-tags;
        in-out property <int> queue-section;
        private property <int> records-origin;
        pure callback trimmed(string) -> string;
        pure callback preview-danmaku(string) -> string;
        in-out property <string> library-song-id: "";
        in-out property <string> library-title: "";
        in property <string> original-library-title;
        in-out property <string> library-tags: "";
        in-out property <string> library-artist: "";
        in-out property <string> library-lyricist: "";
        in-out property <string> library-composer: "";
        in-out property <string> library-cue: "";
        in-out property <string> bulk-import-text: "";

        in-out property <bool> setting-auto-approve-enabled: true;
        in-out property <string> setting-auto-approve-level: "5";
        in-out property <bool> setting-fan-club-only: false;
        in-out property <string> setting-queue-max: "0";
        in-out property <string> setting-per-user-max: "0";
        in-out property <string> setting-duplicate-policy: "allow";
        in-out property <string> setting-undo-levels: "1";
        in-out property <string> setting-room-id: "";
        in-out property <bool> setting-auto-start: true;
        in-out property <string> setting-hotkey-start-next: "F1";
        in-out property <string> setting-hotkey-break: "F2";
        in-out property <string> setting-hotkey-draw: "F3";
        in-out property <string> setting-hotkey-undo: "F4";
        in-out property <string> setting-hotkey-resing-or-skip: "F5";
        in-out property <string> setting-hotkey-approve: "F6";
        in-out property <string> setting-hotkey-reject: "F7";
        in-out property <string> setting-hotkey-toggle-hidden: "F9";

        in-out property <bool> live-dirty;
        in-out property <bool> rules-dirty;
        in-out property <bool> keys-dirty;
        in-out property <bool> hotkeys-disabled;
        in-out property <string> active-key-f1: "F1";
        in-out property <string> active-key-f2: "F2";
        in-out property <string> active-key-f3: "F3";
        in-out property <string> active-key-f4: "F4";
        in property <string> undo-label;
        in property <string> undo-token;
        in-out property <string> active-key-f5: "F5";
        in-out property <string> active-key-f6: "F6";
        in-out property <string> active-key-f7: "F7";
        in-out property <string> active-key-f9: "F9";
        callback hotkey-requested(string);
        callback undo-requested(string);
        callback start-requested();
        callback end-requested();
        callback add-song-requested(string) -> bool;
        callback queue-library-requested(string, string) -> bool;
        callback add-blindbox-requested(string) -> bool;

        function queue-song(id: string, title: string) -> bool {
            if id == "" { return root.add-song-requested(title); }
            return root.queue-library-requested(id, title);
        }

        function open-records() {
            root.records-origin = root.tab;
            root.workflow-filter = "all";
            root.tab = 1;
        }
        callback approve-requested(string);
        callback reject-requested(string);
        callback move-queue-requested(string, int);
        callback rename-queue-requested(string, string) -> bool;
        callback remove-queue-requested(string);
        callback suspend-queue-requested(string);
        callback resume-queue-requested(string);
        callback restore-requested();
        callback new-session-requested();
        callback export-session-requested(string);
        callback copy-session-requested(string);
        callback delete-session-requested(string);
        callback dismiss-restore-requested();
        callback toggle-overlay-requested();
        callback open-preview-requested();
        callback open-editor-requested();
        callback edit-library-requested(string);
        callback save-library-requested();
        callback reset-library-form-requested();
        callback delete-library-requested(string);
        callback bulk-import-requested(string);
        callback save-settings-requested();
        callback revert-settings-requested();
        callback refresh-requested();
        in-out property <bool> tray-ready;
        in-out property <bool> tray-pinned;
        callback hide-to-tray();
        callback quit-requested();
        in property <string> app-version;
        in-out property <string> update-phase: "disabled";
        in-out property <string> update-message;
        in-out property <string> update-version;
        in-out property <int> update-progress;
        callback check-update();
        callback download-update();
        callback install-update();
        callback open-release();

        default-font-family: "Microsoft YaHei UI";
        default-font-size: 13px;
        private property <int> queue-start: (root.is-singing || root.paused-song) && root.queue-model.length > 0 ? 1 : 0;
        private property <int> waiting-count: root.queue-model.length - root.queue-start;
        private property <bool> in-queue: root.tab == 0 || root.tab == 2;
        private property <bool> queue-dialog: root.confirm-action != "" || root.rename-queue-id != "";
        private property <bool> inline-notice: root.in-queue && !root.queue-dialog && root.notice != "";
        private property <bool> short-rail: root.height < 708px;
        private property <bool> narrow: root.width < 1200px;
        private property <int> dock-view: root.tab == 2 ? 0 : root.dock-tab;
        in-out property <int> dock-tab;
        in-out property <bool> requests-only;
        in-out property <string> danmaku-filter: "all";
        in-out property <string> danmaku-search;
        in property <string> danmaku-state;
        in-out property <bool> host-health-ready: false;
        in-out property <string> host-health-error: "";
        in-out property <string> host-health-summary: "尚未检测";
        in-out property <string> host-health-checked-at: "";
        in-out property <string> host-room-status: "未检测";
        in-out property <string> host-room-detail: "点击「检测连接」读取本机宿主状态";
        in-out property <string> host-danmaku-status: "未检测";
        in-out property <string> host-danmaku-detail: "";
        in-out property <string> host-dyhub-status: "未检测";
        in-out property <string> host-dyhub-detail: "";
        in-out property <string> host-obs-status: "未检测";
        in-out property <string> host-obs-detail: "";
        in-out property <bool> host-dyhub-fix-available: false;
        in-out property <bool> host-obs-fix-available: false;
        in-out property <string> host-fix-message: "";
        in property <bool> danmaku-connected;
        in property <bool> setting-review-enabled;
        in property <bool> accepting;
        in property <bool> paused-song;
        in property <string> stats-review-completed;
        in property <string> stats-review-open;
        in property <string> song-duration-text;
        in-out property <float> duration-ms;
        in property <float> song-progress;
        in-out property <string> library-query;
        in-out property <string> library-tag;
        in property <[string]> library-tag-options;
        in-out property <string> library-duration;
        in-out property <string> library-aliases;
        in-out property <bool> library-blindbox: true;
        private property <string> confirm-action;
        callback restore-session-requested(string);
        callback reconnect-requested();
        callback open-data-requested();
        callback clear-requested();
        callback recording-changed(bool);
        callback feedback(string,bool);
        callback request-result(string, string, string, string, int);
        private property <string> result-status;
        private property <string> result-detail;
        private property <string> result-caption;
        private property <bool> result-shown;
        result-timer := Timer { running: false; interval: 2800ms; triggered => { self.stop(); root.result-shown = false; } }
        request-result(status, nick, title, reason, position) => {
            root.result-status = status;
            root.result-caption = status == "success" ? "点歌成功    第 " + position + " 位"
                : status == "pending" ? reason : "点歌失败    " + reason;
            root.result-detail = (nick == "" ? "" : nick + "  ·  ") + title;
            root.result-shown = true;
            if result-timer.running { result-timer.restart(); } else { result-timer.start(); }
        }
        callback switches-requested(bool,bool);
        callback host-health-requested();
        callback host-fix-requested(string);
        toast := Timer { running: false; interval: 2200ms; triggered => { self.stop(); root.notice = ""; } }
        callback restart-toast();
        restart-toast => { if toast.running { toast.restart(); } else { toast.start(); } }
        in-out property <string> library-dialog: "";
        private property <string> library-delete-id;
        private property <string> library-delete-title;

        // Match complete tags, including tags loaded with the old " / " separator.
        private property <string> library-tag-list: ("," + root.library-tags + ",")
            .replace-all("，", ",").replace-all("、", ",").replace-all("/", ",")
            .replace-all(";", ",").replace-all("；", ",")
            .replace-all(" ,", ",").replace-all(", ", ",");

        pure function library-has-tag(tag: string) -> bool {
            return root.library-tag-list.replace-all("," + tag + ",", ",") != root.library-tag-list;
        }

        function library-toggle-tag(tag: string) {
            if root.library-has-tag(tag) {
                // Strip the boundary commas from the single-line field.
                root.library-tags = ("\n" + root.library-tag-list.replace-all("," + tag + ",", ",") + "\n")
                    .replace-all("\n,", "").replace-all(",\n", "").replace-all("\n", "");
            } else {
                root.library-tags = root.library-tags == "" ? tag : root.library-tags + ", " + tag;
            }
        }
        private property <int> recording-index: -1;
        private property <string> recording-error;
        private property <bool> settings-keys-visible: root.tab == 6;
        changed settings-keys-visible => {
            if !root.settings-keys-visible { root.cancel-recording(); }
        }
        private property <[string]> shortcut-labels: [
            "开始演唱 / 完成本首", "进入 / 退出休息", "揭晓盲盒", "撤销上一步",
            "跳过当前歌曲", "通过当前待审", "拒绝当前待审", "隐藏 / 显示叠层"
        ];
        private property <[string]> shortcut-values: [
            root.setting-hotkey-start-next,
            root.setting-hotkey-break,
            root.setting-hotkey-draw,
            root.setting-hotkey-undo,
            root.setting-hotkey-resing-or-skip,
            root.setting-hotkey-approve,
            root.setting-hotkey-reject,
            root.setting-hotkey-toggle-hidden
        ];

        function settings-rules-edited() {
            root.rules-dirty = true;
            
        }

        function begin-recording(index: int) {
            if root.recording-index < 0 {
                root.recording-index = index;
                root.recording-changed(true);
            } else {
                root.recording-index = index;
            }
            root.recording-error = "";
        }

        function cancel-recording() {
            if root.recording-index >= 0 {
                root.recording-index = -1;
                root.recording-changed(false);
            }
            root.recording-error = "";
        }

        function reset-shortcuts() {
            root.cancel-recording();
            root.setting-hotkey-start-next = "F1";
            root.setting-hotkey-break = "F2";
            root.setting-hotkey-draw = "F3";
            root.setting-hotkey-undo = "F4";
            root.setting-hotkey-resing-or-skip = "F5";
            root.setting-hotkey-approve = "F6";
            root.setting-hotkey-reject = "F7";
            root.setting-hotkey-toggle-hidden = "F9";
            root.keys-dirty = true;
            
        }

        pure function function-key-name(code: string) -> string {
            if code == Key.F1 { return "F1"; }
            if code == Key.F2 { return "F2"; }
            if code == Key.F3 { return "F3"; }
            if code == Key.F4 { return "F4"; }
            if code == Key.F5 { return "F5"; }
            if code == Key.F6 { return "F6"; }
            if code == Key.F7 { return "F7"; }
            if code == Key.F8 { return "F8"; }
            if code == Key.F9 { return "F9"; }
            if code == Key.F10 { return "F10"; }
            if code == Key.F11 { return "F11"; }
            if code == Key.F12 { return "F12"; }
            if code == Key.F13 { return "F13"; }
            if code == Key.F14 { return "F14"; }
            if code == Key.F15 { return "F15"; }
            if code == Key.F16 { return "F16"; }
            if code == Key.F17 { return "F17"; }
            if code == Key.F18 { return "F18"; }
            if code == Key.F19 { return "F19"; }
            if code == Key.F20 { return "F20"; }
            if code == Key.F21 { return "F21"; }
            if code == Key.F22 { return "F22"; }
            if code == Key.F23 { return "F23"; }
            if code == Key.F24 { return "F24"; }
            return "";
        }

        function record-shortcut(value: string) {
            if root.recording-index < 0 { return; }
            if value == "" {
                root.recording-error = "请单独按下 F1 至 F24 中的一个键";
                return;
            }
            if root.shortcut-values[root.recording-index] == value {
                root.cancel-recording();
                return;
            }
            if root.setting-hotkey-start-next == value {
                root.recording-error = value + " 已用于「" + root.shortcut-labels[0] + "」，请换一个键";
                return;
            }
            if root.setting-hotkey-break == value {
                root.recording-error = value + " 已用于「" + root.shortcut-labels[1] + "」，请换一个键";
                return;
            }
            if root.setting-hotkey-draw == value {
                root.recording-error = value + " 已用于「" + root.shortcut-labels[2] + "」，请换一个键";
                return;
            }
            if root.setting-hotkey-undo == value {
                root.recording-error = value + " 已用于「" + root.shortcut-labels[3] + "」，请换一个键";
                return;
            }
            if root.setting-hotkey-resing-or-skip == value {
                root.recording-error = value + " 已用于「" + root.shortcut-labels[4] + "」，请换一个键";
                return;
            }
            if root.setting-hotkey-approve == value {
                root.recording-error = value + " 已用于「" + root.shortcut-labels[5] + "」，请换一个键";
                return;
            }
            if root.setting-hotkey-reject == value {
                root.recording-error = value + " 已用于「" + root.shortcut-labels[6] + "」，请换一个键";
                return;
            }
            if root.setting-hotkey-toggle-hidden == value {
                root.recording-error = value + " 已用于「" + root.shortcut-labels[7] + "」，请换一个键";
                return;
            }
            if root.recording-index == 0 { root.setting-hotkey-start-next = value; }
            if root.recording-index == 1 { root.setting-hotkey-break = value; }
            if root.recording-index == 2 { root.setting-hotkey-draw = value; }
            if root.recording-index == 3 { root.setting-hotkey-undo = value; }
            if root.recording-index == 4 { root.setting-hotkey-resing-or-skip = value; }
            if root.recording-index == 5 { root.setting-hotkey-approve = value; }
            if root.recording-index == 6 { root.setting-hotkey-reject = value; }
            if root.recording-index == 7 { root.setting-hotkey-toggle-hidden = value; }
            root.cancel-recording();
            root.keys-dirty = true;
            
        }
        in-out property <int> settings-section: 0;
        private property <int> stats-song-range: 0;
        private property <[StatRow]> stats-ranked-songs: root.stats-song-range == 0
            ? root.stats-weekly-hottest-model : root.stats-songs-model;

        function clear-session-confirmation() {
            root.confirm-session-action = "";
            root.confirm-session-id = "";
            root.confirm-session-summary = "";
        }
        HorizontalLayout {
            x: 0px;
            y: 0px;
            width: root.width;
            height: root.height;
            Rectangle {
                width: root.narrow ? 92px : 236px;
                background: DesignTokens.rail;
                Rectangle { x: parent.width - 2px; width: 2px; height: parent.height; background: DesignTokens.cocoa; }
                VerticalLayout {
                    x: 0px; y: 0px; width: parent.width; height: parent.height;
                    padding-left: root.narrow ? 12px : 14px;
                    padding-right: root.narrow ? 12px : 14px;
                    padding-top: 22px;
                    padding-bottom: 14px;
                    spacing: 4px;
                    if !root.narrow : HorizontalLayout {
                        height: 52px;
                        padding-left: 4px;
                        padding-right: 4px;
                        spacing: 11px;
                        Rectangle {
                            width: 52px; height: 52px;
                            border-radius: 18px;
                            border-width: 2px; border-color: DesignTokens.cocoa;
                            background: DesignTokens.paper;
                            drop-shadow-offset-y: 4px; drop-shadow-blur: 0px; drop-shadow-color: DesignTokens.cocoa;
                            Image { width: 34px; height: 34px; source: @image-url("styleb-assets/app-icon-64.png"); }
                        }
                        VerticalLayout {
                            alignment: center;
                            spacing: 3px;
                            Text { text: "舟粥电台"; font-family: "ZCOOL KuaiLe"; font-size: 28px; color: DesignTokens.ink; }
                            Text { text: "奶油色直播台"; font-size: 11px; font-weight: 700; color: DesignTokens.accent; }
                        }
                    }
                    if root.narrow : Rectangle { height: 8px; }
                    if !root.narrow : Rectangle { height: 8px; }
                    if !root.narrow : Label { height: 24px; vertical-alignment: bottom; text: "主播台"; font-size: 11px; font-weight: 700; color: #B18A8E; }
                    SideNavButton { label: "总览"; icon: @image-url("styleb-icons/sing.svg"); selected: root.tab == 0; narrow: root.narrow; clicked => { root.tab = 0; root.queue-section = 0; root.dock-tab = 0; } }
                    SideNavButton { label: "点歌队列"; icon: @image-url("styleb-icons/list.svg"); selected: root.tab == 2 || root.tab == 1 || root.tab == 12; hint: root.waiting-count; narrow: root.narrow; clicked => { root.queue-section = 0; root.tab = 2; root.dock-tab = 0; } }
                    SideNavButton { label: "弹幕事件"; icon: @image-url("styleb-icons/sparkles.svg"); selected: root.tab == 9; narrow: root.narrow; clicked => { root.dock-tab = 1; root.tab = 9; } }
                    SideNavButton { label: "直播管理"; icon: @image-url("styleb-icons/clock.svg"); selected: root.tab == 11; narrow: root.narrow; clicked => { root.tab = 11; } }
                    SideNavButton { label: "点歌统计"; icon: @image-url("styleb-icons/star.svg"); selected: root.tab == 13 || root.tab == 10; narrow: root.narrow; clicked => { root.tab = 13; } }
                    if !root.narrow : Label { height: 24px; vertical-alignment: bottom; text: "配置"; font-size: 11px; font-weight: 700; color: #B18A8E; }
                    SideNavButton { label: "叠层编辑"; icon: @image-url("styleb-icons/frame.svg"); selected: root.tab == 7; narrow: root.narrow; clicked => { root.tab = 7; } }
                    SideNavButton { label: "直播设置"; icon: @image-url("styleb-icons/gear.svg"); selected: root.tab == 4; narrow: root.narrow; clicked => { root.tab = 4; root.settings-section = 0; } }
                    SideNavButton { label: "点歌规则"; icon: @image-url("styleb-icons/check.svg"); selected: root.tab == 5; narrow: root.narrow; clicked => { root.tab = 5; } }
                    SideNavButton { label: "快捷键"; icon: @image-url("styleb-icons/edit.svg"); selected: root.tab == 6; hint: root.hotkey-warning != "" ? "!" : ""; narrow: root.narrow; clicked => { root.tab = 6; } }
                    SideNavButton { label: "本地曲库"; icon: @image-url("styleb-icons/note.svg"); selected: root.tab == 3; hint: root.library-count; narrow: root.narrow; clicked => { root.tab = 3; } }
                    SideNavButton { label: "关于与更新"; icon: @image-url("styleb-icons/heart.svg"); selected: root.tab == 8; hint: root.update-phase == "available" || root.update-phase == "ready" ? "新" : ""; narrow: root.narrow; clicked => { root.tab = 8; } }
                    Rectangle { vertical-stretch: 1; }
                    if root.hotkey-warning != "" && !root.narrow : Hint { text: root.hotkey-warning; wrap: no-wrap; overflow: elide; min-width: 0px; color: DesignTokens.accent; }
                    if !root.narrow : Rectangle {
                        height: 70px;
                        border-radius: 18px;
                        border-width: 2px; border-color: DesignTokens.cocoa;
                        background: #FFF6E9;
                        drop-shadow-offset-y: 4px; drop-shadow-blur: 0px; drop-shadow-color: DesignTokens.cocoa;
                        HorizontalLayout {
                            padding-left: 11px; padding-right: 11px; spacing: 9px;
                            Image { width: 30px; height: 30px; source: @image-url("styleb-assets/app-icon-64.png"); }
                            VerticalLayout { alignment: center; spacing: 4px;
                                Label { text: "今日也要闪闪发光"; font-family: "ZCOOL KuaiLe"; font-size: 15px; }
                                Hint { text: "一首一首，慢慢唱。"; font-size: 10px; }
                            }
                        }
                    }
                    if !root.narrow : HorizontalLayout {
                        height: 28px;
                        spacing: 4px;
                        ActionButton { label: root.tray-ready ? "隐藏到托盘" : "最小化"; quiet: true; compact: true; clicked => { root.hide-to-tray(); } }
                        ActionButton { label: "退出"; quiet: true; compact: true; clicked => { root.save-settings-requested(); root.quit-requested(); } }
                    }
                    Text { text: "v" + root.app-version + " · 未签名"; font-family: "Consolas"; font-size: 10px; color: DesignTokens.muted; horizontal-alignment: center; }
                }
            }
            Rectangle {
                horizontal-stretch: 1; min-width: 0px;
                VerticalLayout {
                    x: (parent.width - self.width) / 2; y: 0px; height: parent.height; width: min(1480px, parent.width - (root.narrow ? 28px : 44px));
                    padding-top: root.short-rail ? 10px : 16px; padding-bottom: root.short-rail ? 12px : 16px; spacing: root.short-rail ? 10px : 16px;
                    HorizontalLayout {
                        height: 60px; spacing: root.narrow ? 8px : 12px;
                        Image { width: 24px; height: 24px; source: @image-url("styleb-icons/sparkles.svg"); colorize: DesignTokens.pink; }
                        Text { vertical-alignment: center; text: root.tab == 2 || root.tab == 1 || root.tab == 12 ? "点歌队列" : root.tab == 9 ? "弹幕事件" : root.tab == 11 ? "直播管理" : root.tab == 13 || root.tab == 10 ? "点歌统计" : root.tab == 8 ? "关于与更新" : root.tab == 4 ? "直播设置" : root.tab == 5 ? "点歌规则" : root.tab == 6 ? "快捷键" : root.tab == 0 ? "总览" : root.tab == 3 ? "本地曲库" : root.tab == 7 ? "叠层编辑" : "设置"; font-family: "ZCOOL KuaiLe"; font-size: root.narrow ? 27px : 32px; font-weight: 400; color: DesignTokens.ink; }
                        Rectangle {
                            width: live-caption.preferred-width + 30px;
                            Rectangle {
                                height: 26px;
                                border-radius: 7px;
                                background: root.is-live ? (root.is-break ? #ffefd1 : #ddf5eb) : DesignTokens.line;
                                Rectangle {
                                    x: 9px;
                                    width: 6px;
                                    height: 6px;
                                    border-radius: 3px;
                                    background: root.is-live ? (root.is-break ? #b06b0f : DesignTokens.live) : DesignTokens.muted;
                                }
                                live-caption := Label {
                                    x: 21px;
                                    width: self.preferred-width;
                                    text: root.is-ended ? "已结束" : root.is-break ? "休息中" : root.is-live ? "直播中" : "待开播";
                                    color: root.is-live ? (root.is-break ? #93570a : #11684f) : DesignTokens.sub;
                                    font-size: 12px;
                                    font-weight: 600;
                                }
                            }
                        }
                        if root.inline-notice : Label {
                            text: root.notice;
                            wrap: word-wrap;
                            overflow: elide;
                            horizontal-stretch: 1;
                            min-width: 0px;
                            font-size: 12px;
                            font-weight: 600;
                            color: root.notice-error ? DesignTokens.danger : DesignTokens.accent;
                        }
                        if root.has-started && !root.inline-notice : Label {
                            text: "直播 " + root.wall-text + "    纯唱 " + root.total-text + "    已唱 " + root.sung-count + " 首";
                            font-size: root.narrow ? 12px : 13px;
                            color: DesignTokens.sub;
                            overflow: elide;
                            min-width: 0px;
                            horizontal-stretch: 1;
                        }
                        if !root.has-started && !root.inline-notice : Rectangle { horizontal-stretch: 1; }
                        ActionButton {
                            label: root.accepting ? "停止点歌" : "恢复点歌";
                            icon: root.accepting ? @image-url("icons/pause.svg") : @image-url("icons/play.svg");
                            action-id: root.accepting ? "stop" : "resume";
                            selected: !root.accepting;
                            primary: !root.accepting;
                            clicked => { root.switches-requested(!root.accepting, root.setting-review-enabled); }
                        }
                        ToggleField {
                            controlled: true;
                            width: root.narrow ? 80px : 108px;
                            label: root.narrow ? "审核" : "点歌审核";
                            checked: root.setting-review-enabled;
                            toggled => { root.switches-requested(root.accepting, !root.setting-review-enabled); }
                        }
                        ToggleField {
                            controlled: true;
                            width: root.hotkeys-disabled ? 96px : 126px;
                            label: "显示叠层" + (root.hotkeys-disabled ? "" : " " + root.active-key-f9);
                            checked: !root.overlay-hidden;
                            toggled => { root.toggle-overlay-requested(); }
                        }
                    }
                    if root.in-queue : FocusScope {
                        vertical-stretch: 1;
                        min-height: 0px;
                        min-width: 0px;
                        property <bool> dialog-open: root.queue-dialog;
                        init => { if !self.dialog-open { self.focus(); } }
                        changed dialog-open => { if !self.dialog-open { self.focus(); } }
                        capture-key-pressed(event) => {
                            if self.dialog-open { return reject; }
                            if event.modifiers.control && event.text.to-lowercase() == "k" {
                                queue.focus-entry();
                                return accept;
                            }
                            return reject;
                        }
                        HorizontalLayout {
                            spacing: root.narrow ? 12px : 16px;
                            VerticalLayout {
                                spacing: root.short-rail ? 10px : 14px;
                                horizontal-stretch: 1;
                                min-width: 0px;
                                if root.has-restore : HorizontalLayout {
                                    spacing: 8px;
                                    height: 32px;
                                    Label { text: root.restore-summary; overflow: elide; min-width: 0px; horizontal-stretch: 1; }
                                    ActionButton { label: "恢复上一场"; selected: true; compact: true; clicked => { root.confirm-action = "restore"; } }
                                    ActionButton { label: "忽略"; quiet: true; compact: true; clicked => { root.dismiss-restore-requested(); } }
                                }
                                if root.tab == 0 : player := Rectangle {
                                    property <bool> compact: root.narrow;
                                    property <bool> needs-draw: root.current-blindbox && !root.current-drawn && !root.is-singing && !root.is-ended;
                                    property <bool> can-sing: root.has-current && !root.is-ended;
                                    property <string> action-label: root.is-ended ? root.start-button-label
                                        : root.is-break ? (root.paused-song ? "继续演唱" : "结束休息")
                                        : self.needs-draw ? "揭晓盲盒" : root.is-singing ? "完成本首"
                                        : self.can-sing ? (root.is-live ? "开始演唱" : "开播并演唱")
                                        : root.is-live ? "添加歌曲" : root.start-button-label;
                                    property <string> action-key: root.is-ended ? "" : root.is-break ? root.active-key-f2
                                        : self.needs-draw ? root.active-key-f3 : self.can-sing ? root.active-key-f1 : "";
                                    property <string> hint-text: root.is-ended ? "本场记录已保存，可查看场次详情。"
                                        : !root.is-live ? "待开播：开始直播后可继续点歌与演唱。"
                                        : !root.has-current ? "队列还是空的：添加歌曲或等待观众点歌。"
                                        : self.needs-draw ? "盲盒待揭晓：按 " + root.active-key-f3 + " 揭晓后开唱。"
                                        : root.is-break ? "休息中：继续后恢复演唱。"
                                        : root.is-singing ? "演唱中：按 " + root.active-key-f1 + " 完成本首；下一首不会自动开唱。"
                                        : "当前歌曲待开唱：按 " + root.active-key-f1 + " 开始演唱。";
                                    height: root.short-rail ? 198px : 222px;
                                    border-radius: 26px;
                                    border-width: 2px;
                                    border-color: DesignTokens.cocoa;
                                    background: DesignTokens.paper;
                                    drop-shadow-offset-y: 5px;
                                    drop-shadow-blur: 0px;
                                    drop-shadow-color: DesignTokens.cocoa;
                                    VerticalLayout {
                                        padding-left: 20px;
                                        padding-right: 20px;
                                        padding-top: 13px;
                                        padding-bottom: 11px;
                                        spacing: 6px;
                                        HorizontalLayout {
                                            height: 28px;
                                            spacing: 8px;
                                            Rectangle {
                                                width: status-caption.preferred-width + 26px;
                                                height: 28px;
                                                border-radius: 14px;
                                                border-width: 2px;
                                                border-color: DesignTokens.cocoa;
                                                background: root.is-ended ? DesignTokens.subtle : root.is-break ? DesignTokens.butter : root.is-singing ? DesignTokens.mint : player.needs-draw ? DesignTokens.lilac : root.has-current ? DesignTokens.selected : DesignTokens.paper;
                                                status-caption := Label {
                                                    text: root.is-ended ? "本场已结束" : root.is-break ? "休息 " + root.break-text : root.is-singing ? "演唱中" : player.needs-draw ? "盲盒待揭晓" : root.has-current ? "待开唱" : root.is-live ? "空闲" : "待开播";
                                                    font-size: 12px;
                                                    font-weight: 700;
                                                    color: DesignTokens.cocoa;
                                                    horizontal-alignment: center;
                                                }
                                            }
                                            Label { text: "当前播放"; color: DesignTokens.sub; font-size: 12px; font-weight: 700; }
                                            Rectangle { horizontal-stretch: 1; }
                                            if !root.is-ended : Text { text: root.song-text; font-family: "Consolas"; font-size: 28px; font-weight: 800; color: DesignTokens.accent; vertical-alignment: center; }
                                            if !root.is-ended : Text { text: root.has-current ? (root.duration-ms > 0 ? "/ " + root.song-duration-text : "/ 时长未知") : "/ --:--"; font-family: "Consolas"; font-size: 13px; font-weight: 600; color: DesignTokens.sub; vertical-alignment: center; }
                                            if root.is-ended : Text { text: "已唱 " + root.sung-count + " 首"; font-family: "Consolas"; font-size: 13px; font-weight: 600; color: DesignTokens.sub; vertical-alignment: center; }
                                        }
                                        HorizontalLayout {
                                            spacing: 10px;
                                            SongTitle {
                                                text: root.is-ended ? "本场已结束" : root.has-current ? root.current-title : "等待点歌";
                                                copyable: player.can-sing && SongNames.current-copyable;
                                                show-icon: true;
                                                font-family: "ZCOOL KuaiLe";
                                                font-size: player.compact ? 30px : 40px;
                                                font-weight: 400;
                                                color: DesignTokens.ink;
                                                horizontal-stretch: 1;
                                                min-width: 0px;
                                                overflow: elide;
                                            }
                                            if root.current-cue != "" && !root.is-ended : Rectangle {
                                                width: player.compact ? 130px : 170px;
                                                border-radius: 12px;
                                                border-width: 1.5px;
                                                border-color: DesignTokens.cocoa;
                                                background: DesignTokens.butter;
                                                VerticalLayout {
                                                    padding-left: 8px;
                                                    padding-right: 8px;
                                                    padding-top: 4px;
                                                    padding-bottom: 4px;
                                                    spacing: 1px;
                                                    alignment: center;
                                                    Label { text: "演唱提示"; font-size: 9px; font-weight: 700; color: DesignTokens.sub; horizontal-alignment: center; }
                                                    Label { text: root.current-cue; font-size: 10px; color: DesignTokens.ink; overflow: elide; horizontal-alignment: center; }
                                                }
                                            }
                                        }
                                        HorizontalLayout {
                                            spacing: 10px;
                                            height: 18px;
                                            Label {
                                                text: root.is-ended ? "本场记录已保存，可在直播管理中查看" : root.has-current ? root.current-meta + (root.current-credit == "" ? "" : "  ·  " + root.current-credit) : (root.is-live ? "队列还是空的，等待观众点歌" : "尚未开始直播，先开启直播或添加歌曲");
                                                color: DesignTokens.sub;
                                                font-size: 12px;
                                                horizontal-stretch: 1;
                                                min-width: 0px;
                                                overflow: elide;
                                            }
                                            if root.has-current && !root.is-ended && root.current-credit != "" : Label { text: root.current-credit; color: DesignTokens.muted; font-size: 11px; overflow: elide; }
                                        }
                                        Rectangle {
                                            height: 6px;
                                            border-radius: 3px;
                                            border-width: 1.5px;
                                            border-color: DesignTokens.cocoa;
                                            background: #FFF2E6;
                                            Rectangle {
                                                x: 0px;
                                                width: parent.width * root.song-progress;
                                                height: parent.height;
                                                border-radius: 3px;
                                                background: root.is-break ? #E4A53B : DesignTokens.accent;
                                            }
                                        }
                                        HorizontalLayout {
                                            height: 36px;
                                            spacing: player.compact ? 4px : 7px;
                                            ActionButton {
                                                label: player.action-label;
                                                action-id: root.current-id + "/" + player.action-label;
                                                key-label: root.hotkeys-disabled ? "" : player.action-key;
                                                primary: true;
                                                compact: player.compact;
                                                icon: root.is-ended ? @image-url("styleb-icons/reset.svg")
                                                    : root.is-break ? @image-url("styleb-icons/play.svg")
                                                    : player.needs-draw ? @image-url("styleb-icons/dice.svg")
                                                    : root.is-singing ? @image-url("styleb-icons/check.svg")
                                                    : root.is-live && !root.has-current ? @image-url("styleb-icons/plus.svg") : @image-url("styleb-icons/play.svg");
                                                clicked => {
                                                    if root.is-ended { root.start-requested(); }
                                                    else if root.is-break { root.hotkey-requested("F2"); }
                                                    else if player.needs-draw { root.hotkey-requested("F3"); }
                                                    else if player.can-sing { root.hotkey-requested("F1"); }
                                                    else if root.is-live { queue.focus-entry(); }
                                                    else { root.start-requested(); }
                                                }
                                            }
                                            ActionButton { label: root.is-break ? "继续" : "休息"; compact: player.compact; enabled: root.is-live && !root.is-ended; key-label: root.hotkeys-disabled || root.is-break ? "" : root.active-key-f2; clicked => { root.hotkey-requested("F2"); } }
                                            ActionButton { label: "跳过"; compact: player.compact; enabled: player.can-sing && !root.is-break && !root.is-ended; key-label: root.hotkeys-disabled ? "" : root.active-key-f5; clicked => { root.hotkey-requested("F5"); } }
                                            ActionButton { label: "盲盒"; compact: player.compact; enabled: player.needs-draw; key-label: root.hotkeys-disabled ? "" : root.active-key-f3; clicked => { root.hotkey-requested("F3"); } }
                                            ActionButton { label: "撤销"; compact: player.compact; enabled: root.undo-token != ""; key-label: root.hotkeys-disabled ? "" : root.active-key-f4; clicked => { root.undo-requested(root.undo-token); } }
                                            Rectangle { horizontal-stretch: 1; }
                                            ActionButton { label: "结束直播"; compact: player.compact; enabled: root.is-live && !root.is-ended; quiet: true; danger: true; clicked => { root.confirm-action = "end"; } }
                                            if root.is-ended : ActionButton { label: "查看场次"; compact: true; clicked => { root.tab = 11; } }
                                        }
                                        if !root.short-rail : Label { text: player.hint-text; color: DesignTokens.muted; font-size: 10px; overflow: elide; min-width: 0px; }
                                    }
                                }
                                queue := QueuePanel {
                                    vertical-stretch: 1;
                                    rows: root.queue-model;
                                    suspended: root.suspended-model;
                                    sung: root.sung-model;
                                    first-position: root.queue-start;
                                    on-break: root.is-break;
                                    expanded: root.tab == 2;
                                    section <=> root.queue-section;
                                    entry <=> root.song-entry;
                                    query: root.trimmed(root.song-entry);
                                    suggestions: self.query == "" ? [] : root.filter-library(root.all-library, self.query, "");
                                    blindbox-tags: root.blindbox-tags;
                                    enqueue(id, title) => { return root.queue-song(id, title); }
                                    add-blindbox(tag) => { return root.add-blindbox-requested(tag); }
                                    move-song(id, position) => { root.move-queue-requested(id, position); }
                                    rename(id, title) => { root.rename-queue-title = title; root.rename-queue-id = id; }
                                    suspend(id) => { root.suspend-queue-requested(id); }
                                    resume(id) => { root.resume-queue-requested(id); }
                                    remove(id) => { root.remove-queue-requested(id); }
                                    clear => { root.confirm-action = "clear"; }
                                    show-history => { root.open-records(); }
                                    show-library => { root.tab = 3; }
                                    show-stats => { root.tab = 13; }
                                }
                                if root.tab == 0 : Rectangle {
                                    height: 46px;
                                    border-radius: 18px;
                                    border-width: 2px;
                                    border-color: DesignTokens.cocoa;
                                    background: DesignTokens.paper;
                                    drop-shadow-offset-y: 3px;
                                    drop-shadow-blur: 0px;
                                    drop-shadow-color: DesignTokens.cocoa;
                                    HorizontalLayout {
                                        padding-left: 12px;
                                        padding-right: 8px;
                                        spacing: 8px;
                                        Label { text: "直播链路"; font-weight: 700; font-size: 12px; }
                                        Rectangle {
                                            height: 24px;
                                            width: chain-live.preferred-width + 20px;
                                            border-radius: 12px;
                                            border-width: 1.5px;
                                            border-color: DesignTokens.cocoa;
                                            background: root.is-live ? DesignTokens.mint : root.is-ended ? DesignTokens.subtle : DesignTokens.lilac;
                                            chain-live := Text {
                                                text: root.is-live ? "直播中" : root.is-ended ? "已结束" : "待开播";
                                                font-family: "Microsoft YaHei UI";
                                                font-size: 10px;
                                                font-weight: 700;
                                                color: DesignTokens.cocoa;
                                                horizontal-alignment: center;
                                                vertical-alignment: center;
                                            }
                                        }
                                        Hint {
                                            text: (root.has-current ? "正在唱《" + root.current-title + "》" : "当前无歌曲")
                                                + " · 点歌" + (root.accepting ? "接收中" : "已停止")
                                                + " · 弹幕" + root.danmaku-status-label
                                                + " · 叠层" + (root.overlay-hidden ? "已隐藏" : "可见")
                                                + " · OBS " + root.host-obs-status;
                                            horizontal-stretch: 1;
                                            wrap: no-wrap;
                                            overflow: elide;
                                            font-size: 11px;
                                        }
                                        ActionButton {
                                            label: "直播设置 →";
                                            quiet: true;
                                            compact: true;
                                            clicked => { root.tab = 4; root.settings-section = 0; }
                                        }
                                    }
                                }
                            }
                            if root.tab == 0 || root.tab == 2 : Rectangle {
                                width: clamp((parent.width - 16px) * 0.34, 300px, 400px);
                                background: DesignTokens.paper;
                                border-radius: 26px;
                                border-width: 2px;
                                border-color: DesignTokens.cocoa;
                                drop-shadow-offset-y: 5px;
                                drop-shadow-blur: 0px;
                                drop-shadow-color: DesignTokens.cocoa;
                                clip: true;
                                VerticalLayout {
                                    padding: root.narrow ? 10px : 14px;
                                    spacing: 12px;
                                    if root.tab == 0 : HorizontalLayout {
                                        height: 34px;
                                        spacing: 4px;
                                        for caption[index] in ["待审核", "弹幕", "画面预览"] : PillTab {
                                            label: index == 0 ? "待审核 " + root.pending-count : caption;
                                            horizontal-stretch: 1;
                                            preferred-width: 0px;
                                            min-width: 0px;
                                            selected: root.dock-tab == index;
                                            clicked => { root.dock-tab = index; }
                                        }
                                    }
                                    if root.tab == 2 : HorizontalLayout {
                                        height: 34px;
                                        spacing: 8px;
                                        Label {
                                            text: "待审核 " + root.pending-count;
                                            font-family: "ZCOOL KuaiLe";
                                            font-size: 22px;
                                            horizontal-stretch: 1;
                                        }
                                        ActionButton {
                                            label: "全部审核 →";
                                            quiet: true;
                                            compact: true;
                                            clicked => { root.tab = 12; }
                                        }
                                    }
                                    if root.dock-view == 0 : VerticalLayout {
                                        spacing: 10px;
                                        if root.pending-model.length == 0 : VerticalLayout {
                                            alignment: center;
                                            vertical-stretch: 1;
                                            spacing: 10px;
                                            Label {
                                                text: !root.accepting ? "已暂停接收点歌" : "暂无待审核点歌";
                                                font-size: 15px;
                                                font-weight: 600;
                                                horizontal-alignment: center;
                                            }
                                            Hint {
                                                horizontal-alignment: center;
                                                text: !root.accepting ? "开启接收后，观众可以继续点歌"
                                                    : !root.danmaku-connected ? root.danmaku-status-label
                                                    : !root.setting-review-enabled ? "符合规则的点歌会自动入队"
                                                    : "观众可发送「点歌 晴天」或「排一首 晴天」";
                                            }
                                            HorizontalLayout {
                                                alignment: center;
                                                ActionButton {
                                                    label: !root.accepting ? "恢复点歌" : !root.danmaku-connected ? "直播设置" : "点歌规则";
                                                    selected: true;
                                                    clicked => {
                                                        if !root.accepting { root.switches-requested(true, root.setting-review-enabled); }
                                                        else { root.tab = root.danmaku-connected ? 5 : 4; }
                                                    }
                                                }
                                            }
                                        }
                                        if root.pending-model.length > 0 : ScrollView {
                                            vertical-stretch: 1;
                                            min-height: 0px;
                                            horizontal-scrollbar-policy: always-off;
                                            content-width: self.visible-width;
                                            VerticalLayout {
                                                alignment: start;
                                                spacing: 10px;
                                                for request in root.pending-model : Rectangle {
                                                    border-radius: 18px;
                                                    border-width: 2px;
                                                    border-color: DesignTokens.cocoa;
                                                    background: request.first ? DesignTokens.pink-soft : DesignTokens.paper;
                                                    drop-shadow-offset-y: request.first ? 3px : 0px;
                                                    drop-shadow-blur: 0px;
                                                    drop-shadow-color: request.first ? DesignTokens.cocoa : transparent;
                                                    VerticalLayout {
                                                        padding: 12px;
                                                        spacing: 8px;
                                                        HorizontalLayout {
                                                            height: 22px;
                                                            spacing: 6px;
                                                            SongTitle {
                                                                text: request.title == "" ? request.kind : request.title;
                                                                copyable: request.is-song && request.title != "";
                                                                horizontal-stretch: 1;
                                                                min-width: 0px;
                                                                font-size: 16px;
                                                                font-weight: 600;
                                                                overflow: elide;
                                                            }
                                                            if request.badge != "" : Label {
                                                                text: request.badge;
                                                                max-width: 94px;
                                                                color: DesignTokens.accent;
                                                                font-size: 12px;
                                                                overflow: elide;
                                                            }
                                                        }
                                                        HorizontalLayout {
                                                            height: 18px;
                                                            spacing: 8px;
                                                            Label {
                                                                text: request.nick;
                                                                color: DesignTokens.sub;
                                                                min-width: 0px;
                                                                horizontal-stretch: 1;
                                                                overflow: elide;
                                                            }
                                                            Hint { text: request.meta; wrap: no-wrap; overflow: elide; max-width: 116px; }
                                                        }
                                                        if request.flags != "" : Hint {
                                                            text: request.flags;
                                                            color: #a05602;
                                                            font-weight: 600;
                                                        }
                                                        HorizontalLayout {
                                                            spacing: 8px;
                                                            ActionButton {
                                                                label: "通过";
                                                                action-id: request.request-id;
                                                                primary: request.first;
                                                                selected: !request.first;
                                                                key-label: request.first && !root.hotkeys-disabled ? root.active-key-f6 : "";
                                                                horizontal-stretch: 1;
                                                                preferred-width: 0px;
                                                                accessible-label: "通过 " + request.nick + " 的 " + request.title;
                                                                clicked => { root.approve-requested(request.request-id); }
                                                            }
                                                            ActionButton {
                                                                label: "拒绝";
                                                                action-id: request.request-id;
                                                                key-label: request.first && !root.hotkeys-disabled ? root.active-key-f7 : "";
                                                                danger: true;
                                                                horizontal-stretch: 1;
                                                                preferred-width: 0px;
                                                                accessible-label: "拒绝 " + request.nick + " 的 " + request.title;
                                                                clicked => { root.reject-requested(request.request-id); }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if root.tab == 0 : HorizontalLayout {
                                            height: 30px;
                                            ActionButton {
                                                label: "点歌规则";
                                                quiet: true;
                                                compact: true;
                                                clicked => { root.tab = 5; }
                                            }
                                            Rectangle { horizontal-stretch: 1; }
                                            ActionButton {
                                                label: "全部审核";
                                                quiet: true;
                                                compact: true;
                                                clicked => { root.tab = 12; }
                                            }
                                        }
                                        if root.tab == 2 : VerticalLayout {
                                            spacing: 10px;
                                            Rectangle {
                                                border-radius: 20px;
                                                border-width: 2px;
                                                border-color: DesignTokens.cocoa;
                                                background: DesignTokens.surface;
                                                drop-shadow-offset-y: 3px;
                                                drop-shadow-blur: 0px;
                                                drop-shadow-color: DesignTokens.cocoa;
                                                VerticalLayout {
                                                    padding: 12px;
                                                    spacing: 8px;
                                                    HorizontalLayout {
                                                        Label {
                                                            text: "点歌记录";
                                                            font-family: "ZCOOL KuaiLe";
                                                            font-size: 20px;
                                                            horizontal-stretch: 1;
                                                        }
                                                        ActionButton {
                                                            label: "打开 →";
                                                            quiet: true;
                                                            compact: true;
                                                            clicked => { root.open-records(); }
                                                        }
                                                    }
                                                    Hint { text: "从队列面板「点歌记录」进入 · 六态筛选"; font-size: 10px; }
                                                    HorizontalLayout {
                                                        spacing: 6px;
                                                        for item in [
                                                            { caption: "待处理", count: root.workflow-pending-count },
                                                            { caption: "已入队", count: root.workflow-accepted-count },
                                                            { caption: "播放中", count: root.workflow-playing-count }
                                                        ] : Rectangle {
                                                            horizontal-stretch: 1;
                                                            height: 26px;
                                                            border-radius: 13px;
                                                            border-width: 1.5px;
                                                            border-color: DesignTokens.line;
                                                            background: self.selected ? DesignTokens.selected : DesignTokens.subtle;
                                                            property <bool> selected: item.caption == "播放中" && item.count > 0;
                                                            Text {
                                                                text: item.caption + " " + item.count;
                                                                font-family: "Microsoft YaHei UI";
                                                                font-size: 11px;
                                                                font-weight: 600;
                                                                color: DesignTokens.sub;
                                                                horizontal-alignment: center;
                                                                vertical-alignment: center;
                                                                overflow: elide;
                                                            }
                                                        }
                                                    }
                                                    HorizontalLayout {
                                                        spacing: 6px;
                                                        for item in [
                                                            { caption: "已完成", count: root.workflow-completed-count },
                                                            { caption: "失败", count: root.workflow-failed-count },
                                                            { caption: "已跳过", count: root.workflow-skipped-count }
                                                        ] : Rectangle {
                                                            horizontal-stretch: 1;
                                                            height: 26px;
                                                            border-radius: 13px;
                                                            border-width: 1.5px;
                                                            border-color: DesignTokens.line;
                                                            background: item.caption == "失败" && item.count > 0 ? DesignTokens.pink-soft : DesignTokens.subtle;
                                                            Text {
                                                                text: item.caption + " " + item.count;
                                                                font-family: "Microsoft YaHei UI";
                                                                font-size: 11px;
                                                                font-weight: 600;
                                                                color: DesignTokens.sub;
                                                                horizontal-alignment: center;
                                                                vertical-alignment: center;
                                                                overflow: elide;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            if root.tab == 2 && root.height >= 760px : Rectangle {
                                                border-radius: 20px;
                                                border-width: 2px;
                                                border-color: DesignTokens.cocoa;
                                                background: DesignTokens.paper;
                                                drop-shadow-offset-y: 3px;
                                                drop-shadow-blur: 0px;
                                                drop-shadow-color: DesignTokens.cocoa;
                                                VerticalLayout {
                                                    padding: 12px;
                                                    spacing: 6px;
                                                    HorizontalLayout {
                                                        Label {
                                                            text: "操作提示";
                                                            font-family: "ZCOOL KuaiLe";
                                                            font-size: 18px;
                                                            horizontal-stretch: 1;
                                                        }
                                                        Hint { text: "v0.1.5"; font-family: "Consolas"; font-size: 10px; }
                                                    }
                                                    Hint { text: "首项没有「置顶 / 上移」，末项隐藏「下移」；拖动只在待唱内生效。"; wrap: word-wrap; font-size: 11px; }
                                                    Hint { text: "挂起当前歌曲会结束本首计时并回到待命，可在「已挂起」恢复。"; wrap: word-wrap; font-size: 11px; }
                                                    Hint { text: "清空只处理待唱与挂起，保留待审核；休息中不可清空。"; wrap: word-wrap; font-size: 11px; }
                                                }
                                            }
                                        }
                                    }
                                    if root.dock-view == 1 : VerticalLayout {
                                        spacing: 12px;
                                        event-list := ScrollView {
                                            property <string> expanded-event;
                                            vertical-stretch: 1;
                                            horizontal-scrollbar-policy: always-off;
                                            content-width: self.visible-width;
                                            VerticalLayout {
                                                alignment: start;
                                                spacing: 6px;
                                                if root.danmaku-event-model.length == 0 : Hint {
                                                    height: 72px;
                                                    text: root.requests-only ? "暂无点歌指令" : "暂无弹幕";
                                                    horizontal-alignment: center;
                                                }
                                                for event in root.danmaku-event-model : Rectangle {
                                                    property <string> event-key: event.time + "|" + event.meta + "|" + event.label + "|" + event.text + "|" + event.raw;
                                                    property <bool> expanded: event-list.expanded-event == self.event-key;
                                                    border-radius: 14px;
                                                    border-width: 1.5px;
                                                    border-color: self.expanded ? DesignTokens.cocoa : DesignTokens.line;
                                                    background: self.expanded || event.song-request ? DesignTokens.selected
                                                        : event-touch.has-hover ? DesignTokens.subtle : DesignTokens.surface;
                                                    drop-shadow-offset-y: 2px;
                                                    drop-shadow-blur: 0px;
                                                    drop-shadow-color: #D8C1B2;
                                                    event-content := VerticalLayout {
                                                        property <bool> opened: parent.expanded;
                                                        padding: 10px;
                                                        spacing: 4px;
                                                        HorizontalLayout {
                                                            height: 18px;
                                                            spacing: 6px;
                                                            Label {
                                                                text: event.time;
                                                                font-size: 12px;
                                                                color: DesignTokens.muted;
                                                            }
                                                            Label {
                                                                horizontal-stretch: 1;
                                                                text: event.meta == "" ? event.label : event.meta;
                                                                color: event.song-request ? DesignTokens.accent : DesignTokens.sub;
                                                                font-size: 12px;
                                                                overflow: elide;
                                                            }
                                                            Label {
                                                                text: event-content.opened ? "收起" : "详情";
                                                                color: DesignTokens.sub;
                                                                font-size: 12px;
                                                            }
                                                        }
                                                        Label { text: event.text; wrap: word-wrap; }
                                                        if event-content.opened : VerticalLayout {
                                                            padding-top: 4px;
                                                            spacing: 6px;
                                                            for stage in [
                                                                { title: "原始事件", value: event.raw == "" ? event.text : event.raw },
                                                                { title: "识别结果", value: event.recognition != "" ? event.recognition : (event.song-request ? event.text : "普通弹幕") },
                                                                { title: "规则命中", value: event.rule-hit },
                                                                { title: "最终动作", value: event.final-action == "" ? event.decision : event.final-action }
                                                            ] : HorizontalLayout {
                                                                spacing: 8px;
                                                                Hint { width: 50px; text: stage.title; vertical-alignment: top; }
                                                                Hint {
                                                                    horizontal-stretch: 1;
                                                                    text: stage.value == "" ? "未记录" : stage.value;
                                                                    color: DesignTokens.ink;
                                                                    wrap: char-wrap;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    event-touch := TouchArea {
                                                        mouse-cursor: pointer;
                                                        clicked => { event-list.expanded-event = parent.expanded ? "" : parent.event-key; }
                                                    }
                                                }
                                            }
                                        }
                                        ToggleField {
                                            controlled: true; label: "仅看点歌指令";
                                            checked: root.requests-only;
                                            toggled => {
                                                root.requests-only = !root.requests-only;
                                                event-list.expanded-event = "";
                                                event-list.content-y = 0px;
                                            }
                                        }
                                        ActionButton {
                                            label: "全部弹幕事件 →";
                                            quiet: true;
                                            compact: true;
                                            horizontal-stretch: 1;
                                            clicked => { root.tab = 9; }
                                        }
                                    }
                                    if root.dock-view == 2 : VerticalLayout {
                                        spacing: 10px;
                                        DockPreview { vertical-stretch: 1; }
                                        ActionButton { label: "编辑叠层"; clicked => { root.tab = 7; } }
                                    }
                                }
                                if !root.overlay-hidden && (root.dock-view == 2 || (root.dock-view == 0 && root.pending-count == 0)) : result-card := Rectangle {
                                    x: 15px;
                                    width: parent.width - 30px;
                                    height: 68px;
                                    y: parent.height - self.height - (root.result-shown ? 67px : 54px);
                                    opacity: root.result-shown ? 1 : 0;
                                    animate y, opacity { duration: 240ms; easing: ease-out; }
                                    border-radius: 18px;
                                    border-width: 2px;
                                    border-color: DesignTokens.cocoa;
                                    background: root.result-status == "success" ? DesignTokens.mint : root.result-status == "pending" ? DesignTokens.butter : DesignTokens.pink-soft;
                                    drop-shadow-offset-y: 3px;
                                    drop-shadow-blur: 0px;
                                    drop-shadow-color: DesignTokens.cocoa;
                                    private property <color> tint: root.result-status == "success" ? #2F6F57 : root.result-status == "pending" ? #7A5A12 : DesignTokens.danger;
                                    VerticalLayout {
                                        padding: 10px;
                                        padding-left: 14px;
                                        padding-right: 14px;
                                        spacing: 3px;
                                        Label { text: root.result-caption; color: result-card.tint; font-weight: 700; overflow: elide; }
                                        Hint { text: root.result-detail; color: DesignTokens.ink; wrap: no-wrap; overflow: elide; }
                                    }
                                }
                            }
                        }
                    }
                    if root.tab == 12 : Rectangle {
                        vertical-stretch: 1;
                        min-height: 0px;
                        background: transparent;
                        VerticalLayout {
                            spacing: 12px;
                            Rectangle {
                                border-radius: 22px;
                                border-width: 2px;
                                border-color: DesignTokens.cocoa;
                                background: DesignTokens.paper;
                                drop-shadow-offset-y: 3px;
                                drop-shadow-blur: 0px;
                                drop-shadow-color: DesignTokens.cocoa;
                                HorizontalLayout {
                                    padding: 12px;
                                    spacing: 8px;
                                    SectionTitle { text: "待审核点歌" + " · " + root.pending-count; vertical-alignment: center; }
                                    Hint { text: "按接收顺序排列 · F6 / F7 只处理最早一条"; horizontal-stretch: 1; wrap: no-wrap; overflow: elide; }
                                    ActionButton { label: "点歌规则"; quiet: true; compact: true; clicked => { root.tab = 5; } }
                                    ActionButton { label: "点歌记录"; selected: true; compact: true; clicked => { root.open-records(); } }
                                }
                            }
                            Rectangle {
                                vertical-stretch: 1;
                                min-height: 0px;
                                border-radius: 26px;
                                border-width: 2px;
                                border-color: DesignTokens.cocoa;
                                background: DesignTokens.paper;
                                drop-shadow-offset-y: 5px;
                                drop-shadow-blur: 0px;
                                drop-shadow-color: DesignTokens.cocoa;
                                VerticalLayout {
                                    padding: 14px;
                                    spacing: 8px;
                                    Rectangle {
                                        height: 34px;
                                        border-radius: 17px;
                                        border-width: 1.5px;
                                        border-color: DesignTokens.line;
                                        background: DesignTokens.subtle;
                                        HorizontalLayout {
                                            padding-left: 14px;
                                            padding-right: 14px;
                                            spacing: 12px;
                                            Hint { text: "顺序"; width: 36px; font-weight: 700; }
                                            Hint { text: "歌曲 / 类型"; horizontal-stretch: 1; preferred-width: 0px; font-weight: 700; }
                                            Hint { text: "点歌观众 / 粉丝牌"; horizontal-stretch: 1; preferred-width: 0px; font-weight: 700; }
                                            Hint { text: "来源 / 规则提示"; horizontal-stretch: 1; preferred-width: 0px; font-weight: 700; }
                                            Hint { text: "审核操作"; horizontal-alignment: center; width: 184px; font-weight: 700; }
                                        }
                                    }
                                    if root.pending-count == 0 : VerticalLayout {
                                        vertical-stretch: 1;
                                        alignment: center;
                                        spacing: 8px;
                                        Label {
                                            text: !root.accepting ? "已暂停接收点歌" : "没有待审核的点歌";
                                            font-family: "ZCOOL KuaiLe";
                                            font-size: 22px;
                                            horizontal-alignment: center;
                                        }
                                        Hint {
                                            text: !root.accepting ? "在顶栏恢复接收后，观众可以继续点歌。" : root.setting-review-enabled ? "需要审核的请求会自动出现在这里。" : "审核已关闭，符合规则的点歌会直接入队。";
                                            horizontal-alignment: center;
                                            wrap: word-wrap;
                                        }
                                    }
                                    if root.pending-count > 0 : ScrollView {
                                        vertical-stretch: 1;
                                        min-height: 0px;
                                        horizontal-scrollbar-policy: always-off;
                                        content-width: self.visible-width;
                                        VerticalLayout {
                                            alignment: start;
                                            spacing: 8px;
                                            for req[i] in root.pending-model : Rectangle {
                                                height: 84px;
                                                border-radius: 18px;
                                                border-width: 1.5px;
                                                border-color: i == 0 ? DesignTokens.cocoa : DesignTokens.line;
                                                background: i == 0 ? DesignTokens.pink-soft : DesignTokens.surface;
                                                drop-shadow-offset-y: i == 0 ? 3px : 2px;
                                                drop-shadow-blur: 0px;
                                                drop-shadow-color: i == 0 ? DesignTokens.cocoa : #D8C1B2;
                                                HorizontalLayout {
                                                    padding-left: 12px;
                                                    padding-right: 10px;
                                                    spacing: 12px;
                                                    Rectangle {
                                                        width: 32px;
                                                        height: 32px;
                                                        border-radius: 16px;
                                                        border-width: 1.5px;
                                                        border-color: DesignTokens.cocoa;
                                                        background: i == 0 ? DesignTokens.pink : DesignTokens.subtle;
                                                        Text {
                                                            text: i < 9 ? "0" + (i + 1) : "" + (i + 1);
                                                            font-family: "Consolas";
                                                            font-size: 11px;
                                                            font-weight: 700;
                                                            color: DesignTokens.cocoa;
                                                            horizontal-alignment: center;
                                                            vertical-alignment: center;
                                                        }
                                                    }
                                                    VerticalLayout {
                                                        horizontal-stretch: 1;
                                                        preferred-width: 0px;
                                                        min-width: 0px;
                                                        spacing: 4px;
                                                        alignment: center;
                                                        SongTitle {
                                                            text: req.title;
                                                            copyable: req.is-song;
                                                            font-size: 15px;
                                                            tint: i == 0 ? DesignTokens.accent : DesignTokens.ink;
                                                        }
                                                        Hint { text: req.kind; font-size: 11px; }
                                                    }
                                                    VerticalLayout {
                                                        horizontal-stretch: 1;
                                                        preferred-width: 0px;
                                                        min-width: 0px;
                                                        spacing: 4px;
                                                        alignment: center;
                                                        Label { text: req.nick; overflow: elide; font-size: 12px; }
                                                        Hint { text: req.badge == "" ? "未显示粉丝牌" : req.badge; wrap: no-wrap; overflow: elide; font-size: 11px; }
                                                    }
                                                    VerticalLayout {
                                                        horizontal-stretch: 1;
                                                        preferred-width: 0px;
                                                        min-width: 0px;
                                                        spacing: 4px;
                                                        alignment: center;
                                                        Label { text: req.meta; overflow: elide; font-size: 12px; }
                                                        Hint { text: req.flags == "" ? "待人工审核" : req.flags; color: req.flags == "" ? DesignTokens.muted : #b45309; font-size: 11px; }
                                                    }
                                                    VerticalLayout {
                                                        width: 184px;
                                                        alignment: center;
                                                        HorizontalLayout {
                                                            spacing: 8px;
                                                            ActionButton {
                                                                width: 88px;
                                                                label: "通过";
                                                                action-id: req.request-id;
                                                                primary: i == 0;
                                                                selected: i != 0;
                                                                key-label: i == 0 && !root.hotkeys-disabled ? root.active-key-f6 : "";
                                                                clicked => { root.approve-requested(req.request-id); }
                                                            }
                                                            ActionButton {
                                                                width: 88px;
                                                                label: "拒绝";
                                                                action-id: req.request-id;
                                                                danger: true;
                                                                key-label: i == 0 && !root.hotkeys-disabled ? root.active-key-f7 : "";
                                                                clicked => { root.reject-requested(req.request-id); }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if root.tab == 9 : Rectangle {
                        vertical-stretch: 1;
                        min-height: 0px;
                        background: transparent;
                        VerticalLayout {
                            spacing: 12px;
                            Rectangle {
                                border-radius: 22px;
                                border-width: 2px;
                                border-color: DesignTokens.cocoa;
                                background: DesignTokens.paper;
                                drop-shadow-offset-y: 3px;
                                drop-shadow-blur: 0px;
                                drop-shadow-color: DesignTokens.cocoa;
                                VerticalLayout {
                                    padding: 12px;
                                    spacing: 10px;
                                    HorizontalLayout {
                                        height: 32px;
                                        spacing: 10px;
                                        SectionTitle {
                                            text: "弹幕事件 · " + root.all-danmaku-event.length;
                                            vertical-alignment: center;
                                        }
                                        Hint {
                                            text: "原始记录按时间倒序；四阶段按 requestId 关联";
                                            horizontal-stretch: 1;
                                            wrap: no-wrap;
                                            overflow: elide;
                                        }
                                        Rectangle {
                                            height: 28px;
                                            width: status-pill-text.preferred-width + 28px;
                                            border-radius: 14px;
                                            border-width: 1.5px;
                                            border-color: DesignTokens.cocoa;
                                            background: root.danmaku-connected ? DesignTokens.mint : DesignTokens.butter;
                                            status-pill-text := Label {
                                                text: root.danmaku-status-label;
                                                font-size: 11px;
                                                font-weight: 700;
                                                color: DesignTokens.cocoa;
                                                horizontal-alignment: center;
                                                max-width: 220px;
                                                overflow: elide;
                                            }
                                        }
                                    }
                                    Rectangle {
                                        height: 36px;
                                        border-radius: 18px;
                                        border-width: 1.5px;
                                        border-color: DesignTokens.line;
                                        background: DesignTokens.subtle;
                                        HorizontalLayout {
                                            padding: 4px;
                                            spacing: 3px;
                                            for filter[index] in [
                                                { value: "all", caption: "全部" },
                                                { value: "request", caption: "点歌" },
                                                { value: "blocked", caption: "规则拦截" },
                                                { value: "auto", caption: "自动通过" },
                                                { value: "review", caption: "待人工" },
                                                { value: "queued", caption: "已入队" },
                                                { value: "rejected", caption: "已拒绝" },
                                                { value: "connection", caption: "连接异常" }
                                            ] : Rectangle {
                                                horizontal-stretch: 1;
                                                border-radius: 14px;
                                                border-width: 1.5px;
                                                border-color: root.danmaku-filter == filter.value ? DesignTokens.cocoa : transparent;
                                                background: root.danmaku-filter == filter.value ? DesignTokens.paper
                                                    : danmaku-filter-touch.has-hover ? DesignTokens.selected : transparent;
                                                accessible-role: button;
                                                accessible-label: filter.caption;
                                                accessible-action-default => { danmaku-filter-touch.clicked(); }
                                                Label {
                                                    text: filter.value == "all" ? filter.caption + " " + root.all-danmaku-event.length : filter.caption;
                                                    font-size: 11px;
                                                    font-weight: root.danmaku-filter == filter.value ? 700 : 600;
                                                    color: root.danmaku-filter == filter.value ? DesignTokens.ink : DesignTokens.sub;
                                                    horizontal-alignment: center;
                                                    overflow: elide;
                                                }
                                                danmaku-filter-touch := TouchArea {
                                                    mouse-cursor: pointer;
                                                    clicked => {
                                                        root.danmaku-filter = filter.value;
                                                        full-events.content-y = 0px;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    HorizontalLayout {
                                        spacing: 8px;
                                        TextField {
                                            horizontal-stretch: 1;
                                            min-width: 0px;
                                            search: true;
                                            text <=> root.danmaku-search;
                                            placeholder: "搜索昵称 / 原文 / 歌名 / 请求 ID";
                                            edited => { full-events.content-y = 0px; }
                                        }
                                        ToggleField {
                                            width: 152px;
                                            controlled: true;
                                            label: "仅看点歌请求";
                                            checked: root.requests-only;
                                            toggled => {
                                                root.requests-only = !root.requests-only;
                                                full-events.content-y = 0px;
                                            }
                                        }
                                        ActionButton {
                                            label: "待审核 " + root.pending-count + " →";
                                            selected: root.pending-count > 0;
                                            clicked => { root.tab = 12; }
                                        }
                                    }
                                }
                            }
                            if root.danmaku-filter != "all" || root.danmaku-search != "" || root.requests-only : HorizontalLayout {
                                height: 28px;
                                spacing: 8px;
                                Hint {
                                    text: root.danmaku-search != "" ? "搜索：" + root.danmaku-search
                                        : root.danmaku-filter == "connection" ? "当前连接状态：" + (root.danmaku-state == "" ? "未记录" : root.danmaku-state)
                                        : "仅显示符合当前筛选的弹幕事件";
                                    horizontal-stretch: 1;
                                    overflow: elide;
                                    wrap: no-wrap;
                                }
                                ActionButton {
                                    label: "清除筛选";
                                    quiet: true;
                                    compact: true;
                                    clicked => {
                                        root.danmaku-filter = "all";
                                        root.danmaku-search = "";
                                        root.requests-only = false;
                                    }
                                }
                            }
                            Rectangle {
                                vertical-stretch: 1;
                                min-height: 0px;
                                border-radius: 24px;
                                border-width: 2px;
                                border-color: DesignTokens.cocoa;
                                background: DesignTokens.paper;
                                drop-shadow-offset-y: 4px;
                                drop-shadow-blur: 0px;
                                drop-shadow-color: DesignTokens.cocoa;
                                VerticalLayout {
                                    padding: 12px;
                                    spacing: 10px;
                                    HorizontalLayout {
                                        height: 26px;
                                        spacing: 8px;
                                        SectionTitle { text: "事件流"; vertical-alignment: center; }
                                        Hint { text: root.danmaku-event-model.length + " 条"; }
                                        Rectangle { horizontal-stretch: 1; }
                                        Hint { text: "点歌 / 挂起·恢复 / 普通弹幕同流，来源可区分"; wrap: no-wrap; overflow: elide; }
                                    }
                                    Rectangle {
                                        height: 32px;
                                        border-radius: 16px;
                                        border-width: 1.5px;
                                        border-color: DesignTokens.line;
                                        background: DesignTokens.subtle;
                                        HorizontalLayout {
                                            padding-left: 14px;
                                            padding-right: 14px;
                                            spacing: 14px;
                                            for stage in ["原始事件", "识别结果", "规则命中", "最终动作"] : Hint {
                                                text: stage;
                                                color: DesignTokens.sub;
                                                font-size: 10px;
                                                preferred-width: 0px;
                                                horizontal-stretch: stage == "原始事件" ? 4 : 3;
                                            }
                                        }
                                    }
                                    if root.danmaku-event-model.length == 0 : VerticalLayout {
                                        vertical-stretch: 1;
                                        alignment: center;
                                        spacing: 8px;
                                        Label {
                                            text: root.danmaku-search != "" ? "没有匹配的弹幕"
                                                : root.requests-only ? "暂无点歌指令"
                                                : root.danmaku-filter == "connection" ? "暂无连接异常事件"
                                                : "暂无弹幕事件";
                                            font-family: "ZCOOL KuaiLe";
                                            font-size: 22px;
                                            horizontal-alignment: center;
                                        }
                                        Hint {
                                            text: root.danmaku-search != "" ? "换个关键词，或清除搜索条件"
                                                : root.requests-only ? "关闭「仅看点歌请求」可查看普通弹幕"
                                                : root.danmaku-filter == "connection" ? "当前弹幕状态：" + (root.danmaku-state == "" ? "未记录" : root.danmaku-state)
                                                : "收到弹幕后，会在这里显示四阶段处理过程";
                                            horizontal-alignment: center;
                                            wrap: word-wrap;
                                        }
                                        if root.danmaku-filter != "all" || root.danmaku-search != "" || root.requests-only : ActionButton {
                                            label: "清除筛选";
                                            selected: true;
                                            clicked => {
                                                root.danmaku-filter = "all";
                                                root.danmaku-search = "";
                                                root.requests-only = false;
                                            }
                                        }
                                    }
                                    full-events := ScrollView {
                                        visible: root.danmaku-event-model.length > 0;
                                        vertical-stretch: root.danmaku-event-model.length > 0 ? 1 : 0;
                                        min-height: 0px;
                                        horizontal-scrollbar-policy: always-off;
                                        content-width: self.visible-width;
                                        VerticalLayout {
                                            alignment: start;
                                            spacing: 8px;
                                            for ev in root.danmaku-event-model : Rectangle {
                                                border-radius: 18px;
                                                border-width: 2px;
                                                border-color: ev.song-request ? DesignTokens.cocoa : DesignTokens.line;
                                                background: ev.is-rejected ? DesignTokens.pink-soft
                                                    : ev.is-needs-review ? #FFF9E6
                                                    : ev.is-queued ? #F4FBF7
                                                    : ev.song-request ? DesignTokens.selected : DesignTokens.surface;
                                                drop-shadow-offset-y: ev.song-request ? 2px : 0px;
                                                drop-shadow-blur: 0px;
                                                drop-shadow-color: ev.song-request ? DesignTokens.cocoa : transparent;
                                                HorizontalLayout {
                                                    padding: 12px;
                                                    spacing: 14px;
                                                    VerticalLayout {
                                                        preferred-width: 0px;
                                                        min-width: 0px;
                                                        horizontal-stretch: 4;
                                                        alignment: start;
                                                        spacing: 6px;
                                                        HorizontalLayout {
                                                            height: 24px;
                                                            spacing: 6px;
                                                            Label {
                                                                text: ev.time;
                                                                font-family: "Consolas";
                                                                font-size: 11px;
                                                                color: DesignTokens.muted;
                                                            }
                                                            Rectangle {
                                                                width: ev-badge.preferred-width + 18px;
                                                                height: 22px;
                                                                border-radius: 11px;
                                                                border-width: 1.5px;
                                                                border-color: DesignTokens.cocoa;
                                                                background: ev.is-rejected ? DesignTokens.pink
                                                                    : ev.is-needs-review ? DesignTokens.butter
                                                                    : ev.is-auto-approved ? DesignTokens.mint
                                                                    : ev.is-blocked ? #FFD9E3 : DesignTokens.lilac;
                                                                ev-badge := Text {
                                                                    text: ev.label;
                                                                    font-family: "Microsoft YaHei UI";
                                                                    font-size: 10px;
                                                                    font-weight: 700;
                                                                    color: DesignTokens.cocoa;
                                                                    horizontal-alignment: center;
                                                                    vertical-alignment: center;
                                                                }
                                                            }
                                                            Hint {
                                                                text: ev.meta;
                                                                horizontal-stretch: 1;
                                                                min-width: 0px;
                                                                wrap: no-wrap;
                                                                overflow: elide;
                                                            }
                                                        }
                                                        Label {
                                                            text: ev.raw == "" ? ev.text : ev.raw;
                                                            wrap: char-wrap;
                                                            font-weight: 700;
                                                            font-size: 14px;
                                                        }
                                                        if ev.is-blocked : Hint { text: ev.rule-hit == "" ? "规则拦截" : ev.rule-hit; color: #A05602; font-weight: 700; }
                                                    }
                                                    for value[j] in [ev.recognition, ev.rule-hit, ev.final-action == "" ? ev.decision : ev.final-action] : VerticalLayout {
                                                        preferred-width: 0px;
                                                        min-width: 0px;
                                                        horizontal-stretch: 3;
                                                        alignment: center;
                                                        spacing: 4px;
                                                        Hint {
                                                            text: j == 0 ? "识别结果" : j == 1 ? "规则命中" : "最终动作";
                                                            color: DesignTokens.muted;
                                                            font-size: 10px;
                                                        }
                                                        Label {
                                                            text: value == "" ? "未记录" : value;
                                                            vertical-alignment: center;
                                                            wrap: char-wrap;
                                                            color: j == 2 && ev.song-request ? DesignTokens.accent : DesignTokens.sub;
                                                            font-weight: j == 2 ? 700 : 400;
                                                            font-size: 12px;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if root.tab == 7 : OverlayEditor { vertical-stretch: 1; }
                    if root.tab == 1 : Rectangle {
                        background: DesignTokens.paper;
                        border-radius: 26px;
                        border-width: 2px;
                        border-color: DesignTokens.cocoa;
                        drop-shadow-offset-y: 5px;
                        drop-shadow-blur: 0px;
                        drop-shadow-color: DesignTokens.cocoa;
                        vertical-stretch: 1;
                        min-height: 0px;
                        VerticalLayout { padding: 20px; spacing: 16px;

                            HorizontalLayout {
                                height: 36px;
                                spacing: 8px;
                                SectionTitle {
                                    text: "点歌处理记录";
                                    vertical-alignment: center;
                                    horizontal-stretch: 1;
                                }
                                ActionButton {
                                    label: root.records-origin == 2 ? "返回队列" : root.records-origin == 12 ? "返回审核" : "返回导播台";
                                    quiet: true;
                                    clicked => { root.tab = root.records-origin; }
                                }
                                ActionButton {
                                    label: "去审核";
                                    primary: root.workflow-pending-count > 0;
                                    clicked => {
                                        root.tab = 12;
                                    }
                                }
                            }

                            Rectangle {
                                height: 36px;
                                background: DesignTokens.subtle;
                                border-radius: 12px;
                                HorizontalLayout {
                                    padding: 4px;
                                    spacing: 4px;
                                    for filter in [
                                        { value: "all", caption: "全部" },
                                        { value: "pending", caption: "待处理 " + root.workflow-pending-count },
                                        { value: "accepted", caption: "已入队 " + root.workflow-accepted-count },
                                        { value: "playing", caption: "播放中 " + root.workflow-playing-count },
                                        { value: "completed", caption: "已完成 " + root.workflow-completed-count },
                                        { value: "failed", caption: "失败 " + root.workflow-failed-count },
                                        { value: "skipped", caption: "已跳过 " + root.workflow-skipped-count },
                                    ] : Rectangle {
                                        horizontal-stretch: 1;
                                        border-radius: 8px;
                                        background: root.workflow-filter == filter.value ? DesignTokens.surface
                                            : filter-touch.has-hover ? DesignTokens.hover : transparent;
                                        accessible-role: button;
                                        accessible-label: filter.caption;
                                        accessible-action-default => { filter-touch.clicked(); }
                                        Label {
                                            text: filter.caption;
                                            color: root.workflow-filter == filter.value ? DesignTokens.ink : DesignTokens.sub;
                                            font-weight: root.workflow-filter == filter.value ? 600 : 400;
                                            horizontal-alignment: center;
                                            overflow: elide;
                                        }
                                        filter-touch := TouchArea {
                                            mouse-cursor: pointer;
                                            clicked => {
                                                root.workflow-filter = filter.value;
                                                history-list.content-y = 0px;
                                            }
                                        }
                                    }
                                }
                            }

                            if root.workflow-model.length == 0 : Hint {
                                text: root.workflow-filter == "all" ? "收到点歌请求后，处理记录会显示在这里。"
                                    : "该状态暂无记录，选择“全部”查看所有记录。";
                                horizontal-alignment: center;
                                height: 80px;
                            }
                            history-list := ScrollView {
                                content-width: self.visible-width;
                                vertical-stretch: 1;
                                min-height: 0px;
                                horizontal-scrollbar-policy: always-off;
                                VerticalLayout {
                                    width: history-list.visible-width;
                                    alignment: start;
                                    spacing: 4px;
                                    for item in root.workflow-model : Rectangle {
                                        height: 60px;
                                        border-radius: 8px;
                                        background: item.current ? DesignTokens.selected
                                            : history-hover.has-hover ? DesignTokens.hover : DesignTokens.surface;
                                        history-hover := TouchArea { }
                                        HorizontalLayout {
                                            padding-left: 12px;
                                            padding-right: 12px;
                                            spacing: 16px;
                                            VerticalLayout {
                                                horizontal-stretch: 1;
                                                min-width: 0px;
                                                alignment: center;
                                                spacing: 4px;
                                                SongTitle {
                                                    text: item.title;
                                                    copyable: item.has-title;
                                                    font-weight: item.current ? 600 : 500;
                                                    tint: item.current ? DesignTokens.accent : DesignTokens.ink;
                                                    overflow: elide;
                                                }
                                                Hint {
                                                    text: (item.nick != "" ? item.nick + " · " : "") + item.source + " · " + item.requested;
                                                    wrap: no-wrap;
                                                    overflow: elide;
                                                }
                                            }
                                            VerticalLayout {
                                                width: parent.width * 0.36;
                                                alignment: center;
                                                spacing: 4px;
                                                Label {
                                                    text: item.status;
                                                    color: item.status-key == "playing" ? DesignTokens.live
                                                        : item.status-key == "failed" ? #b91c1c
                                                        : item.status-key == "pending" || item.status-key == "accepted" || item.status-key == "paused"
                                                            ? DesignTokens.accent : DesignTokens.sub;
                                                    font-weight: 600;
                                                    horizontal-alignment: right;
                                                    overflow: elide;
                                                }
                                                Hint {
                                                    text: item.reason == "" ? item.updated : item.reason;
                                                    horizontal-alignment: right;
                                                    wrap: no-wrap;
                                                    overflow: elide;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if root.tab == 3 : Rectangle {
                        vertical-stretch: 1;
                        min-height: 0px;
                        background: transparent;
                        VerticalLayout {
                            spacing: 12px;
                            Rectangle {
                                border-radius: 22px;
                                border-width: 2px;
                                border-color: DesignTokens.cocoa;
                                background: DesignTokens.paper;
                                drop-shadow-offset-y: 3px;
                                drop-shadow-blur: 0px;
                                drop-shadow-color: DesignTokens.cocoa;
                                VerticalLayout {
                                    padding: 12px;
                                    spacing: 8px;
                                    HorizontalLayout {
                                        height: 38px;
                                        spacing: 8px;
                                        TextField {
                                            horizontal-stretch: 1;
                                            min-width: 0px;
                                            text <=> root.library-query;
                                            search: true;
                                            placeholder: "搜索歌名、歌手或别名";
                                        }
                                        ActionButton {
                                            label: "添加曲目";
                                            icon: @image-url("styleb-icons/plus.svg");
                                            primary: true;
                                            clicked => {
                                                root.reset-library-form-requested();
                                                root.library-dialog = "edit";
                                            }
                                        }
                                        ActionButton {
                                            label: "批量导入";
                                            icon: @image-url("styleb-icons/export.svg");
                                            clicked => { root.library-dialog = "import"; }
                                        }
                                    }
                                    HorizontalLayout {
                                        height: 34px;
                                        spacing: 8px;
                                        Hint { text: "标签筛选"; color: DesignTokens.sub; font-weight: 700; }
                                        ScrollView {
                                            min-width: 0px;
                                            horizontal-stretch: 1;
                                            vertical-scrollbar-policy: always-off;
                                            HorizontalLayout {
                                                alignment: start;
                                                spacing: 6px;
                                                ActionButton {
                                                    label: "全部";
                                                    compact: true;
                                                    selected: root.library-tag == "" || root.library-tag == "全部";
                                                    clicked => { root.library-tag = ""; }
                                                }
                                                for tag in root.library-tag-options : Rectangle {
                                                    width: tag == "" || tag == "全部" ? 0px : max(56px, tag-label.preferred-width + 24px);
                                                    height: 30px;
                                                    clip: true;
                                                    border-radius: 15px;
                                                    border-width: 1.5px;
                                                    border-color: root.library-tag == tag ? DesignTokens.cocoa : DesignTokens.line;
                                                    background: root.library-tag == tag ? DesignTokens.selected
                                                        : tag-touch.has-hover ? DesignTokens.hover : DesignTokens.subtle;
                                                    tag-label := Text {
                                                        text: tag;
                                                        font-family: "Microsoft YaHei UI";
                                                        font-size: 12px;
                                                        font-weight: root.library-tag == tag ? 700 : 500;
                                                        color: root.library-tag == tag ? DesignTokens.accent : DesignTokens.sub;
                                                        horizontal-alignment: center;
                                                        vertical-alignment: center;
                                                    }
                                                    tag-touch := TouchArea {
                                                        mouse-cursor: pointer;
                                                        clicked => { root.library-tag = tag; }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Rectangle {
                                vertical-stretch: 1;
                                min-height: 0px;
                                border-radius: 26px;
                                border-width: 2px;
                                border-color: DesignTokens.cocoa;
                                background: DesignTokens.paper;
                                drop-shadow-offset-y: 5px;
                                drop-shadow-blur: 0px;
                                drop-shadow-color: DesignTokens.cocoa;
                                VerticalLayout {
                                    padding: 14px;
                                    spacing: 8px;
                                    HorizontalLayout {
                                        height: 30px;
                                        spacing: 8px;
                                        SectionTitle { text: "曲目清单"; vertical-alignment: center; }
                                        Rectangle {
                                            height: 24px;
                                            width: count-pill.preferred-width + 22px;
                                            border-radius: 12px;
                                            border-width: 1.5px;
                                            border-color: DesignTokens.cocoa;
                                            background: DesignTokens.butter;
                                            count-pill := Label {
                                                text: "曲库总数 " + root.library-count + " 首";
                                                font-size: 10px;
                                                font-weight: 700;
                                                color: DesignTokens.cocoa;
                                                horizontal-alignment: center;
                                            }
                                        }
                                        Rectangle {
                                            height: 24px;
                                            width: visible-pill.preferred-width + 22px;
                                            border-radius: 12px;
                                            border-width: 1.5px;
                                            border-color: DesignTokens.cocoa;
                                            background: DesignTokens.mint;
                                            visible-pill := Label {
                                                text: "筛选结果 " + root.library-model.length + " 首";
                                                font-size: 10px;
                                                font-weight: 700;
                                                color: DesignTokens.cocoa;
                                                horizontal-alignment: center;
                                            }
                                        }
                                        Rectangle { horizontal-stretch: 1; }
                                        Hint { text: "歌名上限 20 字"; }
                                    }
                                    Rectangle {
                                        height: 36px;
                                        background: DesignTokens.subtle;
                                        border-radius: 16px;
                                        border-width: 1.5px;
                                        border-color: DesignTokens.line;
                                        HorizontalLayout {
                                            x: 0px;
                                            width: library-scroll.visible-width;
                                            padding-left: 12px;
                                            padding-right: 12px;
                                            spacing: 12px;
                                            Hint { text: "歌名（含别名）"; width: parent.width * 0.19; vertical-alignment: center; font-weight: 700; }
                                            Hint { text: "歌手"; width: parent.width * 0.13; vertical-alignment: center; font-weight: 700; }
                                            Hint { text: "标签"; horizontal-stretch: 1; vertical-alignment: center; font-weight: 700; }
                                            Hint { text: "时长"; width: 54px; vertical-alignment: center; font-weight: 700; }
                                            Hint { text: "已唱次数"; width: 58px; vertical-alignment: center; font-weight: 700; }
                                            Hint { text: "操作"; width: 188px; vertical-alignment: center; horizontal-alignment: center; font-weight: 700; }
                                        }
                                    }
                                    library-scroll := ScrollView {
                                        vertical-stretch: 1;
                                        min-height: 0px;
                                        horizontal-scrollbar-policy: always-off;
                                        VerticalLayout {
                                            width: library-scroll.visible-width;
                                            alignment: start;
                                            spacing: 6px;
                                            if root.library-model.length == 0 : VerticalLayout {
                                                height: 140px;
                                                alignment: center;
                                                spacing: 6px;
                                                Label {
                                                    text: root.library-count == 0 ? "曲库为空" : "没有匹配的曲目";
                                                    font-family: "ZCOOL KuaiLe";
                                                    font-size: 22px;
                                                    horizontal-alignment: center;
                                                }
                                                Hint {
                                                    text: root.library-count == 0 ? "添加曲目或批量导入歌曲" : "换个关键词或标签再试试";
                                                    horizontal-alignment: center;
                                                }
                                            }
                                            for song in root.library-model : Rectangle {
                                                height: 58px;
                                                border-radius: 16px;
                                                border-width: 1.5px;
                                                border-color: song.selected ? DesignTokens.cocoa : DesignTokens.line;
                                                background: song.selected ? DesignTokens.selected
                                                    : library-row-touch.has-hover ? DesignTokens.hover : DesignTokens.surface;
                                                drop-shadow-offset-y: song.selected ? 3px : 2px;
                                                drop-shadow-blur: 0px;
                                                drop-shadow-color: song.selected ? DesignTokens.cocoa : #D8C1B2;
                                                library-row-touch := TouchArea {
                                                    double-clicked => {
                                                        root.edit-library-requested(song.id);
                                                        root.library-dialog = "edit";
                                                    }
                                                }
                                                HorizontalLayout {
                                                    padding-left: 12px;
                                                    padding-right: 8px;
                                                    spacing: 12px;
                                                    VerticalLayout {
                                                        width: parent.width * 0.19;
                                                        alignment: center;
                                                        spacing: 2px;
                                                        SongTitle { text: song.title; font-size: 14px; }
                                                        if song.aliases != "" : Hint { text: song.aliases; overflow: elide; wrap: no-wrap; font-size: 10px; }
                                                    }
                                                    Label {
                                                        width: parent.width * 0.13;
                                                        text: song.artist == "" ? "—" : song.artist;
                                                        vertical-alignment: center;
                                                        overflow: elide;
                                                        font-size: 12px;
                                                    }
                                                    Label {
                                                        horizontal-stretch: 1;
                                                        min-width: 0px;
                                                        text: song.tags;
                                                        color: DesignTokens.sub;
                                                        vertical-alignment: center;
                                                        overflow: elide;
                                                        font-size: 11px;
                                                    }
                                                    Label {
                                                        width: 54px;
                                                        text: song.duration == "" ? "—" : song.duration;
                                                        font-family: "Consolas";
                                                        vertical-alignment: center;
                                                        overflow: elide;
                                                        font-size: 11px;
                                                    }
                                                    Label {
                                                        width: 58px;
                                                        text: song.sung == "" ? "0" : song.sung;
                                                        font-family: "Consolas";
                                                        vertical-alignment: center;
                                                        overflow: elide;
                                                        font-size: 11px;
                                                    }
                                                    HorizontalLayout {
                                                        width: 188px;
                                                        alignment: center;
                                                        spacing: 4px;
                                                        ActionButton {
                                                            width: 80px;
                                                            label: "加入队列";
                                                            action-id: song.id;
                                                            compact: true;
                                                            primary: true;
                                                            clicked => { root.queue-song(song.id, song.title); }
                                                        }
                                                        ActionButton {
                                                            label: "编辑";
                                                            compact: true;
                                                            width: 48px;
                                                            clicked => {
                                                                root.edit-library-requested(song.id);
                                                                root.library-dialog = "edit";
                                                            }
                                                        }
                                                        ActionButton {
                                                            label: "删除";
                                                            compact: true;
                                                            width: 48px;
                                                            danger: true;
                                                            clicked => {
                                                                root.library-delete-id = song.id;
                                                                root.library-delete-title = song.title;
                                                                root.library-dialog = "delete";
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    Hint {
                                        text: "曲库小助手：点歌名复制完整标题 · 双击曲目可编辑 · 旧长标题保留原名只允许改其他字段";
                                        font-size: 10px;
                                        overflow: elide;
                                        wrap: no-wrap;
                                    }
                                }
                            }
                        }
                    }
                    if root.tab == 10 || root.tab == 11 || root.tab == 13 : VerticalLayout {
                        vertical-stretch: 1;
                        min-height: 0px;
                        spacing: 12px;

                        if root.tab != 11 : ScrollView {
                            vertical-stretch: 1;
                            min-height: 0px;
                            horizontal-scrollbar-policy: always-off;
                            content-width: self.visible-width;
                            VerticalLayout {
                            spacing: 12px;
                            Rectangle {
                                height: 38px;
                                border-radius: 19px;
                                border-width: 2px;
                                border-color: DesignTokens.cocoa;
                                background: DesignTokens.paper;
                                drop-shadow-offset-y: 2px;
                                drop-shadow-blur: 0px;
                                drop-shadow-color: DesignTokens.cocoa;
                                HorizontalLayout {
                                    padding-left: 12px;
                                    padding-right: 12px;
                                    spacing: 8px;
                                    Label { text: "统计范围"; font-weight: 700; }
                                    Rectangle {
                                        height: 26px;
                                        width: scope-text.preferred-width + 24px;
                                        border-radius: 13px;
                                        border-width: 1.5px;
                                        border-color: DesignTokens.cocoa;
                                        background: DesignTokens.selected;
                                        scope-text := Text {
                                            text: "本场复盘 + 本周 + 跨场累计";
                                            font-family: "Microsoft YaHei UI";
                                            font-size: 11px;
                                            font-weight: 700;
                                            color: DesignTokens.cocoa;
                                            horizontal-alignment: center;
                                            vertical-alignment: center;
                                        }
                                    }
                                    Hint {
                                        text: root.stats-week-label + (root.stats-week-range == "" ? "" : " · " + root.stats-week-range);
                                        horizontal-stretch: 1;
                                        wrap: no-wrap;
                                        overflow: elide;
                                    }
                                    Hint { text: root.stats-session-count + " 场"; }
                                }
                            }
                            if root.stats-error != "" : Rectangle {
                                border-radius: 16px;
                                border-width: 2px;
                                border-color: #A05602;
                                background: #FFF3D8;
                                VerticalLayout {
                                    padding: 10px;
                                    spacing: 3px;
                                    Label { text: "统计读取失败 · 保留上次有效数据"; font-weight: 700; color: #7A5A12; }
                                    Hint { text: root.stats-error; wrap: word-wrap; color: #7A5A12; }
                                }
                            }
                            HorizontalLayout {
                                height: 112px;
                                spacing: 12px;
                                MetricCard {
                                    horizontal-stretch: 1;
                                    caption: "点歌请求总数";
                                    value: root.stats-has-data ? root.stats-total-requests-text : "—";
                                    note: "跨 " + root.stats-session-count + " 场 · 本周 " + root.stats-weekly-requests + " 次";
                                    tint: DesignTokens.butter;
                                    accent: DesignTokens.ink;
                                    icon: @image-url("styleb-icons/note.svg");
                                }
                                MetricCard {
                                    horizontal-stretch: 1;
                                    caption: "已唱数量";
                                    value: root.stats-has-data ? root.stats-total-sung : "—";
                                    note: "跨场累计已唱 · 手动加歌只计入已唱";
                                    tint: DesignTokens.mint;
                                    accent: DesignTokens.ink;
                                    icon: @image-url("styleb-icons/heart.svg");
                                }
                                MetricCard {
                                    horizontal-stretch: 1;
                                    caption: "终态完成率";
                                    value: root.stats-has-data ? root.stats-cumulative-completion : "—";
                                    note: "跨场累计 · 完成 ÷（完成+拒绝+失败+跳过）";
                                    tint: DesignTokens.pink-soft;
                                    accent: DesignTokens.accent;
                                    icon: @image-url("styleb-icons/check.svg");
                                }
                                MetricCard {
                                    horizontal-stretch: 1;
                                    caption: "本周速览";
                                    value: root.stats-has-data ? root.stats-weekly-requests + " 次" : "—";
                                    note: "本周已唱 " + root.stats-weekly-sung + " 首";
                                    tint: DesignTokens.lilac;
                                    accent: DesignTokens.ink;
                                    icon: @image-url("styleb-icons/clock.svg");
                                }
                            }
                            Card {
                                HorizontalLayout {
                                    height: 28px;
                                    spacing: 10px;
                                    SectionTitle { text: "本场复盘"; }
                                    Rectangle {
                                        height: 24px;
                                        width: review-scope.preferred-width + 22px;
                                        border-radius: 12px;
                                        border-width: 1.5px;
                                        border-color: DesignTokens.cocoa;
                                        background: DesignTokens.selected;
                                        review-scope := Text {
                                            text: "本场 · " + root.session-id;
                                            font-family: "Consolas";
                                            font-size: 10px;
                                            font-weight: 700;
                                            color: DesignTokens.cocoa;
                                            horizontal-alignment: center;
                                            vertical-alignment: center;
                                        }
                                    }
                                    Hint {
                                        text: root.stats-week-label + (root.stats-week-range == "" ? "" : " · " + root.stats-week-range);
                                        horizontal-stretch: 1;
                                        wrap: no-wrap;
                                        overflow: elide;
                                    }
                                    Hint { text: "累计点歌 " + root.stats-total-requests-text + " 次 · 已唱 " + root.stats-total-sung + " 首"; }
                                }
                                HorizontalLayout {
                                    spacing: 6px;
                                    for item[index] in [
                                        { caption: "总请求", amount: root.stats-review-total },
                                        { caption: "已完成", amount: root.stats-review-completed },
                                        { caption: "未结束", amount: root.stats-review-open },
                                        { caption: "拒绝", amount: root.stats-review-rejected },
                                        { caption: "失败", amount: root.stats-review-failed },
                                        { caption: "跳过", amount: root.stats-review-skipped },
                                        { caption: "终态完成率", amount: root.stats-review-completion }
                                    ] : Rectangle {
                                        horizontal-stretch: 1;
                                        height: 62px;
                                        border-radius: 15px;
                                        border-width: 1.5px;
                                        border-color: index == 6 ? DesignTokens.cocoa : DesignTokens.line;
                                        background: index == 6 ? DesignTokens.selected : DesignTokens.subtle;
                                        VerticalLayout {
                                            padding-top: 8px;
                                            padding-bottom: 6px;
                                            padding-left: 6px;
                                            padding-right: 6px;
                                            alignment: center;
                                            spacing: 2px;
                                            Hint { text: item.caption; font-size: 10px; horizontal-alignment: center; }
                                            Text {
                                                text: item.amount;
                                                font-family: "ZCOOL KuaiLe";
                                                font-size: 20px;
                                                color: DesignTokens.ink;
                                                horizontal-alignment: center;
                                                vertical-alignment: center;
                                                overflow: elide;
                                            }
                                        }
                                    }
                                }
                                HorizontalLayout {
                                    spacing: 10px;
                                    Hint { text: "跨场累计复盘"; color: DesignTokens.accent; font-weight: 700; }
                                    Hint {
                                        text: "总请求 " + root.stats-cumulative-total + " · 已完成 " + root.stats-cumulative-completed
                                            + " · 未结束 " + root.stats-cumulative-open + " · 拒绝 " + root.stats-cumulative-rejected
                                            + " · 失败 " + root.stats-cumulative-failed + " · 跳过 " + root.stats-cumulative-skipped
                                            + " · 终态完成率 " + root.stats-cumulative-completion;
                                        horizontal-stretch: 1;
                                        wrap: no-wrap;
                                        overflow: elide;
                                    }
                                }
                            }
                            HorizontalLayout {
                                height: max(284px, root.height - 430px);
                                spacing: 14px;
                                Rectangle {
                                    horizontal-stretch: 1;
                                    min-width: 0px;
                                    background: DesignTokens.paper;
                                    border-radius: 26px;
                                    border-width: 2px;
                                    border-color: DesignTokens.cocoa;
                                    drop-shadow-offset-y: 5px;
                                    drop-shadow-blur: 0px;
                                    drop-shadow-color: DesignTokens.cocoa;
                                    VerticalLayout {
                                        padding: 16px;
                                        spacing: 10px;
                                        HorizontalLayout {
                                            SectionTitle { text: "热门歌曲排行"; horizontal-stretch: 1; }
                                            Hint { text: root.stats-ranked-songs.length + " 首"; }
                                        }
                                        HorizontalLayout {
                                            spacing: 6px;
                                            for category[i] in ["本周歌曲", "累计歌曲"] : ActionButton {
                                                label: category;
                                                compact: true;
                                                selected: root.stats-song-range == i;
                                                horizontal-stretch: 1;
                                                clicked => { root.stats-song-range = i; }
                                            }
                                        }
                                        ScrollView {
                                            vertical-stretch: 1;
                                            min-height: 0px;
                                            horizontal-scrollbar-policy: always-off;
                                            content-width: self.visible-width;
                                            VerticalLayout {
                                                alignment: start;
                                                spacing: 8px;
                                                if root.stats-ranked-songs.length == 0 : Hint {
                                                    text: root.stats-song-range == 0 ? "本周暂无点歌记录" : "暂无点歌记录";
                                                    height: 72px;
                                                    horizontal-alignment: center;
                                                }
                                                for song in root.stats-ranked-songs : Rectangle {
                                                    height: 68px;
                                                    border-radius: 16px;
                                                    border-width: 1.5px;
                                                    border-color: DesignTokens.line;
                                                    background: DesignTokens.surface;
                                                    drop-shadow-offset-y: 2px;
                                                    drop-shadow-blur: 0px;
                                                    drop-shadow-color: #D8C1B2;
                                                    VerticalLayout {
                                                        padding-left: 10px;
                                                        padding-right: 10px;
                                                        padding-top: 6px;
                                                        padding-bottom: 6px;
                                                        alignment: center;
                                                        spacing: 4px;
                                                        HorizontalLayout {
                                                            spacing: 6px;
                                                            Hint { text: song.index; width: 30px; font-family: "Consolas"; color: DesignTokens.accent; font-weight: 700; }
                                                            SongTitle {
                                                                text: song.title;
                                                                font-weight: 700;
                                                                horizontal-stretch: 1;
                                                                overflow: elide;
                                                                min-width: 0px;
                                                                font-size: 14px;
                                                            }
                                                            Label { text: song.value; font-weight: 600; font-size: 11px; }
                                                        }
                                                        HorizontalLayout {
                                                            padding-left: 36px;
                                                            spacing: 8px;
                                                            Rectangle {
                                                                height: 8px;
                                                                horizontal-stretch: 1;
                                                                border-radius: 4px;
                                                                background: #FFF0E2;
                                                                border-width: 1px;
                                                                border-color: DesignTokens.line;
                                                                Rectangle {
                                                                    width: parent.width * song.ratio;
                                                                    height: 100%;
                                                                    background: song.accent ? DesignTokens.accent : DesignTokens.pink;
                                                                    border-radius: 4px;
                                                                }
                                                            }
                                                            Hint { text: song.meta; font-size: 10px; }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                Rectangle {
                                    horizontal-stretch: 1;
                                    min-width: 0px;
                                    background: DesignTokens.paper;
                                    border-radius: 26px;
                                    border-width: 2px;
                                    border-color: DesignTokens.cocoa;
                                    drop-shadow-offset-y: 5px;
                                    drop-shadow-blur: 0px;
                                    drop-shadow-color: DesignTokens.cocoa;
                                    VerticalLayout {
                                        padding: 16px;
                                        spacing: 10px;
                                        HorizontalLayout {
                                            SectionTitle { text: "观众点歌排行"; horizontal-stretch: 1; }
                                            Hint { text: root.stats-fans-model.length + " 人"; }
                                        }
                                        Rectangle {
                                            height: 30px;
                                            border-radius: 15px;
                                            border-width: 1.5px;
                                            border-color: DesignTokens.cocoa;
                                            background: DesignTokens.selected;
                                            Text {
                                                text: "累计观众";
                                                font-family: "Microsoft YaHei UI";
                                                font-size: 12px;
                                                font-weight: 700;
                                                color: DesignTokens.accent;
                                                horizontal-alignment: center;
                                                vertical-alignment: center;
                                            }
                                        }
                                        ScrollView {
                                            vertical-stretch: 1;
                                            min-height: 0px;
                                            horizontal-scrollbar-policy: always-off;
                                            content-width: self.visible-width;
                                            VerticalLayout {
                                                alignment: start;
                                                spacing: 8px;
                                                if root.stats-fans-model.length == 0 : Hint {
                                                    text: "暂无观众点歌记录";
                                                    height: 72px;
                                                    horizontal-alignment: center;
                                                }
                                                for fan in root.stats-fans-model : Rectangle {
                                                    height: 68px;
                                                    border-radius: 16px;
                                                    border-width: 1.5px;
                                                    border-color: DesignTokens.line;
                                                    background: DesignTokens.surface;
                                                    drop-shadow-offset-y: 2px;
                                                    drop-shadow-blur: 0px;
                                                    drop-shadow-color: #D8C1B2;
                                                    HorizontalLayout {
                                                        padding-left: 10px;
                                                        padding-right: 12px;
                                                        spacing: 8px;
                                                        Hint { text: fan.index; width: 30px; font-family: "Consolas"; color: DesignTokens.accent; font-weight: 700; }
                                                        VerticalLayout {
                                                            horizontal-stretch: 1;
                                                            alignment: center;
                                                            spacing: 4px;
                                                            Label { text: fan.nick; overflow: elide; min-width: 0px; font-weight: fan.accent ? 700 : 500; font-size: 14px; }
                                                            Hint { text: fan.meta; font-size: 10px; }
                                                        }
                                                        Label { text: fan.value; font-weight: 600; font-size: 11px; }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        }

                        if root.tab == 11 : VerticalLayout {
                            spacing: 12px;
                            Rectangle {
                                border-radius: 26px;
                                border-width: 2px;
                                border-color: DesignTokens.cocoa;
                                background: DesignTokens.paper;
                                drop-shadow-offset-y: 5px;
                                drop-shadow-blur: 0px;
                                drop-shadow-color: DesignTokens.cocoa;
                                VerticalLayout {
                                    padding: 16px;
                                    spacing: 10px;
                                    HorizontalLayout {
                                        height: 34px;
                                        spacing: 8px;
                                        SectionTitle { text: "当前场次"; }
                                        Rectangle {
                                            height: 26px;
                                            width: session-id-pill.preferred-width + 24px;
                                            border-radius: 13px;
                                            border-width: 1.5px;
                                            border-color: DesignTokens.cocoa;
                                            background: DesignTokens.selected;
                                            session-id-pill := Text {
                                                text: root.session-id;
                                                font-family: "Consolas";
                                                font-size: 11px;
                                                font-weight: 700;
                                                color: DesignTokens.cocoa;
                                                horizontal-alignment: center;
                                                vertical-alignment: center;
                                            }
                                        }
                                        Rectangle {
                                            height: 26px;
                                            width: session-state-pill.preferred-width + 24px;
                                            border-radius: 13px;
                                            border-width: 1.5px;
                                            border-color: DesignTokens.cocoa;
                                            background: root.is-ended ? DesignTokens.subtle : root.is-break ? DesignTokens.butter : root.is-live ? DesignTokens.mint : DesignTokens.lilac;
                                            session-state-pill := Label {
                                                text: root.is-ended ? "已结束" : root.is-break ? "休息中" : root.is-live ? "直播中" : "待开播";
                                                font-size: 11px;
                                                font-weight: 700;
                                                color: DesignTokens.cocoa;
                                                horizontal-alignment: center;
                                            }
                                        }
                                        Rectangle { horizontal-stretch: 1; }
                                        ActionButton {
                                            label: "点歌统计 →";
                                            quiet: true;
                                            compact: true;
                                            clicked => { root.tab = 13; }
                                        }
                                    }
                                    HorizontalLayout {
                                        height: 52px;
                                        spacing: 10px;
                                        for item in [
                                            { caption: "已唱数量", value: "" + root.sung-count },
                                            { caption: "直播时长", value: root.wall-text },
                                            { caption: "纯唱时长", value: root.total-text },
                                            { caption: "事件记录", value: "" + root.danmaku-event-count }
                                        ] : Rectangle {
                                            horizontal-stretch: 1;
                                            height: 50px;
                                            border-radius: 14px;
                                            border-width: 1.5px;
                                            border-color: DesignTokens.line;
                                            background: DesignTokens.subtle;
                                            VerticalLayout {
                                                alignment: center;
                                                padding-left: 8px;
                                                padding-right: 8px;
                                                spacing: 1px;
                                                Hint { text: item.caption; font-size: 10px; }
                                                Text {
                                                    text: item.value;
                                                    font-family: "Consolas";
                                                    font-size: 16px;
                                                    font-weight: 700;
                                                    color: DesignTokens.ink;
                                                    overflow: elide;
                                                }
                                            }
                                        }
                                    }
                                    HorizontalLayout {
                                        spacing: 8px;
                                        ActionButton {
                                            label: "结束直播";
                                            danger: true;
                                            enabled: root.is-live && !root.is-ended;
                                            key-label: root.hotkeys-disabled ? "" : root.active-key-f2;
                                            clicked => { root.confirm-action = "end"; }
                                        }
                                        ActionButton {
                                            label: "新建场次（归档当前）";
                                            primary: true;
                                            clicked => {
                                                root.clear-session-confirmation();
                                                root.confirm-session-action = "new";
                                            }
                                        }
                                        Hint {
                                            horizontal-stretch: 1;
                                            text: "当前场次不能恢复或删除；新建场次会归档当前场次并创建空白场次。";
                                            wrap: no-wrap;
                                            overflow: elide;
                                        }
                                    }
                                }
                            }
                            HorizontalLayout {
                                vertical-stretch: 1;
                                min-height: 0px;
                                spacing: 14px;
                                Rectangle {
                                    horizontal-stretch: 1;
                                    min-width: 0px;
                                    background: DesignTokens.paper;
                                    border-radius: 26px;
                                    border-width: 2px;
                                    border-color: DesignTokens.cocoa;
                                    drop-shadow-offset-y: 5px;
                                    drop-shadow-blur: 0px;
                                    drop-shadow-color: DesignTokens.cocoa;
                                    VerticalLayout {
                                        padding: 16px;
                                        spacing: 10px;
                                        HorizontalLayout {
                                            spacing: 8px;
                                            SectionTitle { text: "历史场次"; vertical-alignment: center; }
                                            Hint { text: root.session-count + " 场"; horizontal-stretch: 1; }
                                            Hint { text: "按创建时间新 → 旧 · 仅历史场次可恢复或删除"; wrap: no-wrap; overflow: elide; }
                                        }
                                        ScrollView {
                                            vertical-stretch: 1;
                                            min-height: 0px;
                                            horizontal-scrollbar-policy: always-off;
                                            content-width: self.visible-width;
                                            VerticalLayout {
                                                alignment: start;
                                                spacing: 8px;
                                                if root.session-model.length == 0 : Hint {
                                                    text: "暂无直播场次";
                                                    height: 72px;
                                                    horizontal-alignment: center;
                                                }
                                                for session in root.session-model : Rectangle {
                                                    height: 100px;
                                                    border-radius: 18px;
                                                    border-width: 2px;
                                                    border-color: session.current ? DesignTokens.cocoa : DesignTokens.line;
                                                    background: session.current ? DesignTokens.selected : DesignTokens.surface;
                                                    drop-shadow-offset-y: session.current ? 3px : 2px;
                                                    drop-shadow-blur: 0px;
                                                    drop-shadow-color: session.current ? DesignTokens.cocoa : #D8C1B2;
                                                    VerticalLayout {
                                                        padding: 10px;
                                                        spacing: 3px;
                                                        HorizontalLayout {
                                                            spacing: 8px;
                                                            Label {
                                                                text: session.id;
                                                                font-family: "Consolas";
                                                                font-size: 12px;
                                                                font-weight: 700;
                                                                color: session-info.empty-session ? DesignTokens.muted : DesignTokens.ink;
                                                                horizontal-stretch: 1;
                                                                overflow: elide;
                                                            }
                                                            Hint { text: session.status; color: session.current ? DesignTokens.accent : DesignTokens.sub; }
                                                        }
                                                        session-info := Label {
                                                            property <bool> empty-session: !session.current && session.summary.starts-with("已唱 0 首");
                                                            text: session.current ? "已唱 " + root.sung-count + " 首 · 直播 " + root.wall-text + " · 纯唱 " + root.total-text : session.summary;
                                                            color: self.empty-session ? DesignTokens.muted : DesignTokens.sub;
                                                            overflow: elide;
                                                            font-size: 11px;
                                                        }
                                                        HorizontalLayout {
                                                            spacing: 4px;
                                                            Hint { text: session.created; horizontal-stretch: 1; wrap: no-wrap; overflow: elide; font-size: 10px; }
                                                            ActionButton {
                                                                label: "导出";
                                                                compact: true;
                                                                width: 48px;
                                                                clicked => { root.export-session-requested(session.id); }
                                                            }
                                                            if session.can-restore && !session.current : ActionButton {
                                                                label: "复制并恢复";
                                                                compact: true;
                                                                width: 88px;
                                                                clicked => {
                                                                    root.confirm-session-id = session.id;
                                                                    root.confirm-session-summary = session.summary;
                                                                    root.confirm-session-action = "restore";
                                                                }
                                                            }
                                                            ActionButton {
                                                                label: "删除";
                                                                compact: true;
                                                                danger: true;
                                                                width: 48px;
                                                                enabled: session.can-delete && !session.current;
                                                                clicked => {
                                                                    root.confirm-session-id = session.id;
                                                                    root.confirm-session-summary = session.summary;
                                                                    root.confirm-session-action = "delete";
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if !root.narrow : Rectangle {
                                    width: clamp(parent.width * 0.27, 248px, 320px);
                                    border-radius: 26px;
                                    border-width: 2px;
                                    border-color: DesignTokens.cocoa;
                                    background: DesignTokens.paper;
                                    drop-shadow-offset-y: 5px;
                                    drop-shadow-blur: 0px;
                                    drop-shadow-color: DesignTokens.cocoa;
                                    VerticalLayout {
                                        padding: 14px;
                                        spacing: 8px;
                                        SectionTitle { text: "场次操作说明"; }
                                        Hint { text: "结束直播"; color: DesignTokens.accent; font-weight: 700; }
                                        Hint { text: "只对正在进行的直播可用；结束后本场变为只读，需新建场次才能继续演唱。"; wrap: word-wrap; font-size: 11px; }
                                        Hint { text: "新建场次"; color: DesignTokens.accent; font-weight: 700; }
                                        Hint { text: "归档当前场次并创建空白场次，旧场次仍会保留在列表中。"; wrap: word-wrap; font-size: 11px; }
                                        Hint { text: "复制并恢复"; color: DesignTokens.accent; font-weight: 700; }
                                        Hint { text: "以所选历史场次为来源创建新当前场次；统计按复制过去去重。"; wrap: word-wrap; font-size: 11px; }
                                        Hint { text: "删除历史场次"; color: DesignTokens.accent; font-weight: 700; }
                                        Hint { text: "不可恢复，建议先导出留档；当前场次不可删除。"; wrap: word-wrap; font-size: 11px; }
                                    }
                                }
                            }
                        }
                    }
                    if root.tab == 4 || root.tab == 5 || root.tab == 6 || root.tab == 8 : VerticalLayout {
                        vertical-stretch: 1;
                        spacing: 16px;
                        if root.tab == 4 : HorizontalLayout {
                            height: 36px;
                            spacing: 4px;
                            alignment: start;
                            ActionButton {
                                label: "直播与连接";
                                selected: root.settings-section == 0;
                                quiet: root.settings-section != 0;
                                clicked => { root.tab = 4; root.settings-section = 0; }
                            }
                            ActionButton {
                                label: "歌词与歌曲";
                                selected: root.settings-section == 1;
                                quiet: root.settings-section != 1;
                                clicked => { root.tab = 4; root.settings-section = 1; }
                            }
                            ActionButton {
                                label: "点歌规则";
                                quiet: true;
                                clicked => { root.tab = 5; }
                            }
                            ActionButton {
                                label: "快捷键";
                                quiet: true;
                                clicked => { root.tab = 6; }
                            }
                        }
                        if root.tab == 5 || root.tab == 6 : HorizontalLayout {
                            height: 36px;
                            spacing: 4px;
                            alignment: start;
                            for title[i] in ["直播与连接", "点歌规则", "快捷键"] : ActionButton {
                                width: 112px;
                                label: title;
                                selected: root.tab == i + 4;
                                quiet: !self.selected;
                                clicked => {
                                    if i == 0 { root.settings-section = 0; }
                                    root.tab = i + 4;
                                }
                            }
                        }

                        if root.tab == 4 || root.tab == 8 : ScrollView {
                            vertical-stretch: 1;
                            min-height: 0px;
                            VerticalLayout {
                                alignment: start;
                                spacing: 16px;
                                if root.tab == 4 && root.settings-section == 0 : Rectangle {
                                    border-radius: 26px;
                                    border-width: 2px;
                                    border-color: DesignTokens.cocoa;
                                    background: DesignTokens.paper;
                                    drop-shadow-offset-y: 5px;
                                    drop-shadow-blur: 0px;
                                    drop-shadow-color: DesignTokens.cocoa;
                                    VerticalLayout {
                                        padding: 16px;
                                        spacing: 10px;
                                        HorizontalLayout {
                                            height: 34px;
                                            spacing: 8px;
                                            SectionTitle { text: "连接状态"; }
                                            Rectangle {
                                                height: 24px;
                                                width: health-summary.preferred-width + 22px;
                                                border-radius: 12px;
                                                border-width: 1.5px;
                                                border-color: DesignTokens.cocoa;
                                                background: root.host-health-error != "" ? DesignTokens.pink-soft : root.host-health-ready ? DesignTokens.mint : DesignTokens.subtle;
                                                health-summary := Label {
                                                    text: root.host-health-summary;
                                                    font-size: 10px;
                                                    font-weight: 700;
                                                    color: DesignTokens.cocoa;
                                                    horizontal-alignment: center;
                                                }
                                            }
                                            Rectangle { horizontal-stretch: 1; }
                                            if root.host-health-ready && root.host-health-checked-at != "" : Hint { text: root.host-health-checked-at; wrap: no-wrap; overflow: elide; }
                                            ActionButton {
                                                label: "检测连接";
                                                icon: @image-url("styleb-icons/reset.svg");
                                                primary: true;
                                                clicked => { root.host-health-requested(); }
                                            }
                                        }
                                        if root.host-health-error != "" : Rectangle {
                                            border-radius: 14px;
                                            border-width: 1.5px;
                                            border-color: #A05602;
                                            background: #FFF3D8;
                                            VerticalLayout {
                                                padding: 8px;
                                                spacing: 2px;
                                                Label { text: "连接检测失败"; font-weight: 700; color: #7A5A12; font-size: 11px; }
                                                Hint { text: root.host-health-error; wrap: word-wrap; color: #7A5A12; font-size: 11px; }
                                            }
                                        }
                                        HorizontalLayout {
                                            height: 84px;
                                            spacing: 10px;
                                            for item[index] in [
                                                {
                                                    caption: "直播间",
                                                    status: root.host-room-status,
                                                    detail: root.host-room-detail,
                                                    tint: root.host-room-status == "已配置" ? DesignTokens.mint : DesignTokens.butter
                                                },
                                                {
                                                    caption: "弹幕来源",
                                                    status: root.host-danmaku-status,
                                                    detail: root.host-danmaku-detail,
                                                    tint: root.host-danmaku-status == "SDK 已连接" ? DesignTokens.mint
                                                        : root.host-danmaku-status == "未配置房间" ? DesignTokens.butter
                                                        : root.host-danmaku-status == "SDK 未接入" ? DesignTokens.subtle : DesignTokens.pink-soft
                                                },
                                                {
                                                    caption: "DyHub",
                                                    status: root.host-dyhub-status,
                                                    detail: root.host-dyhub-detail,
                                                    tint: root.host-dyhub-status == "已连接" ? DesignTokens.mint
                                                        : root.host-dyhub-status == "未配置" ? DesignTokens.butter
                                                        : root.host-dyhub-status == "连接中" ? DesignTokens.lilac : DesignTokens.pink-soft
                                                },
                                                {
                                                    caption: "OBS WebSocket",
                                                    status: root.host-obs-status,
                                                    detail: root.host-obs-detail,
                                                    tint: root.host-obs-status == "已连接" ? DesignTokens.mint
                                                        : root.host-obs-status == "未配置" ? DesignTokens.butter : DesignTokens.pink-soft
                                                }
                                            ] : Rectangle {
                                                horizontal-stretch: 1;
                                                min-width: 0px;
                                                height: 82px;
                                                border-radius: 18px;
                                                border-width: 1.5px;
                                                border-color: DesignTokens.line;
                                                background: DesignTokens.surface;
                                                drop-shadow-offset-y: 2px;
                                                drop-shadow-blur: 0px;
                                                drop-shadow-color: #D8C1B2;
                                                VerticalLayout {
                                                    padding-left: 10px;
                                                    padding-right: 10px;
                                                    padding-top: 8px;
                                                    padding-bottom: 6px;
                                                    spacing: 5px;
                                                    alignment: start;
                                                    HorizontalLayout {
                                                        height: 24px;
                                                        spacing: 4px;
                                                        Label {
                                                            text: item.caption;
                                                            font-size: 12px;
                                                            font-weight: 700;
                                                            horizontal-stretch: 1;
                                                            overflow: elide;
                                                        }
                                                        Rectangle {
                                                            height: 22px;
                                                            width: host-status.preferred-width + 16px;
                                                            border-radius: 11px;
                                                            border-width: 1.5px;
                                                            border-color: DesignTokens.cocoa;
                                                            background: item.tint;
                                                            host-status := Text {
                                                                text: item.status;
                                                                font-family: "Microsoft YaHei UI";
                                                                font-size: 10px;
                                                                font-weight: 700;
                                                                color: DesignTokens.cocoa;
                                                                horizontal-alignment: center;
                                                                vertical-alignment: center;
                                                                max-width: 120px;
                                                                overflow: elide;
                                                            }
                                                        }
                                                    }
                                                    Hint {
                                                        text: item.detail;
                                                        font-size: 10px;
                                                        wrap: no-wrap;
                                                        overflow: elide;
                                                        horizontal-stretch: 1;
                                                    }
                                                }
                                            }
                                        }
                                        if root.host-fix-message != "" : Rectangle {
                                            border-radius: 14px;
                                            border-width: 1.5px;
                                            border-color: DesignTokens.cocoa;
                                            background: DesignTokens.butter;
                                            VerticalLayout {
                                                padding: 8px;
                                                spacing: 2px;
                                                Label { text: "安全修复结果"; font-weight: 700; color: DesignTokens.cocoa; font-size: 11px; }
                                                Hint { text: root.host-fix-message; wrap: word-wrap; color: DesignTokens.cocoa; font-size: 11px; }
                                            }
                                        }
                                        HorizontalLayout {
                                            spacing: 8px;
                                            ActionButton {
                                                label: "重新连接 DyHub";
                                                icon: @image-url("styleb-icons/repeat.svg");
                                                enabled: root.host-dyhub-fix-available;
                                                clicked => { root.host-fix-requested("dyhub"); }
                                            }
                                            ActionButton {
                                                label: "同步 OBS 边界";
                                                icon: @image-url("styleb-icons/reset.svg");
                                                enabled: root.host-obs-fix-available;
                                                clicked => { root.host-fix-requested("obs"); }
                                            }
                                            Hint {
                                                horizontal-stretch: 1;
                                                text: !root.host-health-ready ? "点击「检测连接」读取宿主真实状态后，再使用安全修复。" : "修复只触发受限宿主动作；请求成功不等于已恢复，请重新检测。";
                                                wrap: no-wrap;
                                                overflow: elide;
                                                font-size: 10px;
                                            }
                                        }
                                    }
                                }
                                if root.tab == 4 && root.settings-section == 0 : Card {
                                    SectionTitle { text: "直播间"; }
                                    HorizontalLayout {
                                        spacing: 16px;
                                        Label { text: "房间号"; width: 88px; }
                                        VerticalLayout {
                                            horizontal-stretch: 1;
                                            min-width: 0px;
                                            spacing: 4px;
                                            TextField {
                                                horizontal-stretch: 1;
                                                placeholder: "例如 25273989581 或直播间链接";
                                                text <=> root.setting-room-id;
                                                edited => {
                                                    root.live-dirty = true;
                                                    
                                                }
                                            }
                                            Hint { text: "建议填写网页房间号或直播间链接；19 位内部 room ID 仅当前场次有效"; wrap: word-wrap; }
                                        }
                                    }
                                    HorizontalLayout {
                                        spacing: 16px;
                                        Label { text: "弹幕 SDK"; width: 88px; }
                                        VerticalLayout {
                                            horizontal-stretch: 1;
                                            min-width: 0px;
                                            spacing: 4px;
                                            Label { text: root.danmaku-status-label; font-weight: 600; }
                                            Hint { text: root.danmaku-status-detail; wrap: word-wrap; }
                                        }
                                        ActionButton {
                                            width: 96px;
                                            label: "重新连接";
                                            clicked => { root.reconnect-requested(); }
                                        }
                                    }
                                    ToggleField {
                                        label: "检测到开播时自动开始新场次";
                                        checked <=> root.setting-auto-start;
                                        toggled => {
                                            root.live-dirty = true;
                                            
                                        }
                                    }
                                }
                                if root.tab == 4 && root.settings-section == 1 : LyricsSettingsCard { }
                                if root.tab == 4 && root.settings-section == 0 : Card {
                                    HorizontalLayout {
                                        spacing: 16px;
                                        SectionTitle { text: "本地数据"; vertical-alignment: center; }
                                        Rectangle { horizontal-stretch: 1; }
                                        ActionButton {
                                            label: "打开数据目录";
                                            width: 128px;
                                            clicked => { root.open-data-requested(); }
                                        }
                                    }
                                }
                                if root.tab == 8 : Rectangle {
                                    border-radius: 26px;
                                    border-width: 2px;
                                    border-color: DesignTokens.cocoa;
                                    background: DesignTokens.paper;
                                    drop-shadow-offset-y: 5px;
                                    drop-shadow-blur: 0px;
                                    drop-shadow-color: DesignTokens.cocoa;
                                    HorizontalLayout {
                                        padding: 16px;
                                        spacing: 14px;
                                        Rectangle {
                                            width: 64px;
                                            height: 64px;
                                            border-radius: 22px;
                                            border-width: 2px;
                                            border-color: DesignTokens.cocoa;
                                            background: DesignTokens.selected;
                                            Image { width: 44px; height: 44px; source: @image-url("styleb-assets/app-icon-64.png"); }
                                        }
                                        VerticalLayout {
                                            horizontal-stretch: 1;
                                            min-width: 0px;
                                            spacing: 3px;
                                            Text {
                                                text: "舟粥电台";
                                                font-family: "ZCOOL KuaiLe";
                                                font-size: 30px;
                                                color: DesignTokens.ink;
                                            }
                                            Label { text: "Windows 原生版 · 奶油色直播台"; color: DesignTokens.sub; font-weight: 600; }
                                            HorizontalLayout {
                                                height: 26px;
                                                spacing: 6px;
                                                Rectangle { height: 24px; width: version-badge.preferred-width + 20px; border-radius: 12px; border-width: 1.5px; border-color: DesignTokens.cocoa; background: DesignTokens.butter; version-badge := Text { text: "v" + root.app-version; font-family: "Consolas"; font-size: 10px; font-weight: 700; color: DesignTokens.cocoa; horizontal-alignment: center; vertical-alignment: center; } }
                                                Rectangle { height: 24px; width: w64-badge.preferred-width + 20px; border-radius: 12px; border-width: 1.5px; border-color: DesignTokens.cocoa; background: DesignTokens.subtle; w64-badge := Text { text: "Windows x64"; font-family: "Consolas"; font-size: 10px; font-weight: 700; color: DesignTokens.cocoa; horizontal-alignment: center; vertical-alignment: center; } }
                                                Rectangle { height: 24px; width: unsigned-badge.preferred-width + 20px; border-radius: 12px; border-width: 1.5px; border-color: DesignTokens.cocoa; background: DesignTokens.pink-soft; unsigned-badge := Text { text: "未签名"; font-family: "Microsoft YaHei UI"; font-size: 10px; font-weight: 700; color: DesignTokens.accent; horizontal-alignment: center; vertical-alignment: center; } }
                                                Rectangle { height: 24px; width: local-badge.preferred-width + 20px; border-radius: 12px; border-width: 1.5px; border-color: DesignTokens.cocoa; background: DesignTokens.mint; local-badge := Text { text: "本地优先 · 数据只存本机"; font-family: "Microsoft YaHei UI"; font-size: 10px; font-weight: 700; color: DesignTokens.cocoa; horizontal-alignment: center; vertical-alignment: center; } }
                                            }
                                        }
                                        VerticalLayout {
                                            alignment: center;
                                            spacing: 6px;
                                            ActionButton {
                                                label: "GitHub Releases";
                                                icon: @image-url("styleb-icons/link.svg");
                                                clicked => { root.open-release(); }
                                            }
                                            Hint { text: "1225Sakura/zhouzhou-radio-pig"; font-family: "Consolas"; font-size: 10px; }
                                        }
                                    }
                                }
                                if root.tab == 8 : Rectangle {
                                    border-radius: 26px;
                                    border-width: 2px;
                                    border-color: DesignTokens.cocoa;
                                    background: DesignTokens.paper;
                                    drop-shadow-offset-y: 5px;
                                    drop-shadow-blur: 0px;
                                    drop-shadow-color: DesignTokens.cocoa;
                                    VerticalLayout {
                                        padding: 16px;
                                        spacing: 10px;
                                        if root.update-phase != "disabled" : VerticalLayout {
                                            spacing: 10px;
                                            HorizontalLayout {
                                                spacing: 10px;
                                                SectionTitle { text: "版本更新"; vertical-alignment: center; }
                                                Rectangle {
                                                    height: 24px;
                                                    width: update-badge.preferred-width + 22px;
                                                    border-radius: 12px;
                                                    border-width: 1.5px;
                                                    border-color: DesignTokens.cocoa;
                                                    background: root.update-phase == "error" ? DesignTokens.pink-soft : root.update-phase == "available" || root.update-phase == "ready" ? DesignTokens.butter : DesignTokens.mint;
                                                    update-badge := Label {
                                                        text: root.update-phase == "checking" ? "正在检查"
                                                            : root.update-phase == "downloading" ? "下载中"
                                                            : root.update-phase == "installing" ? "正在安装"
                                                            : root.update-phase == "available" ? "发现新版本"
                                                            : root.update-phase == "ready" ? "已备好"
                                                            : root.update-phase == "error" ? "检查失败" : "当前版本";
                                                        font-size: 10px;
                                                        font-weight: 700;
                                                        color: DesignTokens.cocoa;
                                                        horizontal-alignment: center;
                                                    }
                                                }
                                                Hint { text: "当前版本  v" + root.app-version; }
                                                Rectangle { horizontal-stretch: 1; }
                                                ActionButton {
                                                    label: "发行说明";
                                                    quiet: true;
                                                    compact: true;
                                                    clicked => { root.open-release(); }
                                                }
                                                ActionButton {
                                                    primary: true;
                                                    label: root.update-phase == "checking" ? "正在检查…"
                                                        : root.update-phase == "downloading" ? "下载中 " + root.update-progress + "%"
                                                        : root.update-phase == "installing" ? "正在安装…"
                                                        : root.update-phase == "available" ? "下载 v" + root.update-version
                                                        : root.update-phase == "ready" ? "重启并更新"
                                                        : root.update-phase == "error" ? "重新检查" : "检查更新";
                                                    enabled: root.update-phase != "checking" && root.update-phase != "downloading"
                                                        && root.update-phase != "installing" && !(root.update-phase == "ready" && root.is-live);
                                                    clicked => {
                                                        if root.update-phase == "available" { root.download-update(); }
                                                        else if root.update-phase == "ready" { root.install-update(); }
                                                        else { root.check-update(); }
                                                    }
                                                }
                                            }
                                            if root.update-phase == "downloading" : Rectangle {
                                                height: 7px;
                                                border-radius: 4px;
                                                border-width: 1.5px;
                                                border-color: DesignTokens.cocoa;
                                                background: DesignTokens.butter;
                                                Rectangle {
                                                    x: 0px;
                                                    height: parent.height;
                                                    width: parent.width * clamp(root.update-progress, 0, 100) / 100;
                                                    border-radius: 4px;
                                                    background: DesignTokens.accent;
                                                    animate width { duration: 180ms; easing: ease-out; }
                                                }
                                            }
                                            Hint {
                                                text: root.update-phase == "ready" && root.is-live ? "更新已备好，请在结束直播后重启安装。"
                                                    : root.update-message == "" ? "从 GitHub Releases 检查 Windows x64 稳定版；自动更新只替换程序与字体。" : root.update-message;
                                                color: root.update-phase == "error" ? DesignTokens.danger : DesignTokens.sub;
                                                wrap: word-wrap;
                                            }
                                        }
                                        if root.update-phase == "disabled" : VerticalLayout {
                                            spacing: 4px;
                                            SectionTitle { text: "版本更新"; }
                                            Hint { text: "当前版本 v" + root.app-version + " · 此构建未启用自动更新"; }
                                        }
                                        HorizontalLayout {
                                            spacing: 8px;
                                            Rectangle { height: 24px; width: self-badge.preferred-width + 20px; border-radius: 12px; border-width: 1.5px; border-color: DesignTokens.cocoa; background: DesignTokens.subtle; self-badge := Text { text: "当前版本 v" + root.app-version; font-family: "Consolas"; font-size: 10px; color: DesignTokens.cocoa; horizontal-alignment: center; vertical-alignment: center; } }
                                            Hint { text: "更新失败不会删除当前程序；便携包校验与手动升级说明见发行页。"; }
                                        }
                                    }
                                }
                                if root.tab == 8 : Rectangle {
                                    border-radius: 26px;
                                    border-width: 2px;
                                    border-color: DesignTokens.cocoa;
                                    background: DesignTokens.paper;
                                    drop-shadow-offset-y: 5px;
                                    drop-shadow-blur: 0px;
                                    drop-shadow-color: DesignTokens.cocoa;
                                    VerticalLayout {
                                        padding: 16px;
                                        spacing: 8px;
                                        HorizontalLayout {
                                            spacing: 8px;
                                            SectionTitle { text: "数据目录"; vertical-alignment: center; }
                                            Rectangle { horizontal-stretch: 1; }
                                            ActionButton {
                                                label: "打开数据目录";
                                                icon: @image-url("styleb-icons/link.svg");
                                                compact: true;
                                                clicked => { root.open-data-requested(); }
                                            }
                                        }
                                        Rectangle {
                                            height: 38px;
                                            border-radius: 16px;
                                            border-width: 1.5px;
                                            border-color: DesignTokens.line;
                                            background: DesignTokens.subtle;
                                            Text {
                                                text: "%LOCALAPPDATA%\\舟粥电台\\data";
                                                font-family: "Consolas";
                                                font-size: 12px;
                                                color: DesignTokens.ink;
                                                horizontal-alignment: left;
                                                vertical-alignment: center;
                                                x: 12px;
                                            }
                                        }
                                        Hint { text: "事件库、设置、曲库、本地歌词与导出都保存在这台电脑；不会上传到云端。"; wrap: word-wrap; }
                                    }
                                }
                                if root.tab == 8 : Card {
                                    HorizontalLayout {
                                        spacing: 8px;
                                        SectionTitle { text: "关于与许可"; vertical-alignment: center; }
                                        Rectangle { horizontal-stretch: 1; }
                                        Hint { text: "v" + root.app-version + " · 未签名便携版"; }
                                    }
                                    Label { text: "舟粥电台 · Windows 原生版"; font-weight: 700; }
                                    Hint {
                                        text: "自有代码采用 MITNC-1.0（MIT + NO CLAUDE），旧版代码保留 MIT 许可。界面使用 Slint Royalty-free 2.0。完整声明见发行包 legal 和 assets/licenses 目录。";
                                        wrap: word-wrap;
                                    }
                                    AboutSlint { height: 112px; }
                                }
                            }
                        }

                        if root.tab == 4 && root.settings-section == 0 : SaveRow {
                            horizontal-stretch: 1;
                            label: "保存设置";
                            dirty: root.live-dirty;
                            saved => { root.save-settings-requested(); }
                            reverted => { root.revert-settings-requested(); }
                        }

                        if root.tab == 5 : ScrollView {
                            vertical-stretch: 1;
                            min-height: 0px;
                            horizontal-scrollbar-policy: always-off;
                            content-width: self.visible-width;
                            VerticalLayout {
                                alignment: start;
                                spacing: 16px;
                                Card {
                                    HorizontalLayout {
                                        spacing: 16px;
                                        SectionTitle { text: "弹幕点歌"; }
                                        Hint {
                                            horizontal-stretch: 1;
                                            text: "点歌、排队、点一首、排一首、来一首、想听 ＋ 歌名";
                                        }
                                    }
                                    HorizontalLayout {
                                        spacing: 16px;
                                        trial := TextField {
                                            horizontal-stretch: 1;
                                            preferred-width: 0px;
                                            min-width: 0px;
                                            placeholder: "试一下弹幕，仅预览识别结果";
                                            search: true;
                                        }
                                        Label {
                                            horizontal-stretch: 1;
                                            preferred-width: 0px;
                                            min-width: 0px;
                                            overflow: elide;
                                            text: root.trimmed(trial.text) == "" ? "例如「点歌《晴天》」「排队 古风 盲盒」"
                                                : root.preview-danmaku(trial.text);
                                            color: root.trimmed(trial.text) == "" ? DesignTokens.sub : DesignTokens.accent;
                                        }
                                    }
                                }
                                Card {
                                    SectionTitle { text: "自动通过"; }
                                    HorizontalLayout {
                                        spacing: 16px;
                                        ToggleField {
                                            horizontal-stretch: 1;
                                            label: "自动通过符合条件的点歌";
                                            checked <=> root.setting-auto-approve-enabled;
                                            toggled => { root.settings-rules-edited(); }
                                        }
                                        ToggleField {
                                            horizontal-stretch: 1;
                                            label: "仅限粉丝团成员";
                                            checked <=> root.setting-fan-club-only;
                                            toggled => { root.settings-rules-edited(); }
                                        }
                                    }
                                    HorizontalLayout {
                                        spacing: 16px;
                                        Label { text: "自动通过等级"; }
                                        TextField {
                                            width: 104px;
                                            numeric: true;
                                            text <=> root.setting-auto-approve-level;
                                            edited => {
                                                if self.text.to-float() > 99 { root.setting-auto-approve-level = "99"; }
                                                if self.text.to-float() < 0 { root.setting-auto-approve-level = "0"; }
                                                root.settings-rules-edited();
                                            }
                                        }
                                        Hint { text: "0–99，默认 5"; horizontal-stretch: 1; }
                                    }
                                }
                                Card {
                                    SectionTitle { text: "队列与撤销"; }
                                    HorizontalLayout {
                                        spacing: 16px;
                                        VerticalLayout {
                                            horizontal-stretch: 1;
                                            spacing: 8px;
                                            Label { text: "队列上限（0 为不限）"; }
                                            TextField {
                                                numeric: true;
                                                text <=> root.setting-queue-max;
                                                edited => { root.settings-rules-edited(); }
                                            }
                                        }
                                        VerticalLayout {
                                            horizontal-stretch: 1;
                                            spacing: 8px;
                                            Label { text: "每位观众上限（0 为不限）"; }
                                            TextField {
                                                numeric: true;
                                                text <=> root.setting-per-user-max;
                                                edited => { root.settings-rules-edited(); }
                                            }
                                        }
                                        VerticalLayout {
                                            horizontal-stretch: 1;
                                            spacing: 8px;
                                            Label { text: "连续撤销次数（1–50）"; }
                                            TextField {
                                                numeric: true;
                                                text <=> root.setting-undo-levels;
                                                edited => { root.settings-rules-edited(); }
                                            }
                                        }
                                    }
                                    Label { text: "重复点歌策略"; }
                                    HorizontalLayout {
                                        spacing: 8px;
                                        for policy in [
                                            { title: "允许", value: "allow" },
                                            { title: "标记重复", value: "notify" },
                                            { title: "直接拒绝", value: "reject" }
                                        ] : ActionButton {
                                            horizontal-stretch: 1;
                                            label: policy.title;
                                            selected: root.setting-duplicate-policy == policy.value;
                                            clicked => {
                                                root.setting-duplicate-policy = policy.value;
                                                root.settings-rules-edited();
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        if root.tab == 5 : SaveRow {
                            horizontal-stretch: 1;
                            label: "保存规则";
                            dirty: root.rules-dirty;
                            saved => { root.save-settings-requested(); }
                            reverted => { root.revert-settings-requested(); }
                        }

                        if root.tab == 6 : ScrollView {
                            vertical-stretch: 1;
                            min-height: 0px;
                            VerticalLayout {
                                alignment: start;
                                Card {
                                    HorizontalLayout {
                                        height: 36px;
                                        spacing: 12px;
                                        SectionTitle { text: "全局快捷键"; vertical-alignment: center; }
                                        Rectangle {
                                            horizontal-stretch: 1;
                                            recorder := FocusScope {
                                                enabled: root.recording-index >= 0;
                                                changed has-focus => {
                                                    if !self.has-focus { root.cancel-recording(); }
                                                }
                                                key-pressed(event) => {
                                                    if root.recording-index < 0 { return reject; }
                                                    if event.text == Key.Escape {
                                                        root.cancel-recording();
                                                    } else if event.modifiers.control || event.modifiers.alt
                                                            || event.modifiers.shift || event.modifiers.meta {
                                                        root.record-shortcut("");
                                                    } else {
                                                        root.record-shortcut(root.function-key-name(event.text));
                                                    }
                                                    return accept;
                                                }
                                            }
                                        }
                                        ActionButton {
                                            label: "恢复默认";
                                            width: 104px;
                                            clicked => { root.reset-shortcuts(); }
                                        }
                                    }
                                    Hint {
                                        text: root.recording-index >= 0 ? "按下 F1–F24 中的一个键，按 Esc 取消"
                                            : "点击右侧键位重新录制，支持 F1–F24。";
                                    }
                                    if root.hotkey-warning != "" || root.hotkeys-disabled : Hint {
                                        text: root.hotkeys-disabled ? "本次预览已停用全局快捷键，保存后将在正常启动时生效。" : root.hotkey-warning;
                                        color: DesignTokens.accent;
                                        wrap: word-wrap;
                                    }
                                    VerticalLayout {
                                        spacing: 6px;
                                        for action[i] in root.shortcut-labels : Rectangle {
                                            height: 52px;
                                            border-radius: 16px;
                                            border-width: 1.5px;
                                            border-color: root.recording-index == i ? DesignTokens.cocoa : DesignTokens.line;
                                            background: root.recording-index == i ? DesignTokens.selected
                                                : DesignTokens.surface;
                                            drop-shadow-offset-y: 2px;
                                            drop-shadow-blur: 0px;
                                            drop-shadow-color: root.recording-index == i ? DesignTokens.cocoa : #D8C1B2;
                                            HorizontalLayout {
                                                padding-left: 12px;
                                                padding-right: 8px;
                                                padding-top: 6px;
                                                padding-bottom: 6px;
                                                spacing: 12px;
                                                Label { text: action; vertical-alignment: center; }
                                                Hint {
                                                    horizontal-stretch: 1;
                                                    horizontal-alignment: right;
                                                    text: root.recording-index == i ? root.recording-error : "";
                                                    color: DesignTokens.accent;
                                                }
                                                ActionButton {
                                                    width: 128px;
                                                    primary: root.recording-index == i;
                                                    label: root.recording-index == i ? "录制中 · 取消" : "重录";
                                                    key-label: root.recording-index == i ? "" : root.shortcut-values[i];
                                                    clicked => {
                                                        if root.recording-index == i {
                                                            root.cancel-recording();
                                                        } else {
                                                            root.begin-recording(i);
                                                            recorder.focus();
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if root.tab == 6 : SaveRow {
                            horizontal-stretch: 1;
                            label: "保存快捷键";
                            dirty: root.keys-dirty;
                            saved => { root.save-settings-requested(); }
                            reverted => { root.revert-settings-requested(); }
                        }
                    }
                }
            }
        }
        if root.confirm-action != "" : Rectangle {
            x: 0px;
            y: 0px;
            width: root.width;
            height: root.height;
            background: #3E2A3373;
            TouchArea { scroll-event(event) => { return accept; } }
            FocusScope {
                init => { self.focus(); }
                key-pressed(event) => {
                    if event.text == Key.Escape { root.confirm-action = ""; }
                    return accept;
                }
            }
            Rectangle {
                x: (parent.width - self.width) / 2;
                y: (parent.height - self.height) / 2;
                width: 460px;
                height: confirmation.preferred-height;
                border-radius: 26px;
                border-width: 2px;
                border-color: DesignTokens.cocoa;
                background: DesignTokens.paper;
                drop-shadow-offset-y: 6px;
                drop-shadow-blur: 0px;
                drop-shadow-color: DesignTokens.cocoa;
                confirmation := VerticalLayout {
                    padding: 24px;
                    spacing: 16px;
                    SectionTitle {
                        font-size: 24px;
                        text: root.confirm-action == "end" ? "结束直播？" : root.confirm-action == "clear" ? "清空点歌队列？" : "恢复上一场？";
                    }
                    Label {
                        wrap: word-wrap;
                        color: DesignTokens.sub;
                        text: root.confirm-action == "end" ? "停止直播计时并保存本场记录。"
                            : root.confirm-action == "clear"
                                ? (root.is-singing ? "将停止当前演唱，并移除" : "将移除") + root.waiting-count + " 首待唱歌曲"
                                    + (root.suspended-model.length == 0 ? "" : "和 " + root.suspended-model.length + " 首挂起歌曲") + "。待审核请求会保留。"
                            : "当前场次将归档，上一场记录将复制到新场次。";
                    }
                    HorizontalLayout {
                        height: 36px;
                        alignment: end;
                        spacing: 12px;
                        ActionButton { label: "取消"; key-label: "Esc"; clicked => { root.confirm-action = ""; } }
                        ActionButton {
                            label: root.confirm-action == "clear" ? "清空队列" : root.confirm-action == "end" ? "结束直播" : "恢复上一场";
                            primary: true;
                            danger: root.confirm-action != "restore";
                            enabled: root.confirm-action != "clear" || (!root.is-break && (root.waiting-count > 0 || root.suspended-model.length > 0));
                            clicked => {
                                if root.confirm-action == "end" { root.end-requested(); }
                                else if root.confirm-action == "clear" { root.clear-requested(); }
                                else { root.restore-requested(); }
                                root.confirm-action = "";
                            }
                        }
                    }
                }
            }
        }
        if root.confirm-session-action != "" : Rectangle {
            x: 0px;
            y: 0px;
            width: root.width;
            height: root.height;
            background: #3E2A3373;
            TouchArea { clicked => { } }

            Rectangle {
                width: 460px;
                height: dialog-content.preferred-height;
                x: (parent.width - self.width) / 2;
                y: (parent.height - self.height) / 2;
                background: DesignTokens.paper;
                border-radius: 26px;
                border-width: 2px;
                border-color: DesignTokens.cocoa;
                drop-shadow-blur: 0px;
                drop-shadow-offset-y: 6px;
                drop-shadow-color: DesignTokens.cocoa;
                dialog-content := VerticalLayout {
                    padding: 24px;
                    spacing: 16px;
                    SectionTitle {
                        font-size: 22px;
                        text: root.confirm-session-action == "delete" ? "删除直播场次"
                            : root.confirm-session-action == "restore" ? "恢复直播场次" : "新建直播场次";
                    }
                    if root.confirm-session-id != "" : VerticalLayout {
                        spacing: 4px;
                        Label { text: "场次 " + root.confirm-session-id; font-weight: 600; wrap: word-wrap; }
                        Hint { text: root.confirm-session-summary; }
                    }
                    Label {
                        wrap: word-wrap;
                        text: root.confirm-session-action == "delete"
                            ? "将永久删除该场次的全部事件与记录。删除后无法恢复，建议先导出备份。"
                            : root.confirm-session-action == "restore"
                            ? "将归档当前场次，并复制所选场次的记录作为新场次。原场次会保留在历史列表中。"
                            : "将归档当前场次，并创建一个新的空白场次。";
                    }
                    HorizontalLayout {
                        alignment: end;
                        spacing: 8px;
                        ActionButton {
                            label: "取消";
                            width: 80px;
                            clicked => { root.clear-session-confirmation(); }
                        }
                        ActionButton {
                            width: 100px;
                            label: root.confirm-session-action == "delete" ? "确认删除"
                                : root.confirm-session-action == "restore" ? "确认恢复" : "确认新建";
                            primary: root.confirm-session-action != "delete";
                            danger: root.confirm-session-action == "delete";
                            clicked => {
                                if root.confirm-session-action == "delete" {
                                    root.delete-session-requested(root.confirm-session-id);
                                } else if root.confirm-session-action == "restore" {
                                    root.restore-session-requested(root.confirm-session-id);
                                } else if root.confirm-session-action == "new" {
                                    root.new-session-requested();
                                }
                                root.clear-session-confirmation();
                            }
                        }
                    }
                }
            }
        }
        if root.tab == 3 && root.library-dialog != "" : Rectangle {
            x: 0px;
            y: 0px;
            width: root.width;
            height: root.height;
            background: #3E2A3373;
            TouchArea { scroll-event(event) => { return accept; } }

            library-panel := Rectangle {
                private property <bool> deleting: root.library-dialog == "delete";
                private property <bool> importing: root.library-dialog == "import";
                private property <bool> submitted: false;
                width: min(parent.width - 48px, self.deleting ? 420px : 600px);
                height: min(parent.height - 32px, self.deleting ? 196px : self.importing ? 364px : 608px);
                x: (parent.width - self.width) / 2;
                y: (parent.height - self.height) / 2;
                background: DesignTokens.paper;
                border-radius: 26px;
                border-width: 2px;
                border-color: DesignTokens.cocoa;
                drop-shadow-color: DesignTokens.cocoa;
                drop-shadow-blur: 0px;
                drop-shadow-offset-y: 5px;

                VerticalLayout {
                    padding: 24px;
                    spacing: 16px;
                    SectionTitle {
                        height: 30px;
                        font-size: 24px;
                        text: root.library-dialog == "delete" ? "删除曲目"
                            : root.library-dialog == "import" ? "批量导入"
                            : root.library-song-id == "" ? "添加曲目" : "编辑曲目";
                    }
                    if root.library-dialog == "edit" : ScrollView {
                        vertical-stretch: 1;
                        min-height: 0px;
                        horizontal-scrollbar-policy: always-off;
                        VerticalLayout {
                            alignment: start;
                            spacing: 10px;
                            HorizontalLayout {
                                spacing: 12px;
                                Field { label: "歌名 *"; song-title: true; text <=> root.library-title; placeholder: "最多 " + SongNames.limit + " 字"; }
                                Field { label: "歌手"; text <=> root.library-artist; }
                                Field { width: 104px; label: "时长"; text <=> root.library-duration; placeholder: "03:45"; }
                            }
                            Field {
                                label: "语言 / 风格标签";
                                text <=> root.library-tags;
                                placeholder: "选择下方标签，或输入多个标签并用逗号分隔";
                            }
                            if root.library-tag-options.length > 0 : ScrollView {
                                height: 42px;
                                min-width: 0px;
                                vertical-scrollbar-policy: always-off;
                                HorizontalLayout {
                                    alignment: start;
                                    spacing: 6px;
                                    for tag in root.library-tag-options : ActionButton {
                                        visible: tag != "" && tag != "全部" && tag != "盲盒池";
                                        width: self.visible ? self.preferred-width + 10px : 0px;
                                        compact: true;
                                        label: tag;
                                        selected: root.library-has-tag(tag);
                                        clicked => { root.library-toggle-tag(tag); }
                                    }
                                }
                            }
                            Field { label: "点歌别名"; text <=> root.library-aliases; placeholder: "多个别名用逗号分隔"; }
                            HorizontalLayout {
                                spacing: 12px;
                                Field { label: "作词"; text <=> root.library-lyricist; }
                                Field { label: "作曲"; text <=> root.library-composer; }
                            }
                            Field { label: "演唱提示词"; text <=> root.library-cue; }
                            ToggleField { label: "允许进入盲盒池"; checked <=> root.library-blindbox; }
                        }
                    }
                    if root.library-dialog == "import" : VerticalLayout {
                        spacing: 10px;
                        Hint { text: "每行一首，歌名最多 " + SongNames.limit + " 字，格式为 歌名|标签1,标签2"; height: 20px; }
                        TextField {
                            multiline: true;
                            height: 194px;
                            text <=> root.bulk-import-text;
                            placeholder: "歌名|抒情,中文";
                        }
                    }
                    if root.library-dialog == "delete" : Label {
                        text: "确定从曲库删除《" + root.library-delete-title + "》吗？";
                        wrap: word-wrap;
                        overflow: elide;
                        min-height: 0px;
                        vertical-stretch: 1;
                    }
                    HorizontalLayout {
                        height: 36px;
                        spacing: 10px;
                        Hint {
                            text: library-panel.submitted && root.notice-error ? root.notice : "";
                            color: #b91c1c;
                            overflow: elide;
                            min-width: 0px;
                            horizontal-stretch: 1;
                        }
                        ActionButton {
                            label: "取消";
                            width: 78px;
                            clicked => { root.library-dialog = ""; }
                        }
                        ActionButton {
                            width: 100px;
                            label: library-panel.deleting ? "确认删除" : library-panel.importing ? "导入文本" : "保存曲目";
                            danger: library-panel.deleting;
                            primary: !library-panel.deleting;
                            enabled: library-panel.deleting ? root.library-delete-id != ""
                                : library-panel.importing ? root.trimmed(root.bulk-import-text) != ""
                                : SongNames.valid(root.library-title) || (root.library-song-id != "" && root.library-title == root.original-library-title);
                            clicked => {
                                library-panel.submitted = true;
                                if library-panel.deleting {
                                    root.delete-library-requested(root.library-delete-id);
                                    root.library-dialog = "";
                                } else if library-panel.importing {
                                    root.bulk-import-requested(root.bulk-import-text);
                                } else {
                                    root.save-library-requested();
                                }
                            }
                        }
                    }
                }
            }
        }
        if root.rename-queue-id != "" : Rectangle {
            x: 0;
            y: 0;
            width: root.width;
            height: root.height;
            background: #3E2A3373;

            TouchArea {
                clicked => { }
            }

            Rectangle {
                x: (parent.width - self.width) / 2;
                y: (parent.height - self.height) / 2;
                width: 480px;
                height: 232px;
                border-radius: 26px;
                border-width: 2px;
                border-color: DesignTokens.cocoa;
                background: DesignTokens.paper;
                drop-shadow-offset-y: 5px;
                drop-shadow-blur: 0px;
                drop-shadow-color: DesignTokens.cocoa;

                VerticalLayout {
                    padding: DesignTokens.space-5;
                    spacing: DesignTokens.space-3;

                    HorizontalLayout {
                        height: 30px;
                        SectionTitle { text: "修改歌曲名"; horizontal-stretch: 1; }
                        TitleCount { value: root.rename-queue-title; }
                    }
                    TextField {
                        text <=> root.rename-queue-title;
                        placeholder: "输入新的歌曲名";
                        autofocus: true;
                        key-pressed(event) => {
                            if event.text == Key.Escape {
                                root.rename-queue-id = "";
                                return accept;
                            }
                            return reject;
                        }
                        submitted => {
                            root.confirm-rename();
                        }
                    }
                    Hint {
                        text: SongNames.length(root.rename-queue-title) > SongNames.limit
                            ? "歌名最多 " + SongNames.limit + " 字，请缩短后保存"
                            : "只修改这条点歌，之后演唱和统计都会按新歌名记录。";
                        color: SongNames.length(root.rename-queue-title) > SongNames.limit ? DesignTokens.danger : DesignTokens.muted;
                    }
                    Rectangle { vertical-stretch: 1; }
                    HorizontalLayout {
                        spacing: DesignTokens.space-3;
                        alignment: end;
                        ActionButton {
                            label: "取消";
                            width: 92px;
                            clicked => { root.rename-queue-id = ""; }
                        }
                        ActionButton {
                            label: "保存";
                            width: 92px;
                            primary: true;
                            enabled: SongNames.valid(root.rename-queue-title);
                            clicked => { root.confirm-rename(); }
                        }
                    }
                }
            }
        }


        if root.notice != "" && !root.inline-notice : Rectangle {
            width: min(540px, max(216px, message.preferred-width + 40px)); height: 44px;
            x: root.width - self.width - 24px; y: root.height - self.height - 24px;
            background: root.notice-error ? #991b1b : #182235; border-radius: 12px;
            message := Text { width: parent.width - 32px; text: root.notice; overflow: elide; color: white; horizontal-alignment: center; }
            TouchArea { clicked => { root.notice = ""; } }
        }
    }
}
