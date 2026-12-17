//! 把 HTML 变成一棵能查的树。
//!
//! 不引第三方解析器：自己扫一遍源码，行号拿得到——行号是「指到具体位置」的前提，
//! 抓不到行号的检查器只能笼统地报「这一页有问题」。

mod entities;
mod parse;

pub use parse::parse;

use std::collections::HashMap;

pub(crate) const VOID_TAGS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];
pub(crate) const INVISIBLE_TAGS: &[&str] = &["script", "style", "head", "title", "meta", "link"];

/// 树上的一个节点：标签、属性、子节点、父节点、行号与直接文本。
#[derive(Debug, Clone)]
pub struct Node {
    pub tag: String,
    pub attrs: HashMap<String, String>,
    pub children: Vec<usize>,
    pub parent: Option<usize>,
    pub line: usize,
    pub texts: Vec<String>,
}

/// 一棵文档树：节点放在一个池子里，父子用下标指。
#[derive(Debug, Clone)]
pub struct Document {
    pub nodes: Vec<Node>,
    pub root: usize,
}

impl Document {
    pub(crate) fn new() -> Self {
        Self {
            nodes: vec![Node {
                tag: "#document".to_string(),
                attrs: HashMap::new(),
                children: Vec::new(),
                parent: None,
                line: 0,
                texts: Vec::new(),
            }],
            root: 0,
        }
    }

    pub(crate) fn push(
        &mut self,
        tag: String,
        attrs: HashMap<String, String>,
        line: usize,
        parent: Option<usize>,
    ) -> usize {
        let index = self.nodes.len();
        self.nodes.push(Node {
            tag,
            attrs,
            children: Vec::new(),
            parent,
            line,
            texts: Vec::new(),
        });
        index
    }

    /// 先序遍历：父在前，子在后。
    pub fn walk(&self, start: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack = vec![start];
        while let Some(index) = stack.pop() {
            out.push(index);
            for child in self.nodes[index].children.iter().rev() {
                stack.push(*child);
            }
        }
        out
    }

    /// 找指定标签的后代。
    pub fn find_all(&self, start: usize, tags: &[&str]) -> Vec<usize> {
        self.walk(start)
            .into_iter()
            .filter(|index| tags.contains(&self.nodes[*index].tag.as_str()))
            .collect()
    }

    /// 这段元素里的可读文本（含后代），去掉多余空白。
    pub fn text(&self, index: usize) -> String {
        let mut parts: Vec<String> = self.nodes[index]
            .texts
            .iter()
            .map(|part| part.trim().to_string())
            .filter(|part| !part.is_empty())
            .collect();
        for child in &self.nodes[index].children {
            let text = self.text(*child);
            if !text.is_empty() {
                parts.push(text);
            }
        }
        parts.join(" ")
    }

    /// 给读者看的定位：<button#submit> 或 <h2>「产品」。
    pub fn describe(&self, index: usize) -> String {
        let node = &self.nodes[index];
        let ident = node
            .attrs
            .get("id")
            .map(|id| format!("#{id}"))
            .unwrap_or_default();
        let snippet: String = self.text(index).chars().take(18).collect();
        if snippet.is_empty() {
            format!("<{}{ident}>", node.tag)
        } else {
            format!("<{}{ident}>「{snippet}」", node.tag)
        }
    }

    /// 页面上真正读得到的文本。
    pub fn visible_text(&self, index: usize) -> String {
        self.text(index)
    }

    /// 元素总数（含文档根）。
    pub fn element_count(&self, start: usize) -> usize {
        self.walk(start).len()
    }
}
