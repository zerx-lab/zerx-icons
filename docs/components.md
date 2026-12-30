# 组件库架构

42 个组件,7 个目标。手感规则见 [组件设计规范](component-design.md),本文只写代码如何组织、各目标之间如何对齐。

交互与手感以 [Fluid Functionalism](https://github.com/mickadesign/fluid-functionalism)(MIT)为参照。数值、行为与它一致,代码自行实现。

## 目录

```
tokens/tokens.json            设计 token 的唯一来源
components/<name>/meta.json   组件的公共 API、示例与 playground 清单
components/<name>/craft.md    手感记录,各目标实现的共同依据
packages/ui-core/             与框架无关的 Web 部分:样式、属性函数、DOM 行为
packages/ui-{react,vue,svelte,solid}/   只写标记与状态绑定
crates/ui-{gpui,nsh,brayer}/  原生实现
examples/ui-{react,vue,svelte,solid}/   每个组件一个示例文件
examples/ui-{gpui,nsh,brayer}/          示例应用,编译到 wasm 供官网嵌入
site/components/              官网的组件页
```

包名:npm `@zerx-ui/{core,react,vue,svelte,solid}`,crate `zerx-ui-{gpui,nsh,brayer}`。组件名用 kebab-case 作目录名,代码里用各语言的习惯写法。

## 组件清单

| 组 | 组件 |
|---|---|
| actions | button badge kbd card banner carousel-dots |
| selection | checkbox checkbox-group radio-group switch slider tabs |
| input | input textarea field input-copy input-group number-field |
| menu | dropdown context-menu select combobox autocomplete command-menu |
| navigation | dialog tooltip accordion sidebar toolbar breadcrumb table-of-contents |
| date-color | calendar date-picker color-picker |
| chat | input-message chat-message thinking-indicator thinking-steps ask-user-questions code-block |
| data | table data-table |

## Token

`tokens/tokens.json` 由 `compiler/` 生成到各目标,生成物入库,`bun run check` 比对:

| 目标 | 生成物 |
|---|---|
| Web | `packages/ui-core/src/tokens.css`、`packages/ui-core/src/tokens.ts` |
| gpui | `crates/ui-gpui/src/tokens.rs` |
| NSH | `crates/ui-nsh/src/tokens.rs` |
| Brayer | `crates/ui-brayer/src/tokens.css`、`crates/ui-brayer/src/tokens.rs` |

CSS 变量一律以 `--zx-` 开头:

| 类别 | 变量 |
|---|---|
| 表面与阴影 | `surface-1`…`surface-8`、`shadow-1`…`shadow-8` |
| 文字 | `foreground`、`muted-foreground`、`background` |
| 填充 | `muted`、`selected`、`hover`、`active`、`tint`、`tint-hover` |
| 边线 | `border`、`input`、`ring` |
| 强调 | `accent`(品牌色,默认 `#6B97FF`)、`focus-ring` |
| 中性填充 | `neutral`(开关关闭时的轨道、滑块、灰色标签)、`bubble`(聊天气泡) |
| 按钮派生色 | `primary-hover`、`primary-active`、`destructive-tint`、`destructive-tint-hover`、`destructive-tint-foreground` |
| 标签色板 | `badge-<color>-bg`、`badge-<color>-fg`、`badge-<color>-dot`,18 色 |
| 代码与微光 | `code-<class>`、`shimmer-base`、`shimmer-highlight` |
| 字体 | `font-sans`(Inter)、`font-mono` |
| 状态 | `destructive`、`destructive-light`、`info`、`success`、`warning` |
| 其他颜色 | `overlay`(RGB 三元组)、`checker-a`、`checker-b` |
| 字号与行高 | `fs-<role>`、`lh-<role>`,role 为 `display title subtitle body caption micro` |
| 字重 | `fw-normal`、`fw-semibold`、`fw-bold`,对应的光学尺寸 `opsz-*` |
| 尺寸 | `control`、`icon`、`pad-control`、`pad-row`、`gap`、`segment-item`、`segment-pad`、`touch-field`(触屏输入框 16px) |
| 圆角 | `radius-item`(行与高亮)、`radius-control`(按钮与输入框)、`radius-container`(面板)、`radius-focus`、`radius-merged`(合并后的选中背景)、`radius-key`(键帽) |
| 层级 | `z-sticky`、`z-overlay`、`z-modal`、`z-popover`、`z-tooltip` |
| 动效 | `enter-<tier>`、`exit-<tier>`、`ease-<tier>`(弹簧的 `linear()`)、`ease-exit`,tier 为 `fast moderate slow` |

Rust 侧同名,`-` 换成 `_`。三项设置在所有目标里取值相同:

- 尺寸 `default` / `compact`:Web 用祖先元素的 `data-zx-size`,组件自己的 `size` 优先。
- 圆角 `sharp` / `rounded` / `pill`:`data-zx-radius`。
- 主题 `light` / `dark`:`data-zx-theme`,不写则跟随系统。

嵌套弹层的背景比所在表面高 2 级,对话框高 4 级,最高 8 级;弹层的阴影固定用 3 级。

### 参照专用时长

少数动作在参照里不属于三档速度。为了做到 1:1,数值收在 `tokens.json` 的 `timings`,CSS 变量为 `--zx-time-<name>` 与 `--zx-curve-<name>`,**只能用在表中列出的地方**,不是新的速度档:

| 名称 | 数值 | 只用于 |
|---|---|---|
| `press-release` | 180ms,`cubic-bezier(0.23,1,0.32,1)` | `Press` 松开 |
| `color` | 80ms,`cubic-bezier(0.4,0,0.2,1)` | 文字颜色与字重过渡 |
| `retract` | 40ms | checkbox 勾收回、radio 圆点退场 |
| `slider-preview` | 150ms | slider 悬停预览条 |
| `banner-open`、`banner-close` | 320ms、240ms | banner 展开与收起 |
| `word-in`、`word-out` | 240ms、160ms | thinking-indicator 换词 |
| `recoil` | 420ms,回弹 0.5 | input-message 排队卡片回弹 |
| `loop-glyph`、`loop-shimmer`、`loop-pulse`、`loop-spin` | 6s、1.5s、2s、1s | 循环动画 |

日历换月按整月的宽或高移动,不受 4/8/16px 位移限制。

## `meta.json`

```jsonc
{
  "title": "Dropdown",
  "group": "menu",
  "description": { "en": "…", "zh": "…" },
  "parts": [
    {
      "name": "Dropdown",
      "props": [
        { "name": "open", "type": "boolean", "default": "false", "description": { "en": "…", "zh": "…" } }
      ]
    }
  ],
  "demos": [
    { "id": "basic", "title": { "en": "Basic", "zh": "基本用法" }, "description": { "en": "…", "zh": "…" }, "height": 320 }
  ],
  "playground": [
    { "prop": "variant", "label": { "en": "Variant", "zh": "样式" }, "control": "select", "options": ["primary"], "default": "primary" }
  ],
  "showcase": { "demo": "basic", "span": 1 }
}
```

- `parts` 是公共 API,各目标的名称只做大小写转换:Web 用 camelCase,Rust 用 snake_case 的构建方法。
- 事件叫 `on<X>Change` / `on<Action>`。Vue 额外支持 `v-model:<x>`,Svelte 额外支持 `bind:<x>`。
- 受控与非受控都支持:`value` 配 `onValueChange`,或 `defaultValue`。
- `demos[].height` 是预览区的像素高度,要容得下展开后的弹层:原生目标画在画布里,弹层不能超出画布。
- `control` 为 `switch`、`select`、`text` 或 `number`。每个组件都有 id 为 `playground` 的隐含示例,接收 `playground` 列出的属性。
- 示例文案用英文;说明文字中英各一份。
- 示例内容以 `examples/ui-react/src/demos/<name>/<id>.tsx` 为准:其他目标的文案、条目、顺序、初始状态、图标和布局尺寸与它相同,官网切换框架时画面不变。
- `showcase.span` 是首页网格里占的列数,1 或 2。
- hook 与函数也列在 `parts` 里,名称以 `use` 开头或首字母小写;函数的返回值写成名为 `returns` 的属性。
- `playground` 里可以有组件没有的控件(例如"显示附件"),由示例文件换算成属性。`select` 的 `auto` 表示不传该属性。
- 触发器放在预览区靠上的位置,弹层向下展开时才不会超出画布。

## Web

```
packages/ui-core/src/motion.ts          弹簧求解与可打断的动画
packages/ui-core/src/primitives/*.ts    highlight indicator presence swap collapse layer position
packages/ui-core/src/components/<name>.ts   属性函数与 DOM 行为
packages/ui-core/src/styles/<name>.css  样式,类名 `zx-<name>`,部件用 `data-part`
packages/ui-<fw>/src/<name>.*           组件
```

- **属性函数**是纯函数:输入组件属性,返回要写到元素上的 `class`、`data-*`、`aria-*`。各框架输出同样的标记。
- **行为**是 `behavior(root, options) → { update(options), destroy() }`:负责事件、焦点、测量与动画,通过回调通知状态变化。框架负责渲染元素和保存状态,行为不增删框架渲染的节点。
- 框架包里不写事件逻辑、样式与动画。同一段逻辑在两个框架包里出现,就该移到 core。
- 图标用内部的 `packages/ui-core/src/glyphs.ts`;使用者传入的图标是任意节点。

## 原生目标

- 复用框架自带的无样式组件(`gpui-base`、`nsh-base`、`brayer::base`)处理语义、键盘与焦点,外观和动效用本库的 token 与原语。
- `src/primitives/` 与 Web 的原语一一对应,行为见设计规范。
- 每个组件一个文件 `src/<name>.rs`,示例在 `examples/ui-<target>/src/demos/<name>.rs`。

## 在官网里运行

Web 目标由 Vite 构建成 ES 模块,直接挂到页面上:

```ts
export function mount(host: HTMLElement, component: string, demo: string, config: LiveConfig, props?: Record<string, unknown>): { update(config: LiveConfig, props?: Record<string, unknown>): void; unmount(): void };
```

原生目标编译成 wasm,放在 `/live/<target>/index.html`,每个预览一个 iframe,进入视口才创建,离开后销毁。初始参数来自查询串 `component`、`demo`、`theme`、`accent`、`radius`、`size`、`props`(JSON)。之后的改动用 `postMessage`:

```ts
interface LiveConfig { theme: "light" | "dark"; accent: string; radius: "sharp" | "rounded" | "pill"; size: "default" | "compact" }
// 页面 → iframe
{ type: "zerx:config", config: LiveConfig, props?: Record<string, unknown> }
// iframe → 页面
{ type: "zerx:ready" } | { type: "zerx:error", message: string }
```

示例源码同时是页面上展示的代码:官网直接读取示例文件,不另写一份。gpui 与 Brayer 的示例文件里每个示例是一个函数,名称为示例 id 的 snake_case。Web 与 NSH 的示例每个 id 一个文件:`examples/ui-<fw>/src/demos/<name>/<id>.*`;NSH 的组件用 Rust 写成,同时导出给 TSX,示例用 TSX。
