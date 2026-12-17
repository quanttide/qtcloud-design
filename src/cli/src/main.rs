//! 入口：把命令行交给 `cli` 模块。

fn main() {
    std::process::exit(qtcloud_design_cli::cli::run_from_env());
}
