//! 词汇层：按钮和链接的文案说了要做什么吗、同一个东西全站叫同一个名吗。
//!
//! 对应 Grice：量准则（信息不足）与质准则（文案不诚实）。

use std::collections::{BTreeMap, BTreeSet};

use crate::dom::Document;
use crate::model::Finding;
use crate::rules::Rules;

const BASE_VERBS: &[&str] = &[
    "提交",
    "确定",
    "保存",
    "取消",
    "发送",
    "继续",
    "下一步",
    "确认",
    "搜索",
    "查询",
    "返回",
    "关闭",
];
const VAGUE_LINKS: &[&str] = &[
    "点击这里",
    "点这里",
    "这里",
    "更多",
    "了解更多",
    "详情",
    "read more",
    "click here",
    "more",
    "link",
];

fn clickable_text(doc: &Document, index: usize) -> String {
    let node = &doc.nodes[index];
    if node.tag == "input" {
        return node
            .attrs
            .get("value")
            .map(|value| value.trim().to_string())
            .unwrap_or_default();
    }
    doc.text(index).trim().to_string()
}

fn is_clickable(doc: &Document, index: usize) -> bool {
    let node = &doc.nodes[index];
    match node.tag.as_str() {
        "button" => true,
        "a" => {
            node.attrs.contains_key("href")
                || node.attrs.get("role").map(String::as_str) == Some("button")
        }
        "input" => matches!(
            node.attrs.get("type").map(String::as_str),
            Some("submit" | "button" | "reset")
        ),
        _ => false,
    }
}

fn cta_finding(doc: &Document, index: usize, page: &str) -> Option<Finding> {
    let label = clickable_text(doc, index);
    let where_ = doc.describe(index);
    let line = doc.nodes[index].line;
    if label.is_empty() {
        return Some(Finding::new(
            "lexical",
            "empty_cta",
            page,
            where_,
            line,
            "这个可点元素的文字是空的：读者不知道点下去会发生什么（读屏软件只会念「按钮」）"
                .to_string(),
            "quantity",
            "写清动作与对象，例如「创建订单」「下载发票」",
        ));
    }
    let lowered = label.to_ascii_lowercase();
    if VAGUE_LINKS.contains(&lowered.as_str()) || VAGUE_LINKS.contains(&label.as_str()) {
        return Some(Finding::new(
            "lexical",
            "vague_link",
            page,
            where_,
            line,
            format!("「{label}」脱离上下文就没有意义：读者扫列表时不知道它会打开什么"),
            "quality",
            "把目的地写进文案（「查看 10 月账单」），别用「点击这里」",
        ));
    }
    if BASE_VERBS.contains(&label.as_str()) {
        return Some(Finding::new(
            "lexical",
            "cta_without_object",
            page,
            where_,
            line,
            format!("「{label}」只说了动作没说对象：读者要回想自己在提交什么"),
            "quantity",
            "补上对象（「提交工单」「保存地址」），一屏多个同类按钮时尤其要紧",
        ));
    }
    if label.chars().count() <= 1 {
        return Some(Finding::new(
            "lexical",
            "cta_too_short",
            page,
            where_,
            line,
            format!("「{label}」只有一个字符：图标或单字按钮在正文里几乎不可识别"),
            "manner",
            "补成动词加对象，或同时给出 aria-label",
        ));
    }
    None
}

/// 一个页面的词汇层检查。
pub fn check(doc: &Document, page: &str, rules: &Rules) -> Vec<Finding> {
    let jargon = rules.string_list("lexical", "jargon");
    let mut out = Vec::new();

    for index in doc.walk(doc.root) {
        if is_clickable(doc, index)
            && let Some(finding) = cta_finding(doc, index, page)
        {
            out.push(finding);
        }
    }

    for index in doc.walk(doc.root) {
        let tag = doc.nodes[index].tag.as_str();
        if !matches!(tag, "p" | "li" | "div" | "span" | "td") {
            continue;
        }
        let text = doc.text(index);
        if text.is_empty() {
            continue;
        }
        let Some(hit) = jargon.iter().find(|word| text.contains(word.as_str())) else {
            continue;
        };
        out.push(Finding::new(
            "lexical",
            "jargon",
            page,
            doc.describe(index),
            doc.nodes[index].line,
            format!("页面文案里出现内部术语「{hit}」：用户不知道它指什么"),
            "manner",
            "换成用户自己的说法，术语留在文档里",
        ));
        break;
    }
    out
}

/// 全站术语一致：同一个概念在不同地方用了不同说法。
pub fn check_terms(pages: &[(String, Document)], rules: &Rules) -> Vec<Finding> {
    let groups = rules.string_groups("lexical", "synonym_groups");
    if groups.is_empty() {
        return Vec::new();
    }

    let mut usage: BTreeMap<Vec<String>, BTreeSet<String>> = BTreeMap::new();
    for (_, doc) in pages {
        let text = doc
            .walk(doc.root)
            .into_iter()
            .map(|index| doc.text(index))
            .collect::<Vec<_>>()
            .join("\n");
        for group in &groups {
            for word in group {
                if text.contains(word.as_str()) {
                    usage.entry(group.clone()).or_default().insert(word.clone());
                }
            }
        }
    }

    let mut out = Vec::new();
    for (_, words) in usage {
        if words.len() < 2 {
            continue;
        }
        let shown = words.iter().cloned().collect::<Vec<_>>().join("、");
        out.push(Finding::new(
            "lexical",
            "term_drift",
            "<site>",
            "<全站>".to_string(),
            0,
            format!(
                "同一个东西有 {} 种叫法（{shown}）：用户在页面之间走时会怀疑是不是不同的东西",
                words.len()
            ),
            "manner",
            "选一个作为正名，其余改掉",
        ));
    }
    out
}
