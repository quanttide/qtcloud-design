//! 十二条交互设计评判原则全文。
//!
//! 正文内嵌自 `data/principles.md`，与 `design-review` Skill 同源。

/// 十二条交互设计评判原则全文。
pub fn text() -> &'static str {
    include_str!("../data/principles.md")
}
