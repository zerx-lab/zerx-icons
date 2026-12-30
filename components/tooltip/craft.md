# Tooltip

参照:`Dialog`(进退场);不同之处:反色小气泡,`fast` 档,有 4px 位移,一组触发器可以共用一个气泡滑动。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停触发器 | `Presence`(延迟后打开) | `fast` | 只淡入 |
| 按压触发器 | `Presence`(立即关闭) | `exit-fast` | 只淡出 |
| 焦点(键盘) | `Presence`(立即打开) | `fast` | 只淡入 |
| 选中 | 无 | 无 | 无 |
| 打开 | `Presence`:淡入 + 从所在侧向触发器方向滑 4px | `fast` | 只淡入 |
| 关闭 | `Presence`:淡出 + 滑回 4px | `exit-fast`(60ms) | 只淡出 |
| 内容切换(组内换到邻居) | 气泡形状滑动(`Indicator` 行为)+ 文字 `Swap` | `fast`,旧文字 `exit-fast` | 形状直接到位,文字照样交叉淡化 |
| 布局变化(翻转、滚动跟随) | 无,直接到位 | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 结构与外观

- A1 部件:`TooltipProvider`(应用级,管分组延迟)、`TooltipGroup`(一组共用一个气泡)、`Tooltip`(包住唯一的触发元素,气泡 portal 到最外层)。
- A2 气泡是反色面:底 `foreground`,字 `background`。无阴影、无边框、无箭头。圆角 `radius-item`(rounded 8、pill 20、sharp 1)。
- A3 文字:role `caption`(12/16),字重 `fw-normal`;compact 尺寸下不变。
- A4 内边距左右 8px;单行气泡总高 24px(支持 `text-box: trim-both cap alphabetic` 时用它让字视觉居中,上下 8px;不支持时上下 4px)。不限最大宽度,长句由使用者控制。
- A5 富内容:纵向两行,第一行 `fw-semibold`,第二行颜色 `muted-foreground`。
- A6 快捷键:`shortcut` 在标签后 8px 处画 KeyCap,组合键每键一个,间距 2px(`"⇧⌘O"` 三个;键名带空格时传数组,如 `["Page Up"]`)。KeyCap 高 18、最小宽 18、圆角 2px、左右内边距 4、mono 11px(符号键用正文字体)、底 `background` 15%、字 `background`;上下负外边距 5px,带不带快捷键气泡都是 24px 高。手写 flex 行放进 `content` 会绕过裁剪、高出约 7px,并比邻居更早翻面,所以必须用 `shortcut`。空字符串视为没有快捷键。
- A7 层级 `z-tooltip`(70)。

### 位置

- P1 `side` 默认 `top`;与触发器间距 `sideOffset` 默认 8px;另一轴对齐触发器中心。放不下时翻到对侧,超出视口时沿另一轴平移(视口留 5px)。
- P2 `followCursor="x" | "y"`:指针在触发器上时,气泡沿该轴跟随(偏移 = 指针坐标 − 触发器中心),另一轴仍由 `side` 固定。跟随是逐帧直接写位置,不加缓动,也不触发框架重渲染。受控强制打开、又没有指针时停在中心,指针进来后接手。

### 时序

- D1 鼠标悬停 200ms 后打开(`delayDuration`,0 即立即)。单个 Tooltip 的值优先于 Provider。
- D2 有 `TooltipProvider` / `TooltipGroup` 时:一个气泡关闭后 300ms 内(`skipDelayDuration`)悬停另一个触发器,跳过延迟直接打开。没有外层 Provider 的 Tooltip 各自为政,邻居之间要重新等。
- D3 键盘焦点(`:focus-visible`)立即打开,失焦关闭。指针点击带来的焦点不打开。
- D4 指针离开、按下触发器、`Escape`、失焦时关闭。

### 进出场

- M1 进场:`opacity 0→1`,同时位移归零,走 `enter-fast`(80ms,无回弹)。起始偏移按侧:top 时 `translateY(4px)`,bottom 时 `translateY(-4px)`,left 时 `translateX(4px)`,right 时 `translateX(-4px)`。即从触发器方向长出。翻面后按实际所在侧取偏移。
- M2 退场:`opacity→0` 并滑回该偏移,走 `exit-fast`(60ms)。退场结束后卸载,另有兜底定时器(60 + 100ms;组内再加 150ms)。
- M3 退场中重新悬停:从当前状态继续进场。

### 分组共用气泡

- G1 `TooltipGroup` 内第一个按 D1、M1 打开;有邻居气泡在场时打开下一个(指针或 Tab),同一个气泡从旧位置与尺寸滑到新位置与尺寸,走 `enter-fast`;宽高随新标签变化。新气泡等定位算好后的下一帧才接手,避免从 (0,0) 飞来。
- G2 滑动插值的是气泡背景的四边偏移(left/right/top/bottom),不用 `scale`(圆角会变形),也不把宽度设为 auto(定位需要自然尺寸)。这是对禁止项 M6 的例外:只作用于脱离文档流的单个背景块。起点取旧气泡当下的实际矩形(滑到一半也算),快速扫过保持连续;旧气泡瞬间隐藏,不淡出。祖先有缩放时矩形差值要除以缩放比。
- G3 文字跟着气泡中心移动并交叉淡化:新标签 `0→1`(`enter-fast`),旧标签 `1→0`(`exit-fast`),旧标签不占位、不接收事件。
- G4 组内气泡关闭后先保持 150ms 再淡出,指针跨过两个按钮之间的缝时不闪。保持期内打开的邻居接手(G1);保持期后打开的自己进场;保持期内回到同一个触发器,直接恢复。
- G5 组内气泡不可悬停、不接收指针事件(含定位包装层):否则网格里下排的气泡会挡住上排按钮,指针路径上的触发器也打不开。
- G6 一组气泡永远在触发器的同一侧:整组只写一个 `side`;某个更高的气泡(带 KeyCap)放不下而翻面后,后续邻居跟随翻面后的那一侧,直到页面滚动或窗口尺寸变化才复位。仍然出现两侧不一致的那一次:旧的 `exit-fast` 淡出、新的按 M1 进场,绝不跨着按钮滑过去。
- G7 分组不限于一行:竖排配 `side="right"` 或网格同样两个轴都能滑。两个组之间不共享气泡,跨组重新等延迟。组的延迟默认 200、跳过窗口 300。

## 边界

- E1 `hoverable`(默认 `true`):指针可以从触发器越过 8px 缝移到气泡上并保持打开。`false`:气泡不接收指针,随触发器关闭(用在气泡会盖住下一行的列表里)。
- E2 受控 `open`:`true` 强制打开,`false` 强制关闭,不传按悬停与焦点。`onOpenChange` 报告悬停/焦点想要的状态,即使被强制值覆盖。
- E3 触屏:点按不打开 tooltip;长按也不打开。关键信息不能只放在 tooltip 里(禁止项 M9),图标按钮必须另有 `aria-label`。
- E4 禁用的原生按钮不派发指针事件,tooltip 不打开;需要解释禁用原因时包一层可聚焦元素。
- E5 页面滚动时气泡跟着触发器,不关闭。
- E6 ARIA:气泡 `role="tooltip"`,打开时触发器 `aria-describedby` 指向它;组内滑动时每个触发器仍有自己的气泡节点与描述关系,只是外观被接力。快捷键不进可访问名称,用 `aria-keyshortcuts`。
- E7 RTL:`side` 是物理方向;快捷键与标签顺序随文字方向,KeyCap 组内保持左到右。
- E8 减少动态效果:无 4px 位移,组内气泡形状直接跳到新位置,淡入淡出保留。
- E9 快速划过一整行:任意时刻最多一个气泡;停下后对应指针所在触发器。
- E10 触发器在打开的对话框、下拉内时气泡仍在最上层;触发器同时是下拉触发器且菜单打开时应受控关闭,避免叠在菜单上。

## 验证

- A1 → `tooltip_parts_portal`
- A2、A3 → `tooltip_inverted_surface_type`
- A4 → `tooltip_height_24`
- A5 → 人工
- A6 → `tooltip_shortcut_keeps_height`
- A7 → `tooltip_z_above_popover`
- P1 → `tooltip_side_offset_flip`
- P2 → `tooltip_follow_cursor_axis`
- D1 → `tooltip_open_delay`
- D2 → `tooltip_skip_delay_window`
- D3 → `tooltip_focus_visible_opens_instantly`
- D4 → `tooltip_close_paths`
- M1 → `tooltip_enter_offset_by_side`
- M2 → `tooltip_exit_then_unmount`
- M3 → `tooltip_reenter_mid_exit_continuous`
- G1 → `tooltip_group_glides`
- G2 → `tooltip_group_glide_continuous_mid_flight`
- G3 → `tooltip_group_label_crossfade`
- G4 → `tooltip_group_hold_150`
- G5 → `tooltip_group_pointer_through`
- G6 → `tooltip_group_single_side`
- G7 → `tooltip_groups_independent`、`tooltip_group_vertical`
- E1 → `tooltip_hoverable_toggle`
- E2 → `tooltip_controlled_open`
- E3 → `tooltip_touch_does_not_open`
- E4 → `tooltip_disabled_trigger`
- E5 → `tooltip_follows_on_scroll`
- E6 → `tooltip_aria_describedby`
- E7 → 人工
- E8 → `tooltip_reduced_motion`
- E9 → `tooltip_sweep_single_bubble`
- E10 → 人工
