//! 渲染期判据：直接喂 metrics 字典，不依赖浏览器。

use serde_json::{Value, json};

use qtcloud_design_cli::rendered::check;
use qtcloud_design_cli::rules::Rules;

fn metrics(elements: Value, viewport_height: f64, document_height: f64) -> Value {
    json!({
        "url": "https://example.test/",
        "viewport": {"width": 1280, "height": viewport_height},
        "document": {"height": document_height},
        "elements": elements,
    })
}

fn element(tag: &str, font_size: f64) -> Value {
    json!({
        "tag": tag,
        "text": "一段话",
        "fontSize": font_size,
        "lineHeight": 24,
        "color": "rgb(17, 17, 17)",
        "background": "rgb(255, 255, 255)",
        "clickable": false,
        "rect": {"x": 0, "y": 100, "width": 600, "height": 40},
    })
}

fn kinds(data: &Value) -> Vec<String> {
    check(data, "p.html", &Rules::default())
        .into_iter()
        .map(|finding| finding.kind)
        .collect()
}

// 用例：八
#[test]
fn clean_metrics_reports_nothing() {
    let data = metrics(
        json!([
            element("h1", 32.0),
            element("h2", 24.0),
            element("h3", 19.0),
            element("p", 16.0),
        ]),
        800.0,
        1200.0,
    );
    assert!(check(&data, "p.html", &Rules::default()).is_empty());
}

// 用例：八
#[test]
fn small_tap_target() {
    let mut small = element("a", 16.0);
    small["clickable"] = json!(true);
    small["rect"] = json!({"x": 0, "y": 200, "width": 24, "height": 20});
    let data = metrics(
        json!([
            element("h1", 32.0),
            element("h2", 24.0),
            element("h3", 19.0),
            small,
        ]),
        800.0,
        1200.0,
    );
    assert!(kinds(&data).contains(&"tap_target_small".to_string()));
}

// 用例：八
#[test]
fn computed_low_contrast() {
    let mut low = element("p", 16.0);
    low["color"] = json!("rgb(150, 150, 150)");
    low["background"] = json!("rgb(160, 160, 160)");
    let data = metrics(
        json!([
            element("h1", 32.0),
            element("h2", 24.0),
            element("h3", 19.0),
            low,
        ]),
        800.0,
        1200.0,
    );
    assert!(kinds(&data).contains(&"low_contrast_computed".to_string()));
}

// 用例：八
#[test]
fn large_text_needs_less_contrast() {
    let mut large = element("p", 26.0);
    large["color"] = json!("rgb(130, 130, 130)");
    large["background"] = json!("rgb(255, 255, 255)");
    let data = metrics(
        json!([
            element("h1", 32.0),
            element("h2", 24.0),
            element("h3", 19.0),
            large,
        ]),
        800.0,
        1200.0,
    );
    assert!(!kinds(&data).contains(&"low_contrast_computed".to_string()));
}

// 用例：八
#[test]
fn line_too_wide() {
    let mut wide = element("p", 16.0);
    wide["rect"] = json!({"x": 0, "y": 300, "width": 1200, "height": 40});
    let data = metrics(
        json!([
            element("h1", 32.0),
            element("h2", 24.0),
            element("h3", 19.0),
            wide,
        ]),
        800.0,
        1200.0,
    );
    assert!(kinds(&data).contains(&"line_too_wide".to_string()));
}

// 用例：八
#[test]
fn h1_below_fold() {
    let mut below = element("h1", 32.0);
    below["rect"] = json!({"x": 0, "y": 1200, "width": 600, "height": 40});
    let data = metrics(
        json!([below, element("h2", 24.0), element("h3", 19.0)]),
        800.0,
        1200.0,
    );
    assert!(kinds(&data).contains(&"h1_below_fold".to_string()));
}

// 用例：八
#[test]
fn flat_font_hierarchy() {
    let data = metrics(
        json!([
            element("h1", 18.0),
            element("h2", 18.0),
            element("h3", 18.0)
        ]),
        800.0,
        1200.0,
    );
    assert!(kinds(&data).contains(&"flat_hierarchy".to_string()));
}

// 用例：八
#[test]
fn too_long_page() {
    let data = metrics(
        json!([
            element("h1", 32.0),
            element("h2", 24.0),
            element("h3", 19.0)
        ]),
        800.0,
        9000.0,
    );
    assert!(kinds(&data).contains(&"too_long".to_string()));
}

// 用例：八
#[test]
fn too_many_clickable_options() {
    let mut elements = vec![
        element("h1", 32.0),
        element("h2", 24.0),
        element("h3", 19.0),
    ];
    for index in 0..20 {
        let mut link = element("a", 16.0);
        link["clickable"] = json!(true);
        link["text"] = json!(format!("入口{index}"));
        elements.push(link);
    }
    let data = metrics(Value::Array(elements), 800.0, 1200.0);
    assert!(kinds(&data).contains(&"too_many_options".to_string()));
}

// 用例：八
#[test]
fn missing_fields_are_not_judged() {
    let data = metrics(
        json!([
            {"tag": "a", "clickable": true},
            {"tag": "p", "color": "rgb(1,2,3)"},
        ]),
        800.0,
        1200.0,
    );
    assert!(!kinds(&data).contains(&"tap_target_small".to_string()));
    assert!(!kinds(&data).contains(&"low_contrast_computed".to_string()));
}
