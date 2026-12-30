# Breadcrumb

参照:`Menu`(整组一个高亮);不同之处:项之间无缝、当前页也亮、点缝不转发,分隔符在项内部,菜单步骤的 chevron 会转向。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | `Highlight`(整条一个);文字变 `foreground` | `fast` | 高亮不滑动 |
| 按压 | 无(链接与菜单触发,点下即响应) | 无 | 无 |
| 焦点 | 1px ring,无动画 | 无 | 无 |
| 选中(当前页) | 无 | 无 | 无 |
| 打开与关闭(步骤菜单) | 由 Dropdown 负责;chevron 转 90° | 150ms ease-out | chevron 不过渡 |
| 内容切换(菜单里换步骤) | 无,文字直接换 | 无 | 无 |
| 布局变化(溢出折叠、展开全路径) | 无,绘制前直接到位 | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 结构

- A1 `Breadcrumb`(`<nav aria-label="Breadcrumb">`,高亮范围)> `BreadcrumbList`(`<ol>`,单行不换行)> `BreadcrumbItem`(`<li>`)> 一个 crumb:`BreadcrumbLink`(`<a>`)、`BreadcrumbButton`(`<button type="button">`,开菜单或就地展开)或 `BreadcrumbPage`(当前页)。`BreadcrumbEllipsis` 放在 `BreadcrumbButton` 里代表折叠的中间段。
- A2 可点目标与当前页按 DOM 顺序登记到同一个高亮范围,不需要 index;下拉菜单的弹层挂在 nav 外,不参与。

### 尺寸与颜色

- S1 crumb 高 28px(compact 24),左右内边距 8(compact 6),图标与文字间距 6(compact 4),圆角 `radius-item`;item 之间间距 0。
- S2 带分隔符且不是末项的 crumb,行尾内边距减到 6(compact 4):chevron 字形自带边距。
- S3 文字 role `body`(13/20,compact 12/18),字重一律 `fw-normal`:当前页靠颜色区分,不靠字重。
- S4 链接与按钮静止 `muted-foreground`;高亮落在其上、自己的菜单打开(仅带 `aria-haspopup` 的元素)、键盘聚焦时 `foreground`,过渡 `enter-fast`。当前页恒为 `foreground`。
- S5 图标 16px(compact 14),不缩小。只有图标的链接要给可访问名称。
- S6 键盘焦点:1px `focus-ring`。
- S7 禁用按钮:50% 不透明,不接收指针,不亮。

### 分隔符

- C1 分隔符是每个 crumb 的尾部子元素(`aria-hidden`),属于 crumb,所以高亮盖住它、crumb 之间没有死区。末个 item 里的分隔符隐藏。
- C2 默认是 chevron-right,14px(compact 12),`muted-foreground`。
- C3 开菜单的步骤(`aria-haspopup`):高亮落上、键盘聚焦、菜单打开时 chevron 顺时针转 90° 指向下,150ms ease-out;普通链接不转。这样步骤不需要第二个箭头。
- C4 `separator` 传节点则替换字形(如 `/`),不旋转;传 `null` 去掉分隔符,此时不做 S2 的内边距缩减。

### 高亮

- H1 整个 nav 一个 `Highlight`,`hover` 底,`radius-item`,二维命中;crumb 相贴,高亮沿路径连续滑动,当前页同样会亮。
- H2 点击不做缝隙转发(没有缝;换行外的空白不该触发导航)。

### 宽度与截断

- W1 链接与按钮最宽 192px(12rem;compact 160px),超出以省略号截断;短步骤永远不截。使用者可用 class 改上限。
- W2 只有当前页所在的 item 会收缩,占剩余空间并在原地截断;其他 item 保持宽度,整条永远一行。
- W3 文字子节点包在单独的截断元素里(flex 里的裸文本节点无法出省略号),图标保持原样。
- W4 被截断的 crumb 用 `Tooltip`(下方)显示全名。是否截断在指针进入或键盘聚焦那一刻读取(`scrollWidth > clientWidth + 0.5`);放得下时强制关闭;自己的菜单打开时也强制关闭,不叠在菜单上。

### 溢出折叠

- O1 给 `BreadcrumbList` 传 `count`(完整路径步数,含当前页)和 `onHiddenChange` 即启用。组件回报应隐藏的步数 `hidden`;使用者渲染:第 0 步、一个省略号(代表第 1 到 `hidden` 步)、其余步骤。
- O2 只从第二步起隐藏;第一步、最后一个链接与当前页始终保留,最多隐藏 `count - 3` 步;再放不下则当前页截断。
- O3 算法:每步宽度按下标缓存(当前页要把被截掉的部分加回去);可用宽度 = nav 的 `clientWidth`;总宽超出时,总宽加上省略号宽(未画过时按 44px)后,从第 1 步起逐个减去直到放得下。隐藏步的宽度用上次显示时的值,所以放得下就立即回来。
- O4 在绘制前计算并应用,不闪;nav 尺寸变化时重算。nav 必须有确定宽度(块级默认即可;在 flex 行里给 `flex:1; min-width:0`,否则按内容撑开,永远不溢出)。
- O5 不传 `count` 时不测量,回报 0。

### 菜单与省略号

- M1 步骤菜单用 Dropdown;文档默认悬停打开(指针停 100ms,离开 150ms 后关,跨缝不断;点击固定打开),不开 `openOnHover` 则仅点击。
- M2 菜单宽度按内容,最小为 `max(8rem, 触发器宽)`,不用下拉默认的 288px;单选步骤用 checked 项,8rem 保证勾有位置。
- M3 省略号是 more-horizontal 图标 16(compact 14)加视觉隐藏的 "More"。按钮只含省略号且未给 `label` 时名称为 "Show hidden steps";建议写数量 "Show 3 hidden steps"。
- M4 折叠内容只用一种方式预览:悬停即开菜单时不加 tooltip;仅点击开菜单时给 tooltip "3 hidden steps"(下方),菜单打开时关闭。
- M5 就地展开(另一种用法):省略号按钮点击后渲染完整路径,焦点移到第一个展开出来的链接。

## 边界

- E1 指针快速划过:任意时刻最多一个高亮;离开 nav 熄灭。
- E2 键盘:`Tab` 依次经过链接与按钮(不做 roving),`Enter` 跟随链接,`Enter` / `Space` 触发按钮;当前页不可聚焦。
- E3 触屏:无悬停高亮与 tooltip;菜单点击打开,chevron 在打开时转向。
- E4 ARIA:当前页 `role="link"`、`aria-disabled="true"`、`aria-current="page"`;分隔符 `aria-hidden`;省略号图标无语义。
- E5 RTL:顺序从右到左,chevron 水平镜像指向左,菜单步骤逆时针转 90° 指向下。
- E6 只有两步:不折叠;一步:无分隔符。
- E7 框架路由链接:`asChild` 把样式与行为合并到子元素;修饰键点击交给浏览器。
- E8 减少动态效果:高亮不滑动、chevron 直接换向。

## 验证

- A1 → `breadcrumb_semantics`
- A2 → `breadcrumb_scope_by_dom_order`
- S1、S2 → `breadcrumb_crumb_geometry`
- S3、S4 → `breadcrumb_text_colors`
- S5 → `breadcrumb_icon_size`
- S6 → `breadcrumb_focus_ring`
- S7 → `breadcrumb_disabled`
- C1 → `breadcrumb_separator_hidden_on_last`
- C2 → `breadcrumb_separator_size`
- C3 → `breadcrumb_menu_chevron_turns`
- C4 → `breadcrumb_custom_and_null_separator`
- H1 → `breadcrumb_highlight_flush`
- H2 → `breadcrumb_no_gap_click`
- W1、W2 → `breadcrumb_truncation_one_row`
- W3 → `breadcrumb_icon_with_truncated_label`
- W4 → `breadcrumb_tooltip_only_when_cut`
- O1、O2 → `breadcrumb_collapse_keeps_ends`
- O3 → `breadcrumb_collapse_restores_on_widen`
- O4 → `breadcrumb_collapse_before_paint`
- O5 → `breadcrumb_no_count_no_collapse`
- M1 → `breadcrumb_menu_hover_and_click`
- M2 → `breadcrumb_menu_width`
- M3 → `breadcrumb_ellipsis_name`
- M4 → `breadcrumb_ellipsis_tooltip_or_menu`
- M5 → `breadcrumb_expand_focus`
- E1 → `breadcrumb_sweep`
- E2 → `breadcrumb_keyboard`
- E3 → `breadcrumb_touch`
- E4 → `breadcrumb_aria`
- E5 → `breadcrumb_rtl`
- E6 → `breadcrumb_short_trails`
- E7 → `breadcrumb_as_child_link`
- E8 → `breadcrumb_reduced_motion`
