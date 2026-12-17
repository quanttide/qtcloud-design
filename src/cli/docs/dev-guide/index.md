# 开发指南

## 分层

```text
cli.rs          入口：clap 定义、参数分派、发射
check.rs        调度：一个页面过四层，一个站点再过跨页判据
lexical.rs      词汇层
syntax.rs       句法层
structure.rs    语篇层
pragmatic.rs    语用层
rendered.rs     渲染期判据
dom/            文档树与源码扫描
model.rs        命中结构
rules.rs        规则表读取
contrast.rs     WCAG 对比度
outcome.rs      结果信封
emit.rs         发射
```

## 扩展点

- **加一条判据**：在对应层模块加函数，返回 `Finding`；阈值进 `data/rules/design.toml`；
- **加一层**：在 `model.rs` 的 `LAYERS` 加名字，在 `check.rs` 加分支；
- **换规则表**：`--rules PATH`，不改代码；
- **换采集器**：只要产出同形状的 metrics JSON，CLI 不关心谁采的。

## 测试

```bash
cargo test --locked
sh scripts/validate-usecases.sh
sh scripts/validate-line-count.sh
```

测试按用例组织，见 [CONTRIBUTING.md](../../CONTRIBUTING.md)。
