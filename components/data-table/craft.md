# DataTable

参照:表身是 [Table](../table/craft.md)(行高亮、分隔线隐藏、合并选中背景、表头高亮、空状态都沿用,本文不重复);菜单类手感参照 `Menu`。不同之处:像电子表格一样用键盘操作行;有固定列、列宽与顺序调整、行拖动、筛选 chip、单元格编辑、子行、选择栏和撤销。

用法是"数据 + 列定义 → 一个状态对象(`useDataTable`;Rust 为 `DataTableState`)→ 按需摆放部件"。状态(排序、筛选、可见性、顺序、列宽、固定、选择、展开、分页)全部在状态对象里,部件只读写它,所以每个部件都是可选的。

实现时按章节分工:第 1–15 章各自包含行为和验证项;动画总表在下面;键盘总表、ARIA、触屏、RTL、减少动态效果在「边界」。

## 状态变化

| 章 | 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|---|
| 6 | 行悬停 | `Highlight` | `fast` | 不滑动,保留淡入淡出 |
| 4 | 表头格悬停 / 按压 / 菜单打开 | `Highlight`(横向);底色 hover → active | `fast`;颜色 80ms | 同上 |
| 4 | 排序箭头出现 / 消失 | `Swap` | 出现 80ms ease-out,消失 60ms ease-in(`fast`) | 只淡入淡出 |
| 4 | 排序方向翻转(旋转 0° ↔ 180°) | 无(旋转弹簧) | `moderate` | 当帧到位 |
| 4 | 列移动、显隐、换行方式改变 | 布局过渡(FLIP):位移 + 新列淡入 + 表高变化 | `moderate` | 全部当帧到位 |
| 4 | 拖动表头 | 无(副本 1:1 跟手;原列 40% 透明度) | — | 同 |
| 4 | 拖动列宽 | 无(1:1 跟手);竖线颜色 80ms | `fast` | 同 |
| 4 | Columns 菜单内拖动排序 | 无(跟手);让位与落位 | `fast` | 当帧到位 |
| 5 | 固定列边线、边缘渐隐 | 无(跟随滚动位置,不按时间) | — | 同 |
| 5 | `fill` 表头底线、底部渐隐 | 无(不透明度) | `fast` 80ms | 保留 |
| 6 | 行内空复选框随高亮滑动 | `Highlight` 随行标记 | `fast` | 当帧到位 |
| 6 | 行内复选框显隐 | 无(不透明度) | `fast` 80ms | 保留 |
| 6 | 选中背景增减、合并、分裂 | `Indicator` | `moderate`;拖选时 `fast` | 直接到位 |
| 7 | 拖动行 | 无(副本 1:1 跟手;原行 40%) | — | 同 |
| 7 | 行移动落位 | 布局过渡(FLIP) | `moderate` | 当帧到位 |
| 8 | 搜索框展开 / 收起(宽度) | `Collapse`(横向) | `moderate` | 当帧到位 |
| 8 | 筛选 chip 行出现 / 消失(高度) | `Collapse` | `moderate`;退场先等 60ms 再走 120ms | 只淡入淡出 120ms |
| 8 | 单个 chip 进场 / 退场 | `Presence` | `moderate`,退场 120ms | 只淡入淡出 |
| 8 | chip 宽度随内容变化、其余 chip 让位 | `Collapse`(横向);位移 | `moderate` | 当帧到位 |
| 9 | 视图标签行出现 / 消失、标签移动 | `Collapse`;位移 | `moderate` | 当帧到位 |
| 9 | 重命名时 × 出现 | 无(淡入) | `fast` | 保留 |
| 10 | 编辑框浮起、编辑器切换 | 无(当帧) | — | — |
| 10 | 编辑结束后行归位 | 布局过渡(FLIP) | `moderate` | 当帧到位 |
| 11 | 子行 chevron 旋转 0° → 90° | 无(缓出补间 160ms) | `moderate` | 当帧到位 |
| 11 | 子行展开 / 收起 | `Collapse` | 120ms 缓出(`moderate` 退场时长) | 当帧到位 |
| 12 | 骨架出现 / 脉动 / 与内容交叉淡化 | `Swap` | 见第 12 章 | 保留(只改不透明度) |
| 13 | 选择栏进场 / 退场 | `Presence` | `moderate`,退场 120ms | 只淡入淡出 |
| 13 | 选中数量滚动、数字位数变化 | `Swap`;宽度 | `moderate` | 当帧替换 |
| — | 焦点 | 行:高亮即焦点标记;表头与按钮:焦点环 | `fast` | — |
| — | 排序、翻页、搜索、筛选引起的行变化 | 无(当帧替换,不做动画) | — | — |

## 细节

### 1. 状态与组成

**部件**:`DataTableTitle`、`DataTableSearch`、`DataTableFilters`、`DataTableFilterChips`、`DataTableViewOptions`、`DataTable`、`DataTablePagination`、`DataTableSelectionBar`、`DataTableViews`;列定义里的 `selectColumn()`、`rowHandleColumn()`、`rowActionsColumn(items)`;数据侧的 `moveRows`、`useUndoableRows`、`useDataTableViews`。

- `DataTable` 只渲染表头和表身,不带外框、不带分页。部件纵向堆叠,间距 8px。
- 列是数据:`id`、`header`(字符串)、`type`、`width`、`minWidth`、`grow`、`align`、`lines`、`sortable`、`filterable`、`hideable`、`editable`、`options` 等;只有 `cell` 和 `value` 是每列一个插槽或闭包。
- 菜单、拖动副本里用的列名:`label` → `header` → 把 `id` 按驼峰和 `_`/`-` 拆词后首字母大写。
- 分页默认开启,每页 10 行,不摆 `DataTablePagination` 也生效。
- 数据换了(编辑、移动行、删除、撤销)保持当前页。搜索、筛选、排序任一改变回到第 1 页;当前页已经没有行时退到最后一个有行的页。`manualPagination` 时不做这两步。
- 排序规则:第一次总是升序(数字列也是);字符串忽略大小写并按自然数序比较,数字按数值,日期按时间,空值排最后。

**验证**

- 在第 2 页编辑、删除、撤销后仍在第 2 页 → `dt_page_holds_on_data_change`
- 改搜索/筛选/排序回到第 1 页;删空末页退一页 → `dt_page_reset`
- 不放分页部件时仍只显示 10 行 → `dt_default_page_size`

### 2. 布局与对齐

**尺寸**(沿用 Table:单元格纵向内边距 8 / 5px,横向 12 / 10px,`body` 13/20 / 12/18,盒高 36 / 28px,另有 1px 底边)。

**颜色与字重**

| 文本 | 字号角色 | 字重 | 颜色 |
|---|---|---|---|
| 表头 | body | semibold 550 | `--zx-muted-foreground`;悬停可操作的格、已排序列、菜单打开时 `--zx-foreground`(图标、标题、箭头一起) |
| 表体 | body | normal 400 | `--zx-foreground`(与 Table 不同:内容比表头显眼,高亮不再改文字色) |
| 标题 `DataTableTitle` | display 28/34,compact 24/30 | semibold | `--zx-foreground` |
| 分页栏 | body | normal | `--zx-muted-foreground`,数字等宽 |
| 数字、日期列 | body | normal | 同表体,数字等宽(tabular-nums) |

- 所有列默认起始对齐。
- 列的 `icon` 是 14px,标题前 4px,颜色与标题相同,并且在排序按钮内部,点图标等同点标题。
- **换行**:`lines: 1` 单行省略号;`2` 两行后截断;`"wrap"` 任意换行且允许在词内断(长 URL 不撑出列)。设了 `lines` 的列只占分到的宽度,不按内容撑开(通常配 `grow`)。没设 `lines` 的列在定宽后同样单行省略。
- `cellAlign="auto"`:任一可见列是 `2` 或 `"wrap"` 时全表顶对齐,否则垂直居中;可强制 `center` / `top`。
- 复选框、badge、⋯ 按钮放在高度为一个行高(20 / 18px)的盒子里,上下等量溢出,不把行撑高。状态用无边框无横向内边距的 ghost Badge(圆点对齐列起始边)。
- **单元格内任何东西都不许被硬裁**:文字出省略号;表头标题在图标与箭头之间截断;Badge 收缩并省略文字(只裁横向,保留字母下伸部);标签列单行时最后 16px 渐隐,`wrap` 时换行。单元格会裁剪,所以格内所有焦点环画在内侧(inset)。
- **功能列**
  - 选择列宽 28px:框前 8px、框后 4px;紧随其后的数据列起始内边距改为 8px,框到文字 12px,表头 hover 底色在文字前 8px 处开始。框 16px(compact 14px)。
  - 手柄列宽 20px,在最前,左内边距 4px;手柄 16px 宽、整行高。
  - 操作列宽 36px(compact 32px,按钮贴右缘),左右各 4px,按钮 28×28。
  - 三个功能列都不可排序、隐藏、调宽。选择列与手柄列的底边透明,分隔线从它们之后开始。
- **对齐线**:复选框和分页行数文字都缩进 8px;⋯ 按钮、下一页箭头、搜索图标的中线在右缘内 18px(compact 14px)。

**验证**

- default/compact 下含复选框、badge、⋯ 的行仍是 36/28px 盒高 → `dt_row_ladder`
- 选择列几何(8 / 16 / 4 / 8px) → `dt_select_column_geometry`
- `cellAlign="auto"` 随换行列显隐切换 → `dt_cell_align_auto`
- 长文本、长标题、长 badge 出省略号,无硬裁 → `dt_no_clipped_content`
- 对齐线 → 人工

### 3. 顶栏

- 一行,可换行,项间距 4px:左侧标题,右端依次是 Filter 按钮、Columns 按钮、搜索。顶栏下方到下一块是 12px(8px 堆叠间距 + 4px)。视图标签、chip 行、表格之间 8px。
- 全部用 ghost 按钮(纯图标,带 `aria-label` 和 tooltip);同一行有两个及以上 tooltip 时放进一个 `TooltipGroup`,气泡在按钮间滑动。
- 有选择列时,标题、视图标签、chip 行整体缩进 28px(手柄 + 选择 48px,只有手柄 20px),与第一个数据列的起点对齐。
- "New item" 这类主操作:描边(tertiary)按钮带 + 图标,放在图标之后,距图标 8px。此时图标、搜索、按钮同属一组(弹性占位,基准宽 288px,内容靠右):展开的搜索自己变窄,不把按钮挤到下一行;窄屏时整组换到标题下面。新建用 Dialog,新行插在最前、回到第 1 页,并记为一步可撤销操作。
- `DataTablePagination`:左侧是行数文字,右侧是 "Rows per page" + 无边框 Select + "Page n of m" + 上一页/下一页按钮;两端对齐,组内间距 4px,组间 16px,换行间距 8px。窄屏按组整体换行,组内不断行。
  - 行数文字:有选中 → `3 of 35 rows selected`;多页 → `10 / 35 rows`(本页 / 总数);单页 → `35 rows`(1 条时 `row`)。该文字是 `aria-live="polite"`。
  - 选项默认 `[10, 20, 50]`,当前值不在其中时并入并排序;传空数组隐藏整个 Rows per page。改每页行数时,原来最上面那一行仍在所到的页里。
  - 两个箭头的 tooltip 为 "Previous page" / "Next page",到头禁用。

**验证**

- 有/无选择列时标题缩进 → `dt_title_gutter`
- 分页三种行数文字与禁用状态 → `dt_pagination_labels`
- 窄宽度下分页按组换行;搜索展开不挤掉 New item → `dt_toolbar_wrap`

### 4. 表头与列

**什么表头能点**:能移动、能排序,或菜单里有筛选/冻结可选时,表头格才有 hover 底色、指针光标和文字提亮;否则只是一段文字。可操作的格整格都能点(含内边距和标题后的空白),点了打开该列菜单。

**悬停与按压**:用 Table 的横向表头高亮;按下变 `--zx-active`,菜单打开期间保持;底色停在表头底线上方 1px。`fill` 模式表头吸顶且有不透明背景,高亮层被盖住,改为每格自画:hover `--zx-hover`、按压 `--zx-active`(过渡 80ms,同样离底线 1px,圆角 `--zx-radius-item`),不滑动。

**键盘焦点**:环住整个表头格(与 hover 底色同一区域,离底线 1px),1px `--zx-focus-ring`,圆角 `--zx-radius-item`。

**排序**

- 箭头是一个 14px 的固定格子,未排序时为空(不放上下双箭头,静止的表头读起来就是标题)。
- 出现:向上箭头从不透明度 0、缩放 0.6、模糊 4px 到 1 / 1 / 0,80ms ease-out;消失反向,60ms ease-in。升序到降序是同一个箭头旋转 180°(`moderate`),不换图形。箭头颜色 `--zx-foreground`。
- 已排序的列整个表头(图标、标题、箭头)是 `--zx-foreground`,表头格带 `aria-sort="ascending|descending"`。
- 点击表头(无 Shift):打开列菜单,排序从菜单里选。
- **Shift + 点击**(或键盘 Shift + Enter):多列排序,该列按 升序 → 降序 → 移除 循环,其他列的排序保留。

**列菜单**:宽 208px,起始对齐,距表头按钮 2px。项目顺序与出现条件:

| 项 | 图标 | 条件 |
|---|---|---|
| Sort ascending / Sort descending | arrow-up / arrow-down | 可排序 |
| Clear sort | x | 当前已按它排序 |
| Filter | filter | 页面上有 `DataTableFilterChips` 且该列可筛选 |
| Move left / Move right(右侧显示 Alt 或 ⌥ + 方向键) | arrow-left / arrow-right | 开了 `reorderColumns`;到头时禁用 |
| Freeze up to here / Unfreeze columns | panel-left | 可固定且不是右固定列;自己是最后一个左固定列时显示 Unfreeze |

- Freeze up to here:左固定 = 从第一列到本列的全部可见列。Unfreeze:只保留手柄列和选择列固定(从它们上解冻则全部解除)。
- 菜单关闭后焦点回到表头按钮。菜单内的点击事件不得冒泡回表头格,否则选完又打开。

**列宽算法**(顺序不能改)

1. **测量**。同步完成、不显示中间状态:表格临时按内容自然布局,所有单元格单行、无最大宽度。对每个可见列得到:
   - `head` = 表头内容宽(不算调宽手柄和绝对定位层)+ 左右内边距;
   - `floor` = ceil(max(head, 列的 `minWidth`));
   - `content` = 该列在 max-content 下的宽度(含表头);
   - 有子行时的首个数据列:`chrome` = 左右内边距 + 24(chevron)+ 4(间距);`content` 至少为"最宽的子行文字 + chrome"(折叠着的子行也要从数据里量);`floor` 至少为 min(全部行里最宽的单词 + chrome, 240);
   - 含日期编辑器的列:`floor` 至少为 min(content, 240);
   - 列给了 `width` → 用它且固定;不可调宽的列 → ceil(content) 且固定;其余 → ceil(max(min(content, 240), floor))。固定列(pinned)也视为固定。
2. **适配容器**。`total` = 各列宽之和,`deficit` = total − 可视宽,`give` = 非固定列的 (宽 − floor) 之和;`share` = deficit > 0 且 give > 0 时 min(1, deficit/give),否则 0。每列最终宽 = round(固定 ? 宽 : 宽 − (宽 − floor) × share)。仍放不下就横向滚动。
3. **余量列**不设宽度,吃掉剩余空间:未开 `resizeColumns` 时是第一个 `grow` 列,没有就是最后一个数据列;开了时是最后一个可见的可调宽列。
4. 表格用固定布局,最小宽度 = 各列宽之和。
- 何时重测:数据条数或每页行数变化、列集合/换行方式/图标变化、尺寸档变化、第一次出现子行、`loading` 变化。翻页和排序不重测。`loading` 期间若之前已按真实行量过且列没变,沿用旧值。非首次重测用 FLIP 过渡。
- 未开 `resizeColumns`:容器尺寸变化时只重做第 2 步。开了:第 2 步的结果只用来初始化列宽一次(用户已有的值优先);如果初值来自骨架行,数据到达后重测覆盖一次。
- 后来才出现的列默认 166px。

**调整列宽**(`resizeColumns`)

- 每个可调列右缘有 8px 宽的抓取条,跨骑在列边上(最后一列贴在内侧),正中一条 1px 竖线:平时透明,悬停和拖动时 `--zx-accent`,键盘焦点时 `--zx-focus-ring`,颜色过渡 80ms。光标 `col-resize`。
- 拖动中实时改宽(起始宽 + 位移),下限 64px(本来就更窄的列不强行拉宽)。余量列开始拖时先把当前渲染宽度写成它的宽度,避免跳一下。拖动中列的右缘超出可视区(或右固定列的左缘)时同步横向滚动。
- 键盘:抓取条可聚焦,`←` / `→`(无修饰键)每次 ∓16px,事件不再冒泡;带修饰键的交给表头的列移动。双击:清除该列的手动宽度。
- 语义:`role="separator"`、`aria-orientation="vertical"`、`aria-label="Resize {列名}"`、`aria-valuenow`、`aria-valuemin="64"`。
- 点击抓取条不触发表头。

**拖动移动列**(`reorderColumns`,只有数据列、且不是右固定列能动)

- 算法:
  1. 在表头格主键按下(不在抓取条上)记录起点;水平位移 ≥ 4px 才算拖动,否则仍是点击。
  2. 开始拖动:生成该表头的副本(图标、标题、箭头原样;底色为 `--zx-background` 上叠 `--zx-active`,整体 80% 不透明,圆角 `--zx-radius-item`,无边框无阴影);原列表头和单元格降到 40% 不透明(固定列只降内容,背景保持不透明);隐藏表头高亮;铺一层全页 `grabbing` 光标的遮罩。
  3. 每次移动:`dx` = 指针位移,夹到表格可视框内;副本 translateX(dx)。
  4. 落点看**指针 x**(不看副本):第一个满足 `x < 中心` 的可移动表头 → 放它前面;没有则放最后一个之后。落点不是自己时显示一条 1px `--zx-accent` 竖线,从表头顶到表格可见底,x 为目标格起始或结束缘 −1px,夹在表格框内。
  5. 指针距可视框左右缘 48px 以内时横向自动滚动:速度 = 720px/s × (48 − 距离)/48,按时间计(单帧 dt 上限 50ms);滚动后重算落点。
  6. 松手:吞掉随后的 click;记录布局快照(被拖列表头的起点改为副本所在位置 = 原左 + dx + 期间滚动量),移动列,FLIP `moderate`:表头、单元格、让位的邻列同一档。`pointercancel` 直接放弃。
- 键盘:聚焦表头上 `Alt + ←/→` 与相邻可移动列互换。
- 移动后,左固定的数据列数量不变:取新顺序里最前面的同样多个数据列固定。
- 带移动能力的表头 `touch-action: none`、不可选中文字。

**Columns 菜单**(`DataTableViewOptions`,图标 sliders-horizontal,结束对齐)

- 顶部一项 "Wrap text" 开关(文字在左,开关在右):作用于所有声明了 `lines` 的列(含隐藏列,避免显示它们时行高变化);开 → 全部 `"wrap"`,关 → 回到各自原值(原值是 wrap 的回到 1)。没有这类列时不显示。其下分隔线。
- 小标题(默认 "Columns"),下面按表中顺序列出可隐藏的数据列:14px grip(悬停变 foreground,光标 grab / grabbing)、图标、名称,勾选 = 可见(相邻勾选合并背景)。点项切换显隐(FLIP:新列淡入,其余滑动)。
- 拖 grip 排序:只在列表范围内、无弹性、无惯性,项之间用 `fast` 让位,松手 `fast` 落位;顺序暂存在菜单里,松手时一次性应用到表格。键盘 `Alt + ↑/↓` 同样。
- 菜单打开期间按钮的 tooltip 强制关闭。

**FLIP(布局过渡)**:任何主动改布局的操作先记录表头 offsetLeft、行 offsetTop、表格高度(offset 值不受进行中的 transform 影响);下一次提交后,移动过的表头与单元格从旧位置滑回 0,行从旧 top 滑到新 top,新列/新行淡入,表格高度过渡(`fill` 除外,期间裁掉纵向溢出),全部 `moderate`。其他渲染不测量。减少动态效果时整套跳过。

**验证**

- 排序菜单各项与 Shift 多列循环、`aria-sort` → `dt_sort_menu_and_cycle`
- 菜单项随能力出现和禁用;关闭后焦点回表头 → `dt_column_menu`
- 列宽:240 上限、`width` 优先、压缩按比例且不小于表头、超出则滚动 → `dt_column_widths`
- 调宽拖动、64px 下限、键盘 16px、双击复位 → `dt_column_resize`
- 4px 阈值、落点、边缘滚动、点击被吞、`Alt+←/→` → `dt_column_reorder`
- 冻结数量在移动后保持 → `dt_freeze_count_kept`
- Wrap text 开关和菜单内拖动 → `dt_view_options`
- 落位动画的观感、副本外观 → 人工

### 5. 滚动与固定列

- 表格在 ScrollArea 里:默认只横向滚动;`fill` 时占满父级弹性列,纵横都滚。滚动条静止 4px、悬停变粗(触屏用系统滚动);不允许横向过滚回弹(`fill` 时纵向也不允许)。
- 某一侧还有内容时,该侧 48px 渐隐;滚到头时该侧不渐隐。有固定列时渐隐从固定区内缘开始,固定列永远不渐隐。
- 渐隐只作用于内容,**不能把选中和悬停底色一起淡掉**:在渐隐带下面按每段选中行补一条 `--zx-active`、按高亮行补一条 `--zx-hover` 的渐变,两者相加仍是完整底色,并与渐隐同步出现。原生目标达到同样结果即可。
- **默认固定**:左侧 = 手柄列、选择列、第一个数据列;右侧 = 操作列。`columnPinning` 覆盖,`pinning={false}` 全关。固定列的偏移 = 前面固定列宽度累加;空间不够时保持原宽;不能拖动。
- 固定单元格**永远不透明**(页面背景),无论是否滚动。按"滚动时才不透明"切换会晚一两帧,造成底色重叠或文字透出。层级高于滚动单元格里任何抬起的控件,只低于浮起的编辑框。
- 固定区上的悬停和选中底色:用同一个滑动高亮和同一套合并背景画在固定单元格**之上**(裁到固定区内),不是每个单元格各画各的,否则固定区只能原地闪现、合并形状也不一致。覆盖在文字上的几个百分点色调可忽略。圆角取 `--zx-radius-item`,只圆外侧。
- 固定单元格的底边下垫 1px 背景色,防止下面滚过的行线透出;相邻固定格之间背景向后一格多铺 1px,消除小数像素缝(不要向前一格铺)。
- **固定边线**:固定区内缘 1px,颜色为 `--zx-foreground` 8%(半透明,在选中/悬停行上仍看得见;用不透明的行线色会消失)。只在该侧确有内容滚到固定区下面时显示,按滚动位置在 0–2px 内渐变。
- **`fill` 模式**:表头 `sticky top: 0`、页面背景;纵向滚动后表头下缘出现 1px `--zx-foreground` 8% 线;下方还有行时底部出现 48px 页面背景渐隐加 1px 同色线(不透明度过渡 80ms),渐隐带里选中与悬停底色照样补齐。搜索和分页留在视野里。

**验证**

- 默认固定哪些列、偏移正确、可关 → `dt_default_pinning`
- 固定格不透明;滚动中无文字透出 → `dt_pinned_opaque`
- 边线只在有内容滚入时出现 → `dt_pin_edge_line`
- 渐隐出现条件与固定区避让 → `dt_scroll_fade`
- `fill` 下表头吸顶与底线 → `dt_fill_sticky_header`
- 固定区与滚动区的高亮/合并背景同帧 → 人工(1/10 速度逐帧)

### 6. 行、选择与键盘

**行悬停是否显示**:`rowHover` 不写时,行会响应点击(有 `onRowClick`、选择列、行菜单、手柄、子行或单元格编辑)才显示底色;只读表格不显示,因为底色暗示可点。`false` 时只去掉底色,随行标记和键盘位置照常,表头 hover 不受影响。

**点击行**(`onRowClick`):光标为 pointer;点在行内控件(按钮、链接、输入框、复选框、菜单项、选择格)或行弹出层里的点击不算。

**复选框显示规则**

- 行内框只在以下情况可见:指针下/键盘焦点所在行、已勾选或半选、触屏设备。有选中项时**不会**让其他行的框全部冒出来。表头框在指针停在表头行或焦点在内时显示。显隐 80ms 不透明度;指针不在行上时的勾选变化和批量变化不过渡。
- 整张表只有**一个**空框随行高亮滑动(1.5px `--zx-border` 描边,16px 圆角 5 / compact 14px 圆角 4,sharp 直角),起始位置 8px(前面有手柄列时 28px),只在该行可选且未选时显示;行自己的框在直接悬停、键盘焦点、选择列被固定、触屏时接管。任何时刻不出现两个空框。
- 顶对齐时框在首行的 36 / 28px 内居中,否则在整行居中。
- 整个单元格是点击区(含内边距),悬停单元格任意处框描边加深。
- 半选与选中:父行的子行只选了一部分时显示半选短横。
- **表头全选框**:选中搜索/筛选后剩下的全部行(所有页,含子行),一次性更新;部分选中显示短横。tooltip 写明下一次点击和条数:`Select all 35` / `Unselect all 35`(条数与分页栏一致,按顶层行计)。`Enter` 和 `Space` 都能切换。
- tooltip:行框 "Select" / "Unselect" 带键帽 `X`;手柄见第 7 章。都在上方、不可悬停进入(指针往上移时穿过它)。同一行两个 tooltip 放进一个 `TooltipGroup`。

**选中背景**:用 Table 的合并背景;拖选期间换 `fast`。选中行及其上一行无分隔线。

**Shift 点选**:Shift + 点框或其单元格,锚点在本页且不是本行时,把锚点到本行之间全部设为"本行点击后的状态";之后锚点改为本行。没有可用锚点时就是普通切换。锚点 = 最近一次点过或键盘切换过的行。

**拖选**(在选择格上按住拖动)

1. 主键、无修饰键、该行可选时按下:记录选择快照;`value` = 起始行当前状态取反;**按下当帧**就把起始行设为 `value`。
2. 指针进入另一行且纵向移动 ≥ 2px(触屏 10px)后进入拖选:清除文字选区。
3. 之后每帧最多更新一次:起始行到指针行之间设为 `value`,范围外恢复快照里的值(往回拖会撤销)。
4. 自动滚动:指针进入可视区上下 48px(上缘扣掉表头),且已朝该方向离开起点时,每 60fps 帧滚 max(1, 深度² × 14)px,按时间折算。
5. 松手:保留结果,锚点 = 指针所在行,吞掉随后的 click。`Esc`、`pointercancel`、窗口失焦:恢复快照。
- 选择格 `touch-action: none`。

**键盘模型**(像 Google Sheets 的行)

- 可选、可打开、可移动或可展开的表,行是**一个** roving tab stop(最后聚焦过的行,否则第一行)。`tabindex` 直接改在节点上,不经状态,移动焦点不重绘任何行。没有这些能力的表,行不进 Tab 顺序。
- 焦点行的样子就是悬停的样子:高亮移过来,复选框描边变为 `--zx-foreground` 40%;行和框都不画焦点环。
- 从搜索框或表头按 `↓` 进入第一行。`↑`/`↓` 上下行,`Home`/`End` 本页首末行。焦点在单元格控件上(复选框、链接、⋯)时,这些键移到下一个有同类控件的行的同一列。
- 移动时多露出前方一行:只滚动最近的纵向滚动容器(或页面)、滚最少的量,避开吸顶表头,绝不横向滑动表格。
- `X` 或 `Enter`(有选择列)切换当前行;`Space`:有 `onRowClick` 则打开,否则切换;无选择列时 `Enter` 也打开。长按不重复触发。
- `Shift + ↑/↓`:以锚点为一端扩大或缩小范围,离开范围的行取消选中。
- `⌘A` / `Ctrl+A`:选中所有页的全部行。`Esc`:清除选择(没有选中时不拦截)。用鼠标点过之后按 Esc,不让行因此变成"键盘聚焦"外观。
- 表里只处理自己用到的键,处理时 `preventDefault`,页面快捷键据此让路。输入框(搜索、编辑器)里的按键归输入框。
- **悬停即聚焦**:指针停在某行上按行键(方向键、Home/End、X、Enter、Space、⌘A、Esc、Alt+↑/↓),焦点先移到该行再执行。条件:焦点在页面本体上;或焦点在某行上且上次按键之后指针确实移动过(客户区坐标改变)。静止的指针不会把走开的键盘焦点拉回来。`⌘A` 另外在指针位于表上且焦点不在行、输入框、对话框、菜单里时生效。

**验证**

- 只读表无行底色,有任一能力时有 → `dt_row_hover_default`
- 复选框可见性矩阵;任一时刻最多一个空框 → `dt_checkbox_visibility`
- 全选覆盖所有页、尊重筛选、tooltip 条数 → `dt_select_all`
- Shift 点选、拖选(含回拖、Esc 恢复、触屏阈值、自动滚动) → `dt_range_select`
- 单一 tab stop;方向键/Home/End/控件列跟随/多露一行 → `dt_row_roving`
- X、Enter、Space、Shift+方向键、⌘A、Esc → `dt_selection_keys`
- 悬停行按键生效,指针静止时不抢焦点 → `dt_hover_counts_as_focus`
- 点行内控件不触发 `onRowClick` → `dt_row_click_ignores_controls`

### 7. 行重排

- 开启条件:首列是 `rowHandleColumn()` 且给了 `onRowReorder`。表格只回报 `{ rows, target, place }`,不自己改数据;`moveRows(data, move)` 应用。子行随父行走,没有手柄。
- **手柄**:随行高亮滑动的是一个 grip 图标(`--zx-muted-foreground`,16px,compact 14px,线宽 1.5,离左缘 4px);直接悬停时行自己的手柄按钮接管(foreground,光标 grab);触屏常显。按钮 `tabindex -1`、`aria-label="Drag to move row"`、`aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"`;tooltip "Drag to move" + `Alt`(mac `⌥`)`↑` `↓`。
- **被移动的行**:拖的是选中行 → 所有选中的顶层行一起走(其他页之外的本页选中行都算);否则只走这一行。
- **拖动算法**
  1. 在手柄上主键按下;指针位移(欧氏距离)≥ 4px 开始。
  2. 原位的被移动行(含子行)40% 不透明;合并选中背景不再画这些行;铺全页 `grabbing` 遮罩(不要在根节点上设 cursor 或 pointer-events),其他行不亮。
  3. 生成副本:每个单元格固定为实测宽度,固定列在副本里仍固定且横向滚动位置与表一致,手柄与复选框可见,整体叠 `--zx-active`,80% 不透明,无边框无阴影。多行按原间距排列;总高超过 max(一行高, 视口高 60%) 时改为紧挨着排、被按住的行在最上、裁到该高度,右下角(各 8px)显示 "N rows" 胶囊(foreground 底、background 字、caption)。
  4. 副本 1:1 跟随纵向位移,夹在表身首末行之间。
  5. 落点**不看被夹住的副本**:`y` = 原行顶 + 位移 + 行高/2(不夹)。把表身按顶层行分组(带上各自子行),第一个中心在 `y` 之下的组前面是插入缝,没有则在末尾。结果顺序与原顺序相同时不显示线、松手无事。否则画一条 1px `--zx-accent` 横线,与表同宽,在缝上方 1px。
  6. 距滚动容器(`fill` 时表格视口,否则最近可滚祖先或窗口)上下缘 48px 内自动滚动,720px/s 线性递增,dt 上限 50ms。
  7. 松手:移除副本,回报移动,行用 FLIP `moderate` 从旧位置滑到新位置。`Esc` 或 `pointercancel`:放弃。
- **键盘** `Alt + ↑/↓`:有选中行就移动选中行(与指针指哪无关),否则移动聚焦/指针下的行。选中行一起越过第一个之前(或最后一个之后)的那一行,中间空隙合拢。单次按键 FLIP,高亮(连同手柄、框)跟着行走并由键盘接管,滑动过程中高亮按帧贴住该行;长按时每帧最多一步、不做滑动。
- **排序中**:手柄照常、行照常拖;松手或按键时弹小号 Dialog:标题 "Remove sorting?",正文 "Rows can only be moved while the table isn’t sorted.",按钮 Cancel(ghost)/ Remove sorting。确认后清除排序,行按原始顺序滑回,拖放的那次移动落在所指行旁边(键盘触发的只清排序)。不静默清排序,也不让手柄没反应。

**验证**

- 4px 阈值、选中行成组、子行随行、第一位可放入、无变化不回调 → `dt_row_drag`
- 超高副本与计数胶囊 → `dt_row_drag_many`
- Esc 放回 → `dt_row_drag_escape`
- Alt+↑/↓ 单行与多选、长按节流 → `dt_row_move_keys`
- 排序时的确认对话框 → `dt_row_move_sorted`

### 8. 搜索、筛选与空状态

**搜索**(`DataTableSearch`)

- `column` 指定单列,否则搜所有列。匹配:去首尾空格、忽略大小写的包含;数组值用空格连接。
- `collapsible`(默认):静止时是一个正方形 ghost 图标按钮(36 / 28px,tooltip 为去掉 "…" 的占位文字),点击后宽度弹到 `width`(默认 224px,不超过可用宽)并聚焦;放大镜图标(16 / 14px,muted,离左 10 / 7px)全程不动。输入框无描边,hover 与 focus 时填 `--zx-hover`,文字起点 36 / 28px。
- 空框失焦收起;有内容保持展开。`Esc`:清空、收起、焦点回按钮,且不再冒泡(不让外层对话框收到)。`↓`(无修饰键)进入第一行。
- `type="search"`;`aria-label` = 占位文字去掉省略号;默认占位 "Search…"。

**筛选类型与判定**

| 类型 | 运算符(chip 上的词) | 判定 |
|---|---|---|
| text | is / is not / contains(默认)/ does not contain / starts with / ends with / is empty / is not empty | 忽略大小写与首尾空格;后两个没有输入框;其余空查询不过滤 |
| options | is / is not(选中多个时显示 is any of / is none of) | 单元格任一值命中;未选任何项不过滤 |
| number | from(固定词)`min` to `max` | 闭区间,可只填一端;单元格空或非数字则排除 |
| date | between(默认,闭区间)/ before / after(后两者严格小于/大于) | 按日期(不含时间)比较;没填日期不过滤;单元格无日期则排除 |

- 类型推断顺序:列的 `filter` → 列的 `type` / `options` → 前 500 行的值:全是数字 → number;全是布尔 → options "Yes"/"No";全是 `YYYY-MM-DD` 开头或日期对象 → date;全是字符串且去重后 ≤ 12 且有重复 → options(按字母排序);其余 text。`filterable: false` 不出现。
- **Filter 按钮**(`DataTableFilters`,filter 图标):菜单宽 224px、结束对齐,顶部搜索框 "Filter by…",列出尚无 chip 的可筛选列(带列图标);无匹配 "No columns match";没有可加的列时禁用。选中后该列得到一个空筛选并打开其编辑器,回第 1 页。
- 有筛选且页面上有 chip 行时,按钮变为开关:`aria-label="Filters"`、`aria-pressed`,显示时呈按下态;隐藏时右上角(距上、右各 6px)一个 6px `--zx-accent` 圆点,tooltip `Show 2 filters`,显示时 `Hide filters`。隐藏状态只有用户按这个按钮才通过 `onFiltersHiddenChange` 回报;从表头或菜单新增筛选会把行带回来;筛选清空后隐藏状态复位。

**chip 行**(`DataTableFilterChips`)

- 只在有筛选且未隐藏时存在;可换行,间距 4px,缩进与标题一致。末尾是 + 按钮(同一个可搜索菜单,起始对齐,`aria-label="Add filter"`;所有可筛选列都有 chip 后消失),之后是使用方的操作(如 Save view)。操作不单独把行带出来。
- **行的进出**:高度 0 ↔ 实测值,同时用负的上外边距抵掉堆叠间距,`moderate`,表格平滑下移/上移。首次渲染直接在。行本身不裁剪、不整体淡入。退场时:各项一起淡出 + 模糊 4px(60ms ease-in),60ms 后高度再收(120ms)。减少动态效果:整行 120ms 淡入淡出。
- **chip 进场**:不透明度 0 → 1、模糊 4px → 0、缩放 0.96 → 1(起始缘为原点),`moderate`。随整行一起到来时(如打开保存的视图)延迟 60ms + min(序号 × 40ms, 80ms),+ 按钮比最后一个 chip 再晚 40ms;加到已有行里的不延迟。
- **chip 退场**:原地变为不透明度 0、模糊 4px、缩放 0.96(120ms ease-in),脱离布局流;其余项和 + 从旧位置滑到新位置(`moderate`)。滑动和进场写在两层节点上,不共用一个 transform,且滑动起点在绘制前设好。
- **自动打开编辑器**:新 chip 是 text / number 时输入框自动聚焦;options 的菜单等 chip 落定后打开(150ms + 该项延迟);date 不自动弹日历。一次请求只打开一次:保存的视图带回同一个筛选时 chip 是收起的。

**chip 结构**(像一句话:`Status is any of Active, Invited ×`)

- 外框:1px `--zx-border`,内边距 2px,高为控件高(36 / 28px),圆角 `--zx-radius-control`;内层圆角 sharp 0 / rounded 5px / pill 17px(同心)。只有内部文本框聚焦时描边变 `--zx-foreground` 40%(点过词或值按钮后菜单关闭,不保持加深)。
- 宽度 = 内容实测宽 + 6px,变化时 `moderate`,过程中裁剪。
- 依次:列名(foreground,起始内边距 8 / 6px)、运算符词(muted,左右 4px;有多种选择时是按钮,hover 变 foreground,菜单打开时底 `--zx-active`)、值、×(宽 28 / 24px,muted → hover foreground,tooltip "Remove filter",`aria-label="Remove the {列名} filter"`)。词、值、× 之间一个横向滑动高亮(不处理间隙点击)。内部焦点环 1px。
- 运算符菜单:宽 144px,起始对齐,项首字母大写,当前项勾选。
- text 值:裸输入框,占位 "text",随内容定宽,24–192px。
- number 值:`min` `to` `max` 两个裸数字框,各 16–96px,不显示步进器,`inputmode="decimal"`。
- date 值:ghost DatePicker,可键入,按内容定宽,占位 "any day",填满 chip 内高;between 为范围并带预设 Today、Last 7 days、Last 30 days、This month、Last 3 months、This year。切换运算符时沿用已选日期(单日值 → from → to)。
- options 值:按钮(最宽 224px),未选显示 muted "any";一项显示圆点 + 全名(过长省略);两项及以上显示最多 4 个叠放圆点(重叠 2px)+ `N items`,宽度稳定。点开是宽 192px 的 Dropdown,勾选项背景合并,选中后菜单不关。圆点 7px,取 badge 颜色,gray 用 `--zx-muted-foreground`。
- 任何筛选改动都回第 1 页。

**空状态**

- 表身放 TableEmpty:高度按 `max(1, min(pageSize, 未过滤总行数))` 行占位,分页栏不移动。默认标题 "No results"。
- 有列筛选时,未给 `description` / `action` 则补上 "Remove a filter to see more." 和 ghost compact 按钮 "Clear filter" / "Clear filters"。

**验证**

- 搜索展开/收起/Esc/↓/单列 → `dt_search`
- 各类型各运算符判定 → `dt_filter_predicates`
- 类型推断 → `dt_filter_kind_inference`
- Filter 按钮两种模式与圆点 → `dt_filter_button`
- chip 行进出、交错延迟、自动打开 → `dt_filter_chips_motion`
- chip 各部件与多选摘要 → `dt_filter_chip_parts`
- 空状态高度与清除按钮 → `dt_empty_state`

### 9. 保存的视图

- 视图 = 命名的表状态:`columnFilters`、`search`、`sorting`、`columnVisibility`。存在哪里由使用方决定(`views` + `onViewsChange`)。打开视图 = 写回这些状态并回第 1 页。
- 只有存过至少一个视图才显示标签行;第一个固定标签是"全部"(默认文字 "All",即表最初的状态),永远在最前,不能改名、删除、拖动。
- 标签用常规尺寸的 Tabs,跟随尺寸设置。有标题时单独占标题下一行;没有标题时与 Filter / Columns / 搜索同一行(标签靠左,在自己的份额里横向滚动),第一个视图出现时淡入。行的出现/消失与 chip 行同一套高度过渡。
- **Save view**:ghost 按钮,跟 chip 行的 + 在一起,与 + 同高;仅当当前状态与打开的视图不同(列可见性只比较隐藏了哪些列)时显示。保存得到 "View N" 并立即进入命名。
- **命名**(就地):标签自己的文字变成草稿,标签随输入变宽、推开其他标签;一个与标签同字号字重的裸输入框叠在文字上(名字全选,触屏 16px),除标签底色外没有框和阴影;标签末端 24px 的 × 淡入(`fast`,tooltip "Delete view",hover 变 `--zx-destructive`)。`Enter` 或点别处保存(去空格,空则保留原名),`Esc` 取消,× 删除该视图、回到 All,并给可撤销的提示(撤销放回原位置并打开)。
- 点**已经打开**的标签进入改名;按下那一刻它还没打开的,这次点击只负责打开。
- 名字最宽 192px,超出省略;命名框同宽并可滚动。
- **拖动排序**:位移 4px 开始;原位留空,副本(背景上叠 `--zx-active`,80% 不透明,标签圆角与字体)在标签行范围内跟手;落点是第一个中心在指针右侧的已存标签之前,否则末尾,用 2px `--zx-accent` 竖条(上下各缩 4px)标出;松手后各标签滑到新位置(`moderate`),打开的视图仍是打开的。吞掉这次松手的 click。`Alt + ←/→` 移动聚焦的标签。

**验证**

- 无视图时无标签行;Save view 显隐条件 → `dt_views_save`
- 打开视图恢复状态并回第 1 页 → `dt_views_apply`
- 首次点击只打开,再点改名;Enter/Esc/blur/×/撤销 → `dt_views_rename_delete`
- 拖动与 Alt+←/→ → `dt_views_reorder`

### 10. 可编辑单元格

- 列声明 `editable` 且 DataTable 给了 `onCellEdit` 才可编辑。每次改动(每个按键、每次选择)回调 `{ rowId, row, columnId, value }`,使用方写回数据(子行写进父行的 children)。
- **编辑器看起来就是单元格**:任何状态都没有边框和底色,只有文字光标。控件填满行高,向内边距伸出的量恰好让文字(或第一个标签)起点与本列文字一致:number 10 / 8px,date 8 / 6px,tags 6 / 4px。聚焦时行高不变、内容不移位。输入框在触屏上 16px 字号。
- 整格都是编辑器:点内边距或高行里的空白等同点控件(文本框聚焦且光标到末尾;下拉/日历打开)。光标:文本类 `text`,其余 `pointer`。
- 静止时的样子与激活后像素一致、max-content 宽度不大于控件,指针扫过整表列宽不得变化。每个静止单元格只占一个 tab stop。(Web 端为首屏性能,下拉与控件类编辑器延后挂载:number / tags 在指针进入行时唤醒,select / date 在按下或聚焦时唤醒;指针离开且无焦点无弹层 120ms 后休眠。这是实现优化,行为上不得看出来。)

**编辑器类型**

| `type` | 静止 | 编辑 |
|---|---|---|
| text(单行) | 单行省略文字,整行高可点 | 就地文本域;超宽时浮起(见下) |
| text(`lines: 2` / `wrap`) | 直接是随内容增高的文本域 | 同;`2` 最多两行,超出内部滚动、无滚动条 |
| link | 下划线链接(`--zx-foreground` 30%,偏移 2px,hover 变实,80ms);点文字打开链接(http(s) 开新页),点格内其他处(含右内边距)编辑 | 同 text;`F2` 从链接进入编辑。无协议的值补 `https://` |
| number | 数字(等宽),空时 muted 占位 | Combobox:`options` ∪ 当前值升序;聚焦时全选并列出全部;输入按前缀过滤;任意数字可用(项 "Use 42",逗号按小数点);清空得 null;无匹配 "Type a number";无下拉箭头 |
| date | ghost 日期触发器,占位 "Pick a date" | DatePicker;ISO 字符串仍回写 ISO(保留原时间部分),日期对象回写日期对象;可清空为 null。整列触发器等宽 |
| tags | 标签 chip | 多选 Combobox;默认单行横向滚动、右缘 16px 渐隐,`wrap` 时换行;`creatable` 可新建;无匹配 "No tags match";无下拉箭头 |
| select | 列自己的显示内容(badge 仍是 badge)作整格触发器 | Dropdown,宽 224px、起始对齐,当前项勾选,有 `color` 的项显示 7px 圆点 |

**单行文本浮起状态机**

1. 静止(文字)→ 聚焦:换成文本域,光标到末尾,测文字宽。
2. 文字宽 ≤ 格内宽:原地,高一个行高,不换行。
3. 超出:浮起:相对文字左 −9px、上 −纵向内边距;1px `--zx-border`、`--zx-surface-3` 底、圆角 `--zx-radius-control`;内边距 横 8px、纵 (内边距 − 1px);最小高 = 行盒高;宽 = max(格内宽 + 18, min(上限, ceil(文字宽) + 22)),上限 = min(400, 可视右缘(扣右固定列)到浮框左缘的距离 − 4);超过宽度换行并向下长高。第一行文字位置与原来重合。层级高于下面的行。
4. 编辑期间:锁住表格横向滚动,隐藏行高亮、未勾选的框和手柄。
5. `Enter` 或失焦 → 回到静止。内容随键入已写回。

**通用规则**

- **编辑期间行序冻结**:任一编辑器有焦点或弹层打开时,行顺序和所在页保持不变(值照常更新)。编辑器间交接用计数;失焦 60ms 后再判定(弹层关闭把焦点还给触发器需要时间)。每次放开都用 FLIP 让行归到排序/筛选/分页后的位置,即使焦点已进入另一格(从那格起重新冻结)。
- `Esc`:先关弹层;再按把焦点移到所在行(行可聚焦时),值保留,事件在捕获阶段拦下(不清空 Combobox,不清除选择,不传给页面)。`Enter` 同样结束文本框。
- 聚焦或按下编辑器时(按在标签的 × 上除外),先把整格横向滚进可视区,避开仍可滚动一侧的 48px 渐隐带,滚最少的量。弹层以表格框为碰撞边界(留 4px)。弹层打开时表格横向滚动则按 Esc 关闭它(自动滚入后 400ms 内不算)。
- 格内焦点环内侧绘制;浮起或有弹层的行层级提高。

**验证**

- 各类型回写值 → `dt_edit_commit`
- 静止与激活态像素一致、扫过不改列宽 → `dt_edit_rest_identical`
- 整格点击打开对应控件 → `dt_edit_cell_press`
- 文本浮起的几何与上限 → `dt_edit_text_raised`
- 编辑中排序列不换位,离开后 FLIP 归位 → `dt_edit_holds_order`
- Esc 两级、Enter、F2 → `dt_edit_keys`
- 半露单元格先滚入、横滚关闭弹层 → `dt_edit_reveal`

### 11. 子行

- `getSubRows` 提供子行。分页只数父行;搜索命中子行时保留父行。选中父行连同子行。
- 首个数据列带 chevron:24×24 ghost 按钮(14px chevron-right,线宽 1.5,muted;hover `--zx-hover` 底 + foreground,80ms;圆角 4px,sharp 1px),不是 tab stop;展开时转 90°,160ms,缓动 `cubic-bezier(0.22, 1, 0.36, 1)`,用 transform(子行在同一帧挂载,不能依赖主线程逐帧驱动)。tooltip `Expand 5` / `Collapse 5`;`aria-label="Expand 5 sub-rows"`(1 时单数),`aria-expanded`。
- 子行**不缩进**:没有子项的行保留同宽占位,文字与父行对齐;chevron 与文字间 4px。顶对齐时 chevron 放在首行行高的槽里。
- **引导线**:展开后从 chevron 下方 6px 起,穿过所有后代行,1px `--zx-border`,位于 chevron 槽正中(该列起始内边距 + 11.5px;起始内边距 default 12、compact 10、紧随选择列时 8)。最后一个子行的线离底 8px 收住。带自己 chevron 的子行:线在它上方 6px 断开,下方 6px 接上。展开组内部没有行分隔线(组末行保留),不给子行加底色。
- **列宽**:折叠行的子行名称也参与量宽(见第 4 章),展开不引起换行或截断。
- **展开动画**(120ms,`cubic-bezier(0.23, 1, 0.32, 1)`):
  - 下方已有的行从旧位置平移到新位置;它们上面的选中背景同步平移;
  - 新出现的行自上而下按各自在新块里的比例依次揭开(裁剪从下往上退掉 + 不透明度 0 → 1);
  - 收起时用被移除行的静态副本原地自下而上裁掉并淡出,结束后删除;
  - 表格容器高度同步过渡(`fill` 除外);
  - 分隔线开关当帧生效,不走 80ms。
  连续快速开合:丢掉上一个副本,从当前状态重来。高亮与合并背景用 `snapKey` 当帧到位。减少动态效果:全部当帧。
- 键盘(焦点在行上):`→` 收起态展开,展开态进入第一个子行;`←` 展开态收起,否则回父行。`Enter` / `Space` 在行没有其他默认动作时开合。

**验证**

- 分页只数父行、子行匹配保留父行 → `dt_subrows_model`
- chevron、tooltip、ARIA → `dt_expand_toggle`
- 引导线几何(含嵌套) → `dt_subrow_guides`
- →/← 行为 → `dt_expand_keys`
- 快速开合后无残留副本 → `dt_expand_interrupt`
- 揭开与收起观感 → 人工

### 12. 加载

- `loading`:表身换成 `loadingRows`(默认每页行数)行骨架,与真实行同高。每格:选择列一个 16 / 14px 方块(圆角 5 / 4,sharp 0);其他数据格一条高 10px 的条(圆角 sharp 1 / rounded 3 / pill 满),宽度按 `[72,56,88,64,48,80,60][(行×3+列) % 7]` %;手柄列和操作列留空。填充 `--zx-hover`。
- **节奏**:先等 160ms(快的请求看不到骨架),250ms ease-in-out 淡入;410ms 起按 2s `cubic-bezier(0.4, 0, 0.6, 1)` 在不透明度 1 ↔ 0.5 间脉动。
- **换成数据**:每个新单元格上覆盖一份立即可见、不脉动的骨架,120ms ease-in 淡出;同时内容在真实布局里 160ms ease-out 淡入。没有空白格,行高不变。覆盖层约 400ms 后移除。
- 表格 `aria-busy="true"`;骨架行 `aria-hidden`。行以记录 id 为 key,格内状态跟着记录走。
- 文字放在承担截断的块里(只裁横向);功能列不包裹,避免裁掉点击区。

**验证**

- 160ms 内结束的加载不出现骨架 → `dt_loading_delay`
- 切换时无空白格、行高不变 → `dt_loading_swap`
- `aria-busy` → `dt_loading_aria`

### 13. 行操作与选择栏

**行菜单**

- `rowActionsColumn(items)`:每行一个 ⋯(ghost,28×28,`aria-label="Row actions"`),菜单宽 224px、结束对齐。`items(row)` 返回 `{ label, icon?, destructive?, disabled?, onSelect }` 列表。
- 同一份菜单也是行的右键菜单(在指针处打开),以及聚焦行上 `Shift + F10` / `ContextMenu` 键。菜单打开期间该行单元格保持 `--zx-hover`(首末格圆角,固定格同样),不改变选择。
- 危险项(Delete、Remove):标签和图标 `--zx-destructive`,静止 80%、高亮时 100%。删除后给带 Undo 的提示。
- 表格打开的所有菜单(表头、Filter、Columns、⋯、右键、chip 的词和值、select 单元格)下面铺一层透明遮罩:其他东西不亮,按遮罩即关闭菜单。

**选择栏**(`DataTableSelectionBar`)

- 任一页有选中行且表格在视口内(视口底部 64px 不算)时出现。挂到页面根上,不占布局。
- 位置:水平居中于表格可见框;底边距窗口底 20px;表格底边进入视口后改为距表格底边 20px。滚动、尺寸变化时直接改节点,不重新渲染。层级 `--zx-z-sticky`,若表格祖先层级更高(对话框里)则取其最大值 + 1。
- 表面比所在面高 2 级、阴影 3 级(不反色);圆角 sharp 1 / rounded 12 / pill 全圆;内边距 4px,起始内边距 20px(compact 18px),项间 4px,单行不换行。`role="toolbar"`,`aria-label="Selected rows"`。
- 内容:`N selected`(foreground,等宽数字);ghost "Actions" 按钮带 ⌘K / Ctrl K 键帽(与文字再隔 4px,按钮与计数再隔 4px,结束内边距 12 / 8px),没有 `actions` 时省略;ghost × 图标按钮,`aria-label="Clear selection"`,tooltip 带 `Esc` 键帽。子行随父行选中时只数父行。
- 进场:上移 8px → 0、缩放 0.96 → 1(原点在底边中点)、模糊 4px → 0(`moderate`),不透明度 120ms ease-out;退场反向 120ms ease-in。整体一个物体,内部不交错。退场期间保留最后的数字。
- **数字滚动**:只有变化的位滚动,数量增加时旧字向上走、新字从下 0.5em 进,减少反向;同时不透明度与 2px 模糊,`moderate`;按从个位起的位置对应。位数变化时数字框宽度弹到新值。滚动数字 `aria-hidden`,另给读屏一份纯文本,区域 `aria-live="polite"`。
- **键**:`⌘K`(`shortcut`,可为 null)只在有选中行时绑定,打开 CommandMenuDialog:标题 "Selection actions",描述 "Actions for the 3 selected rows.",占位 "Act on 3 rows…",空 "No action matches.",带底栏。焦点在栏内且菜单关闭时 `Esc` 清除选择。
- 对话框关闭后:鼠标打开的,焦点不回到 Actions 按钮,而是回表格当前的 tab stop 行;键盘打开的回到按钮。

**验证**

- ⋯、右键、Shift+F10 打开同一菜单,行保持高亮 → `dt_row_menu`
- 选择栏出现条件与两种定位 → `dt_selection_bar_placement`
- 进退场、数字滚动、减少动态效果 → `dt_selection_bar_motion`
- ⌘K 只在有选中时生效;焦点归还 → `dt_selection_bar_keys`

### 14. 性能

- **不做虚拟化**:靠分页控制行数。一页超过 30 行且是新出现的行时分批挂载:先 30 行,之后每帧以可打断的方式再加 30;已在屏上的行总是渲染,所以排序、搜索、编辑不分批。未挂载部分用一个占位行顶着(剩余行数 × 已挂载行的平均高),滚动条与分页不跳。列宽按第一批量。加载结束后数据落地用低优先级更新。原生目标若自带列表虚拟化,只有在高亮、合并背景、动画、键盘行为完全一致时才能用。
- 行按记录比较(同 id、同原始对象、同序号与父级、子行对象相同),一次编辑/移动/删除只重绘改动的行;行外壳与单元格分开缓存,换位只动外壳。`columns` 必须稳定。
- 方向键移动焦点不重绘任何行;Shift + 方向键只重绘受影响的行。
- 长按会改数据的键(撤销、重做、Alt + 方向键)每帧一步,来不及画的重复事件丢弃。
- 不在逐帧回调里读布局;不在根节点或大容器上临时设继承属性(cursor、pointer-events、user-select)。

**验证**

- 100 行页首帧只挂 30 行,总高稳定 → `dt_progressive_mount`
- 编辑一格只重绘一行;移动焦点零重绘 → `dt_redraw_counts`

### 15. 撤销

- `useUndoableRows(initial, { getId, limit = 100 })`:数据以快照保存,每次改动是一个带标签的步骤(`edit` / `remove` / `insert` / `apply`),新改动清空重做栈,最多保留 100 步。同一行同一组字段 1 秒内的连续改动合并为一步(撤销一个词,不是一个字母)。默认标签 "Edited a row"、"Deleted 3 rows"、"Added 1 row"。
- `stepCount` 计入被裁掉的步数,改动前读它,之后 `undoTo(它)` 就回到改动前(提示里的 Undo 用这个)。
- `onUndo` / `onRedo`:`⌘Z` / `Ctrl+Z` 撤销;`⇧⌘Z` / `Ctrl+Shift+Z` / `Ctrl+Y` 重做。监听在表上;焦点落回页面本体时,最后用过(按下或聚焦过)的那张表仍响应。输入框里不拦(编辑器保留自己的撤销)。
- 全部删光时空状态应说明并提供 Undo(例:标题 "No components left"),而不是搜索式的"无匹配"。

**验证**

- 合并、上限、`undoTo` → `dt_undo_history`
- 快捷键作用域与输入框豁免 → `dt_undo_keys`

## 边界

### 键盘总表

| 位置 | 按键 | 动作 |
|---|---|---|
| 行 / 指针下的行 | `↑` `↓` | 上一行 / 下一行 |
| 行 / 指针下的行 | `Home` `End` | 本页首行 / 末行 |
| 搜索框、表头 | `↓` | 进入第一行 |
| 行、行内复选框 | `X`、`Enter` | 切换选中 |
| 行 | `Space` | 打开(`onRowClick`),否则切换选中 |
| 行 | `Enter`(无选择列) | 打开 |
| 行 | `Shift + ↑/↓` | 扩大/缩小范围 |
| 表内 | `⌘A` / `Ctrl+A` | 全选(所有页) |
| 表内、选择栏 | `Esc` | 清除选择 |
| 页面(有选中时) | `⌘K` / `Ctrl+K` | 选择操作菜单 |
| 表头框 | `Space`、`Enter` | 全选/全不选 |
| 可展开行 | `→` | 展开,再按进入子行 |
| 可展开行 | `←` | 收起,或回父行 |
| 可展开行(无选择、无点击) | `Enter`、`Space` | 开合 |
| 行 | `Shift + F10`、`ContextMenu` | 行菜单 |
| 行 / 指针下的行 | `Alt + ↑/↓` | 移动行(选中的或当前的) |
| 拖行中 | `Esc` | 放回 |
| 表头 | `Enter`、`Space` | 打开列菜单 |
| 表头 | `Shift + Enter` | 多列排序循环 |
| 表头 | `Alt + ←/→` | 移动列 |
| 列宽抓取条 | `←` `→` | ∓16px |
| Columns 菜单项 | `Alt + ↑/↓` | 调整列顺序 |
| 视图标签 | `Alt + ←/→` | 移动视图 |
| 搜索框 | `Esc` | 清空并收起 |
| 编辑器 | `Enter`、`Esc` | 结束编辑,保留输入 |
| 链接单元格 | `F2` | 编辑链接 |
| 表内 | `⌘Z` / `⇧⌘Z` / `Ctrl+Y` | 撤销 / 重做 |

mac 上 `Alt` 显示为 `⌥`,`⌘` 在其他系统为 `Ctrl`。

### ARIA

- 只读表(行不可聚焦):原生 `table` 语义。
- 行可聚焦的表:`role="grid"`(有子行时 `treegrid`),行是焦点单位;有选择列时 `aria-multiselectable="true"`,行带 `aria-selected`;子行带 `aria-level`、`aria-expanded`(可展开的行)、`aria-posinset`、`aria-setsize`;分页时 `aria-rowcount` 为过滤后总数 + 表头,每行 `aria-rowindex` 为跨页序号。
- 表头 `columnheader` + `aria-sort`;有菜单的表头按钮 `aria-haspopup="menu"`、`aria-expanded`;可展开按钮、手柄、复选框、⋯、分页、清除选择按第 2–13 章给出的 `aria-label`。
- 高亮、背景层、拖动副本、落点线、随行标记一律 `aria-hidden` 且不可聚焦。
- 表格接受可访问名称(标题或 `aria-label`)。

### 触屏

- 无悬停高亮;复选框与手柄常显,随行标记不画。
- tooltip 不出现;长按行打开行菜单(时长同 ContextMenu)。
- 选择格可拖选(10px 阈值),因此在该列上滑动不会滚动页面;可移动的表头、手柄、列宽条同样 `touch-action: none`。
- 编辑器一次点按即激活对应控件;输入框 16px 防止 iOS 缩放。
- 横向滚动用系统惯性滚动;固定列照常。

### RTL

- 全部用逻辑方向:列从右到左,"左固定"即起始侧固定,操作列固定在结束侧;渐隐、边线、缩进、手柄与复选框位置、chip 排列、分页随之镜像;上一页/下一页图标镜像。
- chevron 未展开时指向结束方向(左),展开转向下。
- 列宽抓取条在结束缘,向左拖变宽;其上 `←` 加宽、`→` 收窄。
- 方向键按视觉方向:`←` 展开、`→` 收起;表头和标签上 `Alt + ←/→` 向箭头所指方向移动。
- 落点与拖动计算用实际几何,不假定左小右大的序号关系。
- 数字、日期按本地格式显示,筛选和排序用原值。

### 减少动态效果

保留淡入淡出与颜色过渡;去掉一切位移、缩放、旋转、模糊和尺寸过渡:高亮与合并背景直接到位,FLIP 与子行动画跳过,搜索框和 chip 宽度当帧变化,chip 行只淡入淡出,选择栏只淡入淡出,数字直接替换,排序箭头只淡入淡出。功能不变。

### 其他

- 快速操作:所有弹簧从当前位置改道;菜单、chip、子行、选择栏反复开合以最后一次输入为准,无残留节点。
- 动画期间不屏蔽输入,不靠定时器等动画结束。
- 禁用:不可选的行复选框禁用(不进范围和全选);到头的翻页、移动列菜单项禁用;无可加筛选时 Filter 禁用。
- 内容过长:见第 2 章;表比容器宽时横向滚动,固定列保持可见。
- 数据为空、只有一页、没有选择列、没有任何可操作能力时,对应部件各自隐藏或禁用,布局不跳。

## 验证

各章末尾列出了细节对应的测试。跨章节的边界:

- 键盘总表逐项 → `dt_keyboard_map`
- ARIA 角色与属性 → `dt_aria_grid`
- 触屏:无高亮、控件常显、拖选阈值 → `dt_touch`
- RTL 镜像与方向键 → `dt_rtl`
- 减少动态效果下无位移缩放、功能一致 → `dt_reduced_motion`
- 100ms 内连续开合菜单/子行/chip 5 次,状态正确无残留 → `dt_rapid_toggle`
- 手感(与 Menu、Table 并排,1 倍与 1/10 速度) → 人工
