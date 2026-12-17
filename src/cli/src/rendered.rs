//! 渲染期判据：浏览器量出来的东西，静态源码量不到。
//!
//! 采集与判定分开——`review` 不绑任何浏览器。谁采集都行，只要交上来一份这个形状的 JSON：
//!
//! ```json
//! {"url": "...", "viewport": {"width": 1280, "height": 800},
//!  "document": {"height": 4200},
//!  "elements": [{"tag": "h1", "text": "...", "fontSize": 32, "lineHeight": 40,
//!                "color": "#111111", "background": "#ffffff", "clickable": false,
//!                "rect": {"x": 0, "y": 60, "width": 600, "height": 40}}]}
//! ```
//!
//! 缺字段就不判：半截数据算出来的结论比不判更糟。

mod elements;

use serde_json::Value;

use crate::model::Finding;
use crate::rules::Rules;
use elements::{contrast, line_too_wide, rect, tap_target, where_};

fn above_fold(metrics: &Value, page: &str) -> Vec<Finding> {
    let height = metrics
        .get("viewport")
        .and_then(|viewport| viewport.get("height"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    if height <= 0.0 {
        return Vec::new();
    }
    let Some(heading) = metrics
        .get("elements")
        .and_then(Value::as_array)
        .and_then(|elements| {
            elements
                .iter()
                .find(|element| element.get("tag").and_then(Value::as_str) == Some("h1"))
        })
    else {
        return Vec::new();
    };
    let Some((_, y, _, _)) = rect(heading) else {
        return Vec::new();
    };
    if y < height {
        return Vec::new();
    }
    vec![Finding::new(
        "pragmatic",
        "h1_below_fold",
        page,
        where_(heading),
        0,
        format!("主标题的纵坐标 {y:.0} 已在首屏（{height:.0}）之外：用户打开页面看不到这页讲什么"),
        "quantity",
        "把主标题与主操作提到首屏内，装饰性区块往后放",
    )]
}

fn font_hierarchy(metrics: &Value, page: &str, min_steps: usize) -> Vec<Finding> {
    let mut sizes: Vec<f64> = metrics
        .get("elements")
        .and_then(Value::as_array)
        .map(|elements| {
            elements
                .iter()
                .filter(|element| {
                    element
                        .get("tag")
                        .and_then(Value::as_str)
                        .map(|tag| tag.starts_with('h'))
                        .unwrap_or(false)
                })
                .filter_map(|element| element.get("fontSize").and_then(Value::as_f64))
                .filter(|size| *size > 0.0)
                .collect()
        })
        .unwrap_or_default();
    sizes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    sizes.dedup();
    if sizes.len() >= min_steps {
        return Vec::new();
    }
    let shown = if sizes.is_empty() {
        "（没有标题字号）".to_string()
    } else {
        sizes
            .iter()
            .map(|size| format!("{size:.0}px"))
            .collect::<Vec<_>>()
            .join("、")
    };
    vec![Finding::new(
        "syntax",
        "flat_hierarchy",
        page,
        "<标题群>".to_string(),
        0,
        format!(
            "标题只用了 {} 档字号（{shown}）：读者看不出谁隶属谁",
            sizes.len()
        ),
        "manner",
        format!("至少拉开 {min_steps} 档，相邻档差 2px 以上").as_str(),
    )]
}

fn scroll_depth(metrics: &Value, page: &str, max_screens: f64) -> Vec<Finding> {
    let height = metrics
        .get("viewport")
        .and_then(|viewport| viewport.get("height"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let total = metrics
        .get("document")
        .and_then(|document| document.get("height"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    if height <= 0.0 || total <= 0.0 {
        return Vec::new();
    }
    let screens = total / height;
    if screens <= max_screens {
        return Vec::new();
    }
    vec![Finding::new(
        "structure",
        "too_long",
        page,
        "<整页>".to_string(),
        0,
        format!("整页有 {screens:.1} 屏（阈 {max_screens}）：主操作被推得很远"),
        "quantity",
        "把次要内容折叠或分页，主操作留在前两三屏",
    )]
}

fn hick_options(metrics: &Value, page: &str, max_options: usize) -> Vec<Finding> {
    let clickable = metrics
        .get("elements")
        .and_then(Value::as_array)
        .map(|elements| {
            elements
                .iter()
                .filter(|element| {
                    element
                        .get("clickable")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                })
                .count()
        })
        .unwrap_or(0);
    if clickable <= max_options {
        return Vec::new();
    }
    vec![Finding::new(
        "pragmatic",
        "too_many_options",
        page,
        "<首屏可点元素>".to_string(),
        0,
        format!("可点元素有 {clickable} 个（阈 {max_options}）：选项越多，用户决定越慢"),
        "quantity",
        "把次要入口收进菜单，主操作只留一到两个",
    )]
}

/// 渲染期检查：一份 metrics JSON 过七条判据。
pub fn check(metrics: &Value, page: &str, rules: &Rules) -> Vec<Finding> {
    let mut out = Vec::new();
    if let Some(elements) = metrics.get("elements").and_then(Value::as_array) {
        for element in elements {
            for finding in [
                tap_target(element, page),
                contrast(element, page),
                line_too_wide(element, page),
            ]
            .into_iter()
            .flatten()
            {
                out.push(finding);
            }
        }
    }
    out.extend(above_fold(metrics, page));
    out.extend(font_hierarchy(
        metrics,
        page,
        rules.usize("rendered", "min_font_steps", 3),
    ));
    out.extend(scroll_depth(
        metrics,
        page,
        rules.f64("rendered", "max_screens", 6.0),
    ));
    out.extend(hick_options(
        metrics,
        page,
        rules.usize("rendered", "max_clickable", 12),
    ));
    out
}
