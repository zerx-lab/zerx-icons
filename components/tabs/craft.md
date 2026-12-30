# Tabs

参照:Fluid Functionalism 的 `Tabs`(悬停高亮部分同标杆 `Menu`)。不同之处:

- 部件为 `Tabs`(状态根)/ `TabsList` / `TabsItem` / `TabsPanel`,用 `value` 关联,不让使用者传 `index`、`selectedIndex`、`idPrefix`。
- 点在 tab 之间 2px 缝里命中亮着的 tab(设计规范对 `Highlight` 的要求)。
- 布局变化时指示器直接到位;RTL 下左右方向键对调;减少动态效果按本库规范处理。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | `Highlight`(不经过选中项) | `fast`,淡入 80ms、淡出 60ms | 直接到位,淡入淡出保留 |
| 按压 | 无(tab 没有按压形变) | 无 | 无 |
| 焦点 | `Indicator`(共用焦点环) | `fast`,淡出 60ms | 直接到位 |
| 选中(药丸) | `Indicator` | `moderate` | 直接到位 |
| 选中(文字、图标) | 无(过渡) | 80ms | 保留 |
| 内容切换(面板) | 无(立即换) | 无 | 无 |
| 内容切换(`activeLabel` 文字收展) | `Collapse`(横向) | `fast`,透明度 60ms | 宽度直接变,淡入淡出保留 |
| 打开与关闭 | 无 | 无 | 无 |
| 布局变化 | `Highlight` / `Indicator` 重新测量 | 直接到位(收展过程中逐帧跟随) | 直接到位 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无(挂载时不动画) | 无 | 无 |

## 细节

### 结构

- D1 `TabsList`:单行 flex,垂直居中,tab 间距 2px,`position:relative`,`user-select:none`,没有自己的底色和边框(tab 是独立药丸,不是分段控件)。
- D2 层次:选中药丸 → 悬停药丸 → tab 按钮(`z-index:10`,背景透明)→ 焦点环(`z-index:20`)。药丸在列表内绝对定位,随横向滚动一起走,`pointer-events:none`。
- D3 `TabsItem`:原生 `button type="button"`,内容为可选图标 + 文字,`cursor:pointer`。

### 尺寸

| 项 | default | compact |
|---|---|---|
| tab 高(`control`,固定高度) | 36px | 28px |
| 左右内边距(`pad-control`) | 12px | 10px |
| 图标与文字间距(`gap`) | 8px | 4px |
| 图标 | 16px | 14px |
| 文字(body) | 13/20 | 12/18 |
| `activeLabel` 展开时文字左外边距 | 8px | 6px |

| 圆角档 | tab 与药丸(`radius-item`) | 焦点环 |
|---|---|---|
| rounded | 8 | 10 |
| pill | 20 | 22 |
| sharp | 1 | 3 |

- D4 tab 高度与按钮、输入框同一档,能在一行里对齐。
- D5 compact 的展开间距 6px 是单独取值,比 `gap` 大 2px。

### 文字、图标与颜色

| 状态 | 文字与图标色 | 字重 | 图标描边 | 药丸 |
|---|---|---|---|---|
| 未选,静止 | `--zx-muted-foreground` | 400 | 1.5 | 无 |
| 未选,悬停或键盘焦点 | `--zx-foreground` | 400 | 2 | `--zx-active`,整层 opacity 0.4 |
| 选中(含悬停) | `--zx-foreground` | 550 | 2 | `--zx-active`,opacity 1 |

- D6 字重 `'wght' 400, 'opsz' 14` → `'wght' 550, 'opsz' 18`,只随选中变化。
- D7 加粗不改变宽度:文字两层叠在同一 grid 单元,底层常驻 semibold、不可见、`aria-hidden`;两层都做 `text-box: trim-both cap alphabetic`;文字不换行。
- D8 颜色、字重、图标描边过渡 80ms,曲线 `cubic-bezier(0.4,0,0.2,1)`。图标是使用者传入的节点,描边宽度通过样式施加到其中的 SVG;原生目标图标不支持改描边时只变色。
- D9 tab 固定高度,文字做了 `text-box` 修剪也不会让它变矮。

### 选中药丸

- D10 整组一个,覆盖选中 tab 的盒子,换选时用 `moderate`(无回弹)滑过去,透明度 80ms。首次出现直接到位。
- D11 悬停别的 tab 时,选中药丸保持 opacity 1,不让位、不变淡。
- D12 `value` 与任何 tab 都不匹配时不画药丸。

### 悬停药丸

- D13 进入时在目标 tab 原地从 opacity 0 淡到 0.4(80ms);相邻未选中 tab 之间用 `fast` 滑动(位置与宽高);指针离开列表时原地淡出(60ms)。
- D14 指针在选中 tab 上时不显示悬停药丸。
- D15 悬停药丸不从选中 tab 滑出,也不横穿它:下列情况旧药丸原地淡出、新药丸在目标处淡入——之前没有悬停;上一个悬停的是选中项;上一个与当前分处选中项两侧(指针很快时会直接跳过选中项)。只有同侧两个未选中 tab 之间才滑动。
- D16 指针停在 tab 之间 4px 以内时保持当前 tab,点在缝里等于点亮着的 tab。指针移动按帧合并,只响应鼠标。
- D17 焦点也会点亮悬停药丸与前景色(选中项除外)。焦点离开列表时,若指针仍在列表内则保留高亮,否则熄灭。

### 焦点环

- D18 整组共用一个 1px `--zx-focus-ring`,在 tab 外扩 2px,圆角比 tab 大 2px;只在 `:focus-visible` 时出现;首次直接到位,之后 `fast` 滑动,离开列表淡出 60ms。

### 测量

- D19 药丸与焦点环的矩形取布局偏移量(不受祖先缩放影响);量好之前不画。观察列表和每一个 tab 的尺寸变化,tab 增删时重测。观察器随组件存在,不因每次渲染重建。

### 溢出

- D20 列表可横向滚动,滚动条隐藏;还有内容可滚的一侧做 32px 渐隐,到头的一侧保持清晰;`scroll-padding` 32px,键盘聚焦的 tab 停在渐隐区之外。
- D21 列表左右各内边距 4px 配 −4px 外边距,上下同理,`max-width: calc(100% + 8px)`:给外扩 2px 的焦点环留地方,不被滚动裁掉,又不改变外部布局。用 `max-width:100%` 会让首尾 tab 的环被裁。

### `activeLabel`

- D22 带图标的未选中 tab 只显示图标(文字节点移除,按钮用 `aria-label` 保留名称);选中的显示图标 + 文字。没有图标的 tab 始终显示文字。
- D23 文字展开:包裹层(`overflow:hidden`)宽度 0 → 实测布局宽、左外边距 0 → 8px(compact 6px)、opacity 0 → 1;收起反向。宽与边距 `fast` 弹簧,透明度 60ms。新旧两个 tab 同时进行。
- D24 目标宽度必须是实测值(布局宽),不能对 `auto` 做插值:在缩放的祖先下会按视觉尺寸过冲再弹回。首次测量完成前宽度用 CSS `auto`,挂载时不播动画。
- D25 收展过程中药丸逐帧跟随 tab 的实时尺寸。
- D26 此模式下按钮不加 `gap`,间距全部由 D23 的左外边距提供。

### 面板

- D27 `TabsPanel`:`role="tabpanel"`,`tabindex="-1"`,无轮廓;未选中时 `hidden` 且内容不渲染;切换无动画。
- D28 列表与面板的间距由使用者决定(示例 16px)。

### 键盘与 ARIA

- D29 手动激活:`←`/`→` 只移动焦点(首尾循环),`Home`/`End` 到首末,`Enter`/`Space` 选中。
- D30 Roving tabindex:整个列表一个 tab 停靠点,初始为选中项;`Tab` 离开列表。
- D31 ARIA:`role="tablist"`;按钮 `role="tab"`、`aria-selected`、`id` 与 `aria-controls`;面板 `aria-labelledby`。id 前缀由根自动生成,同页多组不冲突。
- D32 受控(`value`)与非受控(`defaultValue`,缺省第一个 tab)。点击已选中项不回调。
- D33 `Tabs` 的 `size` 对所有 tab 生效。

## 边界

- 快速切换:选中药丸从当前位置改道,面板立即是最后一次选中的内容。
- 指针快速划过:任意时刻最多一个悬停药丸处于进入状态,旧的只在淡出。
- 触屏:无悬停药丸,点按即选中;横向滑动滚动列表。
- 内容过长:不换行,列表横向滚动(D20)。
- 禁用:参照没有禁用的 tab,本组件不提供。
- RTL:tab 从右向左排,`←` 向后、`→` 向前;越过选中项的判断按 DOM 顺序,不受方向影响。
- 减少动态效果:药丸、焦点环、文字宽度直接到位,淡入淡出保留。

## 示例

四个 tab:`Overview`、`Activity`、`Starred`、`Members`(value 为小写),默认 `overview`;图标依次为网格、时钟、星、多人。面板文字 `Showing the <Label> panel.`,body 字号、`--zx-muted-foreground`、左右 12px;列表与面板间距 16px;`ariaLabel="Workspace views"`。

- `basic`:只有文字。
- `with-icons`:图标 + 文字。
- `active-label`:`activeLabel`,图标 + 仅选中项显示文字。
- `playground`:图标 + 文字;只传取值不等于默认值的属性。

## 验证

| 细节 | 测试 |
|---|---|
| D1–D5 D9 | `tabs.geometry_per_size_and_shape` |
| D6–D8 | `tabs.semibold_on_select_without_width_change` |
| D10–D12 | `tabs.selected_pill_glides_and_stays_opaque` |
| D13–D15 | `tabs.hover_pill_never_crosses_selected` |
| D16 D17 | `tabs.gap_hold_click_and_focus_highlight` |
| D18 D19 | `tabs.focus_ring_and_remeasure` |
| D20 D21 | `tabs.overflow_fades_and_ring_not_clipped` |
| D22 D23 D25 D26 | `tabs.active_label_expands_and_pill_follows` |
| D24 | `tabs.no_overshoot_under_scaled_ancestor` |
| D27 D28 D31 | `tabs.panel_linking_and_hidden` |
| D29 D30 D32 D33 | `tabs.manual_activation_keyboard` |
| 快速切换、RTL、减少动态效果 | `tabs.rapid_select`、`tabs.rtl_arrows`、`tabs.reduced_motion` |
| 触屏 | 人工 |
