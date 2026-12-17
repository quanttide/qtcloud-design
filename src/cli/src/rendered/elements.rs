//! 渲染期判据里逐元素的那三条：点击目标、计算对比度、行宽。

use serde_json::Value;

use crate::contrast::{parse_color, ratio};
use crate::model::Finding;

const MIN_TAP_PIXELS: f64 = 44.0;
const READABLE_LINE_PIXELS: f64 = 900.0;

pub(crate) fn rect(element: &Value) -> Option<(f64, f64, f64, f64)> {
    let rect = element.get("rect")?.as_object()?;
    Some((
        rect.get("x")?.as_f64()?,
        rect.get("y")?.as_f64()?,
        rect.get("width")?.as_f64()?,
        rect.get("height")?.as_f64()?,
    ))
}

pub(crate) fn where_(element: &Value) -> String {
    let tag = element.get("tag").and_then(Value::as_str).unwrap_or("?");
    let text: String = element
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .chars()
        .take(18)
        .collect();
    if text.is_empty() {
        format!("<{tag}>")
    } else {
        format!("<{tag}>「{text}」")
    }
}

pub(crate) fn tap_target(element: &Value, page: &str) -> Option<Finding> {
    if !element
        .get("clickable")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return None;
    }
    let (_, _, width, height) = rect(element)?;
    let smallest = width.min(height);
    if smallest >= MIN_TAP_PIXELS {
        return None;
    }
    Some(Finding::new(
        "pragmatic",
        "tap_target_small",
        page,
        where_(element),
        0,
        format!("这个可点区域只有 {width:.0}×{height:.0}：手指点不准，会点到旁边的元素"),
        "manner",
        "把可点区域放大到至少 44×44，间距也留出来",
    ))
}

pub(crate) fn contrast(element: &Value, page: &str) -> Option<Finding> {
    let foreground = parse_color(element.get("color").and_then(Value::as_str).unwrap_or(""))?;
    let background = parse_color(
        element
            .get("background")
            .and_then(Value::as_str)
            .unwrap_or(""),
    )?;
    let size = element
        .get("fontSize")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let required = if size >= 24.0 { 3.0 } else { 4.5 };
    let value = ratio(foreground, background);
    if value >= required {
        return None;
    }
    Some(Finding::new(
        "pragmatic",
        "low_contrast_computed",
        page,
        where_(element),
        0,
        format!("这段文字与背景的计算对比度 {value:.1}，低于该类字号的 {required}：亮环境下看不清"),
        "manner",
        "调深文字或调浅背景",
    ))
}

pub(crate) fn line_too_wide(element: &Value, page: &str) -> Option<Finding> {
    let tag = element.get("tag").and_then(Value::as_str).unwrap_or("");
    if !matches!(tag, "p" | "li" | "article") {
        return None;
    }
    let (_, _, width, _) = rect(element)?;
    if width <= READABLE_LINE_PIXELS {
        return None;
    }
    Some(Finding::new(
        "syntax",
        "line_too_wide",
        page,
        where_(element),
        0,
        format!("这段正文宽 {width:.0}px：一行塞下太多字，读到行尾再回到下一行容易跳错"),
        "manner",
        "给正文容器加最大宽度（中文大约 40 个字一行）",
    ))
}
