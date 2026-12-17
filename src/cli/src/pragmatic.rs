//! 语用层：意图传达到了吗——这页要让用户做什么，三秒内看得出来吗。
//!
//! 对应 Grice：质准则（不误导）与方式准则（一眼能懂）。

use std::collections::HashSet;

use crate::contrast::{parse_color, ratio};
use crate::dom::Document;
use crate::model::Finding;
use crate::rules::Rules;

const ERROR_HINTS: &[&str] = &["error", "invalid", "warning", "danger", "alert"];
const ACTION_WORDS: &[&str] = &[
    "请", "应该", "必须", "不能", "需要", "输入", "填写", "改成", "重试", "见 ", "用 ",
];
const FORM_FIELDS: &[&str] = &["input", "select", "textarea"];

fn inline_color(doc: &Document, index: usize, prop: &str) -> String {
    let style = doc.nodes[index]
        .attrs
        .get("style")
        .map(String::as_str)
        .unwrap_or("");
    for part in style.split(';') {
        let (name, value) = part.split_once(':').unwrap_or((part, ""));
        if name.trim().eq_ignore_ascii_case(prop) {
            return value.trim().to_string();
        }
    }
    String::new()
}

/// 往上找第一个带背景色的祖先，作为对比度的底。
fn background_above(doc: &Document, index: usize) -> String {
    let mut current = Some(index);
    while let Some(node) = current {
        let color = inline_color(doc, node, "background-color");
        let color = if color.is_empty() {
            inline_color(doc, node, "background")
        } else {
            color
        };
        let color = if color.is_empty() {
            doc.nodes[node]
                .attrs
                .get("bgcolor")
                .cloned()
                .unwrap_or_default()
        } else {
            color
        };
        if !color.is_empty() && parse_color(&color).is_some() {
            return color;
        }
        current = doc.nodes[node].parent;
    }
    String::new()
}

fn has_accessible_name(doc: &Document, index: usize, labelled: &HashSet<String>) -> bool {
    let node = &doc.nodes[index];
    if node.attrs.contains_key("aria-label") || node.attrs.contains_key("aria-labelledby") {
        return true;
    }
    if matches!(
        node.attrs.get("type").map(String::as_str),
        Some("submit" | "button" | "reset" | "hidden")
    ) {
        return true;
    }
    node.attrs
        .get("id")
        .map(|id| labelled.contains(id))
        .unwrap_or(false)
}

fn contrast_finding(doc: &Document, index: usize, page: &str) -> Option<Finding> {
    let foreground = parse_color(&inline_color(doc, index, "color"))?;
    let background = parse_color(&background_above(doc, index))?;
    let value = ratio(foreground, background);
    if value >= 4.5 {
        return None;
    }
    Some(Finding::new(
        "pragmatic",
        "low_contrast",
        page,
        doc.describe(index),
        doc.nodes[index].line,
        format!("这段文字与背景的对比度只有 {value:.1}：正文要求 4.5，低于这个数在亮环境下看不清"),
        "manner",
        "调深文字或调浅背景；只有 18pt 以上的大字号才可以放宽到 3.0",
    ))
}

fn describe_src(doc: &Document, index: usize) -> String {
    let source = doc.nodes[index]
        .attrs
        .get("src")
        .map(String::as_str)
        .unwrap_or("");
    if source.is_empty() {
        "<img>".to_string()
    } else {
        let snippet: String = source.chars().take(40).collect();
        format!("<img src=\"{snippet}\">")
    }
}

/// 一个页面的语用层检查。
pub fn check(doc: &Document, page: &str, rules: &Rules) -> Vec<Finding> {
    let min_error_chars = rules.usize("pragmatic", "error_msg_min_chars", 8);
    let max_first_screen = rules.usize("pragmatic", "first_screen_elements", 30);
    let mut out = Vec::new();

    let labelled: HashSet<String> = doc
        .find_all(doc.root, &["label"])
        .into_iter()
        .filter_map(|index| doc.nodes[index].attrs.get("for").cloned())
        .collect();

    for index in doc.walk(doc.root) {
        let node = &doc.nodes[index];
        if node.tag == "img" && !node.attrs.contains_key("alt") {
            out.push(Finding::new(
                "pragmatic",
                "img_no_alt",
                page,
                describe_src(doc, index),
                node.line,
                "图片没有 alt：读屏用户听不到，图片挂了也看不出原来是什么".to_string(),
                "relation",
                "写 alt 描述图里的信息；纯装饰写成 alt=\"\"",
            ));
        }
        if FORM_FIELDS.contains(&node.tag.as_str()) && !has_accessible_name(doc, index, &labelled) {
            out.push(Finding::new(
                "pragmatic",
                "input_no_label",
                page,
                doc.describe(index),
                node.line,
                "这个输入框没有 label：用户不知道要填什么（placeholder 一输入就消失）".to_string(),
                "quality",
                "加 <label for>，或用 aria-label",
            ));
        }
    }

    for index in doc.walk(doc.root) {
        let node = &doc.nodes[index];
        let marker = format!(
            "{} {}",
            node.attrs.get("class").map(String::as_str).unwrap_or(""),
            node.attrs.get("id").map(String::as_str).unwrap_or("")
        )
        .to_ascii_lowercase();
        if !ERROR_HINTS.iter().any(|hint| marker.contains(hint)) {
            continue;
        }
        let text = doc.text(index).trim().to_string();
        if text.is_empty()
            || text.chars().count() >= min_error_chars
            || ACTION_WORDS.iter().any(|word| text.contains(word))
        {
            continue;
        }
        out.push(Finding::new(
            "pragmatic",
            "vague_error",
            page,
            doc.describe(index),
            node.line,
            format!("错误提示「{text}」只说了不许什么，没说该怎么办"),
            "manner",
            "补成「哪里错了 + 该怎么改」，例如「邮箱缺少 @，请检查拼写」",
        ));
    }

    if let Some(html_node) = doc
        .walk(doc.root)
        .into_iter()
        .find(|index| doc.nodes[*index].tag == "html")
        && !doc.nodes[html_node].attrs.contains_key("lang")
    {
        out.push(Finding::new(
            "pragmatic",
            "no_lang",
            page,
            "<html>".to_string(),
            doc.nodes[html_node].line,
            "<html> 没有 lang：读屏软件会用错语音，中文页面被按英文念".to_string(),
            "manner",
            "写 <html lang=\"zh-CN\">",
        ));
    }

    if let Some(h1) = doc
        .walk(doc.root)
        .into_iter()
        .find(|index| doc.nodes[*index].tag == "h1")
    {
        let position = doc
            .walk(doc.root)
            .into_iter()
            .position(|index| index == h1)
            .map(|position| position + 1)
            .unwrap_or(0);
        if position > max_first_screen {
            out.push(Finding::new(
                "pragmatic",
                "intent_below_fold",
                page,
                doc.describe(h1),
                doc.nodes[h1].line,
                format!("标题排在页面第 {position} 个元素：用户在首屏看不到这页是干什么的"),
                "quantity",
                "把标题与主操作提到前面，装饰性区块往后放",
            ));
        }
    }

    for index in doc.walk(doc.root) {
        if let Some(finding) = contrast_finding(doc, index, page) {
            out.push(finding);
        }
    }
    out
}
