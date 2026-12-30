# Sidebar

参照:`Dialog`(抽屉与 peek 的进出场)、`Menu`(整组一个高亮)、`Accordion`(实测高度折叠);不同之处:整列宽度用 `slow` 档,可拖动改宽与拖到收起,没有只剩图标的收起态(收起就是整列消失)。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停(菜单行) | `Highlight`(每个 `SidebarMenu` 一个);文字、图标变深变粗 | `fast` | 高亮不滑动 |
| 悬停(拖动条、窄边条) | 1px 线淡入 | 80ms 颜色过渡 | 不变 |
| 按压 | 菜单行无(点下即切换);图标按钮走 `Press` | `fast` | 不变 |
| 焦点(菜单行) | 一个 ring 在行间移动 | `fast`,淡出 `exit-fast` | ring 直接到位 |
| 选中(当前行) | 选中底 `Indicator` 滑到新行;文字变 semibold | `moderate`;消失 `exit-moderate` | 直接到位 |
| 打开(桌面展开) | 列宽 `0→width`,面板平移滑入 | `slow` | 直接到位 |
| 关闭(桌面收起) | 反向 | `exit-slow`(160ms) | 直接到位 |
| 打开 / 关闭(窄屏抽屉) | `Presence`:面板平移 + scrim 淡入淡出 | `moderate` / `exit-moderate` | 面板不滑,scrim 照常淡 |
| 打开 / 关闭(peek 浮层) | `Presence`:从边缘平移 | `moderate` / `exit-moderate` | 直接出现与消失 |
| 打开 / 关闭(分组、子菜单) | `Collapse` 实测高度 + 透明度;chevron 转 90° | `moderate` / `exit-moderate`;chevron `fast` | 高度直接到位,内容淡入淡出 |
| 内容切换(工作区行与触发按钮) | 透明度交叉 | 80ms | 不变 |
| 布局变化(上方分组折叠导致行移动) | 无:高亮、选中底、ring 直接跟上 | 无 | 无 |
| 拖动(改宽) | 宽度贴着指针;中途越过收起阈值时弹过去 | 0ms;翻转时 `moderate` / `exit-moderate` | 直接到位 |
| 加载 | `SidebarMenuSkeleton` 脉冲 | 2s 循环 | 不脉冲 |

## 细节

### 结构

- A1 `SidebarProvider`(状态、宽度、快捷键,根是横向 flex,最小高 `100svh`)> `Sidebar` + `SidebarInset`(主内容)。`Sidebar` 内依次 `SidebarHeader`、`SidebarContent`(唯一滚动区)、`SidebarFooter`。内容区里是 `SidebarGroup`(`SidebarGroupLabel`、`SidebarGroupAction(s)`、`SidebarGroupContent`、`SidebarMenu`)。菜单:`SidebarMenu` > `SidebarMenuItem` > `SidebarMenuButton` + `SidebarMenuBadge` / `SidebarMenuAction(s)` + `SidebarMenuSub` > `SidebarMenuSubItem` > `SidebarMenuSubButton`。另有 `SidebarTrigger`、`SidebarRail`、`SidebarInput`、`SidebarSeparator`、`SidebarMenuSkeleton`、`useSidebar()`。
- A2 `useSidebar()` 给出 `state`("expanded" | "collapsed")、`open`、`setOpen`、`openMobile`、`setOpenMobile`、`isMobile`、`toggleSidebar`、`isPeeking`、`width`、`side`、`shortcut`、`peek`。在 Provider 外调用要报错。
- A3 桌面侧栏是常驻文档流的吸顶列(`position:sticky; top:0; height:100svh`),宽度推挤主内容;内部是定宽面板,收起时向外平移并被裁掉。布局相对容器而非视口,可放进任意定高框。`side="right"` 用 flex 顺序排到右侧,DOM 顺序不变。
- A4 尺寸:展开宽 `16rem`(256),抽屉宽 `18rem`(288),都可由 `width` / `widthMobile` 改,并以 `--sidebar-width`、`--sidebar-width-mobile` 暴露。

### 三种外观

- V1 `sidebar`(默认):透明底;内侧 1px `border`(`bordered={false}` 去掉)。
- V2 `floating`:面板四周留 8px,里面是一张卡片:圆角 `radius-container`,表面级别 = 所在级别 + 1(最高 8),`shadow-3`。
- V3 `inset`:侧栏无边框,面板上下各 8px;`SidebarInset` 变成卡片:外边距 8px,靠侧栏一侧为 0(收起后恢复 8px),外边距过渡 80ms;圆角 `radius-container`;底 `surface-2`,`shadow-2`。
- V4 `collapsible="none"`:静态满高列,无拖动条、无抽屉、无快捷收起效果。`collapsible` 只有 `offcanvas` 与 `none`,刻意没有图标窄栏:图标栏要靠逐个悬停才认得出,分组标题也无处可放。

### 开合、持久化与快捷键

- O1 受控 `open` + `onOpenChange`,或 `defaultOpen`(默认 `true`)。`persist`(默认 `true`)时把桌面状态写入 cookie `sidebar_state=true|false; path=/; max-age=604800`(7 天),服务端布局读出来传给 `defaultOpen`。抽屉状态永不持久化,初始关闭。原生目标把持久化做成回调外的本地存储或直接不做。
- O2 展开:列宽与面板平移同走 `enter-slow`;收起走 `exit-slow`。整列移动是本组件里最大的位移,所以用慢一档。
- O3 快捷键是单个裸键:左侧栏 `[`,右侧栏 `]`,随 `side` 变;`shortcut` 可改,`null` 关闭。按着 Meta、Ctrl、Alt 时忽略(浏览器的 ⌘[ 前进后退不受影响);焦点在 input、textarea、select、contenteditable 时忽略;匹配不分大小写。
- O4 同时挂着多个 Provider 时一次按键只有一个响应:包含焦点的最内层;焦点不在任何 Provider 里时取最外层。焦点元素本身包着 Provider(嵌入的预览框)时由它包住的最外层响应;焦点在 `data-keyboard-scope` 区域内时,区域外的 Provider 让开。

### 触发按钮与拖动条

- R1 `SidebarTrigger`:ghost 图标按钮(36×36,compact 28×28),图标 `panel-left`(右侧栏 `panel-right`)。tooltip 在下方,文字 "Expand sidebar" / "Collapse sidebar" + 快捷键 KeyCap(快捷键被关闭时仍显示该侧默认键)。可访问名称 "Toggle Sidebar"。桌面切换 `open`,窄屏切换 `openMobile`。
- R2 `SidebarRail`(默认随侧栏画出,`rail={false}` 去掉):贴内侧边的 8px 宽抓取条,指针 `col-resize`,`touch-action:none`,不进 Tab 顺序,可访问名称 "Resize or collapse sidebar"。悬停时边上出现 1px `foreground` 25% 的线(80ms)。floating 时抓取条内移 4px 骑在卡片边上;floating 与 inset 的线上下各缩 8px,在圆角半径范围内全透明,再用 24px 淡入(下端对称)。
- R3 rail 的 tooltip:在侧栏外侧(左栏在右),间距 8px,`followCursor="y"`;两行,间距 8px:"Drag to resize"("Drag" semibold)与 "Click to collapse"("Click" semibold)后 6px 接快捷键 KeyCap。拖动中强制隐藏;`railTooltipOpen` 可钉住显示或隐藏,钉住显示时那条线也点亮。
- R4 拖动:指针位移不到 4px 不算拖;超过后开始改宽,宽度夹在 160–360px,零缓动贴着指针。右侧栏位移取反。
- R5 拖到宽度小于 160 − 56 = 104px:预览收起(宽度记为 160,`open` 置 `false`),拖动会话不结束;拖回阈值以上立即重新展开。松手前的越界因此可以反悔。翻转走 `enter-moderate` / `exit-moderate`,翻转后 260ms 内的指针移动继续用弹簧改目标,之后恢复零缓动。
- R6 从按下到松开没超过 4px 就是点击:切换开合。指针被取消(触摸打断、丢失捕获):拖动原地结束,不算点击。

### 窄屏抽屉与 peek

- W1 视口宽度小于 `mobileBreakpoint`(默认 768)时侧栏是模态抽屉:贴 `side` 那一边,宽 `widthMobile`,满高,直角,表面级别 = 所在级别 + 2(最高 8),`shadow-3`,`z-modal`;scrim `rgb(0 0 0 / 0.4)`,深色 0.8。从屏外 100% 平移进出(M 见状态表),无回弹过头露出背后页面。
- W2 抽屉困焦点、锁滚动、`Escape` 与点 scrim 关闭、关闭后焦点归还;初始焦点落在面板自身(落在第一个导航行上会看起来像被选中)。可访问名称 "Sidebar"。退场结束后卸载,兜底 260ms;退场中不接收指针。没有滑动手势关闭。
- W3 跨过断点时桌面栏不是一下子消失:透明度 160ms 淡出后才 `display:none`,同时列宽按 `exit-slow` 收回;变宽时 240ms 淡入。首屏不做淡入。减少动态效果时无过渡。服务端与首帧按桌面处理。
- P1 `peek`(默认 `"none"`):收起状态下在边缘放一条 12px 宽、满高的按钮(可访问名称 "Peek sidebar",带 `aria-expanded`),悬停或聚焦时最外侧 1px `border` 线淡入。点击立即打开浮层;`"hover"` 时鼠标停 150ms 打开。
- P2 浮层是真正的侧栏内容:上下内缩 8px,floating 时离边 8px、其他外观贴边;宽度为 `width − 16px`(floating)或 `width − 8px`;圆角 `radius-container`,表面级别 + 1,`shadow-3`,`z-modal`;从 108% 屏外平移进出。内边距位置与固定展开时一致,从 peek 固定展开时行不会横移,且列宽动画期间(约 340ms)不裁切,看起来浮层原地变成固定栏。
- P3 `"hover"` 模式下窄边条、收起态的 `SidebarTrigger`、浮层共用一个计时器:离开后 250ms 收起,中途回到任一处取消。是否离开按指针坐标是否出了浮层矩形(外扩 8px)判断,不看 enter/leave:浮层里打开的 tooltip 或菜单会抢走命中。
- P4 `Escape` 或在外部按下收起浮层。peek 从不固定侧栏、不写 cookie。固定展开或关掉 `peek` 时浮层与未到点的计时器一并清掉。拖动中不切换到 peek 形态。

### 分区

- G1 `SidebarHeader` / `SidebarFooter`:内边距 8,纵向间距 8,不收缩;Footer 贴底。`SidebarSeparator`:1px `border` 横线,左右外边距 8,`role="separator"`。
- G2 `SidebarInput`:高 32(compact 28),左右 12,role `body`,圆角 `radius-control`;静止透明无边;悬停底 `muted` 50% + 1px `border` ring;聚焦底 `card` + `border` ring;`:focus-visible` 时 ring 换 `focus-ring`;占位符 `muted-foreground`;过渡 80ms。
- G3 `SidebarContent`:滚动区,滚动条按 `ScrollArea`;上下各 48px 渐隐,只在那一侧还有内容时出现;滚出内容后顶部出现 1px `border` 线,下面还有内容时底部有线;上面没有 Header 就没有顶线,下面没有 Footer 就没有底线;inset 外观时两线左右各缩 8px。窄屏抽屉里用原生滚动,线同样内缩 8px。行在最窄宽度下要能收缩截断,不能撑开视口。
- G4 `SidebarGroup`:内边距 8,纵向。`SidebarGroupLabel`:高 32(不随 compact 变),左右 8,间距 8,role `caption`,`muted-foreground`;前导文字截断,其后的元素保持原样。
- G5 `collapsible` 分组:标签变按钮(`aria-expanded`、`aria-controls`,圆角 `radius-item`,1px focus ring),悬停时文字颜色不变;行尾 24×24 的 chevron 槽,展开时转 90° 指下。展开且静止时槽宽为 0(不占位),悬停或聚焦标题行(含行上的动作按钮)、动作菜单打开、触屏(粗指针)时为 24;收起时常显,提示可展开。槽宽不做过渡。
- G6 分组折叠:标签与动作按钮不动,其后全部内容进 `Collapse`。只有本组开合时播动画;子菜单在组内折叠引起的高度变化直接跟上(否则第二条弹簧追着子级,下面的内容晚到)。展开完成后解除裁切,首末行的焦点 ring 不被削掉。收起的内容从读屏与 Tab 顺序移除。
- G7 单个 `SidebarGroupAction`:绝对定位,右 14px、上 12px,24×24。`SidebarGroupActions`(1–3 个):右 14、上 8、高 32、间距 4,组内一个共用气泡的 tooltip 组。带 n 个动作时标签右内边距 `28n + 6`。
- G8 所有行内与分区动作按钮:24×24,圆角 `radius-item`,`muted-foreground`,悬停 `hover` 底 + `foreground`,图标 16(compact 14)描边 1.5、悬停 2,1px focus ring,80ms。中心距侧栏内侧边 26px,与徽标同一竖轴,相邻列距 28px。

### 菜单行

- M1 `SidebarMenu`:`ul` 纵向间距 2,不可选中文字;`size` 固定档位;`focusRing={false}` 时键盘焦点只移动悬停底。
- M2 `SidebarMenuButton`:高 32(compact 28),`size="sm"` 28、`"lg"` 48(两行行);左内边距 8,间距 8,圆角 `radius-item`;文字 role `body`(`sm` 用 compact 的 12/18),单行截断。
- M3 颜色与字重:静止 `muted-foreground` + `fw-normal`;悬停 `foreground`(不加粗);当前行 `foreground` + `fw-semibold`;过渡 80ms。文字叠一份不可见 semibold 副本预留宽度;裁切盒上下各放宽 0.25em,省略号裁切不削掉字母上下伸部。
- M4 图标 16(compact 14),静止描边 1.5、点亮 2。
- M5 `status`:图标位画 8px 圆点(占一个图标大小的槽)。`active`、`unread` 实心,`idle` 1px 空心;颜色静止 `muted-foreground` 50%,点亮 `foreground` 60%。`unread` 追加视觉隐藏的 ", unread";`active` 等同 `isActive`。`dot="filled" | "ring"` 只管外观并覆盖 status 推出的点;给了 `icon` 时忽略。
- M6 `variant="outline"`:1px `border` + `background` 底,用于独立的行;自身底色盖住悬停与选中底。
- M7 禁用:50% 不透明,不点亮、点缝不命中、键盘跳过。
- M8 当前行 `aria-current="page"`。多行可同时为当前(例如当前分区与其中的当前页)。
- M9 行尾留白按实际内容算:无尾部件 8px;n 个动作 `6 + 24n + 4(n−1) + 4`;只有徽标 36;两者都有 `8 + 24 + 4 + 动作宽 + 4`。`showOnHover` 的动作静止时不占位(文字铺满),行悬停、聚焦或动作菜单打开时留白以 80ms 过渡撑开。
- M10 `SidebarMenuBadge`:右 8px,高 20、最小宽 20、左右 4,垂直居中;role `micro`,等宽数字;`muted-foreground`,所在行为当前行时 `foreground` + semibold(悬停不变);不接收指针。有动作时徽标占最右位,动作让到右 34px。
- M11 `SidebarMenuAction`:单个时右 6px、垂直居中。`showOnHover`:只随本行按钮的悬停或键盘焦点(子行随子行)、动作自身悬停聚焦、菜单打开时显示;悬停子级不显示父行动作。点击阻止冒泡,不触发行。`SidebarMenuActions`:多个动作一簇,间距 4,共用一个气泡;整簇一起显隐。有下拉的动作不加 tooltip。
- M12 `SidebarMenuSkeleton`:高同菜单行,左右 8、间距 8;`showIcon` 时 16×16 方块;文字条高 16,最大宽按 62、74、55、82、68% 循环(确定性取值,服务端与客户端一致);底 `hover`,圆角 6px,脉冲。
- M13 `SidebarMenuSub`(`open` 默认 `true`):左外边距 15px、1px `border` 左线、左内边距 8、行距 2,子行文字起点与父行文字对齐(都在 32px)。高度用实测值做 `Collapse`,只在自身开合时播动画。收起的子行不可见、不可聚焦、不参与高亮。
- M14 `SidebarMenuSubButton`:默认渲染链接;高 28(compact 24),`size="sm"` 24;字号与父行相同,只行高降一档;其余同 M3、M4。
- M15 头像由使用者提供:20px 圆形,内缩 1px 描边(浅色黑 10%,深色白 10%),浅色头像在行底上仍看得出是圆。

### 菜单的高亮、选中与焦点

- H1 每棵 `SidebarMenu` 树一个高亮范围,子行也在内,高亮从父行连续滑进子行。命中与画框按行的按钮而不是整个 `li`(展开的子树不会把缝算给父行);没有按钮的行矩形高度封顶 48。行按 DOM 顺序登记,无需 index。
- H2 悬停底 `hover`,画在选中底之上;行缝内保持,点缝触发亮着的行。
- H3 选中底 `active`,`radius-item`,每一层级(根、每个子菜单)各自一块:选中在本层移动时滑过去(`enter-moderate`,透明度 80ms),取消时淡出。同一行只是被重排推动时直接跟位置。
- H4 焦点 ring:比行框四边大 2px,1px `focus-ring`,`radius-focus`;仅 `:focus-visible`;指针按下即撤掉。
- H5 侧栏里任何弹出菜单打开时,全部菜单冻结悬停追踪(折叠行的 `aria-expanded` 不算)。

### 组合用法(示例照做)

- C1 工作区行:20px 字母方块(底 `foreground`、字 `background`、10px semibold,圆角随形状 rounded 6)绝对定位左 6px,行左内边距 32;名称 role `body` semibold `foreground` 截断;行尾 chevron-down 16,行宽小于 7rem 时隐藏。peek 时方块与一个 `SidebarTrigger`(无悬停底,图标 16)原位交叉淡化 80ms。无菜单时是不可交互的标志行(高 32)。
- C2 页脚用户行:20px 头像左右各 −2px,名称,行尾 chevrons-up-down 放在 24px 槽;菜单向上开,偏移 6。
- C3 侧栏内下拉菜单:最小宽 240、宽 = 触发行 + 10px、左移 4px;菜单项左 8、右 6、间距 8,图标与文字落在侧栏行的同两条竖线上。动作按钮的菜单固定 240,偏移 4。
- C4 搜索框:`SidebarInput` 左内边距 32、右 48,放大镜左 8px;`⌘K` KeyCap 右 8px,悬停或聚焦时 80ms 淡入。
- C5 主区顶栏:高 48,左右 6,间距 8,放 `SidebarTrigger`;peek 时它淡出,固定后延迟 200ms 用 160ms 淡回(不跟着主区滑)。
- C6 头、尾的 24px 图标按钮间距 4、行右内边距 6,对齐 G8 的竖轴。父行 chevron:24px 槽、右移 2px,展开时转 90°(`enter-fast`),展开且静止时不可见,本行悬停或聚焦时显示;该行右留白固定为展开值,chevron 不横移。
- C7 页脚提示卡堆叠(示例 `callout-*`):最多露 2 张,每张向上露 12px 并缩小 5%;底部对齐、原点底边中心;高度按最前一张实测值。只有 inline 堆叠在悬停时展开为间距 4 的竖列;关闭前一张后下一张顶上。新卡从 `y+14, scale 0.96, opacity 0` 进,关闭缩到 0.9 淡出(`exit-moderate`),其余 `moderate`;堆叠容器高度不回弹。卡片表面级别 + 1、`shadow-2`,悬停级别 + 2、`shadow-3`。示例里清空 1600ms 后补回。

## 边界

- E1 连按快捷键:宽度从当前值反向,最终状态等于最后一次输入。
- E2 键盘:每个菜单一个 Tab 停靠点:所有当前行的按钮,没有当前行时首行(当前子行同样可达);`ArrowUp` / `ArrowDown`(以及左右键)在全部可见行按钮间移动并首尾循环,`Home` / `End` 到首末,跳过收起与禁用的行;处理过的方向键不再冒泡到页面。动作按钮按 DOM 顺序 Tab 到达。
- E3 触屏:无悬停高亮;`showOnHover` 的动作靠聚焦显示,分组 chevron 常显;抽屉点 scrim 关闭;拖动条可触摸拖动。
- E4 长标签一律单行截断,行高不变。
- E5 RTL:`side` 是物理侧;行内图标、徽标、动作按逻辑方向镜像,子菜单线在起始侧,左右方向键对调。
- E6 ARIA:当前行 `aria-current`,折叠按钮 `aria-expanded`;菜单是 `ul` / `li` 列表,按钮与链接用原生语义;抽屉 `role="dialog"`。
- E7 减少动态效果:状态表最后一列,功能与结果不变。
- E8 一个页面多个 Provider(示例预览):互不影响;嵌套时快捷键按 O4。

## 验证

- A1 → `sidebar_parts_structure`
- A2 → `sidebar_use_sidebar_outside_provider_throws`
- A3 → `sidebar_reflows_inset`
- A4 → `sidebar_widths`
- V1–V3 → `sidebar_variant_geometry`
- V4 → `sidebar_collapsible_none`
- O1 → `sidebar_cookie_persist`
- O2 → `sidebar_open_close_tiers`
- O3 → `sidebar_shortcut_guards`
- O4 → `sidebar_shortcut_single_provider`
- R1 → `sidebar_trigger`
- R2、R3 → `sidebar_rail_hover_and_tooltip`
- R4 → `sidebar_drag_resize_clamped`
- R5 → `sidebar_drag_collapse_reversible`
- R6 → `sidebar_rail_click_vs_drag`
- W1 → `sidebar_drawer_geometry`
- W2 → `sidebar_drawer_focus_and_dismiss`
- W3 → `sidebar_breakpoint_dissolve`
- P1 → `sidebar_peek_intent_delay`
- P2 → `sidebar_peek_geometry_and_pin`
- P3 → `sidebar_peek_geometric_leave`
- P4 → `sidebar_peek_dismiss`
- G1 → `sidebar_header_footer_separator`
- G2 → `sidebar_input_states`
- G3 → `sidebar_content_fade_and_divider`
- G4 → `sidebar_group_label`
- G5 → `sidebar_group_chevron_visibility`
- G6 → `sidebar_group_collapse_nested_snaps`
- G7、G8 → `sidebar_action_axis`
- M1 → `sidebar_menu_focus_ring_off`
- M2–M4 → `sidebar_row_geometry_and_tone`
- M5 → `sidebar_status_dot`
- M6、M7 → `sidebar_row_outline_disabled`
- M8 → `sidebar_aria_current`
- M9 → `sidebar_trailing_gutter`
- M10 → `sidebar_badge`
- M11 → `sidebar_action_reveal_own_row`
- M12 → `sidebar_skeleton_widths`
- M13、M14 → `sidebar_sub_menu_collapse`
- M15 → 人工
- H1 → `sidebar_highlight_crosses_levels`
- H2 → `sidebar_highlight_gap_click`
- H3 → `sidebar_active_glides_per_level`
- H4 → `sidebar_focus_ring_travel`
- H5 → `sidebar_hover_freezes_under_popup`
- C1–C6 → `sidebar_demo_blocks`
- C7 → `sidebar_callout_stack`
- E1 → `sidebar_rapid_toggle`
- E2 → `sidebar_keyboard`
- E3 → `sidebar_touch`
- E4 → 人工
- E5 → `sidebar_rtl`
- E6 → `sidebar_aria`
- E7 → `sidebar_reduced_motion`
- E8 → `sidebar_multiple_providers`
