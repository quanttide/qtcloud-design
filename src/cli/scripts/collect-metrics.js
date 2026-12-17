// 在页面里跑，交出一份 qtcloud-design review 读得懂的渲染期指标。
// 用法：打开页面 → 把这个文件的内容粘进 console → 复制打印出来的 JSON → qtcloud-design review --metrics。
// 也可以用 Playwright：page.evaluate(fs.readFileSync('scripts/collect-metrics.js', 'utf8'))
(function collectMetrics() {
  const style = (el) => getComputedStyle(el);
  const isVisible = (el) => {
    const s = style(el);
    const r = el.getBoundingClientRect();
    return s.display !== "none" && s.visibility !== "hidden" && r.width > 0 && r.height > 0;
  };
  const clickable = (el) => {
    if (["A", "BUTTON"].includes(el.tagName) && (el.href || el.tagName === "BUTTON")) return true;
    if (el.tagName === "INPUT" && ["submit", "button", "reset"].includes(el.type)) return true;
    return el.getAttribute("role") === "button";
  };
  const backgroundOf = (el) => {
    let node = el;
    while (node) {
      const bg = style(node).backgroundColor;
      if (bg && bg !== "rgba(0, 0, 0, 0)" && bg !== "transparent") return bg;
      node = node.parentElement;
    }
    return "rgb(255, 255, 255)";
  };

  const elements = [];
  for (const el of document.querySelectorAll("body *")) {
    if (!isVisible(el)) continue;
    const rect = el.getBoundingClientRect();
    const s = style(el);
    elements.push({
      tag: el.tagName.toLowerCase(),
      text: (el.textContent || "").trim().slice(0, 60),
      fontSize: parseFloat(s.fontSize),
      lineHeight: parseFloat(s.lineHeight) || 0,
      color: s.color,
      background: backgroundOf(el),
      clickable: clickable(el),
      rect: {
        x: rect.x + window.scrollX,
        y: rect.y + window.scrollY,
        width: rect.width,
        height: rect.height,
      },
    });
  }

  return JSON.stringify({
    url: location.href,
    viewport: { width: window.innerWidth, height: window.innerHeight },
    document: { height: document.documentElement.scrollHeight },
    elements: elements,
  }, null, 2);
})();
