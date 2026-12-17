//! 语篇层：这一页在讲一件事吗、用户走得到下一步吗、全站怎么连起来。
//!
//! 对应 Grice：关系准则（只说相关的）。

use crate::dom::Document;
use crate::model::Finding;
use crate::rules::Rules;

/// 一个页面的语篇层检查。
pub fn check(doc: &Document, page: &str, rules: &Rules) -> Vec<Finding> {
    let max_top_sections = rules.usize("structure", "max_top_sections", 8);
    let mut out = Vec::new();

    let headings: Vec<usize> = doc
        .walk(doc.root)
        .into_iter()
        .filter(|index| matches!(doc.nodes[*index].tag.as_str(), "h1" | "h2"))
        .collect();
    let h1s: Vec<usize> = headings
        .iter()
        .copied()
        .filter(|index| doc.nodes[*index].tag == "h1")
        .collect();
    if h1s.is_empty() {
        out.push(Finding::new(
            "structure",
            "no_h1",
            page,
            "<整页>".to_string(),
            0,
            "页面没有 <h1>：用户扫一眼不知道该页的主题是什么，读屏软件也无从跳读".to_string(),
            "quantity",
            "给这页一个能替代页面名的 h1",
        ));
    } else if h1s.len() > 1 {
        out.push(Finding::new(
            "structure",
            "many_h1",
            page,
            doc.describe(h1s[1]),
            doc.nodes[h1s[1]].line,
            format!("一页里有 {} 个 <h1>：等于标题里说了几件不同的事", h1s.len()),
            "quantity",
            "只留一个 h1，其余降成 h2",
        ));
    }

    let top_sections = headings
        .iter()
        .filter(|index| doc.nodes[**index].tag == "h2")
        .count();
    if top_sections > max_top_sections {
        out.push(Finding::new(
            "structure",
            "multi_thread",
            page,
            "<整页>".to_string(),
            0,
            format!(
                "这一页有 {top_sections} 个一级区块（阈 {max_top_sections}）：读者无法判断哪个是主线"
            ),
            "relation",
            "按一个主要目的重排，次要内容分到子页面",
        ));
    }

    let links = doc
        .walk(doc.root)
        .into_iter()
        .filter(|index| {
            let node = &doc.nodes[*index];
            node.tag == "a" && node.attrs.contains_key("href")
        })
        .count();
    let buttons = doc.find_all(doc.root, &["button"]).len();
    if links == 0 && buttons == 0 {
        out.push(Finding::new(
            "structure",
            "dead_end",
            page,
            "<整页>".to_string(),
            0,
            "这页既没有链接也没有按钮：用户读到任何位置都走不到下一步".to_string(),
            "relation",
            "给主操作一个出口，并保留回上层的路",
        ));
    }

    let has_nav = !doc.find_all(doc.root, &["nav"]).is_empty();
    if !has_nav && links > 3 {
        out.push(Finding::new(
            "structure",
            "no_nav",
            page,
            "<整页>".to_string(),
            0,
            "页面有多个链接却没有 <nav>：用户不知道哪些是站内导航、哪些是正文里的引用".to_string(),
            "manner",
            "把站内导航放进 <nav>，正文链接留在正文",
        ));
    }
    out
}
