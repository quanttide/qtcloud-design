//! 数字面走查与十二条评判原则全文。

use std::path::{Path, PathBuf};
use std::process::Command;

use qtcloud_design_cli::numeric::{Severity, check};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_qtcloud-design")
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "qtcloud-design-numeric-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("建临时目录");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn write_html(root: &Path, name: &str, text: &str) {
    std::fs::write(root.join(name), text).expect("写文件");
}

// 用例：十
#[test]
fn px低于十二报缺陷() {
    let (status, findings) = check("a.html", "<style>.t { font-size: 11px; }</style>");
    assert_eq!(status.fonts, 1);
    assert_eq!(status.min_px, Some(11.0));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Error);
    assert_eq!(findings[0].kind, "font");
}

// 用例：十
#[test]
fn rem按十六像素根换算() {
    let (status, findings) = check("a.html", "<style>.t { font-size: 0.68rem; }</style>");
    assert_eq!(status.rem, 1);
    assert_eq!(status.min_px, Some(10.88));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Error);
}

// 用例：十
#[test]
fn 十二到十四只报嫌疑() {
    let (_, findings) = check("a.html", "<style>.t { font-size: 13px; }</style>");
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Suspect);
}

// 用例：十
#[test]
fn 十四以上不报() {
    let (_, findings) = check(
        "a.html",
        "<style>.t { font-size: 14px; font-size: 1rem; }</style>",
    );
    assert!(findings.is_empty(), "{findings:?}");
}

// 用例：十
#[test]
fn em只计数不换算() {
    let (status, findings) = check("a.html", "<style>.t { font-size: 2em; }</style>");
    assert_eq!(status.em, 1);
    assert_eq!(status.min_px, None);
    assert!(findings.is_empty(), "{findings:?}");
}

// 用例：十
#[test]
fn 大小写与空格都认() {
    let (status, _) = check("a.html", "<style>.t { FONT-SIZE : 14px; }</style>");
    assert_eq!(status.px, 1);
}

// 用例：十
#[test]
fn 行号指向声明所在行() {
    let text = "<style>\n.a { color: red; }\n.b { font-size: 10px; }\n</style>";
    let (_, findings) = check("a.html", text);
    assert_eq!(findings[0].line, 3);
}

// 用例：十
#[test]
fn 单个主按钮不报() {
    let (status, findings) = check(
        "a.html",
        r#"<button class="primary" onclick="go()">开始</button>"#,
    );
    assert_eq!(status.primaries, 1);
    assert!(findings.is_empty(), "{findings:?}");
}

// 用例：十
#[test]
fn 多个主按钮报一次嫌疑() {
    let text = r#"<button class="primary">派活</button>
<button class="primary wide">确认</button>
<button class="btn primary">再来一个</button>"#;
    let (status, findings) = check("a.html", text);
    assert_eq!(status.primaries, 3);
    assert_eq!(findings.len(), 1, "多于一个只报一次：{findings:?}");
    assert_eq!(findings[0].severity, Severity::Suspect);
    assert_eq!(findings[0].kind, "primary");
}

// 用例：十
#[test]
fn 单引号与非连续类名也认() {
    let (status, _) = check(
        "a.html",
        r#"<button class='btn primary-action'>Go</button>"#,
    );
    assert_eq!(status.primaries, 1);
}

// 用例：十
#[test]
fn 普通按钮不算主按钮() {
    let (status, findings) = check(
        "a.html",
        r#"<button class="link">取消</button>
<button>提交</button>"#,
    );
    assert_eq!(status.primaries, 0);
    assert!(findings.is_empty(), "{findings:?}");
}

// 用例：十
#[test]
fn 小字号报缺陷并退一() {
    let temp = TempRoot::new("small-font");
    write_html(
        temp.path(),
        "index.html",
        "<style>\n.t { font-size: 11px; }\n</style>",
    );
    let output = Command::new(bin())
        .args(["numeric", "."])
        .current_dir(temp.path())
        .output()
        .expect("跑命令");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("缺陷"), "{stdout}");
    assert!(stdout.contains("11.0px"), "{stdout}");
}

// 用例：十
#[test]
fn 干净文件退零() {
    let temp = TempRoot::new("clean");
    write_html(
        temp.path(),
        "index.html",
        "<style>\n.t { font-size: 14px; }\n</style>\n<button class=\"primary\">开始</button>",
    );
    let output = Command::new(bin())
        .args(["numeric", "."])
        .current_dir(temp.path())
        .output()
        .expect("跑命令");
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("没有命中"), "{stdout}");
}

// 用例：十
#[test]
fn 没有html文件退零() {
    let temp = TempRoot::new("no-html");
    let output = Command::new(bin())
        .args(["numeric", "."])
        .current_dir(temp.path())
        .output()
        .expect("跑命令");
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("没有 HTML 文件"), "{stdout}");
}

// 用例：十
#[test]
fn 目录递归扫html并跳过排除目录() {
    let temp = TempRoot::new("recurse");
    write_html(temp.path(), "a.html", "<style>.t{font-size:10px}</style>");
    std::fs::create_dir_all(temp.path().join("node_modules")).expect("建目录");
    write_html(
        temp.path(),
        "node_modules/b.html",
        "<style>.t{font-size:1px}</style>",
    );
    let output = Command::new(bin())
        .args(["numeric", "."])
        .current_dir(temp.path())
        .output()
        .expect("跑命令");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("a.html"), "{stdout}");
    assert!(!stdout.contains("b.html"), "{stdout}");
}

// 用例：十
#[test]
fn json能解析出文件与命中() {
    let temp = TempRoot::new("json");
    write_html(
        temp.path(),
        "index.html",
        "<style>\n.t { font-size: 10px; }\n</style>\n<button class=\"primary\">一</button>\n<button class=\"primary\">二</button>",
    );
    let output = Command::new(bin())
        .args(["numeric", ".", "--json"])
        .current_dir(temp.path())
        .output()
        .expect("跑命令");
    assert_eq!(output.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON 输出");
    assert_eq!(value["files"][0]["min_px"], 10.0);
    assert_eq!(value["files"][0]["primaries"], 2);
    assert!(
        value["findings"]
            .as_array()
            .expect("findings 是数组")
            .iter()
            .any(|item| item["kind"] == "primary")
    );
}

// 用例：十一
#[test]
fn 原则全文能摊开() {
    let temp = TempRoot::new("principles");
    let output = Command::new(bin())
        .arg("principles")
        .current_dir(temp.path())
        .output()
        .expect("跑命令");
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for keyword in [
        "第一条",
        "第九条",
        "第十二条",
        "评分标准",
        "10 | 敢给真实用户用",
    ] {
        assert!(stdout.contains(keyword), "缺 {keyword}：{stdout}");
    }
}
