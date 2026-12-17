//! 调度：一个页面过四层，一个站点再过一条跨页判据。

use std::path::{Path, PathBuf};

use crate::dom::{self, Document};
use crate::lexical;
use crate::model::Finding;
use crate::pragmatic;
use crate::rules::Rules;
use crate::structure;
use crate::syntax;

/// 一个页面过四层。
pub fn check_page(html: &str, page: &str, rules: &Rules, layers: &[&str]) -> Vec<Finding> {
    let doc = dom::parse(html);
    check_doc(&doc, page, rules, layers)
}

/// 已解析的文档过四层。
pub fn check_doc(doc: &Document, page: &str, rules: &Rules, layers: &[&str]) -> Vec<Finding> {
    let mut out = Vec::new();
    if layers.contains(&"lexical") {
        out.extend(lexical::check(doc, page, rules));
    }
    if layers.contains(&"syntax") {
        out.extend(syntax::check(doc, page, rules));
    }
    if layers.contains(&"structure") {
        out.extend(structure::check(doc, page, rules));
    }
    if layers.contains(&"pragmatic") {
        out.extend(pragmatic::check(doc, page, rules));
    }
    out
}

/// 目录下所有 HTML 文件；给了文件就只查那一个。
pub fn html_files(root: &Path) -> Vec<PathBuf> {
    if root.is_file() {
        return vec![root.to_path_buf()];
    }
    let mut out = Vec::new();
    collect(root, &mut out);
    out.sort();
    out
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path
                .file_name()
                .map(|name| name == "node_modules")
                .unwrap_or(false)
            {
                continue;
            }
            collect(&path, out);
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm"))
            .unwrap_or(false)
        {
            out.push(path);
        }
    }
}

/// 一个站点：返回（命中，读不了的文件）。读不了是环境问题，调用方该报退出码 2。
pub fn check_site(
    root: &Path,
    rules: &Rules,
    layers: &[&str],
) -> (Vec<Finding>, Vec<(String, String)>) {
    let base = root;
    let mut findings = Vec::new();
    let mut broken = Vec::new();
    let mut pages: Vec<(String, Document)> = Vec::new();

    for path in html_files(base) {
        let rel = if base.is_dir() {
            path.strip_prefix(base)
                .map(|rel| rel.to_string_lossy().to_string())
                .unwrap_or_else(|_| path.display().to_string())
        } else {
            path.file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| path.display().to_string())
        };
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                broken.push((rel, error.to_string()));
                continue;
            }
        };
        let html = String::from_utf8_lossy(&bytes).into_owned();
        let doc = dom::parse(&html);
        findings.extend(check_doc(&doc, &rel, rules, layers));
        pages.push((rel, doc));
    }

    if layers.contains(&"lexical") && pages.len() > 1 {
        findings.extend(lexical::check_terms(&pages, rules));
    }
    (findings, broken)
}
