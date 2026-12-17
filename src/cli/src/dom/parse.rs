//! 源码扫描：标签、属性、文本与行号。

use std::collections::HashMap;

use super::entities::decode_entities;
use super::{Document, INVISIBLE_TAGS, VOID_TAGS};

/// 把 HTML 源码解析成树。
pub fn parse(html: &str) -> Document {
    let mut doc = Document::new();
    let mut stack = vec![doc.root];
    let bytes = html.as_bytes();
    let mut index = 0usize;
    let mut line = 1usize;

    while index < bytes.len() {
        if bytes[index] != b'<' {
            let start = index;
            let end = html[index..]
                .find('<')
                .map(|offset| index + offset)
                .unwrap_or(bytes.len());
            let raw = &html[start..end];
            line += raw.matches('\n').count();
            push_text(&mut doc, &stack, raw);
            index = end;
            continue;
        }

        if html[index..].starts_with("<!--") {
            let end = html[index + 4..]
                .find("-->")
                .map(|offset| index + 4 + offset + 3)
                .unwrap_or(bytes.len());
            line += html[index..end].matches('\n').count();
            index = end;
            continue;
        }
        if html[index..].starts_with("<!") || html[index..].starts_with("<?") {
            let end = html[index..]
                .find('>')
                .map(|offset| index + offset + 1)
                .unwrap_or(bytes.len());
            line += html[index..end].matches('\n').count();
            index = end;
            continue;
        }
        if html[index..].starts_with("</") {
            let end = html[index..]
                .find('>')
                .map(|offset| index + offset + 1)
                .unwrap_or(bytes.len());
            let name = html[index + 2..end.saturating_sub(1)]
                .trim()
                .to_ascii_lowercase();
            line += html[index..end].matches('\n').count();
            index = end;
            if !VOID_TAGS.contains(&name.as_str())
                && let Some(position) = stack.iter().rposition(|node| doc.nodes[*node].tag == name)
            {
                stack.truncate(position);
            }
            continue;
        }
        if index + 1 >= bytes.len() || !bytes[index + 1].is_ascii_alphabetic() {
            let start = index;
            index += 1;
            let end = html[index..]
                .find('<')
                .map(|offset| index + offset)
                .unwrap_or(bytes.len());
            let raw = &html[start..end];
            line += raw.matches('\n').count();
            push_text(&mut doc, &stack, raw);
            index = end;
            continue;
        }

        let start = index;
        let tag_line = line;
        index += 1;
        let name_start = index;
        while index < bytes.len() && !is_name_end(bytes[index]) {
            index += 1;
        }
        let tag = html[name_start..index].to_ascii_lowercase();
        let (attrs, self_closing) = read_attrs(html, &mut index);
        line += html[start..index].matches('\n').count();

        let parent = *stack.last().expect("栈不空");
        let node = doc.push(tag.clone(), attrs, tag_line, Some(parent));
        doc.nodes[parent].children.push(node);
        if tag == "script" || tag == "style" {
            let close = format!("</{tag}>");
            let end = find_case_insensitive(&html[index..], &close)
                .map(|offset| index + offset + close.len())
                .unwrap_or(bytes.len());
            line += html[index..end].matches('\n').count();
            index = end;
        } else if !self_closing && !VOID_TAGS.contains(&tag.as_str()) {
            stack.push(node);
        }
    }
    doc
}

fn push_text(doc: &mut Document, stack: &[usize], raw: &str) {
    let text = decode_entities(raw);
    let current = *stack.last().expect("栈不空");
    if !INVISIBLE_TAGS.contains(&doc.nodes[current].tag.as_str()) && !text.trim().is_empty() {
        doc.nodes[current].texts.push(text);
    }
}

fn read_attrs(html: &str, index: &mut usize) -> (HashMap<String, String>, bool) {
    let bytes = html.as_bytes();
    let mut attrs = HashMap::new();
    let mut self_closing = false;
    while *index < bytes.len() {
        while *index < bytes.len() && is_space(bytes[*index]) {
            *index += 1;
        }
        if *index >= bytes.len() {
            break;
        }
        if bytes[*index] == b'>' {
            *index += 1;
            break;
        }
        if bytes[*index] == b'/' && *index + 1 < bytes.len() && bytes[*index + 1] == b'>' {
            *index += 2;
            self_closing = true;
            break;
        }
        let name_start = *index;
        while *index < bytes.len() && !is_attr_name_end(bytes[*index]) {
            *index += 1;
        }
        let name = html[name_start..*index].to_ascii_lowercase();
        if name.is_empty() {
            *index += 1;
            continue;
        }
        while *index < bytes.len() && is_space(bytes[*index]) {
            *index += 1;
        }
        let mut value = String::new();
        if *index < bytes.len() && bytes[*index] == b'=' {
            *index += 1;
            while *index < bytes.len() && is_space(bytes[*index]) {
                *index += 1;
            }
            if *index < bytes.len() && (bytes[*index] == b'"' || bytes[*index] == b'\'') {
                let quote = bytes[*index];
                *index += 1;
                let value_start = *index;
                while *index < bytes.len() && bytes[*index] != quote {
                    *index += 1;
                }
                value = html[value_start..*index].to_string();
                if *index < bytes.len() {
                    *index += 1;
                }
            } else {
                let value_start = *index;
                while *index < bytes.len() && !is_space(bytes[*index]) && bytes[*index] != b'>' {
                    *index += 1;
                }
                value = html[value_start..*index].to_string();
            }
        }
        attrs.insert(name, value);
    }
    (attrs, self_closing)
}

fn is_space(byte: u8) -> bool {
    byte.is_ascii_whitespace()
}

fn is_name_end(byte: u8) -> bool {
    is_space(byte) || byte == b'>' || byte == b'/'
}

fn is_attr_name_end(byte: u8) -> bool {
    is_space(byte) || byte == b'=' || byte == b'>' || byte == b'/'
}

fn find_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    haystack
        .to_ascii_lowercase()
        .find(&needle.to_ascii_lowercase())
}
