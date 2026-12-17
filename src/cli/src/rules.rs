//! 阈值全在 data/rules/design.toml。改口径不碰代码。

use std::path::Path;

use toml::Value;

/// 规则表：整份 TOML 读进来，按节取值。
pub struct Rules {
    raw: Value,
}

impl Default for Rules {
    fn default() -> Self {
        Self::load(None).expect("内置规则表应当可读")
    }
}

impl Rules {
    /// 读规则表；不给路径就用编译进二进制的缺省表。
    pub fn load(path: Option<&Path>) -> Result<Self, String> {
        let text = match path {
            Some(path) => std::fs::read_to_string(path)
                .map_err(|error| format!("{}：{error}", path.display()))?,
            None => include_str!("../data/rules/design.toml").to_string(),
        };
        let raw: Value = toml::from_str(&text).map_err(|error| error.to_string())?;
        Ok(Self { raw })
    }

    fn section(&self, name: &str) -> Option<&toml::Table> {
        self.raw.get(name)?.as_table()
    }

    /// 取一个字符串数组。
    pub fn string_list(&self, section: &str, key: &str) -> Vec<String> {
        self.section(section)
            .and_then(|table| table.get(key))
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 取一个字符串数组的数组（同义词组）。
    pub fn string_groups(&self, section: &str, key: &str) -> Vec<Vec<String>> {
        self.section(section)
            .and_then(|table| table.get(key))
            .and_then(Value::as_array)
            .map(|groups| {
                groups
                    .iter()
                    .filter_map(Value::as_array)
                    .map(|group| {
                        group
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 取一个整数阈值。
    pub fn usize(&self, section: &str, key: &str, default: usize) -> usize {
        self.section(section)
            .and_then(|table| table.get(key))
            .and_then(Value::as_integer)
            .map(|value| value.max(0) as usize)
            .unwrap_or(default)
    }

    /// 取一个浮点阈值。
    pub fn f64(&self, section: &str, key: &str, default: f64) -> f64 {
        self.section(section)
            .and_then(|table| table.get(key))
            .and_then(|value| {
                value
                    .as_float()
                    .or_else(|| value.as_integer().map(|v| v as f64))
            })
            .unwrap_or(default)
    }
}
