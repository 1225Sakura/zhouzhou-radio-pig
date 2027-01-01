use serde_json::Value;

use crate::{js, State};

pub fn should_auto_start(state: &State, danmaku: Option<&Value>, settings: &Value) -> bool {
    if settings.get("autoStartOnLive") == Some(&Value::Bool(false)) {
        return false;
    }
    let Some(danmaku) = danmaku else {
        return false;
    };
    if danmaku.get("status").and_then(Value::as_str) != Some("live") {
        return false;
    }
    if state.started_at.is_some_and(|value| value != 0) && state.ended_at.is_none() {
        return false;
    }
    let d_started = js::number(danmaku.get("startedAt"));
    if let Some(ended_at) = state.ended_at.filter(|value| *value != 0) {
        return d_started > ended_at as f64;
    }
    let blocked = js::number(settings.get("autoStartBlockedAt"));
    if blocked != 0.0 && !blocked.is_nan() {
        return d_started > blocked;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn state(started_at: Option<i64>, ended_at: Option<i64>) -> State {
        let mut state = State::initial(json!({}));
        state.started_at = started_at;
        state.ended_at = ended_at;
        state
    }

    fn live(started_at: i64) -> Value {
        json!({"status":"live","startedAt":started_at})
    }

    #[test]
    fn new_live_without_active_session_auto_starts_once() {
        assert!(should_auto_start(
            &state(None, None),
            Some(&live(100)),
            &json!({})
        ));
        assert!(!should_auto_start(
            &state(Some(100), None),
            Some(&live(100)),
            &json!({})
        ));
    }

    #[test]
    fn manual_end_blocks_same_live_but_allows_next_live() {
        let ended = state(Some(100), Some(200));
        assert!(!should_auto_start(&ended, Some(&live(100)), &json!({})));
        assert!(should_auto_start(&ended, Some(&live(250)), &json!({})));
        assert!(!should_auto_start(
            &ended,
            Some(&live(250)),
            &json!({"autoStartOnLive": false})
        ));
        assert!(!should_auto_start(&ended, None, &json!({})));
    }

    #[test]
    fn persisted_block_survives_reset_to_blank_session() {
        let reset = state(None, None);
        let settings = json!({"autoStartBlockedAt": 200});
        assert!(!should_auto_start(&reset, Some(&live(100)), &settings));
        assert!(should_auto_start(&reset, Some(&live(250)), &settings));
    }
}
