# Dropdown

参照:本组件就是标杆 `Menu`;不同之处:无。`context-menu`、`select`、`combobox`、`autocomplete`、`command-menu` 的手感记录以本文为底,只写差异。

数字的单位是 px。「默认 / 紧凑」指 `size` 为 `default` / `compact`。颜色、阴影、圆角一律写 token 名(CSS 变量加 `--zx-` 前缀)。

## 组成

| 部件 | 作用 |
|---|---|
| `Dropdown` | 常驻在页面里的面板,没有 trigger、定位和关闭逻辑 |
| `DropdownMenu` | 弹出菜单的根,持有开合状态 |
| `DropdownTrigger` | 包住任意可按元素(通常是 `Button`) |
| `DropdownContent` | 弹层面板 |
| `MenuItem` | 一行:`leading` 插槽、图标、文字、勾选标记或快捷键键帽 |
| `DropdownLabel` / `DropdownSeparator` | 分组标题、分隔线 |
| `DropdownSub` / `DropdownSubTrigger` / `DropdownSubContent` | 子菜单 |
| `DropdownSearch` / `DropdownEmpty` | 弹层顶部的搜索框、无结果提示 |

面板内从下到上的绘制顺序:表面底色 → 选中背景 → 悬停高亮 → 行内容 → 焦点环(仅常驻面板)。高亮和背景是整个列表共用的绝对定位层,行本身不画背景。行与背景层在同一个滚动内容里,一起滚动。

## 尺寸与排版

| 部件 | 默认 | 紧凑 |
|---|---|---|
| 面板内边距 | 4 | 4 |
| 行间距 | 2 | 2 |
| 行高(固定,不随内容变) | `control` = 36 | 28 |
| 行左右内边距 `pad-row` | 8 | 6 |
| 行内间距 `gap` | 8 | 4 |
| 图标与勾 `icon` | 16 | 14 |
| 行文字 | `body` 13/20 | `body` 12/18 |
| 分组标题 | `caption` 12/16,内边距 6 上下、8 左右 | `caption` 11/14,内边距相同 |
| 分隔线 | 高 1,上下外边距 4,左右外扩 4(顶到面板边) | 同左 |
| 无结果提示 | `body`,内边距 24 上下、8 左右,居中 | `body` 12/18 |
| 键帽 | `Kbd` 组件,组内间距 2,靠行尾(`margin-inline-start: auto`) | 同左 |

面板宽度:

- 常驻面板:288,父容器更窄时取父容器宽度。
- 弹层:`max(288, trigger 宽度)`。
- 子菜单:固定 224,不跟随锚点行的宽度。
- 弹层最大高度:`min(480, 可用高度)`,超出部分在面板内滚动。行 `flex-shrink: 0`,长列表滚动而不是把行压扁。

文字:

- 未高亮且未选中:`muted-foreground`,字重 `fw-normal`(400,opsz 14)。
- 高亮或选中:`foreground`。
- 选中:字重 `fw-semibold`(550,opsz 18)。高亮不改字重。
- 每个标签叠放一份不可见的 semibold 副本占宽,改字重时行宽和勾的位置都不动。
- 过长时单行省略号;裁剪框要比按大写字高裁过的文字盒上下各多 0.25em,否则 `g`、`Å` 被切。文字按大写字高与基线垂直居中。
- 图标:未高亮且未选中 `muted-foreground`、线宽 1.5;高亮或选中 `foreground`、线宽 2。没有图标的行不预留图标列。
- `destructive` 行:文字与图标 `destructive` 80% 不透明度,高亮时 100%。
- 禁用行:整行 50% 不透明度,不接收指针。

## 颜色、层级与圆角

| 部件 | token |
|---|---|
| 面板背景 | `surface-{所在表面 + 2}`,最高 8;页面上即 `surface-3`,对话框里即 `surface-7` |
| 面板阴影 | 固定 `shadow-3`,不随背景层级变 |
| 子菜单背景 | 在父菜单表面上再加 2 级,阴影仍 `shadow-3` |
| 面板层级 | `z-popover`;透明遮挡层为 `z-popover - 1` |
| 面板圆角 | `radius-container`(rounded 12,sharp 1) |
| 行、悬停高亮、选中背景、搜索框悬停底色 | `radius-item`(rounded 8,sharp 1) |
| 焦点环 | 1px 边框 `focus-ring`,圆角 `radius-focus`(rounded 10,sharp 3),比行四周各外扩 2 |
| 悬停高亮 | `hover` |
| 选中背景(单选与多选) | `active` |
| 分隔线与搜索框下边线 | `border` 60% 不透明度 |
| 打开时的 trigger | 保持按下外观 `active` |

弹层圆角最多到 rounded:全局 `data-zx-radius="pill"` 时弹层和行仍按 rounded 取值(大圆角在这个尺寸会让内边距看起来不均匀),`sharp` 时跟着变直角。

## 弹层定位

- `side` 默认 `bottom`,`align` 默认 `start`,`sideOffset` 默认 6,`alignOffset` 默认 0,`collisionPadding` 默认 0。
- 首选侧放不下且对侧空间更大时翻到对侧;沿对齐轴平移使面板留在可视范围内;两侧都放不下时缩小最大高度,靠滚动。
- 范围默认是窗口,给了 `collisionBoundary` 就限制在它的矩形内。
- 页面滚动或锚点移动时面板跟着锚点走。菜单是非模态的:页面仍可滚动。
- transform-origin 与进场位移按**翻转后实际落在的那一侧**决定:

| 实际侧 | transform-origin | 进场起点 `translateY` |
|---|---|---|
| `bottom` | 上边 | -4 |
| `top` | 下边 | +4 |
| `right` | 左边 | 0 |
| `left` | 右边 | 0 |

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停高亮在行间移动 | `Highlight` | `fast` | 位置直接跳到位 |
| 高亮首次出现 / 熄灭 | `Highlight` | 淡入 `fast` 80ms / 淡出 `fast` 退场 60ms | 保留淡入淡出 |
| 行文字与图标的颜色、线宽、字重 | 无(CSS 过渡 80ms,`fast`) | `fast` | 保留 |
| 按压行 | 无。行不缩,按下外观就是高亮 | 无 | 无 |
| 按压 trigger | `Press`(由 `Button` 提供) | `fast` | 无缩放 |
| 焦点(弹层内) | 复用 `Highlight`,不画环 | `fast` | 同悬停 |
| 焦点(常驻面板) | 焦点环,位置随行移动;出现淡入 80ms,离开淡出 60ms | `fast` | 位置直接到位 |
| 单选切换 | `Indicator`(选中背景滑到新行);透明度 80ms | `moderate`,退场 120ms | 直接到位,保留淡入淡出 |
| 多选合并与拆分 | `Indicator`(见下) | `moderate`,退场 120ms | 直接到位 |
| 勾出现 / 消失 | 勾线描画 80ms ease-out / 擦除 40ms ease-in | `fast` | 保留 |
| 打开 | `Presence`:opacity 0→1、`scaleY` 0.96→1、`translateY` ±4→0 | `fast` 80ms | 只保留 opacity |
| 关闭 | `Presence`:反向 | `fast` 退场 60ms | 只保留 opacity |
| 子菜单开合 | 同弹层 `Presence` | `fast` | 同上 |
| 搜索框悬停底色、图标 | 无(颜色过渡 80ms) | `fast` | 保留 |
| 内容切换(过滤增删行) | 无,直接替换 | 无 | 无 |
| 布局变化(重新测量、面板尺寸变化) | 高亮与背景直接到位,不播动画 | 无 | 同左 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 开合与焦点

- D1 按下即开:鼠标在 trigger 上 `pointerdown` 当帧打开,不等 `click`。打开时再按 trigger 关闭。键盘 `Enter`、`Space`、`ArrowDown` 打开并聚焦第一个可用行,`ArrowUp` 打开并聚焦最后一个可用行。
- D2 打开时焦点落在第一个可用行上(指针打开也一样),该行随之高亮,直接按 `Enter` 就能选。不落在已选中的行:高亮不能从选中行起步再滑走。有 `DropdownSearch` 时焦点进搜索框,打开过程中没有任何行亮起。
- D3 打开时出现的高亮在原地淡入,不从别处滑来。面板量好尺寸前不画高亮与选中背景。
- D4 打开期间页面上别的东西不响应悬停:面板下方铺一层透明遮挡层,按在上面等于点了外部,菜单关闭且这次按压不传给底下的元素;在遮挡层上滚轮要传给底下本来会滚的容器;遮挡层上屏蔽系统右键菜单。trigger 保持按下外观。
- D5 关闭途径:`Escape`(每次只关一层)、点外部、再按 trigger、焦点移出、选中一行(`closeOnClick`)。
- D6 关闭后焦点回到 trigger;因点外部或焦点移出而关闭时,焦点留在用户去的地方。关闭动画期间可以立即重新打开,从当前的 opacity 与缩放继续。100ms 内连续开合以最后一次输入为准。退场播完才卸载;后台标签页里动画停摆时,用「退场时长 + 100ms」的定时器兜底卸载。
- D7 `openOnHover`:鼠标在 trigger 上静止 100ms(`delay`)后打开;离开 trigger 与菜单后关闭(`closeDelay` 默认 0,靠安全区保护斜向移动)。悬停打开的菜单是预览:焦点原地不动,没有遮挡层,打开 200ms 内的松手不选任何行。点击把它固定为普通打开。触屏和键盘按普通方式打开。

### 按下、拖动、松开

- D8 在 trigger 上按下 → 不松手移到某一行 → 松开,等于点了这一行(单选、复选、动作行都算,按该行的 `closeOnClick` 决定是否关闭)。条件:按下已超过 200ms(防止手抖时一次点击就选中弹到指针下的行)。
- D9 按下后拖到 trigger 与面板之外松开,菜单关闭;松在 trigger 上,菜单保持打开。触屏不支持拖选。

### 高亮

- D10 只点亮指针所在的行。面板内边距、分组标题、最后一行之后等空白处熄灭;再进入时在目标行原地淡入。
- D11 缝隙保持:指针离当前亮行和另一行都不超过 4px、且不在任何行内时,亮行保持;此时点击落在缝隙里,触发亮着的那一行(派发一次真实的点击)。更宽的空白点了没反应。行内的点击、输入框和按钮上的点击、子菜单里的点击都不走这条路。
- D12 禁用行不亮、缝隙点击不命中它、方向键与 typeahead 跳过它。
- D13 键盘与指针共用同一个高亮;键盘移动后,因滚动导致的指针下内容变化不改高亮,直到指针真正移动。
- D14 选中行可以被悬停(在选中背景上再叠 `hover`),但高亮从不以选中行为出发点,离开时也不滑回选中行。
- D15 高亮变化只更新离开和到达的两行,不重绘整个列表。

### 单选与多选

- D16 `MenuItem` 给了 `checked`(哪怕是 `false`)就是可选项;面板 `multiple` 时为复选行,否则为单选行;不给 `checked` 是动作行。
- D17 单选:选中背景是整个面板一个,值变化时从旧行滑到新行(`moderate`,不回弹)。初次显示直接在位,不从别处飞来。
- D18 多选:复选行点选后菜单不关。连续选中的行(按可见顺序相邻)共用一块背景,圆角只在整块的四角。
  - 合并(选中夹在两段之间的那一行):上下两块的相邻边同时移向这一行的垂直中点,相邻的圆角延后 70–100ms 再变直角,相遇后无位移地换成一整块。
  - 拆分(取消中间一行):先就地切成上下两块(接缝在该行中点,零位移),下一帧两块分开滑向各自的目标,接缝处圆角逐渐长出。
  - 快速反复点:从当前几何继续,不跳回起点;定时收尾(合并 310ms、拆分 240ms)不依赖动画完成回调。
  - 新出现的块透明度 80ms 淡入。
- D19 勾:固定画在行尾,路径 `M4 12 L9 17 L20 6`(24 视口),线宽 2,圆头圆角,颜色 `foreground`。首次渲染已选中的行直接显示完成的勾,不描画。弹层宽度固定,勾的出现不改变面板宽度。

### 子菜单

- D20 触发行就是一个 `MenuItem` 加行尾右箭头(尺寸 `icon`,随行高亮变 `foreground`、线宽 2)。箭头在 RTL 下水平镜像。
- D21 指针在触发行上静止 100ms 后打开;点击立即打开;`closeDelay` 0。指针离开触发行与子菜单即关闭,除非落在安全区内。
- D22 定位:`side` = 阅读方向末端(LTR 右、RTL 左),`align` `start`,`sideOffset` 6(从触发行量,扣掉父面板 4 的内边距后两个面板相隔 2),`alignOffset` -4(子菜单第一行与触发行齐平)。放不下时翻到另一侧,进场 origin 跟着翻。
- D23 安全区算法。记 `A` = 指针离开触发行瞬间的坐标,`T` = 触发行矩形,`S` = 子菜单矩形,以子菜单在右侧为例(左侧镜像)。之后每个 `pointermove` 按顺序判断:
  1. 指针在 `S` 内:记 `landed`,保持打开。在 `T` 内:清掉 `landed`,保持打开。
  2. 子菜单自己还开着下一级:保持打开。
  3. `A.x <= T.left + 1`(从触发行背向子菜单的一侧离开):关闭。
  4. 指针在两面板之间的窄带内(x 从 `T.right - 1` 到 `S.left + 1`,y 取两者中较矮那个的上下边):保持打开。
  5. 已 `landed` 过且现在不在 `T` 内:关闭。
  6. 指针移动速度低于 0.1 px/ms:关闭(用户停下来了,不是在赶路)。
  7. 判断指针是否在四边形内,四个顶点是:`(A.x - 0.5, A.y + d)`、`(A.x - 0.5, A.y - d)`、`S` 朝向触发行一侧的上角与下角(x = `S.left + 0.5`)。`d`:`S` 比 `T` 高时 0.25,否则 2;`S` 不比 `T` 高时两个近顶点取同一侧(`A.x` 之后指针从 `S` 下半部离开取 `+d`,否则 `-d`),远侧对应角改用 `S.right`。在四边形外:关闭。在内且未 `landed`:起一个 40ms 定时器,40ms 内没有新移动就关闭;有新移动则重置。
- D24 安全区生效期间,除触发行和子菜单外整页不接收指针事件;父菜单的高亮锁在触发行上,只有焦点移动(指针真正离开安全区后)才换行。
- D25 子菜单关闭时高亮交给:当前聚焦的行;没有则指针所在行;再没有则熄灭。整棵菜单一起关闭时高亮留在原处随面板淡出。
- D26 悬停打开子菜单时焦点留在父菜单;键盘打开(`→`、`Enter`、`Space`)时焦点进子菜单第一行。`←`(RTL 下 `→`)或 `Escape` 关子菜单,焦点回到触发行,父菜单保持打开。

### 搜索框

- D27 粘在面板顶部,左右和上方顶出 4 的内边距;自身高 = 行高,上下再各留 4,下接 1px `border` 60% 分隔线,分隔线下 4 到第一行。背景与面板同色,行从下面滚过。左右内边距 12(紧凑 10),图标与输入框间距 `gap`。
- D28 悬停:四周内缩 4 的 `hover` 底色(圆角 `radius-item`),80ms;聚焦后撤掉。搜索图标 `muted-foreground` 线宽 1.5,悬停变 `foreground`,聚焦变 `foreground` 线宽 2。
- D29 输入框 `body` 字号,行高 24(紧凑 20),触屏上字号 16(否则 iOS 聚焦时放大页面);占位文字默认 `Search…`,`muted-foreground`;不自动补全、不自动纠正、不拼写检查。整条带子都是输入框的热区:按图标或留白同样聚焦。
- D30 有搜索框时滚动渐隐只作用于底边。
- D31 打开时清空查询并聚焦(`autoFocus` 默认开);关闭时也清空(`clearOnClose` 默认开),重开是完整列表。
- D32 过滤由使用者做:组件只给 `value` / `onValueChange`,使用者过滤后只渲染命中的行。示例统一用「不区分大小写的包含匹配,保持原顺序」。过滤当帧高亮与背景直接到位。
- D33 按键:
  - 在框内:`↓` 聚焦第一行,`↑` 聚焦最后一行;`Enter` 什么也不选(并阻止表单提交);`Escape`、`Tab` 交给菜单;其余键不传给菜单的 typeahead。IME 组合期间的按键不处理。
  - 在行上:可打印字符(空格除外)焦点跳回框内并把字符接在末尾;`Backspace` 跳回框内删末字符;空格仍是激活当前行。
  - 第一个可用行上按 `↑`、最后一个可用行上按 `↓`:回到框内,列表滚回顶部。
- D34 焦点在框内时没有任何行高亮。所以搜索菜单里 `Enter` 永远不会选中用户没走到过的行。
- D35 由查询新建:`trim` 后的查询非空且与任何标签都不完全相同(不区分大小写)时,在所有匹配之后追加一行,带加号图标,文字 `Create “查询”`。放最后是为了让搜索框里按一次 `↑` 就到它。选中后新项加入列表并勾上、查询清空;多选时菜单不关,单选时关闭。
- D36 无结果:面板保持最后一次有结果时的可见高度,`DropdownEmpty` 在其中垂直居中;它是 `aria-live="polite"` 的状态区。有新建行时不显示它。

### 滚动

- D37 键盘移动时让目标行滚入可视区(就近对齐),并停在渐隐区之外(滚动内边距 32)。用 typeahead 移动同样滚动。
- D38 滚动渐隐:蒙版在仍有内容的那一边把 32px 淡到透明。顶边在滚过 0→32px 时从不渐隐过渡到完全渐隐;底边在距末尾 32px 内反向过渡。内容不溢出时两边都不渐隐。
- D39 滚动条是覆盖式的,不占宽度:轨道宽 10,滑块宽 4(悬停轨道时 6),离右边 2、上下各 4;颜色为 `overlay` 8% → 悬停 12% → 按住 16%。指针在面板上或正在滚动时显示(淡入 160ms),停止后等 160ms 再用 120ms 淡出。触屏用系统原生滚动。

### typeahead

- D40 弹层里直接打字按标签前缀(不区分大小写)跳行,从当前行的下一行开始找,绕回开头;两次按键间隔超过 500ms 重新开始。连续按同一个字母在以它开头的项之间轮换。匹配中的空格算输入内容,不触发行。禁用行跳过。常驻面板和带搜索框的菜单没有 typeahead。

### 常驻面板

- D41 语义是 `role="group"`(用 `aria-label` 命名),不是菜单。行 `role` 同弹层;整组只有一个 Tab 停靠点:已选中的行(多选取第一个选中的),没有则第一个可用行。
- D42 `↓`/`→` 下一行,`↑`/`←` 上一行,首尾相接;`Home`/`End`;`Enter`/`Space` 触发。键盘聚焦(`:focus-visible`)时画焦点环,环在行间用 `fast` 移动;指针聚焦不画。焦点离开面板后环和高亮消失。

### 行内容

- D43 `leading`(如拖动手柄)在图标之前,它上面的点击只属于它,不触发行。
- D44 `shortcut` 只显示不绑定,键帽对读屏隐藏,行的可访问名称只用 `label`。

## 键盘

| 位置 | 按键 | 结果 |
|---|---|---|
| trigger | `Enter` `Space` `↓` / `↑` | 打开,聚焦首行 / 末行 |
| 菜单内 | `↓` `↑` | 下一个 / 上一个可用行,首尾相接 |
| 菜单内 | `Home` `PageUp` / `End` `PageDown` | 首行 / 末行 |
| 菜单内 | `Enter` `Space` | 激活当前行 |
| 子菜单触发行 | `→` `Enter` `Space`(RTL:`←`) | 打开子菜单,聚焦首行 |
| 子菜单内 | `←` `Escape`(RTL:`→`) | 只关子菜单 |
| 菜单内 | `Escape` | 关闭,焦点回 trigger |
| 菜单内 | `Tab` `Shift+Tab` | 关闭整棵菜单,焦点按页面顺序从 trigger 处继续 |
| 菜单内 | 可打印字符 | typeahead;有搜索框时进搜索框 |

## ARIA

- trigger:`aria-haspopup="menu"`、`aria-expanded`、打开时 `aria-controls`。
- 面板:`role="menu"`,由 trigger 命名。行:`menuitem` / `menuitemradio` / `menuitemcheckbox`,后两者带 `aria-checked`;禁用带 `aria-disabled`。
- 子菜单触发行:`aria-haspopup="menu"`、`aria-expanded`。
- 分隔线 `role="separator"`。搜索框 `role="searchbox"`。无结果提示 `role="status"`。
- 焦点用 roving tabindex(真实焦点在行上),不用 `aria-activedescendant`。

## 边界

- 触屏:没有悬停高亮,轻点激活;按下到抬起之间移动超过滚动阈值算滚动,不激活。子菜单轻点打开。
- RTL:`align="start"` 对齐右边;图标、文字、勾、键帽顺序整体镜像;子菜单向左开;`←`/`→` 对调。
- 减少动态效果:没有位移和缩放;高亮、选中背景直接到位;弹层只淡入淡出;功能不变。
- 禁用整个 `DropdownMenu`:trigger 不可打开。
- 内容过长:标签省略号;行数多时面板内滚动。
- 打开中行增删:重新测量,高亮与背景直接到位;高亮所在行被删则熄灭。
- 嵌套在对话框里:背景随表面层级抬高;`Escape` 先关菜单,再按一次才关对话框。

## 验证

测试待建;名称前缀 `dropdown/`。

| 细节 | 验证 |
|---|---|
| D1 按下即开与方向键开 | `open-on-pointerdown-and-keys` |
| D2 首行聚焦、有搜索时不亮行 | `open-focus` |
| D3 原地淡入、测量前不画 | `highlight-no-slide-on-open` |
| D4 遮挡层、滚轮、trigger 按下态 | `shield-blocks-hover-passes-wheel` |
| D5 关闭途径 | `dismiss-reasons` |
| D6 焦点归还、退场中重开、连续开合 | `focus-return`、`reopen-during-exit`、`toggle-5x-100ms` |
| D7 悬停打开 | `hover-open-preview` |
| D8 D9 拖选与取消 | `press-drag-release`、`drag-out-cancels` |
| D10 D12 D13 高亮进出、禁用、键盘优先 | `highlight-empty-space`、`highlight-skips-disabled`、`scroll-keeps-keyboard-highlight` |
| D11 缝隙保持与缝隙点击 | `seam-hold-and-click` |
| D14 选中行与高亮 | `highlight-never-originates-from-selected` |
| D15 只更新两行 | `highlight-rerenders-two-rows` |
| D16 D17 角色与选中背景 | `item-roles`、`selected-glides` |
| D18 合并与拆分、快速反复点 | `merge-split-frames`、`merge-split-spam` |
| D19 勾、宽度不变 | `check-draw-no-width-change` |
| D20 D21 D22 子菜单外观、时延、定位 | `submenu-timing-and-position` |
| D23 D24 安全区 | `submenu-safe-area-diagonal`、`submenu-safe-area-stop-closes` |
| D25 D26 高亮与焦点交接 | `submenu-close-focus-highlight` |
| D27–D30 搜索框外观 | 人工 |
| D31 清空与聚焦 | `search-reset-on-reopen` |
| D32–D34 过滤与按键 | `search-keys-ring`、`search-enter-picks-nothing` |
| D35 新建 | `create-from-query` |
| D36 无结果保高 | `empty-keeps-height` |
| D37 D38 滚入与渐隐 | `scroll-into-view`、`scroll-fade-edges` |
| D39 滚动条 | 人工 |
| D40 typeahead | `typeahead-500ms` |
| D41 D42 常驻面板 | `inline-roving-focus-ring` |
| D43 D44 leading 与快捷键 | `leading-click-isolated`、`shortcut-aria-hidden` |
| 键盘表、ARIA | `keyboard-only-walkthrough`、`aria-snapshot` |
| RTL、减少动态效果、触屏 | `rtl-mirror`、`reduced-motion`,触屏手感人工 |
