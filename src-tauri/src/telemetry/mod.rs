//! 埋点接收（M0 骨架）。
//!
//! 前端队列批量上报；本命令仅做合法性与体积校验后返回确认。
//! M6 里程碑接入真实服务端：签名、压缩、按渠道分流。

#[derive(serde::Deserialize)]
pub struct TelemetryEventIn {
    pub name: String,
    pub props: serde_json::Value,
    pub ts: u64,
}

#[tauri::command]
pub fn telemetry_report(events: Vec<TelemetryEventIn>) -> Result<usize, String> {
    const MAX_BATCH: usize = 100;
    const MAX_NAME_LEN: usize = 64;
    const MAX_FUTURE_SKEW_MS: u64 = 5 * 60 * 1000;
    if events.len() > MAX_BATCH {
        return Err(format!("batch too large: {} > {MAX_BATCH}", events.len()));
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    for e in &events {
        if e.name.is_empty() || e.name.len() > MAX_NAME_LEN {
            return Err("invalid event name".into());
        }
        if !e.props.is_object() {
            return Err("props must be an object".into());
        }
        // 拒绝明显来自未来的时间戳（时钟异常/伪造）
        if e.ts.saturating_sub(now) > MAX_FUTURE_SKEW_MS {
            return Err("event timestamp out of range".into());
        }
    }
    // M0：丢弃（本地确认）；M6：转发埋点接收服务。
    Ok(events.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(ts: u64) -> TelemetryEventIn {
        TelemetryEventIn {
            name: "e".into(),
            props: serde_json::json!({}),
            ts,
        }
    }

    #[test]
    fn rejects_oversized_batch() {
        let v: Vec<_> = (0..101).map(|_| event(0)).collect();
        assert!(telemetry_report(v).is_err());
    }

    #[test]
    fn rejects_future_timestamps() {
        let far_future = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64
            + 60 * 60 * 1000;
        assert!(telemetry_report(vec![event(far_future)]).is_err());
    }
}
