//! 从我们自己的 v1.0.4 server/lib/autoStart.mjs 重写。
//! 手动结束同一场直播后，不能每 10 秒又被自动拉起来；新一场 live 才允许。
use crate::State;
use serde_json::Value;

fn num(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.parse::<f64>().unwrap_or(f64::NAN),
        _ => 0.0,
    }
}
pub fn should_auto_start(state: &State, danmaku: Option<&Value>, settings: &Value) -> bool {
    if settings.get("autoStartOnLive") == Some(&Value::Bool(false)) {
        return false;
    }
    let Some(d) = danmaku else { return false };
    if d.get("status").and_then(Value::as_str) != Some("live") {
        return false;
    }
    if state.started_at.unwrap_or(0) != 0 && state.ended_at.is_none() {
        return false;
    }
    let ds = num(d.get("startedAt"));
    if let Some(end) = state.ended_at.filter(|v| *v != 0) {
        return ds > end as f64;
    }
    let blocked = num(settings.get("autoStartBlockedAt"));
    if blocked == 0.0 {
        return true;
    }
    if blocked.is_nan() {
        return false;
    }
    ds > blocked
}
