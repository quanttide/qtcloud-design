//! 量潮交互设计云 CLI —— 入口与发射。
//!
//! 这一层只做三件事：clap 定义、把参数交给 `review` / `numeric` / `principles`、把结果发射出去。

mod render;

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand, ValueEnum};
use serde_json::json;

use crate::check::check_site;
use crate::emit::emit;
use crate::model::{Finding, LAYERS};
use crate::numeric;
use crate::outcome::Outcome;
use crate::principles;
use crate::rendered;
use crate::rules::Rules;
use render::{page_label, render};

/// 量潮交互设计云 CLI。
#[derive(Parser)]
#[command(
    name = "qtcloud-design",
    version,
    about = "量潮交互设计云 CLI：网页语用检查与交互设计走查",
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
    /// 数字面走查：数 HTML 交付物的字号（第九条）与主按钮（第五条）
    Numeric {
        /// 要走查的目录或 HTML 文件
        #[arg(default_value = ".")]
        root: PathBuf,
        /// 目录模式最多列几个文件
        #[arg(long, default_value_t = 15)]
        top: usize,
        /// 输出 JSON
        #[arg(long)]
        json: bool,
    },
    /// 打印十二条交互设计评判原则全文
    Principles,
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
        Command::Numeric { root, top, json } => numeric::run(&root, top, json),
        Command::Principles => {
            print!("{}", principles::text());
            0
        }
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
