//! 认几个常见实体；认不出就原样留着，不猜。

pub(crate) fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'&'
            && let Some(offset) = text[index..].find(';')
        {
            {
                let entity = &text[index + 1..index + offset];
                let decoded = match entity {
                    "amp" => Some("&".to_string()),
                    "lt" => Some("<".to_string()),
                    "gt" => Some(">".to_string()),
                    "quot" => Some("\"".to_string()),
                    "apos" => Some("'".to_string()),
                    "nbsp" => Some(" ".to_string()),
                    _ => decode_numeric(entity),
                };
                if let Some(value) = decoded {
                    out.push_str(&value);
                    index += offset + 1;
                    continue;
                }
            }
        }
        let ch = text[index..].chars().next().expect("非空");
        out.push(ch);
        index += ch.len_utf8();
    }
    out
}

fn decode_numeric(entity: &str) -> Option<String> {
    let digits = entity.strip_prefix('#')?;
    let code = if let Some(hex) = digits
        .strip_prefix('x')
        .or_else(|| digits.strip_prefix('X'))
    {
        u32::from_str_radix(hex, 16).ok()?
    } else {
        digits.parse::<u32>().ok()?
    };
    char::from_u32(code).map(|ch| ch.to_string())
}
