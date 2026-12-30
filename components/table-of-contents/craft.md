# Table of Contents

参照:`Menu`(展开后的列表高亮)与 `Dialog`(进退场);不同之处:闭合态是一列短线,展开是整块按比例放大;当前章节是一个沿轨道滑动、带拖尾的标记。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停(闭合轨道) | `Presence`,停 100ms 后展开 | `moderate` | 淡入 |
| 悬停(展开列表) | `Highlight` | `fast` | 不滑动 |
| 按压 | 无(链接点下即跳转) | 无 | 无 |
| 焦点(键盘) | 打开列表;高亮跟焦点走 | `fast` | 同左 |
| 选中(当前章节) | `Indicator`:标记沿轨道滑动 | 头部 `fast`,尾部指数追赶(M3) | 直接到位 |
| 打开 | `Presence`:整块由轨道比例放大 | `moderate` | 原尺寸原位淡入 160ms |
| 关闭 | `Presence`:缩回轨道 | `exit-moderate`(120ms) | 淡出 120ms 后归位 |
| 内容切换(标签字重) | 字重过渡 | `fast` | 不变 |
| 布局变化(标题增删、视口变化) | 无,直接到位 | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 结构

- A1 `TableOfContents` 渲染 `<nav aria-label="Table of contents">`,内含一个绝对定位面板:表面层(卡片背景)、高亮、`<ul>` 列表。每项是一个链接,链接里同时有短线(bar,`aria-hidden`)和标签:短线就是缩小画的链接,所以轨道闭合时 Tab 与读屏也能到达每个章节,悬停不挂载也不卸载任何节点。`items` 为空时不渲染。
- A2 放在页边距里:示例用 `fixed/absolute`、距侧边 24px、垂直居中。

### 尺寸

- S1 闭合轨道宽 16px(最长短线的长度),高度见 R1;指针可命中区四周各外扩 8px。
- S2 default / compact:行高 28 / 24,轨道上两线间距(pitch)10 / 8,行左右内边距 8 / 6,每级缩进 12 / 10,行间距 2,面板内边距 4。
- S3 短线高 2px、全圆角;1、2、3 级长 16、12、6px;贴轨道外缘(`side` 那一侧)对齐,垂直居中于自己的行线。
- S4 面板宽按内容,最小 128px,最大 `min(280px, 100vw - 32px)`;向正文一侧展开,横向超出轨道一个「面板内边距 + 行内边距」,使短线起点与标签起点在同一条线上。
- S5 展开面板是弹层:表面级别 = 页面 + 2,阴影固定 `shadow-3`;圆角封顶 rounded(容器 12、行 8;pill 设置下也一样;sharp 为 1)。
- S6 标签 role `body`(13/20,compact 12/18),单行截断,两侧轨道都左对齐。颜色 `muted-foreground`;高亮落上、是当前项、键盘聚焦时 `foreground`。当前项 `fw-semibold`,其余 `fw-normal`;叠一份不可见 semibold 副本预留宽度。
- S7 短线颜色:当前项 `foreground` 100%,其余 `foreground` 25%;长度不随选中改变(长度一变轨道轮廓就在动,只靠深浅就能看出)。
- S8 层级:闭合时 `z-sticky`,展开时 `z-popover`;z 写在 nav 上。

### 展开与收起

- O1 鼠标停在轨道上 100ms 后展开(只是穿过页边距不打开);离开 150ms 后收起(与 Dropdown 悬停延迟相同);键盘焦点在内时不因指针离开而收起。
- O2 点击或轻触轨道立即展开(不等 100ms);在别处按下立即收起。
- O3 整个开合是一个 0→1 的量(spread),所有部件从它读自己的缩放与位置;中途反向从当前帧继续。
- O4 闭合比例 = pitch / (行高 + 2)(default 1/3)。闭合时列表按此比例画,每行中心落在自己短线的行线上;展开时卡片、行、文字整体放大到 1,没有任何行单独长大。
- O5 列表在 spread 达到 0.3 时已完全可见(此时尺寸仍接近轨道);短线在 spread 0.12 前淡完且停在各自行线上不跟着走,清晰的列表里不会残留短线。
- O6 展开锚点:指针所指那一行留在它短线的行线上,列表从它长出,指到什么就点到什么;然后把列表拉回可见区域内(滚动容器与窗口的交集),四周留 8px。指针打开时,指针下那一行当帧点亮。
- O7 指针高度到行号:`floor((指针相对轨道顶 + 轨道滚动量) / pitch)`,夹在首末之间。
- O8 列表比可见区域高时:面板限高为可用高度,内部滚动,带上下渐隐(48px)、隐藏滚动条、`overscroll-behavior:contain`;打开时滚到让被指行留在原线上;关闭时滚动归零但用位移补偿,收回过程中保持裁剪,不闪出滚出去的行。放大过程中每个标签按视口裁剪,文字永远不超出卡片。
- O9 点击链接后立即收起,且指针仍停在轨道(含 8px 外扩)上时不重新打开;指针离开过一次(哪怕只是移到列表原来的位置旁边)再回来,照常打开;点轨道也立即打开。

### 长轨道

- R1 轨道高 = min(项数 × pitch, max(可视高度 − 48, 4 × pitch))。可视高度取滚动容器的 `clientHeight`,无容器时取窗口高。
- R2 超出时轨道是一扇窗:滚动量让标记头部居中(取整像素,线保持锐利);还有内容的那一端短线在 32px 内淡出。

### 当前章节与标记

- M1 自动追踪:每帧最多一次,按顺序看每个标题,顶边到达「容器顶 + 落点」即算进入,取最后一个进入的;一个都没有时是第一项。落点 = 标题的 `scroll-margin-top`,未设时 24px。滚到底部(内容可滚动且余量 ≤1px)时一定是最后一项。初值为第一项。
- M2 滚动容器 = 第一个标题最近的、`overflow-y` 可滚且内容超出的祖先,否则窗口;内容、容器、窗口尺寸变化时重新查找。只响应会移动这些标题的滚动(文档或其祖先),列表自身和代码块的滚动忽略。
- M3 标记是一个整体:头部用 `enter-fast` 弹簧奔向当前项(中途改目标保持速度);尾部每帧向「上一帧头部位置」指数靠拢,时间常数 = `moderate` 时长的 1/4(40ms),单帧最多按 32ms 计。头尾之间的短线都画成深色,头尾外 1 格内按距离插值。慢滚时一根交给下一根;快滚时拉长盖过途经的每根,即使掉帧每根也至少亮一次。停稳条件:头部静止且差距 < 0.01。
- M4 标记数值直接驱动短线透明度,不经框架重渲染,滚动同帧就动。没有当前项时标记移出轨道;从无到有、从有到无都直接到位。
- M5 受控 `activeId`:以它为准,`null` 不标任何项;同时给了 `onActiveChange` 才继续追踪滚动并回报。不受控时点击或滚动改变当前项都会调用 `onActiveChange`。

### 点击跳转

- J1 带 `Ctrl`/`Meta`/`Shift`/`Alt` 或非左键的点击交给浏览器。否则阻止默认行为,立即选中该项,平滑滚动到「标题顶 − 落点」。
- J2 这次滚动结束前追踪暂停(否则标记把沿途每节走一遍):以 `scrollend` 为准,另有 1000ms 兜底;不支持 `scrollend` 时为 150ms 无滚动事件。之后下一次滚动重新读取,所以靠近末尾、到不了顶部的节保留点击给的标记。
- J3 页面级滚动时用 `replaceState` 把地址改成 `#id`(不新增历史);滚动的是某个内部容器时不改地址。
- J4 键盘触发的点击(点击计数 0)同时把焦点交给目标标题:无 `tabindex` 的标题临时加 `-1`、失焦移除,不画焦点框;可编辑文档里改为把光标放到标题开头。

### 键盘与提示

- K1 `Tab` 经过全部链接;键盘焦点落到链接时围绕它展开。展开的行以高亮作焦点指示,不画 ring;闭合态下聚焦项的短线变 `focus-ring` 色。
- K2 `ArrowUp` / `ArrowDown` 在链接间移动(到端点停住,不循环),`Home` / `End` 到首末;`Escape` 收起并保留焦点;焦点移出且指针不在上面时收起。
- K3 标签被截断且列表展开时,悬停或聚焦用 `Tooltip` 显示全名:出现在正文一侧(左轨道在右),气泡不可悬停。

### 从内容读取标题

- U1 `useHeadings(container, selector = "h2, h3")`(Web;Vue composable、Svelte、Solid 同名):列出有 `id` 且有文字的标题,重复 `id` 只取第一个;级别以找到的最高级为 1,最多 3;内容增删改时更新,结果没变时不触发更新。
- U2 原生目标没有 DOM:用 `TableOfContentsAnchor` 包住每个标题位置,组件从外层滚动容器读取它们的位置,M1、M2、J1 的规则相同(落点 24px)。

## 边界

- E1 指针快速进出:不足 100ms 不打开;150ms 内回来保持打开。
- E2 开合中途反向,位置连续。
- E3 触屏:点轨道展开(不按指针行点亮),再点链接跳转并收起;点别处收起。
- E4 ARIA:当前链接 `aria-current="location"`。
- E5 RTL:`side` 是物理侧;标签对齐与缩进随文字方向。
- E6 减少动态效果:不缩放不位移,列表原位淡入淡出,标记直接到位,跳转瞬时滚动。
- E7 祖先有缩放:矩形是绘制像素,位移用布局像素,所有距离按缩放比换算。
- E8 只有一项:一根短线,行为不变。

## 验证

- A1 → `toc_links_present_when_closed`、`toc_empty_renders_nothing`
- A2 → 人工
- S1–S4 → `toc_geometry_by_size`
- S5 → `toc_panel_surface_and_radius`
- S6、S7 → `toc_text_and_bar_tones`
- S8 → `toc_z_by_state`
- O1、O2 → `toc_open_close_timing`
- O3 → `toc_reverse_continuous`
- O4、O5 → `toc_spread_samples`
- O6、O7 → `toc_opens_around_pointed_row`
- O8 → `toc_tall_list_scrolls`
- O9 → `toc_pick_holds_closed`
- R1、R2 → `toc_cut_rail_window`
- M1 → `toc_active_section`
- M2 → `toc_scroller_detection`
- M3 → `toc_mark_visits_every_bar`
- M4 → `toc_mark_without_rerender`
- M5 → `toc_controlled_active`
- J1 → `toc_click_scrolls_and_selects`
- J2 → `toc_spy_locked_during_click_scroll`
- J3 → `toc_hash_only_for_window`
- J4 → `toc_keyboard_click_focuses_heading`
- K1、K2 → `toc_keyboard`
- K3 → `toc_cut_label_tooltip`
- U1 → `toc_use_headings`
- U2 → `toc_native_anchors`
- E1 → `toc_hover_intent`
- E2 → `toc_reverse_continuous`
- E3 → `toc_touch`
- E4 → `toc_aria_current`
- E5 → 人工
- E6 → `toc_reduced_motion`
- E7 → `toc_scaled_ancestor`
- E8 → `toc_single_item`
