//! 命令行：退出码与 JSON 信封。

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_qtcloud-design")
}

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir =
        std::env::temp_dir().join(format!("qtcloud-design-cli-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("建临时目录");
    dir
}

// 用例：九
#[test]
fn bad_page_exits_one_and_json_has_findings() {
    let output = Command::new(bin())
        .args(["review", "examples/bad-page.html", "--json"])
        .output()
        .expect("跑命令");
    assert_eq!(output.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON 信封");
    assert_eq!(value["ok"], false);
    assert!(
        !value["data"]["findings"]
            .as_array()
            .expect("findings")
            .is_empty()
    );
}

// 用例：九
#[test]
fn clean_page_exits_zero() {
    let dir = temp_dir("clean");
    let page = dir.join("clean.html");
    std::fs::write(
        &page,
        r#"<!doctype html><html lang="zh-CN"><head><title>t</title></head><body>
<nav><a href="/">首页</a></nav><main><h1>订单详情</h1>
<p>这一页显示你最近一笔订单的状态与发票入口。</p>
<img src="/r.png" alt="单据"><form><label for="q">搜索订单</label>
<input id="q" name="q"><button type="submit">创建订单</button></form></main></body></html>"#,
    )
    .expect("写页面");
    let output = Command::new(bin())
        .args(["review", page.to_str().expect("路径"), "--json"])
        .output()
        .expect("跑命令");
    assert_eq!(output.status.code(), Some(0));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON 信封");
    assert_eq!(value["ok"], true);
    std::fs::remove_dir_all(&dir).ok();
}

// 用例：九
#[test]
fn missing_rules_exits_two() {
    let output = Command::new(bin())
        .args([
            "review",
            "examples/bad-page.html",
            "--rules",
            "/nonexistent/rules.toml",
        ])
        .output()
        .expect("跑命令");
    assert_eq!(output.status.code(), Some(2));
}

// 用例：九
#[test]
fn metrics_are_merged_into_findings() {
    let dir = temp_dir("metrics");
    let page = dir.join("page.html");
    std::fs::write(
        &page,
        "<!doctype html><html lang=\"zh-CN\"><body><h1>甲</h1></body></html>",
    )
    .expect("写页面");
    let metrics = dir.join("metrics.json");
    std::fs::write(
        &metrics,
        r#"{"url":"https://example.test/","viewport":{"width":1280,"height":800},
            "document":{"height":1200},
            "elements":[{"tag":"a","text":"入口","clickable":true,
            "rect":{"x":0,"y":200,"width":24,"height":20}}]}"#,
    )
    .expect("写指标");
    let output = Command::new(bin())
        .args([
            "review",
            page.to_str().expect("路径"),
            "--metrics",
            metrics.to_str().expect("路径"),
            "--json",
        ])
        .output()
        .expect("跑命令");
    assert_eq!(output.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON 信封");
    let findings = value["data"]["findings"].as_array().expect("findings");
    assert!(
        findings
            .iter()
            .any(|finding| finding["kind"] == "tap_target_small")
    );
    std::fs::remove_dir_all(&dir).ok();
}
