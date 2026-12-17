#!/usr/bin/env python3
"""用本机 Chrome 采集渲染期指标，产出 `qtcloud-design review --metrics` 读得懂的 JSON。

不需要 Playwright 下载浏览器：直接指向系统已装的 Chrome。
Playwright 只当 CDP 客户端用（`uv add playwright`）。

    python scripts/collect_via_chrome.py page.html -o metrics.json
    qtcloud-design review page.html --metrics metrics.json
"""

from __future__ import annotations

import argparse
import json
import pathlib
import sys

DEFAULT_CHROME = "/usr/bin/google-chrome"


def _as_url(target: str) -> str:
    if target.startswith(("http://", "https://", "file://")):
        return target
    return "file://" + str(pathlib.Path(target).resolve())


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="采集渲染期指标")
    parser.add_argument("target", help="URL 或本地 HTML 路径")
    parser.add_argument("-o", "--output", help="输出文件（缺省打到 stdout）")
    parser.add_argument("--chrome", default=DEFAULT_CHROME, help="Chrome 可执行文件路径")
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=800)
    args = parser.parse_args(argv)

    try:
        from playwright.sync_api import sync_playwright
    except ImportError:
        print("需要 playwright：uv add playwright", file=sys.stderr)
        return 2

    script_path = pathlib.Path(__file__).parent / "collect-metrics.js"
    script = script_path.read_text(encoding="utf-8")
    chrome = pathlib.Path(args.chrome)
    if not chrome.exists():
        print(f"找不到 Chrome：{chrome}（用 --chrome 指定）", file=sys.stderr)
        return 2

    with sync_playwright() as driver:
        browser = driver.chromium.launch(executable_path=str(chrome), args=["--no-sandbox"])
        page = browser.new_page(viewport={"width": args.width, "height": args.height})
        page.goto(_as_url(args.target), wait_until="load")
        raw = page.evaluate(script)
        browser.close()

    data = json.loads(raw) if isinstance(raw, str) else raw
    text = json.dumps(data, ensure_ascii=False, indent=2)
    if args.output:
        pathlib.Path(args.output).write_text(text, encoding="utf-8")
        print(f"写好：{args.output}（{len(data.get('elements', []))} 个元素）", file=sys.stderr)
    else:
        print(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
