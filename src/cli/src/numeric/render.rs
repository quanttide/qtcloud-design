//! 数字面走查的文本与 JSON 输出。

use serde_json::json;

use super::{Finding, Severity, Status};

pub(super) fn print_single(rel: &str, status: &Status, findings: &[Finding]) {
    println!("设计走查：{rel}");
    println!(
        "  font-size 声明 {} 处（px {}，rem {}，em {}），{}",
        status.fonts,
        status.px,
        status.rem,
        status.em,
        match status.min_px {
            Some(px) => format!("最小 {px:.1}px（rem 按 16px 根换算）"),
            None => "换算不出最小字号".to_string(),
        }
    );
    println!("  class 含 primary 的按钮 {} 个", status.primaries);
    print_findings(findings);
}

pub(super) fn print_status_rows(rows: &[(String, Status, Vec<Finding>)], top: usize) {
    let mut sorted: Vec<&(String, Status, Vec<Finding>)> = rows.iter().collect();
    sorted.sort_by(|a, b| b.2.len().cmp(&a.2.len()).then_with(|| a.0.cmp(&b.0)));
    let mut total = Status::default();
    let mut hits = 0usize;
    for (_, status, findings) in rows {
        total.merge(status);
        hits += findings.len();
    }
    println!(
        "设计走查：{} 个文件，font-size 声明 {} 处（最小 {}），primary 按钮 {} 个，命中 {} 处（按命中数从多到少，最多列 {top} 个）",
        rows.len(),
        total.fonts,
        match total.min_px {
            Some(px) => format!("{px:.1}px"),
            None => "—".to_string(),
        },
        total.primaries,
        hits
    );
    for (rel, status, findings) in sorted.iter().take(top) {
        println!(
            "  {rel}  字号 {} 处 最小 {}  primary {} 个  命中 {}",
            status.fonts,
            match status.min_px {
                Some(px) => format!("{px:.1}px"),
                None => "—".to_string(),
            },
            status.primaries,
            findings.len()
        );
    }
    if rows.len() > top {
        println!("  （还有 {} 个文件没列）", rows.len() - top);
    }
}

pub(super) fn print_findings(findings: &[Finding]) {
    if findings.is_empty() {
        println!("没有命中：字号与主按钮都在线上");
        return;
    }
    println!("命中 {} 处：", findings.len());
    for finding in findings {
        println!(
            "  [{}] {} L{}  {}",
            finding.severity.label(),
            finding.kind,
            finding.line,
            finding.excerpt
        );
        println!("          → {}", finding.advice);
    }
    println!("报的是嫌疑不是判决：逐处读上下文再改。");
}

pub(super) fn render_json(rows: &[(String, Status, Vec<Finding>)]) {
    let files: Vec<serde_json::Value> = rows
        .iter()
        .map(|(rel, status, _)| {
            json!({
                "path": rel,
                "fonts": status.fonts,
                "px": status.px,
                "rem": status.rem,
                "em": status.em,
                "min_px": status.min_px.map(|px| (px * 100.0).round() / 100.0),
                "primaries": status.primaries,
            })
        })
        .collect();
    let hits: Vec<serde_json::Value> = rows
        .iter()
        .flat_map(|(_, _, findings)| findings.iter())
        .map(|finding| {
            json!({
                "kind": finding.kind,
                "severity": match finding.severity {
                    Severity::Error => "error",
                    Severity::Suspect => "suspect",
                },
                "path": finding.path,
                "line": finding.line,
                "excerpt": finding.excerpt,
                "advice": finding.advice,
            })
        })
        .collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "files": files,
            "findings": hits,
        }))
        .unwrap_or_else(|_| "{}".to_string())
    );
}
