# Select

参照:[`dropdown`](../dropdown/craft.md);不同之处:值是表单值;trigger 是自带的字段外观;打开时焦点落在已选行;有焦点环;选中后停 300ms 再关;关闭态可直接打字换值。弹层外观、高亮、选中背景、滚动、遮挡层、动效照 `dropdown`,本文只写差异。

## 组成

`Select`(根)、`SelectTrigger`、`SelectContent`、`SelectItem`、`SelectGroup`、`SelectLabel`、`SelectSeparator`。

## 尺寸与外观

| trigger | 默认 | 紧凑 |
|---|---|---|
| 高 | 36 | 28 |
| 左右内边距 `pad-control` | 12 | 10 |
| 间距 `gap` | 8 | 4 |
| 最小宽 | 160 | 128 |
| 文字 | `body` 13/20 | 12/18 |
| 图标与箭头 | 16 | 14 |

- 圆角 `radius-control`,跟随全局形状(pill 时 20;弹层仍最多 rounded)。
- 边框 1px:`bordered` 为 `border`,`borderless` 透明。两者背景透明,悬停 `hover`,打开时 `active`(同 `dropdown` 的按下外观)。
- 键盘聚焦:1px `focus-ring` 环。禁用:50% 不透明度,不接收指针。
- 内容:可选前置图标(`muted-foreground`、线宽 1.5,悬停 trigger 时 `foreground`、线宽 2)+ 当前项标签(占满、单行省略;未选时占位文字 `Select…`,`muted-foreground`)+ 下箭头(路径 `M6 9 l6 6 6-6`,线宽 2,`muted-foreground` → 悬停 `foreground`)。
- 错误:边框 `destructive` 50%(悬停不变);trigger 下方 4px 处一行 `caption` `destructive` 文字,左内边距 12。
- 颜色、背景、圆角、阴影、透明度过渡 80ms;高度和内边距改变时直接跳。

行:尺寸同 `dropdown` 的行,差异:

- 字重不随选中变化,始终 `fw-normal`;颜色在高亮或选中时 `foreground`。
- 行尾固定留一个 `icon` 见方的勾槽,选没选中都占位,所以选中不改变弹层宽度。勾的画法同 `dropdown` D19。

弹层:`side` `bottom`、`align` `start`、`sideOffset` 6(固定);最小宽 = trigger 宽(内容更长则随内容);最大高 `min(300, 可用高度)`;内边距 4,行距 2。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 行悬停 | `Highlight` | `fast` | 直接到位 |
| trigger 悬停与打开态 | 无(颜色过渡 80ms) | `fast` | 保留 |
| 按压 | 无(trigger 是字段,不缩) | 无 | 无 |
| 行焦点(键盘) | 焦点环,出现淡入 80ms,行间移动 | `fast` | 直接到位 |
| 选中 | `Indicator`(背景滑到新行)+ 勾描画 80ms、擦除 40ms | `moderate` / 勾 `fast` | 背景直接到位,勾保留 |
| 打开与关闭 | `Presence`,同 `dropdown`;选中触发的关闭延后 300ms | `fast` | 只保留 opacity |
| 内容切换(trigger 文字与图标) | 无,直接换 | 无 | 无 |
| 布局变化 | 直接到位 | 无 | 无 |
| 拖动、加载 | 无 | 无 | 无 |

## 细节

- S1 按下即开(同 `dropdown` D1);`Enter`、`Space`、`↓`、`↑` 打开。
- S2 打开时焦点与高亮在已选行,列表滚到让它可见;没有值时在第一个可用行。指针进入列表时高亮在指针下的行原地淡入,不从已选行滑过来。
- S3 选中确认:点选或 `Enter` 选中后值立即改变(`onValueChange` 当帧触发),弹层再停 300ms,让勾画完、背景滑到新行,然后走正常退场。`Escape`、点外部、点 trigger 立即关闭并取消这个等待;等待期间改选别的行则重新计时。等待不屏蔽输入(M8 例外:这里的定时器是为了让结果可见,不是等动画结束)。
- S4 选同一个值也关闭(同样停 300ms),不触发 `onValueChange`。
- S5 打开中值从外部改变:背景直接滑到新行,不重新测量、不闪。
- S6 焦点环只给键盘:打开瞬间看 trigger 是否 `:focus-visible`;之后在弹层里按过方向键、`Home`、`End`、`PageUp`、`PageDown`、`Tab` 也算。指针移进弹层撤掉环。
- S7 拖选:在 trigger 上按下拖到行上松开即选中。防误选:未选行要么指针在按住状态下纵向累计移动 ≥ 8px,要么打开已超过 400ms;已选行必须超过 400ms。拖到 trigger 与弹层外松开则关闭。触屏不适用。
- S8 关闭态打字:焦点在 trigger 上直接输入字符,按标签前缀匹配并**直接改值**,规则同 `dropdown` D40(500ms、同字母轮换、跳过禁用)。打开态打字只移动高亮。
- S9 关闭开始时高亮、焦点环、选中背景立即撤掉,由面板淡出盖住;下次打开不会从上次的行飞过来。
- S10 关闭后焦点回到 trigger;因点外部关闭时不抢。
- S11 列表非循环:首行再 `↑`、末行再 `↓` 停住。
- S12 `name` 渲染隐藏的表单控件,`required` 参与原生校验(Web)。
- S13 初始值在弹层从未打开时也能显示对应标签和图标不缺字:标签取自 `SelectItem` 的 `label`。

## 键盘

| 位置 | 按键 | 结果 |
|---|---|---|
| trigger | `Enter` `Space` `↓` `↑` | 打开 |
| trigger | 字符 | 直接换值 |
| 列表 | `↓` `↑` | 移动,不循环 |
| 列表 | `Home` `PageUp` / `End` `PageDown` | 首 / 末 |
| 列表 | `Enter` `Space` | 选中 |
| 列表 | `Escape` | 关闭,值不变,焦点回 trigger |
| 列表 | `Tab` | 关闭且不改值,焦点前进 |
| 列表 | 字符 | 移动高亮 |

## ARIA

trigger:`role="combobox"`、`aria-haspopup="listbox"`、`aria-expanded`、打开时 `aria-controls`、`aria-invalid`、`aria-required`。弹层 `role="listbox"`;行 `role="option"` + `aria-selected`,禁用 `aria-disabled`;分组 `role="group"`,由 `SelectLabel` 命名;分隔线 `role="separator"`。焦点是真实焦点(roving)。

## 边界

- 长列表(示例 16 项时区):弹层内滚动加渐隐。
- 长标签:trigger 与行都省略号。
- 禁用整个 `Select`:打不开、不可聚焦;禁用单项:不亮、键盘与打字跳过。
- 触屏:轻点开、轻点选,仍停 300ms。
- RTL:整体镜像。减少动态效果:只淡入淡出,300ms 停留保留。

## 验证

测试待建;名称前缀 `select/`。

| 细节 | 验证 |
|---|---|
| 尺寸与各态颜色、错误 | 人工 + `trigger-states-snapshot` |
| S1 打开方式 | `open-keys` |
| S2 焦点在已选行、指针原地淡入 | `open-on-selected` |
| S3 S4 300ms 确认与取消 | `selection-ack-300ms`、`escape-cancels-ack` |
| S5 外部改值 | `value-change-while-open` |
| S6 焦点环门控 | `focus-ring-keyboard-only` |
| S7 拖选阈值 | `drag-release-guards` |
| S8 关闭态打字 | `closed-typeahead` |
| S9 关闭后重开不飞行 | `reopen-no-stale-overlay` |
| S10 S11 焦点归还、不循环 | `focus-return`、`no-loop` |
| S12 表单 | `form-submit` |
| S13 初始标签 | `initial-label-before-open` |
| RTL、减少动态效果、ARIA | `rtl-mirror`、`reduced-motion`、`aria-snapshot` |
