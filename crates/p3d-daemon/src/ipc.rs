//! Newline-delimited JSON over stdin and stdout. See `docs/ipc.md`.
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::Write;

/// Longest request line accepted.
pub const MAX_LINE: usize = 1_000_000;

#[derive(Debug, Deserialize)]
pub struct Request {
    pub id: u64,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

pub fn parse(line: &str) -> Result<Request, String> {
    if line.len() > MAX_LINE {
        return Err("Request too large".into());
    }
    serde_json::from_str(line).map_err(|e| format!("Bad request: {e}"))
}

pub fn response(id: u64, result: Result<Value, String>) -> Value {
    match result {
        Ok(v) => json!({"id": id, "ok": v}),
        Err(e) => json!({"id": id, "error": e}),
    }
}

/// Line-atomic write to the client.
pub fn send(message: &Value) {
    let mut out = std::io::stdout().lock();
    // A closed pipe means the client is gone; the read loop then ends.
    let _ = writeln!(out, "{message}").and_then(|()| out.flush());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_requests() {
        let r = parse(r#"{"id":3,"method":"snapshot"}"#).unwrap();
        assert_eq!((r.id, r.method.as_str(), r.params), (3, "snapshot", Value::Null));
        assert!(parse("nope").is_err());
        assert!(parse(&" ".repeat(MAX_LINE + 1)).is_err());
    }

    #[test]
    fn shapes_responses() {
        assert_eq!(response(1, Ok(json!(2))), json!({"id": 1, "ok": 2}));
        assert_eq!(response(1, Err("x".into())), json!({"id": 1, "error": "x"}));
    }
}
