//! 发射：把动作算出的结果印出去。

use crate::outcome::Outcome;

/// 印结果：`--json` 给信封，否则逐行给人看。
pub fn emit(outcome: &Outcome, json: bool) {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&outcome.to_json()).unwrap_or_default()
        );
    } else {
        for line in &outcome.lines {
            println!("{line}");
        }
    }
}
