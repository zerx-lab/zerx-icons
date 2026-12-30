---
area: ui-components
type: reference
status: active
summary: 组件的数量、交互和手感对标 fluidfunctionalism.com,源码是 MIT,可查细节但代码自己写
created: 2026-12-30
verified: 2026-12-30
anchors:
  - docs/components.md
---
组件库对标 <https://www.fluidfunctionalism.com/>(42 个组件),用户要求交互效果和手感 1:1,官网组件页的布局也参考它。

**Why**:用户在立项时明确指定。**How to apply**:`craft.md` 没写清的视觉细节去查它的源码(`registry/base/`),查清规则后写回 `craft.md`,各框架再按规格实现;不直接搬代码。它的线上站点请求多了会返回 403,批量比对时在本地跑一份。
