# qtcloud-design CLI

量潮交互设计云命令行 —— 网页语用检查：判的不是「符不符合规范」，而是**用户能不能在几秒内看懂这页要干什么、点得到下一步**。

四层判据来自 Grice 的合作原则：词汇（文案说不说得清）、句法（层次看不看得出来）、语篇（这页在讲一件事吗）、语用（意图传达到了吗）。静态解析读 HTML 源码；渲染期指标由浏览器采集，CLI 只负责判。

## 装与跑

```bash
cargo install qtcloud-design-cli        # 从 crates.io 装
cargo build --release                   # 或本仓构建，产物 target/release/qtcloud-design
qtcloud-design --help
```

## 命令面

| 命令 | 说明 |
| :-- | :-- |
| `review [ROOT]` | 审一个 HTML 文件或目录；`--layer` 只看一层，`--top` 每类限量，`--rules` 换规则表，`--metrics` 叠加渲染期指标，`--json` 输出信封 |
| `numeric [ROOT]` | 数字面走查：数 HTML 交付物的字号（第九条）与主按钮（第五条），`--top` 目录限量，`--json` 输出 |
| `principles` | 打印十二条交互设计评判原则全文 |

退出码：**0 无命中 / 1 有命中 / 2 读不了**。阈值全在 `data/rules/design.toml`，改口径不碰代码。

## 渲染期指标

静态解析量不到字号、颜色、尺寸与页面长度。这部分交给浏览器采集，CLI 只负责判：

```bash
qtcloud-design review page.html --metrics metrics.json
```

指标 JSON 的形状见 [接口参考](docs/api-references/review.md)。缺字段就不判：半截数据算出来的结论比不判更糟。

采集脚本在 `scripts/collect-metrics.js`（浏览器 console）与 `scripts/collect_via_chrome.py`（本机 Chrome，需 Playwright）。

## 文档

- [使用指南](docs/user-guide/index.md)——怎么用，含真事用例；
- [接口参考](docs/api-references/index.md)——命令、选项、输出与退出码；
- [开发指南](docs/dev-guide/index.md)——分层、扩展点与测试；
- [吸收评估](docs/dev-guide/absorption.md)——旧项目怎么被批判性吸收进新项目。

## 开发

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
sh scripts/validate-usecases.sh      # 文档用例与测试出处对账
sh scripts/validate-line-count.sh    # src/ 下单文件超 250 行即红
```

测试按用例组织：一个场景一个文件，测试上标 `// 用例：N`，与使用指南的「用例」对账；分层规矩见 [`CONTRIBUTING.md`](CONTRIBUTING.md)。

## 依赖与许可

| 依赖 | 版本 | 许可 | 用途 |
| :-- | :-- | :-- | :-- |
| `clap` | 4 | MIT OR Apache-2.0 | 命令行解析（derive） |
| `serde` | 1 | MIT OR Apache-2.0 | 序列化派生，供 `serde_json` 用 |
| `serde_json` | 1 | MIT OR Apache-2.0 | `--json` 输出与渲染期指标读取 |
| `toml` | 0.8 | MIT OR Apache-2.0 | 规则表 `data/rules/design.toml` 读取 |

## 许可

Apache-2.0
