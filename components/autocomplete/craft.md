# Autocomplete

参照:[`combobox`](../combobox/craft.md)(弹层部分即 [`dropdown`](../dropdown/craft.md));不同之处:值就是输入的文字,建议只负责填进去;方向键按下前不高亮任何行;有行内补全、匹配加粗、加载与条数上限;字段没有下箭头。

## 组成

`Autocomplete`(根)、`AutocompleteInput`、`AutocompleteContent`、`AutocompleteList`、`AutocompleteItem`、`AutocompleteEmpty`、`AutocompleteStatus`、`AutocompleteMatch`。

## 字段

| 项 | 默认 | 紧凑 |
|---|---|---|
| 高 | 36 | 28 |
| 左右内边距 | 12 | 10 |
| 间距 | 8 | 4 |
| 输入文字 | `body`,行高 24,触屏 16px | 行高 20,触屏 16px |
| 前置图标 / 转圈 | 16 | 14 |
| ↓ 提示槽 / 图标 | 16 / 13 | 14 / 12 |
| 清除按钮 | 24×24 | 20×20 |

- 发丝边框字段,画法同 `Input`:1px `border`,背景透明,悬停 `hover`;聚焦时边框 `foreground` 40%、去掉悬停底。错误:边框 `destructive` 50%,聚焦时仍换成中性的 `foreground` 40%(方便安静地改)。禁用 50%。过渡 80ms(背景、边框)。圆角 `radius-control`。
- 从左到右:前置图标、输入区(占满)、↓ 提示、尾部转圈(无前置图标时)、清除按钮。
- 清除按钮样式与热区同 `combobox`;框空时不可见但占位;按下不抢焦点,点击清空并聚焦输入框。

弹层同 `combobox`(锚点为整个字段,最大高 300);另有 `avoidCollisions`(默认开,关掉后固定在 `side`)。行尺寸同 `combobox`,没有勾槽,换成行尾固定的按键槽(16,紧凑 14)。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 行悬停 / 键盘高亮 | `Highlight` | `fast`;过滤重排当帧到位 | 直接到位 |
| 字段悬停、聚焦、图标 | 无(颜色过渡 80ms) | `fast` | 保留 |
| 按压 | 无(清除按钮只换 `active` 底) | 无 | 无 |
| 选中 | 无(没有选中态) | 无 | 无 |
| 打开与关闭 | `Presence` | `fast` | 只保留 opacity |
| 行尾 ↵、↓ 提示显隐 | 无(透明度过渡 80ms) | `fast` | 保留 |
| 图标与转圈切换 | `Swap`(同一格叠放交叉淡化),转圈延迟 150ms | `fast` | 保留淡化,转圈不旋转 |
| 行内补全出现与消失 | 无,随文字当帧更新 | 无 | 无 |
| 布局变化、拖动 | 无 | 无 | 无 |
| 加载 | 见 A11–A14 | 见上 | 见上 |

## 细节

### 值与打开

- A1 值 = 框里的文字。`onValueChange` 每次输入和采纳建议时触发。关闭弹层不改、不还原文字。
- A2 打开途径:打字、点字段(框里已有文字也能直接看到匹配)、`↓`/`↑`。仅仅聚焦不打开。
- A3 没有任何行高亮,直到按方向键。`↓` 到首行,`↑` 到末行;越过两端回到输入框(清掉高亮),再按从另一端进。
- A4 `Enter`:无高亮时保留所输文字、关闭弹层、表单照常提交;有高亮时用该行标签填入框、关闭、不提交。
- A5 点行:填入标签、关闭、焦点回输入框、光标移到末尾。
- A6 `Escape`:开着时关闭;关着时清空文字。`Tab` 见 A9。

### 过滤与排序

- A7 默认:标签不区分大小写包含查询;**以查询开头的排最前**(组内保持原顺序),这样首行总是行内补全正在补的那一项。`filter={null}` 原样显示 `items`(异步搜索自己过滤)。空查询列全部。`limit` 在排序后截断。

### 行内补全

- A8 首行(键盘高亮时为高亮行)的标签以所输文字开头且更长时,把剩余部分用 `muted-foreground` 画在光标后,后接一个 `Tab` 键帽(左距 6,上移 1)。它是覆盖层而不是框内文本,采纳前值不变:覆盖层里先放一份不可见的已输文字把剩余部分顶到光标处,字体、字重(400)、字号与输入框一致。文字超出框宽(输入框已横向滚动)时整个隐藏。只在弹层打开且 `inlineComplete`(默认 true)时显示。指针停在某行上不改变补全。对读屏隐藏。
- A9 `Tab`,或光标在文字末尾时的 `→`,采纳补全(等同点该行)。带任何修饰键(含 `Shift+Tab`)、没有可补全项、IME 组合中时按键保持原意。RTL 下用 `←`。

### 行与提示

- A10 行标签里命中查询的第一段用 `fw-semibold`(opsz 18)+ `foreground` 画出,靠 opsz 保持宽度;行本身高亮时整行 `foreground`。行尾固定槽只在高亮行显示回车 `↵` 图标(13,紧凑 12),不改变行宽。字段末尾的 `↓`(`muted-foreground`)在弹层显示且没有高亮时出现,隐藏时仍占位,字段宽度不变。

### 加载

- A11 `loading` 时反馈在字段上:有前置图标则图标淡出、同位置转圈淡入;都延迟 150ms,快的响应不闪。没有前置图标时转圈出现在字段末尾,150ms 后才占位。输入框 `aria-busy`。减少动态效果时转圈不旋转。
- A12 旧结果一直显示到新结果到达。
- A13 还没有任何行且在加载中:弹层先不出现(不打开一个只写着 "Searching…" 的空框);已经显示出来的弹层(上一次的结果或"无结果")保持不动。
- A14 `AutocompleteEmpty` 只在查询非空、无匹配且不在加载时显示;上一次就是空结果时,下一次加载中继续显示它。弹层保持最后一次有结果时的高度。

### 条数

- A15 `AutocompleteStatus`:`limit` 截掉了行时显示 `N more`;给了 `loadingLabel` 且加载中时改显示它(前面 12px 转圈);`children` 整体替换。没有内容时不占位。`caption` `muted-foreground`,内边距 上 4、下 10、左右 14(紧凑:下 8、左右 12),`aria-live="polite"`。

### 其他

- A16 遮挡层只在字段持有焦点且弹层有内容时铺设;受控地常开但没聚焦的弹层(静态示例)不影响页面悬停。
- A17 字段是锚点和遮挡层的挖空区;行 `pointerdown` 不抢焦点。
- A18 高亮归属与过滤当帧到位同 `combobox` B4、B5、B13。

## 键盘

| 按键 | 结果 |
|---|---|
| `↓` `↑` | 打开 / 在行间移动,两端经过输入框 |
| `Enter` | 有高亮则填入;否则提交原文 |
| `Tab` `→` | 采纳行内补全(见 A9),否则原意 |
| `Escape` | 关闭;再按清空 |
| `Home` `End` | 移动光标 |

## ARIA

输入框 `role="combobox"`、`aria-expanded`、`aria-controls`、`aria-autocomplete="list"`、`aria-activedescendant`、`aria-busy`、`aria-invalid`;列表 `role="listbox"`,行 `role="option"`,禁用 `aria-disabled`;空与状态行 `role="status"`;清除按钮 `aria-label="Clear"`;补全覆盖层、↓ 与 ↵ 图标对读屏隐藏。使用者需给 `aria-label`。

## 边界

- 触屏:轻点打开、轻点填入;补全仍显示,没有 `Tab` 键时只能点行。
- RTL:整体镜像。
- 长文字:补全隐藏,标签省略号。
- 禁用:字段变淡且不接收指针,不打开。
- 减少动态效果:弹层只淡入淡出,转圈静止。

## 验证

测试待建;名称前缀 `autocomplete/`。

| 细节 | 验证 |
|---|---|
| 字段尺寸与各态 | 人工 + `field-states-snapshot` |
| A1 A2 值与打开 | `value-is-text`、`open-routes` |
| A3 A4 A5 A6 | `no-highlight-until-arrow`、`enter-submits-plain`、`pick-fills`、`escape-two-stage` |
| A7 排序与 limit | `starts-with-first`、`filter-null` |
| A8 A9 行内补全 | `ghost-position-and-overflow`、`accept-keys` |
| A10 匹配加粗与按键槽 | `match-weight-no-width-change` |
| A11–A14 加载与空 | `spinner-after-150ms`、`stale-results-kept`、`waits-closed`、`empty-while-loading` |
| A15 状态行 | `status-more` |
| A16 A17 A18 | `shield-only-when-focused`、`input-keeps-focus`、`filter-snaps-overlays` |
| RTL、减少动态效果、ARIA | `rtl-mirror`、`reduced-motion`、`aria-snapshot` |
