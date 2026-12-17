//! 结果：一次动作的答复。
//!
//! 四样：`ok` 通不通、`lines` 给人看的话、`data` 给脚本与窗口的那一栏。

use serde_json::{Value, json};

/// 一次动作的答复。
pub struct Outcome {
    pub ok: bool,
    pub lines: Vec<String>,
    pub data: Option<Value>,
}

impl Outcome {
    /// 信封：四样，`data` 有才写。
    pub fn to_json(&self) -> Value {
        let mut envelope = serde_json::Map::new();
        envelope.insert("ok".to_string(), json!(self.ok));
        envelope.insert("lines".to_string(), json!(self.lines));
        if let Some(data) = &self.data {
            envelope.insert("data".to_string(), data.clone());
        }
        Value::Object(envelope)
    }
}
