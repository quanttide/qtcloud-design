# 使用指南

`qtcloud-design review` 审一个 HTML 文件或目录，报的是用户视角的风险，不是错误。

## 基本用法

```bash
qtcloud-design review site/                 # 查整个目录的 HTML
qtcloud-design review page.html --layer pragmatic
qtcloud-design review site/ --json
qtcloud-design review site/ --top 2         # 每类最多两条
```

退出码：0 无命中 / 1 有命中 / 2 读不了。

## 四层

- **词汇层**：按钮和链接的文案说了要做什么吗；
- **句法层**：层次看得出来吗；
- **语篇层**：这页在讲一件事吗、走得到下一步吗；
- **语用层**：意图传达到了吗。

判据来自 Grice 的合作原则：量（信息密度）、质（不误导）、关系（只说相关的）、方式（一眼能懂）。每条命中都写清违反哪一条。

## 渲染期指标

静态解析量不到字号、颜色、尺寸与页面长度。这部分交给浏览器采集，CLI 只负责判：

```bash
qtcloud-design review page.html --metrics metrics.json
```

指标 JSON 的形状见 [接口参考](../api-references/review.md)。缺字段就不判：半截数据算出来的结论比不判更糟。

## 数字面走查与原则全文

`qtcloud-design numeric [ROOT]` 扫 HTML 交付物的字号（第九条）与主按钮（第五条），支持 `--top` 与 `--json`；`qtcloud-design principles` 摊开十二条交互设计评判原则全文。

## 用例

用例与测试一一对应，见 [用例](usecases.md)。
