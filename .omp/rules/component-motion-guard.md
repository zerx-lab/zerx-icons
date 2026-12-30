---
description: "阻止在组件里手写时长、曲线、逐项悬停或串行切换"
scope:
  - "tool:edit(packages/ui-*/**)"
  - "tool:write(packages/ui-*/**)"
  - "tool:edit(**/packages/ui-*/**)"
  - "tool:write(**/packages/ui-*/**)"
  - "tool:edit(crates/ui-*/**)"
  - "tool:write(crates/ui-*/**)"
  - "tool:edit(**/crates/ui-*/**)"
  - "tool:write(**/crates/ui-*/**)"
interruptMode: always
repeatMode: after-gap
condition:
  - "\\b(duration|delay|stiffness|damping|bounce)\\s*:\\s*[\\d.]"
  - "\\b(duration|delay)-(\\[|\\d)"
  - "cubic-bezier\\(|\\btransition-all\\b|transition:\\s*all\\b"
  - "mode=[\"']wait[\"']"
  - "\\bhover:bg-"
  - "\\.(duration|with_animation)\\(|Animation::new\\("
---

刚写的代码可能绕过了交互原语。对照 `docs/component-design.md` 的「禁止项」判断:

- **组件里手写了时长、曲线或弹簧参数**(M1、M2):改用原语,只选 `fast`、`moderate`、`slow`。
- **列表的每一项各自写悬停背景**(M3):改用 `Highlight`,整组共用一个高亮。
- **旧内容退完,新内容才进**(M4):改用 `Swap`,新旧同时进行。
- **`transition: all`**(M5):去掉,动效交给原语。
- **正在实现原语本身**:可以继续,但数值只从 token 读取;改变已有行为要先征得用户同意。
- **独立控件的悬停底色、测试代码,或与动效无关的同名字段**:忽略本条。

现有原语做不到时,停下来说明场景,不在组件里绕过。