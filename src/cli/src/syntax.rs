//! 句法层：视觉结构与排版层次清不清楚。
//!
//! 对应 Grice：方式准则（一眼能懂）。静态解析拿不到字号与间距，所以这里判的是
//! 「结构有没有给出层次」，不是「层次好不好看」。

use crate::dom::Document;
use crate::model::Finding;
use crate::rules::Rules;

const HEADINGS: &[&str] = &["h1", "h2", "h3", "h4", "h5", "h6"];
const SECTIONS: &[&str] = &[
    "main", "section", "article", "aside", "nav", "header", "footer",
];

fn level(tag: &str) -> usize {
    tag[1..].parse().unwrap_or(0)
}

/// 一个页面的句法层检查。
pub fn check(doc: &Document, page: &str, rules: &Rules) -> Vec<Finding> {
    let max_heading_level = rules.usize("syntax", "max_heading_level", 4);
    let max_paragraph = rules.usize("syntax", "max_paragraph_chars", 300);
    let max_density = rules.usize("syntax", "max_elements", 1200);
    let mut out = Vec::new();

    let headings: Vec<usize> = doc
        .walk(doc.root)
        .into_iter()
        .filter(|index| HEADINGS.contains(&doc.nodes[*index].tag.as_str()))
        .collect();
    for pair in headings.windows(2) {
        let previous = &doc.nodes[pair[0]];
        let current = &doc.nodes[pair[1]];
        if level(&current.tag) > level(&previous.tag) + 1 {
            out.push(Finding::new(
                "syntax",
                "heading_skip",
                page,
                doc.describe(pair[1]),
                current.line,
                format!(
                    "标题从 <{}> 跳到 <{}>：读者靠层级判断从属关系，跳级会读错结构",
                    previous.tag, current.tag
                ),
                "manner",
                "补上中间那一级，或把它降到与上一节同级",
            ));
        }
    }

    for index in &headings {
        let node = &doc.nodes[*index];
        if level(&node.tag) > max_heading_level {
            out.push(Finding::new(
                "syntax",
                "heading_too_deep",
                page,
                doc.describe(*index),
                node.line,
                format!(
                    "标题用到了 <{}>（阈 {max_heading_level} 级）：这个深度说明一页分了太多层",
                    node.tag
                ),
                "quantity",
                "把这段拆到子页面，或压平中间层级",
            ));
            break;
        }
    }

    for index in doc.find_all(doc.root, &["p"]) {
        let length = doc.text(index).chars().count();
        if length > max_paragraph {
            out.push(Finding::new(
                "syntax",
                "long_paragraph",
                page,
                doc.describe(index),
                doc.nodes[index].line,
                format!("这一段 {length} 个字：屏幕上一团字，读者只能跳读"),
                "quantity",
                "切成几段，每段一个意思；重点提到段首",
            ));
        }
    }

    let total = doc.element_count(doc.root);
    if total > max_density {
        out.push(Finding::new(
            "syntax",
            "page_density",
            page,
            "<整页>".to_string(),
            0,
            format!("这一页有 {total} 个元素（阈 {max_density}）：元素太多，主操作会被埋掉"),
            "quantity",
            "把次要模块折叠或分页，一屏只留一条主线",
        ));
    }

    let has_sections = doc
        .walk(doc.root)
        .into_iter()
        .any(|index| SECTIONS.contains(&doc.nodes[index].tag.as_str()));
    if !has_sections && total > 40 {
        out.push(Finding::new(
            "syntax",
            "no_semantic_structure",
            page,
            "<整页>".to_string(),
            0,
            "整页只有 div 堆叠，没有任何 main／section／nav：读屏软件与搜索引擎都读不出结构"
                .to_string(),
            "manner",
            "用 main／section／nav 划出区域，标题留在区域内",
        ));
    }
    out
}
