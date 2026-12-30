# Combobox

参照:[`dropdown`](../dropdown/craft.md);不同之处:焦点始终留在输入框,行由 `aria-activedescendant` 指向;输入即过滤;打开即高亮首行;多选用 chip。弹层外观、高亮、选中背景与合并拆分、滚动、遮挡层、动效照 `dropdown`;行的样子同 [`select`](../select/craft.md)。

## 组成

`Combobox`(根)、`ComboboxInput`(单选字段)、`ComboboxChips`(多选字段)、`ComboboxContent`、`ComboboxList`、`ComboboxItem`、`ComboboxEmpty`。

数据在根上:`items` 是字符串数组(值与标签相同)或 `{ value, label, icon?, disabled? }` 数组。`ComboboxList` 默认为每个匹配项渲染一行。

## 字段

| 项 | 默认 | 紧凑 |
|---|---|---|
| 高(chip 字段为最小高) | 36 | 28 |
| 左右内边距 | 10 | 8 |
| 间距 | 8 | 4 |
| 最小宽 | 160 | 128 |
| 输入文字 | `body`,行高 24,触屏 16px 字号 | `body`,行高 20,触屏 16px 字号 |
| 前置图标 | 16 | 14 |
| 清除与下箭头按钮 | 24×24 | 20×20 |
| chip 高 | 24 | 20 |
| chip ✕ 按钮 / 图标 | 20 / 12 | 16 / 10 |

- 圆角 `radius-control`(跟随全局形状)。整个字段用 1px 环(不占布局)。
- `bordered`:环 `border`,背景透明,悬停 `muted` 50%,聚焦(字段内任一处)`surface-3`。
- `borderless`:静止无环;悬停 `muted` 50% 加 `border` 环;聚焦 `surface-3` 加 `border` 环。
- 错误:所有状态环为 `destructive` 50%;下方 4px 一行 `caption` `destructive` 文字,左内边距 12。
- 禁用:50% 不透明度,不接收指针。
- 颜色类过渡 80ms;高度、内边距不过渡(chip 字段的高度见 B16)。
- 前置图标 `muted-foreground` 线宽 1.5,字段聚焦时 `foreground` 线宽 2。
- 清除按钮:✕ 线宽 1.5,`muted-foreground` → 悬停 `foreground` + `hover` 底,按下 `active`;热区上下撑满字段(±6,紧凑 ±4),左右只外扩 2。没有可清的内容时不可见但仍占位。
- 下箭头按钮:`muted-foreground` → 悬停 `foreground`,不在 Tab 顺序里。
- 按钮圆角:pill 全圆,sharp 1,rounded 6。

弹层:锚点是**整个字段**;`side` `bottom`、`align` `start`、`sideOffset` 6;最小宽 = 字段宽;最大高 `min(300, 可用高度)`;可配 `collisionBoundary`、`collisionPadding`。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 行悬停 / 键盘高亮 | `Highlight` | `fast`;过滤重排当帧直接到位 | 直接到位 |
| 字段悬停、聚焦 | 无(颜色过渡 80ms) | `fast` | 保留 |
| 清除、箭头、chip ✕ 按压 | 无(只换 `active` 底色) | 无 | 无 |
| 单选切换 | `Indicator` | `moderate` | 直接到位 |
| 多选合并与拆分 | `Indicator`,同 `dropdown` D18 | `moderate` | 直接到位 |
| 勾 | 描画 80ms / 擦除 40ms | `fast` | 保留 |
| 打开与关闭 | `Presence` | `fast` | 只保留 opacity |
| chip 进出 | `Presence`:opacity 0→1、scale 0.9→1,origin 左(RTL 右) | `fast`,退场 60ms | 只淡入淡出 |
| chip 换位 | 位移动画(transform) | `fast` | 直接到位 |
| chip 字段高度随换行变化 | 高度动画(见 B16) | `fast` | 直接到位 |
| 过滤 | 无,行直接替换 | 无 | 无 |
| 拖动、加载 | 无 | 无 | 无 |

## 细节

### 开合与高亮

- B1 打开途径:点输入框或字段、点下箭头(再点关闭,焦点给输入框)、打字、`↓`(高亮首行)、`↑`(高亮末行)。
- B2 打开瞬间就高亮第一行(`↑` 打开时是末行),所以 `Enter` 一定有目标;每次输入后回到第一行。自动和键盘高亮用同一个 `hover` 底,没有焦点环。
- B3 方向键穿过输入框循环:末行再 `↓` 清掉高亮(输入框是这一站),再按到首行;`↑` 反向。高亮清掉时 `aria-activedescendant` 同时移除,`Enter` 什么也不做。
- B4 键盘高亮要自己滚入视野(就近对齐,焦点在输入框,浏览器不会代劳),指针离开列表后仍保留;指针高亮只决定 `Enter` 的目标,指针离开列表即熄灭。
- B5 指针在列表上时底色归指针:跨过行间 2px 缝隙时组件自动回高首行的那次变化不得带着底色跑。
- B6 行上 `pointerdown` 阻止默认行为,焦点不离开输入框;打开和关闭都不做自动聚焦转移。
- B7 遮挡层在字段处挖空,打开时字段、chip、清除照常可用。

### 文字与过滤

- B8 显示的文字与过滤用的查询分开:带着已选值打开时,框里是标签,但列出全部项,直到用户改动文字。
- B9 默认过滤:对标签做不区分大小写的包含匹配(查询先 `trim`),保持 `items` 原顺序;`filter(item, query)` 可替换。
- B10 不选任何项就关闭(`Escape`、点外部、`Tab`):框里文字恢复为当前选中项标签(多选恢复为空),查询清空。
- B11 单选时把框内文字删光,选择一并清除(`onValueChange("")`)。
- B12 `Escape`:开着时只关闭;关着时清掉选择和文字(确实清掉了东西时阻止事件继续冒泡,避免同时关掉外层对话框)。
- B13 过滤的那一帧,高亮、选中背景、合并块全部直接到位,不滑行(否则每敲一键整个列表都在抹动);选值引起的变化照常动画。

### 多选与 chip

- B14 在**没有过滤**的列表里选:切换勾选,弹层保持打开。**过滤状态下**选:切换后关闭弹层并清空查询。
- B15 chip:底 `hover`,左内边距 8、右 2,内距 2,`caption` 字号,标签单行省略,最大宽不超过字段;chip 间距 4,可换行;圆角 pill 全圆、rounded 6、sharp 1。有 chip 且没有前置图标时整行向左收 4,让首个 chip 到三边距离相等。输入框宽度按已输入字符数 + 1,最小 24,与 chip 同行放得下就同行,放不下才换行;占位文字只在没有 chip 时显示。
- B16 chip 进出走 `fast`,离场的 chip 立刻脱离排版(字段马上回流)且不可点;其余 chip 滑到新位置。字段高度随 chip 行数用 `fast` 弹簧过渡(对 M6 的例外:要和 chip 位移同步)。**输入框本身永远不做动画**:chip 滑,输入框跳,否则删掉最后一个 chip 时占位文字像从右边滑进来。首次渲染已有的 chip 不播进场。
- B17 空输入框按 `Backspace` 删最后一个 chip。
- B18 光标在开头时 `←` 焦点进最后一个 chip;chip 间 `←`/`→` 移动,末尾 chip 再 `→` 回输入框;`Backspace`/`Delete` 删掉当前 chip,焦点给同位置的下一个,没有则前一个,再没有则输入框;`Enter`/`Space`/字符键回输入框;`↓`/`↑` 回输入框并打开。RTL 下左右对调。
- B19 chip 的 ✕ 删除后焦点回输入框;热区向外扩 2,达到 chip 全高且不碰到邻居。
- B20 `hideSelected`(仅多选):已选项从列表移除,只能从 chip 取消。
- B21 多选里 `items` 暂时没有的已选值保持选中并保持原位,新选的排在后面。
- B22 多选清除按钮删掉全部 chip 和查询。

### 新建

- B23 给了 `onCreate`,且 `trim` 后的查询与任何标签都不完全相同(不区分大小写)时,列表末尾加一行,加号图标,文字默认 `Create “查询”`(`createLabel` 可改)。放最后:有真匹配时 `Enter` 选真匹配,没有匹配时 `Enter` 新建。它的内部值不会与使用者的值冲突。
- B24 选它:调 `onCreate(查询)`,返回了项就选中它(单选填入标签,多选追加 chip),弹层关闭、查询清空。没返回:单选保持原值。

### 空状态

- B25 无匹配:弹层保持最后一次有结果时的高度,`ComboboxEmpty` 在其中垂直居中(`body` `muted-foreground`,内边距 24 上下、12 左右);列表收掉内边距。空状态是常驻的 `aria-live="polite"` 区域,内容只在空时渲染。
- B26 `hideSelected` 把列表清空且没输入时,显示 `allSelected` 内容而不是"没找到"。

## 键盘

| 按键 | 关闭时 | 打开时 |
|---|---|---|
| `↓` / `↑` | 打开并高亮首 / 末行 | 移动,经过输入框循环 |
| `Enter` | 交给表单 | 选中高亮行;无高亮则无事 |
| `Escape` | 清除选择与文字 | 关闭并恢复 |
| `Home` `End` | 移动光标 | 移动光标 |
| `Tab` | 焦点前进 | 关闭并恢复,焦点前进(清除按钮是一站,下箭头不是) |
| `Backspace`(空框、多选) | 删末个 chip | 同左 |

IME 组合期间(含 `keyCode` 229)的按键全部留给输入法。

## ARIA

输入框 `role="combobox"`、`aria-expanded`、打开时 `aria-controls`、`aria-autocomplete="list"`、`aria-activedescendant`、`aria-invalid`。列表 `role="listbox"`(多选加 `aria-multiselectable`),行 `role="option"` + `aria-selected`(已选为 true)。清除按钮 `aria-label="Clear"`,下箭头 `aria-label="Open"`,chip 以标签命名,✕ 为 `Remove <标签>`。`name`/`required` 走隐藏表单控件。

## 边界

- 触屏:轻点字段打开,轻点行选中;输入框字号 16。
- RTL:整体镜像,chip 方向键对调。
- 减少动态效果:chip 只淡入淡出,字段高度与换位直接到位。
- 快速输入:高亮永远指向当前存在的行;越界的高亮视为无。
- 选项很多(示例 25 项时区):弹层内滚动加渐隐。

## 验证

测试待建;名称前缀 `combobox/`。

| 细节 | 验证 |
|---|---|
| 字段尺寸与各态 | 人工 + `field-states-snapshot` |
| B1 B2 打开与首行高亮 | `open-routes-highlight` |
| B3 穿过输入框循环 | `loop-through-field` |
| B4 B5 滚入、指针与键盘归属 | `keyboard-highlight-scrolls`、`seam-keeps-pointer-fill` |
| B6 B7 焦点不离开、遮挡层挖空 | `input-keeps-focus` |
| B8 B9 打开列全部、过滤 | `open-with-selection-lists-all`、`default-filter` |
| B10 B11 B12 恢复、删空、Escape | `revert-on-close`、`empty-input-clears`、`escape-two-stage` |
| B13 过滤当帧到位 | `filter-snaps-overlays` |
| B14 多选开合 | `multiple-pick-filtered-vs-unfiltered` |
| B15 B16 chip 布局与动画 | `chips-wrap-height`、`chip-exit-reflows`、人工 |
| B17 B18 B19 chip 键盘 | `chips-keyboard` |
| B20 B21 B22 | `hide-selected`、`unknown-values-kept`、`clear-all` |
| B23 B24 新建 | `create-row` |
| B25 B26 空状态 | `empty-keeps-height`、`all-selected` |
| RTL、减少动态效果、ARIA | `rtl-mirror`、`reduced-motion`、`aria-snapshot` |
