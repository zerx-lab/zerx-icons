# Command menu

参照:[`dropdown`](../dropdown/craft.md)(行与高亮)、[`combobox`](../combobox/craft.md)(焦点留在输入框);不同之处:面板常在(内嵌或放进对话框),没有弹层定位;方向键不经过输入框、首尾直接相接;面板高度随行数变化;有页签、筛选条、页脚和全局快捷键。

## 组成

`CommandMenu`(根)、`CommandMenuDialog`、`CommandMenuInput`、`CommandMenuTabs`、`CommandMenuFilters`、`CommandMenuList`、`CommandMenuItem`、`CommandMenuEmpty`、`CommandMenuFooter`、`CommandMenuShortcut`、`CommandMenuPlatform`(仅 Web 服务端渲染用)。自上而下:输入行、页签行或筛选条、列表、页脚。

行数据在根的 `items`:`value`(唯一)、`label`、`action`、`description`、`icon`、`shortcut`、`keywords`、`group`、`disabled`、`destructive`、`onSelect`。

## 尺寸

| 部件 | 默认 | 紧凑 |
|---|---|---|
| 输入行 | 高 48,左右 16,间距 10,图标 16 | 高 40,左右 12,间距 8,图标 14 |
| 输入文字 | `subtitle` 14,行高 24 | `subtitle` 13,行高 20 |
| 页签行 | 左右 10,下 8,间距 8;页签用紧凑档 `Tabs` | 左右 8,下 6,间距 4 |
| 独立筛选条 | 左右 10,下 8,间距 4,可换行 | 左右 8,下 6 |
| 列表 | 内边距 4;分组之间 4;组内行距 2 | 同左 |
| 分组标题 | 高 28,左右 8,`caption`,`muted-foreground` | 高 24,左右 6 |
| 行 | 高 36,左右 8,间距 8,`body` | 高 28,左右 6,间距 4 |
| 无结果 | 上下 24,左右 12,居中,`body`,`muted-foreground` | 同左 |
| 页脚 | 高 40,左右 16,项间 16,项内 6,`caption` | 高 32,左右 12,项间 12 |

- 输入框没有边框和底色,整行就是面板的标题行;触屏字号 16。图标 `muted-foreground` 线宽 1.5,聚焦时 `foreground` 线宽 2。占位默认 `Type a command or search…`;`icon={null}` 不画图标。
- 页签行和筛选条里的控件一律紧凑档;筛选条里的 `Select` 用 `borderless`,宽度随内容。筛选条放在页签行末尾时只占自身宽度。
- 行:图标 + 标签 + 同字号的 `description`(`muted-foreground`,与标签按基线对齐、间距 8,两者都可省略)+ 行尾键帽。字重不变;颜色未高亮 `muted-foreground`、高亮 `foreground`;`destructive` 行 `destructive` 80% → 100%;禁用 50%。
- 面板本身由外层提供:内嵌示例为 `surface-{所在 + 2}`、`shadow-3`、`radius-container`,最大高 360、宽不超过 520(playground 560),内容超过时只有列表滚动。

## 对话框

- 外壳是 `Dialog`(层级、遮罩、进退场以 `dialog` 的手感记录为准:`slow`,缩放 0.97→1 + 淡入,遮罩淡入),不画关闭按钮,内边距 0。
- 宽同 `Dialog` 的大号(540,紧凑 480);最大高 `min(440, 76% 视口高)`;顶边固定在 `max(12% 视口高, 50% 视口高 - 220)`,所以过滤时输入框纹丝不动,只有下沿收缩。
- 标题 `Command menu`、说明 `Search for a command to run.` 只给读屏。
- `modal` 默认开:焦点困在里面、页面不滚。打开时焦点进输入框,关闭后回到打开前的元素。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 行悬停 / 键盘高亮 | `Highlight` | `fast` | 直接到位 |
| 键盘移动时列表滚动 | 滚动位置动画,与高亮同一弹簧 | `fast` | 直接跳 |
| 按压 | 无 | 无 | 无 |
| 焦点 | 无(焦点始终在输入框,列表里没有焦点环) | 无 | 无 |
| 选中 | 无 | 无 | 无 |
| 对话框打开与关闭 | `Presence`(由 `Dialog`) | `slow`,退场 160ms | 只淡入淡出 |
| 面板高度随行数变化 | 高度动画到量出的高度 | `moderate` | 直接到位 |
| 页签切换 | `Indicator`(由 `Tabs`) | `moderate` | 直接到位 |
| 过滤、页脚文字变化 | 无,直接替换 | 无 | 无 |
| 列表上下边线 | 无(透明度跟随滚动位置) | 无 | 同左 |
| 拖动、加载 | 无 | 无 | 无 |

## 细节

### 过滤与分组

- M1 默认过滤:查询按空白切词,每个词都要出现在 `label + description + keywords`(不区分大小写)里;不重新排序,行不会在打字时互换位置。空查询列全部。`filter` 可替换。
- M2 分组按 `group` 首次出现的顺序排;没有 `group` 的行合成一个无标题段。
- M3 `suggestions`:只在查询为空时,按给定顺序把这些行提到最前,标题 `suggestionsLabel`(默认 `Suggestions`),并从原组移除,不重复列出;打一个字后回到原组。

### 高亮与键盘

- M4 焦点一直在输入框;行由 `aria-activedescendant` 指向。高亮只有悬停底色,指针和键盘共用,`Enter` 执行它指着的行。
- M5 行集合变化(过滤、换页签)时高亮回到第一个可用行并滚回顶部(含分组标题)。行的 `value` 序列没变就不重置,即使 `items` 是新数组。
- M6 指针离开列表,高亮留在原处,`Enter` 仍有目标。
- M7 `↓`/`↑` 跳过禁用行,首尾直接相接,不停在输入框。`Home`/`End` 仅在查询为空时跳首末行,否则移动光标。
- M8 键盘移动后把目标行滚到可视区**中央**(受两端限制),滚动与高亮用同一个 `fast` 弹簧,看起来一起走;移到第一行时直接回顶。只滚列表自身,不带动页面。指针移动不触发滚动。
- M9 行 `pointerdown`/`mousedown` 阻止默认,点击不让输入框失焦;页签按钮同样(键盘仍可 `Tab` 过去)。

### 页签

- M10 有 `CommandMenuTabs` 时,输入框里 `←`/`→` 切页签(首尾相接),不移动光标;带 `Shift`/`Alt`/`Ctrl`/`Meta` 时保持编辑原意(`Shift+←` 仍能选文字)。RTL 下方向随页签的视觉顺序。页签只改 `value`,行由使用者据此派生。

### 执行与关闭

- M11 点击或 `Enter`:先调行的 `onSelect`,再调根的 `onSelect`;在对话框里且 `closeOnSelect`(默认 true)则关闭。禁用行什么也不发生。
- M12 `Escape`:对话框里直接关闭;内嵌时清空查询,查询本来就空则不拦截。
- M13 IME 组合期间(含 Safari 提交时的 `keyCode` 229)所有按键留给输入法。

### 高度、边线与滚动

- M14 面板高度弹到内容的实测高度(量布局高度,不受祖先缩放影响;永远不用 `auto` 做动画目标)。首次显示直接到位。外层给了最大高就停在那里,列表滚动。这是对禁止项 M6 的例外:面板只有下沿在动。
- M15 列表上方固定一条 `border` 60% 分隔线;内容滚到它下面时线在前 48px 滚动距离内加深到 `border`;下沿线在还有内容时显示,最后 48px 内淡出。没有页脚时不画下沿线(否则和面板边重叠)。
- M16 列表上下 32px 滚动渐隐、覆盖式滚动条,同 `dropdown` D38、D39。

### 无结果与页脚

- M17 无匹配时列表保持最后一次有结果的可见高度,提示在中间(`role="status"`),面板不跳。
- M18 默认页脚提示,从左到右:`Select ↑ ↓`;有页签时 `Tabs ← →`;在对话框里 `Close Esc`;靠尾端是当前高亮行的动作名(`action`,缺省用 `label`)加 `↵`,颜色 `foreground`,过长省略。它在最右,宽度变化不推动其他提示。没有高亮行时不显示。给了 `hints` 或 `children` 则整体替换。

### 快捷键

- M19 写法:`+` 连接,修饰键在前;`mod` 在 Mac 上显示 ⌘、别处 Ctrl,监听时两者都认。预排版写法(`⌘⇧P`)按字符拆成键帽。Mac 画符号(⌘ ⌥ ⇧ ⌃ ↵),别处画单词(Ctrl、Alt、Shift、Enter);字母大写;`esc` 画 `Esc`;方向键画箭头。行上的键帽只显示不绑定。
- M20 `CommandMenuDialog` 的 `shortcut`(默认 `mod+k`,`null` 不绑)全页切换开合。忽略长按重复;带修饰键的组合在输入框里也生效,裸键不打断打字;当 `key` 不是拉丁字母数字或按着 `Alt` 时按物理键位匹配,Dvorak 上不带修饰的 "t" 不会被当成物理 K。
- M21 多个对话框绑了同一组合时只有一个响应:已打开的优先(这次按键关闭它);否则取最后挂载、且焦点在其 `shortcutScope` 内的;没有 scope 的处处有效,但焦点在标了 `data-keyboard-scope` 的区域(内嵌预览)而自己在区域外时让开。

## 键盘

| 按键 | 结果 |
|---|---|
| `↓` `↑` | 移动高亮,首尾相接 |
| `Home` `End` | 查询为空时首末行,否则光标 |
| `←` `→` | 有页签时切页签,否则光标 |
| `Enter` | 执行高亮行 |
| `Escape` | 关对话框 / 清查询 |
| `Tab` | 到页签、筛选控件,再往后 |
| `mod+k` 等 | 开合对话框 |

## ARIA

输入框 `role="combobox"`、`aria-expanded="true"`、`aria-controls`、`aria-autocomplete="list"`、`aria-activedescendant`。列表 `role="listbox"`、`tabindex="-1"`;每段 `role="group"`,`aria-labelledby` 指向标题(id 按段序号生成,不用标题文字);行 `role="option"`、`aria-selected`(高亮行)、`aria-disabled`。无结果 `role="status"`。对话框 `role="dialog"` 带标题与说明。

## 边界

- 触屏:轻点执行;没有悬停高亮,首个可用行仍高亮。页脚键位提示照常显示。
- RTL:整体镜像,页签方向随视觉。
- 减少动态效果:高度、滚动、高亮直接到位;对话框只淡入淡出。
- 长标签与说明:各自省略号,键帽不缩。
- 全部行被禁用:没有高亮,`Enter` 无事。

## 验证

测试待建;名称前缀 `command-menu/`。

| 细节 | 验证 |
|---|---|
| 各部件尺寸与颜色 | 人工 + `layout-snapshot` |
| 对话框位置 | `dialog-top-fixed` |
| M1 M2 M3 | `filter-all-words-no-resort`、`grouping`、`suggestions` |
| M4 M5 M6 | `focus-stays`、`reset-on-row-set-change`、`pointer-leave-keeps-highlight` |
| M7 M8 | `wrap-skips-disabled`、`scroll-centers-row` |
| M9 | `click-keeps-focus` |
| M10 | `arrows-switch-tabs` |
| M11 M12 M13 | `select-order-and-close`、`escape`、`ime-composition` |
| M14 M15 M16 | `panel-height-follows`、`divider-opacity`、人工 |
| M17 M18 | `empty-keeps-height`、`footer-hints` |
| M19 M20 M21 | `format-shortcut`、`match-shortcut`、`dialog-arbitration` |
| RTL、减少动态效果、ARIA | `rtl-mirror`、`reduced-motion`、`aria-snapshot` |
