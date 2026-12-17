//! 四层各一条真样本，加一条跨页判据。不依赖浏览器。

use std::path::Path;

use qtcloud_design_cli::check::{check_page, check_site};
use qtcloud_design_cli::dom::parse;
use qtcloud_design_cli::rules::Rules;

const ALL: &[&str] = &["lexical", "syntax", "structure", "pragmatic"];

fn rules() -> Rules {
    Rules::default()
}

fn wrap(body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"zh-CN\"><head><title>t</title></head><body>{body}</body></html>"
    )
}

fn kinds(html: &str, layer: Option<&str>) -> Vec<String> {
    check_page(html, "p.html", &rules(), ALL)
        .into_iter()
        .filter(|finding| layer.map(|layer| finding.layer == layer).unwrap_or(true))
        .map(|finding| finding.kind)
        .collect()
}

const CLEAN: &str = r#"<!doctype html>
<html lang="zh-CN">
<head><title>订单详情</title></head>
<body>
<nav><a href="/">首页</a></nav>
<main>
<h1>订单详情</h1>
<p>这一页显示你最近一笔订单的状态与发票入口。</p>
<img src="/receipt.png" alt="订单发货单据照片">
<form>
<label for="query">搜索订单</label>
<input id="query" name="query">
<button type="submit">创建订单</button>
</form>
</main>
</body>
</html>
"#;

// 用例：一
#[test]
fn clean_page_reports_nothing() {
    assert!(check_page(CLEAN, "p.html", &rules(), ALL).is_empty());
}

// 用例：二
#[test]
fn empty_button_text() {
    assert!(kinds(&wrap("<button></button>"), None).contains(&"empty_cta".to_string()));
}

// 用例：二
#[test]
fn generic_submit_needs_object() {
    assert!(
        kinds(&wrap("<button>提交</button>"), None).contains(&"cta_without_object".to_string())
    );
}

// 用例：二
#[test]
fn vague_link_text() {
    assert!(kinds(&wrap("<a href=\"/x\">点击这里</a>"), None).contains(&"vague_link".to_string()));
}

// 用例：二
#[test]
fn jargon_in_page_text() {
    assert!(
        kinds(&wrap("<p>这一页会同步 payload 到端侧</p>"), None).contains(&"jargon".to_string())
    );
}

// 用例：三
#[test]
fn heading_skip() {
    assert!(kinds(&wrap("<h1>甲</h1><h3>丙</h3>"), None).contains(&"heading_skip".to_string()));
}

// 用例：三
#[test]
fn long_paragraph() {
    let body = format!("<h1>甲</h1><p>{}</p>", "字".repeat(400));
    assert!(kinds(&wrap(&body), None).contains(&"long_paragraph".to_string()));
}

// 用例：四
#[test]
fn missing_h1() {
    assert!(kinds(&wrap("<p>只有段落</p>"), None).contains(&"no_h1".to_string()));
}

// 用例：四
#[test]
fn many_h1() {
    assert!(kinds(&wrap("<h1>甲</h1><h1>乙</h1>"), None).contains(&"many_h1".to_string()));
}

// 用例：四
#[test]
fn dead_end_page() {
    assert!(kinds(&wrap("<h1>说明</h1><p>没有出口</p>"), None).contains(&"dead_end".to_string()));
}

// 用例：五
#[test]
fn img_without_alt() {
    assert!(
        kinds(&wrap("<h1>甲</h1><img src=\"/a.png\">"), None).contains(&"img_no_alt".to_string())
    );
}

// 用例：五
#[test]
fn input_without_label() {
    assert!(
        kinds(&wrap("<h1>甲</h1><input name=\"q\">"), None).contains(&"input_no_label".to_string())
    );
}

// 用例：五
#[test]
fn placeholder_is_not_a_label() {
    assert!(
        kinds(
            &wrap("<h1>甲</h1><input name=\"q\" placeholder=\"搜索\">"),
            None
        )
        .contains(&"input_no_label".to_string())
    );
}

// 用例：五
#[test]
fn short_error_message() {
    assert!(
        kinds(
            &wrap("<h1>甲</h1><div class=\"error\">格式错误</div>"),
            None
        )
        .contains(&"vague_error".to_string())
    );
}

// 用例：五
#[test]
fn actionable_error_passes() {
    assert!(
        !kinds(
            &wrap("<h1>甲</h1><div class=\"error\">邮箱缺少 @，请检查拼写</div>"),
            None
        )
        .contains(&"vague_error".to_string())
    );
}

// 用例：五
#[test]
fn missing_lang() {
    let html = "<!doctype html><html><body><h1>甲</h1></body></html>";
    assert!(kinds(html, None).contains(&"no_lang".to_string()));
}

// 用例：五
#[test]
fn low_contrast_text() {
    let html =
        wrap("<h1>甲</h1><p style=\"color:#777777;background-color:#888888\">看不清的字</p>");
    assert!(kinds(&html, None).contains(&"low_contrast".to_string()));
}

// 用例：五
#[test]
fn good_contrast_passes() {
    let html = wrap("<h1>甲</h1><p style=\"color:#111111;background-color:#ffffff\">清楚的字</p>");
    assert!(!kinds(&html, None).contains(&"low_contrast".to_string()));
}

// 用例：六
#[test]
fn term_drift_across_pages() {
    let base = std::env::temp_dir().join(format!("qtcloud-design-{}", std::process::id()));
    std::fs::create_dir_all(&base).expect("建临时目录");
    std::fs::write(
        base.join("a.html"),
        wrap("<h1>甲</h1><p>你的购物车是空的</p>"),
    )
    .expect("写 a");
    std::fs::write(
        base.join("b.html"),
        wrap("<h1>乙</h1><p>购物袋里有三件</p>"),
    )
    .expect("写 b");
    let (found, broken) = check_site(&base, &rules(), &["lexical"]);
    assert!(broken.is_empty());
    assert!(found.iter().any(|finding| finding.kind == "term_drift"));
    std::fs::remove_dir_all(&base).ok();
}

// 用例：七
#[test]
fn dom_line_numbers_are_available() {
    let doc = parse(CLEAN);
    let h1 = doc
        .walk(doc.root)
        .into_iter()
        .find(|index| doc.nodes[*index].tag == "h1")
        .expect("有 h1");
    assert!(doc.nodes[h1].line > 0);
}

// 用例：七
#[test]
fn missing_file_is_not_a_finding() {
    let (found, broken) = check_site(Path::new("/nonexistent/qtcloud-design"), &rules(), ALL);
    assert!(found.is_empty());
    assert!(broken.is_empty());
}
