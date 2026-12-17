//! 量潮交互设计云 CLI —— 入口与发射。
//!
//! 这一层只做三件事：clap 定义、把参数交给 `review`、把结果发射出去。
//! 算法都在 `check` 与四层模块里，结果都走 `Outcome` 那一层。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand, ValueEnum};
use serde_json::json;

use crate::check::check_site;
use crate::emit::emit;
use crate::model::{Finding, LAYERS, layer_name, principle_name};
use crate::outcome::Outcome;
use crate::rendered;
use crate::rules::Rules;

/// 量潮交互设计云 CLI。
#[derive(Parser)]
#[command(
    name = "qtcloud-design",
    version,
    about = "量潮交互设计云 CLI：网页语用检查",
    disable_help_subcommand = true
)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 审一个页面或目录：四层静态检查，可叠加渲染期指标
    #[command(
        after_help = "例子：\n  qtcloud-design review site/\n  qtcloud-design review page.html --layer pragmatic\n  qtcloud-design review site/ --json\n细节看 docs/api-references/review.md"
    )]
    Review {
        /// HTML 文件或目录
        #[arg(default_value = ".")]
        root: PathBuf,
        /// 只看某一层，可重复
        #[arg(long = "layer", value_enum)]
        layers: Vec<Layer>,
        /// 每类最多报几条（0 表示全报）
        #[arg(long, default_value_t = 0)]
        top: usize,
        /// 规则表路径
        #[arg(long)]
        rules: Option<PathBuf>,
        /// 渲染期指标 JSON
        #[arg(long)]
        metrics: Option<PathBuf>,
        /// 输出 JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Layer {
    Lexical,
    Syntax,
    Structure,
    Pragmatic,
}

impl Layer {
    fn as_str(self) -> &'static str {
        match self {
            Layer::Lexical => "lexical",
            Layer::Syntax => "syntax",
            Layer::Structure => "structure",
            Layer::Pragmatic => "pragmatic",
        }
    }
}

/// 入口：解析环境里的参数、跑一遍、把退出码交出去。
pub fn run_from_env() -> i32 {
    let cli = Cli::parse();
    match cli.command {
        Command::Review {
            root,
            layers,
            top,
            rules,
            metrics,
            json,
        } => review(
            &root,
            &layers,
            top,
            rules.as_deref(),
            metrics.as_deref(),
            json,
        ),
    }
}

fn review(
    root: &Path,
    layers: &[Layer],
    top: usize,
    rules_path: Option<&Path>,
    metrics_path: Option<&Path>,
    json: bool,
) -> i32 {
    let rules = match Rules::load(rules_path) {
        Ok(rules) => rules,
        Err(error) => {
            eprintln!("规则表读不了：{error}");
            return 2;
        }
    };
    let layer_names: Vec<&str> = if layers.is_empty() {
        LAYERS.to_vec()
    } else {
        layers.iter().map(|layer| layer.as_str()).collect()
    };
    let (mut findings, broken) = check_site(root, &rules, &layer_names);

    if let Some(path) = metrics_path {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("指标读不了：{error}");
                return 2;
            }
        };
        let metrics: serde_json::Value = match serde_json::from_str(&text) {
            Ok(value) => value,
            Err(error) => {
                eprintln!("指标读不了：{error}");
                return 2;
            }
        };
        let page = page_label(
            metrics
                .get("url")
                .and_then(|url| url.as_str())
                .unwrap_or(""),
        );
        findings.extend(rendered::check(&metrics, &page, &rules));
    }

    let ok = findings.is_empty() && broken.is_empty();
    let lines = if json {
        Vec::new()
    } else {
        render(&findings, top)
    };
    let outcome = Outcome {
        ok,
        lines,
        data: Some(json!({
            "findings": findings.iter().map(Finding::to_json).collect::<Vec<_>>(),
            "broken": broken,
        })),
    };
    emit(&outcome, json);
    if !broken.is_empty() {
        2
    } else if !findings.is_empty() {
        1
    } else {
        0
    }
}

fn page_label(url: &str) -> String {
    if let Some(path) = url.strip_prefix("file://") {
        return Path::new(path)
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| url.to_string());
    }
    url.split_once("://")
        .map(|(_, rest)| rest.to_string())
        .unwrap_or_else(|| url.to_string())
}

fn render(findings: &[Finding], top: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut by_layer: BTreeMap<&str, Vec<&Finding>> = BTreeMap::new();
    for finding in findings {
        by_layer
            .entry(finding.layer.as_str())
            .or_default()
            .push(finding);
    }
    for layer in LAYERS {
        let Some(group) = by_layer.get(layer) else {
            continue;
        };
        out.push(String::new());
        out.push(format!("【{}】{} 处", layer_name(layer), group.len()));
        let mut shown: BTreeMap<&str, usize> = BTreeMap::new();
        for finding in group {
            let count = shown.entry(finding.kind.as_str()).or_default();
            if top > 0 && *count >= top {
                continue;
            }
            *count += 1;
            out.push(format!(
                "  [{}] {}:{}  {}",
                finding.kind, finding.path, finding.line, finding.location
            ));
            out.push(format!("      问题：{}", finding.message));
            out.push(format!(
                "      依据：违反{}",
                principle_name(&finding.principle)
            ));
            out.push(format!("      建议：{}", finding.advice));
        }
    }
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for finding in findings {
        *counts.entry(finding.layer.as_str()).or_default() += 1;
    }
    let summary = if counts.is_empty() {
        "无".to_string()
    } else {
        counts
            .iter()
            .map(|(layer, count)| format!("{} {count}", layer_name(layer)))
            .collect::<Vec<_>>()
            .join("，")
    };
    out.push(String::new());
    out.push(format!("合计 {} 处（{summary}）", findings.len()));
    if !findings.is_empty() {
        out.push("报的是用户视角的风险，不是错误：逐条对着页面看再改。".to_string());
    }
    out
}
