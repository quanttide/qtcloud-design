//! 一条命中长什么样。四层共用同一个结构，输出才整齐。

use serde::Serialize;
use serde_json::{Value, json};

/// 四层的固定顺序：输出与汇总都按它走。
pub const LAYERS: [&str; 4] = ["lexical", "syntax", "structure", "pragmatic"];

/// 层的中文名。
pub fn layer_name(layer: &str) -> &str {
    match layer {
        "lexical" => "词汇层",
        "syntax" => "句法层",
        "structure" => "语篇层",
        "pragmatic" => "语用层",
        _ => layer,
    }
}

/// Grice 合作原则的中文名。
pub fn principle_name(principle: &str) -> &str {
    match principle {
        "quantity" => "量准则（信息密度适中）",
        "quality" => "质准则（不误导）",
        "relation" => "关系准则（只说相关的）",
        "manner" => "方式准则（一眼能懂）",
        _ => principle,
    }
}

/// 一条命中：层、种类、位置、依据与建议。
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Finding {
    pub layer: String,
    pub kind: String,
    pub path: String,
    #[serde(rename = "where")]
    pub location: String,
    pub line: usize,
    pub message: String,
    pub principle: String,
    pub advice: String,
}

impl Finding {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        layer: &str,
        kind: &str,
        path: &str,
        location: String,
        line: usize,
        message: String,
        principle: &str,
        advice: &str,
    ) -> Self {
        Self {
            layer: layer.to_string(),
            kind: kind.to_string(),
            path: path.to_string(),
            location,
            line,
            message,
            principle: principle.to_string(),
            advice: advice.to_string(),
        }
    }

    /// 给脚本与窗口的那一栏：补上中文名，字段只加不改。
    pub fn to_json(&self) -> Value {
        json!({
            "layer": self.layer,
            "layer_name": layer_name(&self.layer),
            "kind": self.kind,
            "path": self.path,
            "where": self.location,
            "line": self.line,
            "message": self.message,
            "principle": self.principle,
            "principle_name": principle_name(&self.principle),
            "advice": self.advice,
        })
    }
}
