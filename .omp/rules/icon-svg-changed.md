---
description: "改动图标 SVG 后提醒同步四种风格并验证"
scope:
  - "tool:edit(icons/**/*.svg)"
  - "tool:write(icons/**/*.svg)"
  - "tool:edit(**/icons/**/*.svg)"
  - "tool:write(**/icons/**/*.svg)"
  - "tool:bash"
  - "tool:eval"
interruptMode: never
repeatMode: after-gap
condition:
  - "<(svg|g|path|circle|ellipse|line|polyline|polygon|rect|linearGradient|radialGradient|stop|clipPath)\\b[^>]*>"
  - "(writeFile|Bun\\.write|\\b(cp|mv|tee|sed -i)\\b|>)[^\\n]*icons/[^\\s\"'`]*\\.svg"
---

如果这次改动了 `icons/` 下的 SVG(包括用脚本批量生成),结束前必须做到以下几点。只是读取或处理别处的 SVG 时忽略本条。

- 还没读 `docs/icon-design.md` 就先读,再对照检查刚写的图形;流程见 `rule://icon-design`。
- 同一图标的 `line`、`solid`、`duotone`、`color` 已同步,外轮廓重合。
- 全部改完后运行 `bun run build` 和 `bun run check`。
- 在 16px 与 24px、浅色与深色下看过四种风格。
- `color` 的颜色、不透明度、线宽都取自 `compiler/paint.ts`,渐变上浅下深。
- 检查不通过时改图形,不放宽阈值,不改 `data-part` 或写 `multicolor` 绕过。
