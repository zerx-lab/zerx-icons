# CheckboxGroup

参照:Fluid Functionalism 的 `CheckboxGroup`(行高亮部分同标杆 `Menu`)。不同之处:

- 选中状态按 `value`(字符串)管理,行序号由 DOM 顺序得出,不让使用者传 `index`。
- 触屏不显示悬停高亮;RTL 与减少动态效果按本库规范处理。
- 参照里已选中的行照常参与悬停高亮(高亮叠在选中底色上,并会从它滑向相邻行)。本实现与参照一致,这一点和设计规范「选中项不参与悬停」不同,待确认。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | `Highlight` | `fast`,淡入 80ms、淡出 60ms | 高亮直接到位,淡入淡出保留 |
| 按压 | 无(行没有按压形变) | 无 | 无 |
| 焦点 | `Indicator`(一个共用的焦点环) | `fast`,淡出 60ms | 环直接到位,淡出保留 |
| 选中(方框) | `Swap` | 画出 80ms、收回 40ms | 不画线,80ms 淡入 / 60ms 淡出 |
| 选中(文字字重与颜色) | 无(过渡) | 80ms | 保留 |
| 选中(整行底色,含合并与拆分) | `Indicator` 的多段形态 | `moderate`;内侧圆角延后 70–100ms;移除淡出 120ms | 几何直接到位,移除淡出保留 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换 | 无 | 无 | 无 |
| 布局变化 | `Highlight` / `Indicator` 重新测量 | 直接到位 | 同左 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无(挂载时已选中的直接显示) | 无 | 无 |

## 细节

### 结构

- D1 组容器:纵向 flex,行间距 2px,宽 288px、`max-width:100%`,`position:relative`,`user-select:none`(连点时不选中文字),无内边距。
- D2 层次从下到上:选中底色块 → 悬停高亮 → 行(`z-index:10`)→ 焦点环(`z-index:20`)。底色和高亮都是容器里绝对定位的兄弟节点,不是行自己的背景;它们 `pointer-events:none`、`aria-hidden`。
- D3 每行:方框 + 间距 + 文字,垂直居中,整行可点,`cursor:pointer`。

### 尺寸

| 项 | default | compact |
|---|---|---|
| 行最小高度 | 36px | 28px |
| 行上下内边距 | 12px | 8px |
| 行左右内边距(`pad-control`) | 12px | 10px |
| 方框与文字间距(`gap`) | 8px | 4px |
| 方框 | 16×16 | 14×14 |
| 方框圆角(rounded / pill;sharp) | 5px;0 | 4px;0 |
| 勾的 SVG | 18×18 | 16×16 |
| 文字(body) | 13/20 | 12/18 |

| 圆角档 | 行与高亮(`radius-item`) | 选中底色块 | 焦点环 |
|---|---|---|---|
| rounded | 8 | 8 | 10 |
| pill | 20 | 16 | 22 |
| sharp | 1 | 1 | 3 |

- D4 行高用 `min-height` 而不是固定高度:单行时落在控件高度上,长文字换行时行随内容长高。
- D5 选中底色块在 pill 下用 16px 而不是 20px,单独一行选中时也一样,避免多行合并后两端过圆。

### 文字

- D6 字号行高取 body;Inter 可变字体。未选 `'wght' 400, 'opsz' 14`,选中 `'wght' 550, 'opsz' 18`。
- D7 字重只表示选中:悬停和焦点不加粗。
- D8 加粗不引起重排:两层文字叠在同一个 grid 单元,底层永远是 semibold、`visibility:hidden`、`aria-hidden`,负责撑宽;上层是可见文字。
- D9 两层都加 `text-box: trim-both cap alphabetic`,盒子完全一致,否则可见文字会贴在格子顶部。原生目标按大写字母高度居中。
- D10 文字 `overflow-wrap:anywhere`、`min-width:0`,长词也能换行。
- D11 字重与颜色过渡 80ms,曲线 `cubic-bezier(0.4,0,0.2,1)`。

### 颜色

| 行状态 | 方框边框(1.5px) | 文字 | 勾 | 行底色 |
|---|---|---|---|---|
| 未选,静止 | `--zx-border` | `--zx-muted-foreground` | 无 | 无 |
| 未选,高亮(悬停或焦点) | `--zx-foreground` 40% | `--zx-foreground` | 无 | `--zx-hover` |
| 选中,静止 | 透明 | `--zx-foreground` | `--zx-foreground` | `--zx-active` |
| 选中,高亮 | 透明 | `--zx-foreground` | `--zx-foreground` | `--zx-hover` 叠在 `--zx-active` 上 |

- D12 40% 用 `color-mix(in oklab, var(--zx-foreground) 40%, transparent)`;边框色过渡 80ms。
- D13 选中后边框透明,只靠勾表示;悬停选中行也不重新出框(与单个 `Checkbox` 不同,这里整行底色已经说明状态)。

### 勾

- D14 路径 `M6 12L10 16L18 8`,`viewBox 0 0 24 24`,描边 2,round 端点,居中叠在方框上。
- D15 画出 `pathLength` 0→1,80ms easeOut;收回 40ms easeIn,结束后移除节点。
- D16 挂载时已选中的行不画勾。

### 悬停高亮

- D17 整组一个高亮,尺寸位置等于目标行,颜色 `--zx-hover`,圆角 `radius-item`。
- D18 指针进入组(或经过大于 4px 的空白后再进入)时在目标行原地淡入(80ms),不从上次位置滑来。行间移动时用 `fast` 滑动。离开组时原地淡出(60ms)。
- D19 指针停在两行之间 4px 以内时保持当前行,点在缝里等于点亮着的行。
- D20 指针移动按帧合并处理;只响应鼠标,触屏不显示。
- D21 进入时目标正好是已经亮着的行(键盘点亮的),直接接管,不重新淡入。
- D22 位置量好之前不显示;用布局偏移量(offsetTop 等)测量,不受祖先 transform 影响;行增删、尺寸变化时重新测量并直接到位。高亮只改动离开和到达的两行,不重绘整组。

### 焦点环

- D23 整组共用一个 1px `--zx-focus-ring` 边框,位于目标行外扩 2px(left/top −2,宽高 +4),圆角比行大 2px,与行同心。
- D24 只在键盘焦点(`:focus-visible`)时出现。首次出现直接放在目标行上,不滑入;行间移动用 `fast`;焦点离开整组后淡出 60ms。
- D25 鼠标按下时阻止浏览器默认焦点移动,改由脚本把焦点放到行上,且这一次不画焦点环(脚本 focus 会被浏览器判成 `:focus-visible`)。不这样做,点 16px 方框会把焦点放进内部隐藏控件,方向键失效。行内真正可交互的子元素(按钮、链接、输入框)不拦截。

### 选中底色:合并与拆分

- D26 连续选中的行画成一个整块,而不是每行一块。块的几何:`top` = 首行 top;`left` = 首末行 left 的较小值;`width` = 首末行宽的较大值;`height` = 末行底 − 首行 top;四角圆角 `R`(见上表)。
- D27 分段与稳定 ID:选中行号升序,相邻的并成一段。每段按行号顺序找第一个上一次属于某段、且该 ID 还没被前面的段占用的行,沿用它的 ID;找不到就发新 ID。拆分后上段保留 ID,下段拿新 ID。
- D28 段扩大或缩小(勾选相邻行、取消首尾行):同一个块用 `moderate` 变到新几何。
- D29 独立新段直接出现,不淡入;整段取消时原地淡出 120ms。
- D30 合并判定:新的某一段里恰好包含上一次的两段,且两段之间只隔一行(记为缝隙行 g),并且新段沿用了其中一段的 ID。
  1. `midY = g.top + g.height / 2`。
  2. 沿用 ID 的块变成上半:`top` 不变,`height = midY − top`,圆角 `[R, R, 0, 0]`(左上、右上、右下、左下)。
  3. 另一个块变成下半:`top = midY`,`height = 整段底 − midY`,圆角 `[0, 0, R, R]`。两半的内侧边从原位置滑到缝隙行中线。下半块如果是新建节点,从同样的几何、四角 `R` 起步。
  4. 边界用 `moderate`;两半的圆角延后 `d = min(100, max(70, 70 + midY / g.height × 2))` 毫秒再变直(越靠下的合并延后略多),保证两半相遇前仍是圆的。
  5. 310ms 后(160 + 70 + 80 余量)提交:沿用 ID 的块**瞬间**变为整段几何、四角 `R`;另一块同一帧保持下半几何、透明度 0,下一帧无淡出移除。画面上没有任何跳动。
- D31 拆分判定:上一次的某一段在本次恰好变成两段,中间只隔一行 g。
  1. 第一帧(瞬间,不加动画):上段的块从段首画到 `midY`,圆角 `[R, R, 0, 0]`;下段的块从 `midY` 画到段尾,圆角 `[0, 0, R, R]`。两块对接,看起来和原来的整块一样。
  2. 下一帧撤掉覆盖,两块用 `moderate` 回到各自真实几何,圆角回到 `R`,没有延后。
  3. 240ms(160 + 80)后结束本次拆分。
  4. 第一帧必须在绘制之前就处于对接状态,否则下段会直接闪在终点。
- D32 打断:选中集合每次变化都重新校验进行中的合并/拆分。合并仍有效的条件是沿用 ID 的段仍严格包含 g;拆分仍有效的条件是两个 ID 的段分别结束于 g−1、开始于 g+1。失效的取消其计时,块从当前几何直接奔向新目标。用定时结束而不是动画完成回调:快速反复点击时目标等于当前值,回调不会触发,会留下半块。
- D33 只有单行缝隙触发合并/拆分;程序一次改多行时按 D28、D29 处理。

### 行为、键盘、ARIA

- D34 点击行任意位置切换该行;内部方框不单独处理点击,避免切两次。
- D35 受控(`value`)与非受控(`defaultValue`);`onValueChange` 给出按行顺序排列的 `value` 数组。
- D36 每一行都是独立的 tab 停靠点(不用 roving tabindex,各项互不相关)。`ArrowDown` / `ArrowUp` 移动焦点并首尾循环,`Home` / `End` 到首末行,只移动焦点不切换。`ArrowLeft` / `ArrowRight` 不处理。
- D37 `Space` 或 `Enter` 在 keydown 时切换,并阻止默认行为(Space 不滚动页面)。
- D38 焦点同时点亮悬停高亮(高亮、文字色、边框跟着键盘走);焦点离开整组时高亮熄灭。
- D39 ARIA:容器 `role="group"`,名称用 `ariaLabel` 或使用者的 `aria-labelledby`;行 `role="checkbox"`、`aria-checked`、`aria-label` 为该项文字;内部方框 `aria-hidden` 且 `tabindex="-1"`,否则每项会被读两遍。
- D40 查询行时只匹配行部件标记,不能按 `[role=checkbox]` 匹配。
- D41 `size` 传给组后所有行生效。

## 边界

- 快速连点与连续勾选:状态以最后一次输入为准,块从当前几何继续(D32),不残留半块。
- 触屏:无悬停高亮,点按切换;行高 36 / 28px。
- 长文字:换行,行长高,底色块与高亮按实际测量跟随。
- 禁用:参照没有单项或整组禁用,本组件不提供。
- 空组或单项:方向键停在原处。
- RTL:方框在右;几何用实测坐标,合并/拆分不受影响;方向键不变。
- 减少动态效果:高亮、焦点环、底色块几何直接到位,跳过合并/拆分过程;淡入淡出与颜色过渡保留。

## 示例

- `basic`:四项 `Email`、`Push`、`SMS`、`In-app`(value:`email`、`push`、`sms`、`in-app`),默认选中 `email`;组的 `ariaLabel` 为 `Notification channels`。
- `playground`:同上;只传取值不等于默认值的属性。

## 验证

| 细节 | 测试 |
|---|---|
| D1–D5 | `checkbox_group.layout_and_radius_per_shape_size` |
| D6–D11 | `checkbox_group.semibold_on_check_without_width_change` |
| D12 D13 | `checkbox_group.colors_per_row_state` |
| D14–D16 | `checkbox_group.check_draw_timing_and_no_draw_on_mount` |
| D17 D18 D20 D21 | `checkbox_group.single_highlight_fade_on_enter_glide_between` |
| D19 | `checkbox_group.gap_click_hits_lit_row` |
| D22 | `checkbox_group.remeasure_snaps_and_repaints_two_rows` |
| D23–D25 | `checkbox_group.focus_ring_keyboard_only_and_arrows_after_click` |
| D26–D29 D33 | `checkbox_group.run_geometry_and_stable_ids` |
| D30 | `checkbox_group.bridge_merge_edges_meet_at_midpoint_without_jump` |
| D31 | `checkbox_group.split_starts_abutted_then_diverges` |
| D32 | `checkbox_group.rapid_bridge_toggle_leaves_no_halves` |
| D34 D35 D41 | `checkbox_group.row_click_toggles_once_and_orders_value` |
| D36–D40 | `checkbox_group.keyboard_and_aria` |
| 减少动态效果 | `checkbox_group.reduced_motion_snaps_geometry` |
| 触屏、长文字、RTL | 人工 |
