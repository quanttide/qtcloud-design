//! `review` 的文本渲染与指标页名提取。

use std::collections::BTreeMap;
use std::path::Path;

use crate::model::{Finding, LAYERS, layer_name, principle_name};

pub(super) fn page_label(url: &str) -> String {
    if let Some(path) = url.strip_prefix("file://") {
        return Path::new(path)
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| url.to_string());
    }
    url.split_once("://")
        .map(|(_, rest)| rest.to_string())
        .unwrap_or_else(|| url.to_string())
}

pub(super) fn render(findings: &[Finding], top: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut by_layer: BTreeMap<&str, Vec<&Finding>> = BTreeMap::new();
    for finding in findings {
        by_layer
            .entry(finding.layer.as_str())
            .or_default()
            .push(finding);
    }
    for layer in LAYERS {
        let Some(group) = by_layer.get(layer) else {
            continue;
        };
        out.push(String::new());
        out.push(format!("【{}】{} 处", layer_name(layer), group.len()));
        let mut shown: BTreeMap<&str, usize> = BTreeMap::new();
        for finding in group {
            let count = shown.entry(finding.kind.as_str()).or_default();
            if top > 0 && *count >= top {
                continue;
            }
            *count += 1;
            out.push(format!(
                "  [{}] {}:{}  {}",
                finding.kind, finding.path, finding.line, finding.location
            ));
            out.push(format!("      问题：{}", finding.message));
            out.push(format!(
                "      依据：违反{}",
                principle_name(&finding.principle)
            ));
            out.push(format!("      建议：{}", finding.advice));
        }
    }
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for finding in findings {
        *counts.entry(finding.layer.as_str()).or_default() += 1;
    }
    let summary = if counts.is_empty() {
        "无".to_string()
    } else {
        counts
            .iter()
            .map(|(layer, count)| format!("{} {count}", layer_name(layer)))
            .collect::<Vec<_>>()
            .join("，")
    };
    out.push(String::new());
    out.push(format!("合计 {} 处（{summary}）", findings.len()));
    if !findings.is_empty() {
        out.push("报的是用户视角的风险，不是错误：逐条对着页面看再改。".to_string());
    }
    out
}
