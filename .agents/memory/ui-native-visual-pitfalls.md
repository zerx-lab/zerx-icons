---
area: ui-components
type: gotcha
status: active
summary: 原生组件测试全过也可能画错;列出 gpui、Brayer 已踩过的三个视觉坑
created: 2026-12-30
verified: 2026-12-30
anchors:
  - crates/ui-gpui/src/thinking_steps.rs#底层 Button 把行高设成 1 倍
---
无头测试只查行为,下面三种错误都是截图与 React 对照时才发现的:

- gpui-base 的 `Button` 把行高设成字号的 1 倍,用它做文字链接时这一行会变矮,要再套一次 `zx_text`。
- gpui 里给已经带透明度的颜色再调透明度时要相乘;直接设 alpha 会覆盖原值,描边会变得很重。
- Brayer 的描边图标不会自动取文字颜色,样式里要写 `stroke: currentColor`,否则图标是空白。

**Why**:三个坑在多个组件里重复出现。**How to apply**:写完原生组件,把 wasm 预览和 React 预览在像素比 1 下逐示例截图比对,差异超过约 1% 就看图找原因。已知无害的差异:徽标换行位置不同(原生把文字宽度向上取整)、等宽字体不同。
