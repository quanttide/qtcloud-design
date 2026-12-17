# review

审一个 HTML 文件或目录。

## 命令

```bash
qtcloud-design review [ROOT] [--layer LAYER]... [--top N] [--rules PATH] [--metrics PATH] [--json]
```

## 选项

| 选项 | 说明 |
| :-- | :-- |
| `ROOT` | HTML 文件或目录，缺省 `.` |
| `--layer` | 只看某一层，可重复：`lexical` / `syntax` / `structure` / `pragmatic` |
| `--top N` | 每类最多报几条，0 表示全报 |
| `--rules PATH` | 规则表路径，缺省用内置表 |
| `--metrics PATH` | 渲染期指标 JSON |
| `--json` | 输出 JSON 信封 |

## 输出

`--json` 输出信封：

```json
{
  "ok": false,
  "lines": [],
  "data": {
    "findings": [
      {
        "layer": "lexical",
        "layer_name": "词汇层",
        "kind": "empty_cta",
        "path": "page.html",
        "where": "<button>",
        "line": 3,
        "message": "这个可点元素的文字是空的……",
        "principle": "quantity",
        "principle_name": "量准则（信息密度适中）",
        "advice": "写清动作与对象……"
      }
    ],
    "broken": []
  }
}
```

## 退出码

| 码 | 含义 |
| :-- | :-- |
| 0 | 无命中 |
| 1 | 有命中 |
| 2 | 读不了（规则表、指标或文件） |

## 渲染期指标 JSON

```json
{
  "url": "https://example.test/",
  "viewport": {"width": 1280, "height": 800},
  "document": {"height": 4200},
  "elements": [
    {
      "tag": "h1",
      "text": "订单详情",
      "fontSize": 32,
      "lineHeight": 40,
      "color": "#111111",
      "background": "#ffffff",
      "clickable": false,
      "rect": {"x": 0, "y": 60, "width": 600, "height": 40}
    }
  ]
}
```

缺 `rect` 或颜色缺一边时跳过该元素，不判。
