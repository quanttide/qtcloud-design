//! `numeric`：交互设计评判的数字面。
//!
//! 十二条评判原则里，机器只判得了两条的数字面：第九条的字号（中文微排版）与第五条的主按钮（主行动唯一）。
//! `numeric` 扫 HTML 交付物：`font-size` 低于 12px 报缺陷、12–14px 报嫌疑；class 含 `primary` 的按钮
//! 一个文件多于一个报嫌疑（多屏合订本可豁免，归逐屏自查）。

mod render;

use std::path::{Path, PathBuf};

use crate::dom;

/// 第九条的两条线：辅助文字 ≥ 12px，正文 ≥ 14px；更小一律是缺陷。
const MIN_AUX_PX: f64 = 12.0;
const MIN_BODY_PX: f64 = 14.0;
/// rem 的根字号：浏览器缺省 16px。没解析 `<html>` 的自定义根字号，先按缺省算。
const ROOT_PX: f64 = 16.0;
/// 走查时跳过的目录。
const SKIP_DIRS: [&str; 4] = [".git", "node_modules", "target", "_build"];

/// 一处命中。报的是嫌疑不是判决：逐处读上下文再改。
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub path: String,
    pub line: usize,
    pub severity: Severity,
    /// `font`（第九条）或 `primary`（第五条）
    pub kind: &'static str,
    pub excerpt: String,
    pub advice: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// 违反原则：更小的中文文字一律视为缺陷
    Error,
    /// 嫌疑：分不出正文与辅助，也分不出单屏与多屏合订本
    Suspect,
}

impl Severity {
    fn label(self) -> &'static str {
        match self {
            Severity::Error => "缺陷",
            Severity::Suspect => "嫌疑",
        }
    }
}

/// 一篇交付物的数字面。全零表示一个 `<style>` 也没有的裸 HTML。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Status {
    /// `font-size` 声明总数（px + rem + em）
    pub fonts: usize,
    pub px: usize,
    pub rem: usize,
    /// em 相对父级，换算不了，只计数
    pub em: usize,
    /// 可换算声明里的最小字号（px 计）；一处都换算不出来时为空
    pub min_px: Option<f64>,
    /// class 含 primary 的按钮数
    pub primaries: usize,
}

impl Status {
    fn merge(&mut self, other: &Status) {
        self.fonts += other.fonts;
        self.px += other.px;
        self.rem += other.rem;
        self.em += other.em;
        self.min_px = match (self.min_px, other.min_px) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, b) => b,
        };
        self.primaries += other.primaries;
    }
}

/// 一篇交付物：先给数字，再给命中。
pub fn check(rel: &str, text: &str) -> (Status, Vec<Finding>) {
    let mut status = Status::default();
    let mut findings = Vec::new();

    for (line, excerpt, px) in scan_font_sizes(text) {
        match px {
            Some(value) => {
                status.px += 1;
                status.min_px = Some(status.min_px.map_or(value, |cur| cur.min(value)));
                if value < MIN_AUX_PX {
                    findings.push(Finding {
                        path: rel.to_string(),
                        line,
                        severity: Severity::Error,
                        kind: "font",
                        excerpt,
                        advice: "第九条：更小的中文文字一律视为缺陷；辅助文字 ≥ 12px，正文 ≥ 14px"
                            .to_string(),
                    });
                } else if value < MIN_BODY_PX {
                    findings.push(Finding {
                        path: rel.to_string(),
                        line,
                        severity: Severity::Suspect,
                        kind: "font",
                        excerpt,
                        advice: "第九条：12–14px 只够辅助文字；是正文就得抬到 ≥ 14px".to_string(),
                    });
                }
            }
            None => {
                status.em += 1;
            }
        }
        status.fonts += 1;
    }

    let doc = dom::parse(text);
    let primary_buttons: Vec<usize> = doc
        .find_all(doc.root, &["button"])
        .into_iter()
        .filter(|&idx| {
            doc.nodes[idx]
                .attrs
                .get("class")
                .is_some_and(|class| has_primary_token(class))
        })
        .collect();
    status.primaries = primary_buttons.len();
    if primary_buttons.len() > 1 {
        let second = primary_buttons[1];
        let class = doc.nodes[second]
            .attrs
            .get("class")
            .map(String::as_str)
            .unwrap_or("primary");
        findings.push(Finding {
            path: rel.to_string(),
            line: doc.nodes[second].line,
            severity: Severity::Suspect,
            kind: "primary",
            excerpt: truncate(&format!("<button class=\"{class}\""), 60),
            advice: format!(
                "第五条：主行动唯一；本文件 class 含 primary 的按钮共 {} 个——多屏合订本可豁免，逐屏自查",
                primary_buttons.len()
            ),
        });
    }

    (status, findings)
}

fn has_primary_token(class: &str) -> bool {
    class
        .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
        .any(|token| token == "primary")
}

/// 扫描源码里的 `font-size: <num><px|rem|em>`，返回（行号，摘录，换算后的 px；em 为 None）。
fn scan_font_sizes(text: &str) -> Vec<(usize, String, Option<f64>)> {
    let bytes = text.as_bytes();
    let lower = text.to_ascii_lowercase();
    let lbytes = lower.as_bytes();
    let needle = b"font-size";
    let mut out = Vec::new();
    let mut pos = 0usize;

    while pos + needle.len() <= lbytes.len() {
        let Some(rel) = lower[pos..].find("font-size") else {
            break;
        };
        let start = pos + rel;
        let end_kw = start + needle.len();
        pos = end_kw;

        if start > 0 && is_ident_byte(bytes[start - 1]) {
            continue;
        }
        let mut i = end_kw;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b':' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let num_start = i;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
            i += 1;
        }
        if i == num_start {
            continue;
        }
        let num_end = i;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let unit_start = i;
        let unit = if lbytes[unit_start..].starts_with(b"rem") {
            "rem"
        } else if lbytes[unit_start..].starts_with(b"px") {
            "px"
        } else if lbytes[unit_start..].starts_with(b"em") {
            "em"
        } else {
            continue;
        };
        let match_end = unit_start + unit.len();
        if match_end < bytes.len() && is_ident_byte(bytes[match_end]) {
            continue;
        }
        let value: f64 = text[num_start..num_end].parse().unwrap_or(0.0);
        let px = match unit {
            "px" => Some(value),
            "rem" => Some(value * ROOT_PX),
            _ => None,
        };
        out.push((
            line_of(text, start),
            truncate(&text[start..match_end], 60),
            px,
        ));
        pos = match_end;
    }
    out
}

fn is_ident_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn line_of(text: &str, offset: usize) -> usize {
    text[..offset].lines().count().max(1)
}

fn truncate(text: &str, max: usize) -> String {
    let mut out = String::new();
    for (index, ch) in text.chars().enumerate() {
        if index >= max {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

/// 要走查的 HTML 文件：给文件就走查它，给目录就递归找 `.html`。
fn html_files(root: &Path) -> Vec<PathBuf> {
    if root.is_file() {
        return vec![root.to_path_buf()];
    }
    let mut out = Vec::new();
    collect(root, &mut out);
    out.sort();
    out
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| SKIP_DIRS.contains(&name))
            {
                continue;
            }
            collect(&path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("html") {
            out.push(path);
        }
    }
}

fn rel_of(path: &Path, base: Option<&Path>) -> String {
    match base {
        Some(base) => path
            .strip_prefix(base)
            .unwrap_or(path)
            .display()
            .to_string(),
        None => path.display().to_string(),
    }
}

/// `numeric`：0 没命中 / 1 有命中 / 2 有文件读不了。
pub fn run(root: &Path, top: usize, json: bool) -> i32 {
    let base = if root.is_dir() { Some(root) } else { None };
    let files = html_files(root);
    if files.is_empty() {
        println!("设计走查：没有 HTML 文件");
        return 0;
    }

    let mut rows: Vec<(String, Status, Vec<Finding>)> = Vec::new();
    let mut broken = Vec::new();
    for path in &files {
        let rel = rel_of(path, base);
        let Ok(text) = std::fs::read_to_string(path) else {
            broken.push(rel);
            continue;
        };
        let (status, findings) = check(&rel, &text);
        rows.push((rel, status, findings));
    }
    for path in &broken {
        eprintln!("读不了：{path}");
    }

    if json {
        render::render_json(&rows);
        return exit_code(&rows, &broken);
    }

    match rows.as_slice() {
        [(rel, status, findings)] => render::print_single(rel, status, findings),
        many => {
            render::print_status_rows(many, top);
            let all: Vec<Finding> = many
                .iter()
                .flat_map(|(_, _, findings)| findings.iter().cloned())
                .collect();
            render::print_findings(&all);
        }
    }
    exit_code(&rows, &broken)
}

fn exit_code(rows: &[(String, Status, Vec<Finding>)], broken: &[String]) -> i32 {
    if !broken.is_empty() {
        return 2;
    }
    i32::from(rows.iter().any(|(_, _, findings)| !findings.is_empty()))
}
