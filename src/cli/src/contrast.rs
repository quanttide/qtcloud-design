//! WCAG 对比度：文字与背景差多少才看得清。
//!
//! 只算得出来的部分：内联样式或直接写在标签上的颜色。外部 CSS 要在浏览器里计算样式，
//! 那是渲染期的事，静态解析拿不到——这种情况不报，宁缺不错。

const NAMED: &[(&str, &str)] = &[
    ("black", "#000000"),
    ("white", "#ffffff"),
    ("red", "#ff0000"),
    ("green", "#008000"),
    ("blue", "#0000ff"),
    ("gray", "#808080"),
    ("grey", "#808080"),
    ("silver", "#c0c0c0"),
    ("yellow", "#ffff00"),
    ("orange", "#ffa500"),
    ("navy", "#000080"),
    ("maroon", "#800000"),
];

/// 认 hex、rgb()/rgba() 与少量常用色名。认不出就返回 None，不猜。
pub fn parse_color(text: &str) -> Option<(u8, u8, u8)> {
    let raw = text.trim().to_ascii_lowercase();
    if raw.is_empty() {
        return None;
    }
    let raw = NAMED
        .iter()
        .find(|(name, _)| *name == raw)
        .map(|(_, hex)| (*hex).to_string())
        .unwrap_or(raw);
    if let Some(hex) = raw.strip_prefix('#') {
        let digits: String = if hex.len() == 3 {
            hex.chars().flat_map(|ch| [ch, ch]).collect()
        } else {
            hex.to_string()
        };
        if digits.len() != 6 && digits.len() != 8 {
            return None;
        }
        let red = u8::from_str_radix(&digits[0..2], 16).ok()?;
        let green = u8::from_str_radix(&digits[2..4], 16).ok()?;
        let blue = u8::from_str_radix(&digits[4..6], 16).ok()?;
        return Some((red, green, blue));
    }
    let inner = raw
        .strip_prefix("rgba(")
        .or_else(|| raw.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
    if parts.len() < 3 {
        return None;
    }
    let mut channels = [0u8; 3];
    for (index, part) in parts.iter().take(3).enumerate() {
        let number = part.trim_end_matches('%').parse::<f64>().ok()?;
        channels[index] = number.clamp(0.0, 255.0) as u8;
    }
    Some((channels[0], channels[1], channels[2]))
}

/// WCAG 的相对亮度分量：低值线性、高值取 2.4 次幂。
fn channel(value: u8) -> f64 {
    let scaled = value as f64 / 255.0;
    if scaled <= 0.03928 {
        scaled / 12.92
    } else {
        ((scaled + 0.055) / 1.055).powf(2.4)
    }
}

/// 相对亮度。
pub fn luminance(color: (u8, u8, u8)) -> f64 {
    0.2126 * channel(color.0) + 0.7152 * channel(color.1) + 0.0722 * channel(color.2)
}

/// WCAG 对比度比：1 到 21。正文要 4.5，大字号 3.0。
pub fn ratio(foreground: (u8, u8, u8), background: (u8, u8, u8)) -> f64 {
    let first = luminance(foreground);
    let second = luminance(background);
    let lighter = first.max(second);
    let darker = first.min(second);
    (lighter + 0.05) / (darker + 0.05)
}
