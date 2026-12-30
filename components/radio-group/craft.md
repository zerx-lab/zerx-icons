# RadioGroup

参照:Fluid Functionalism 的 `RadioGroup`(行高亮部分同标杆 `Menu`)。不同之处:

- 选中状态只按 `value` 管理(参照另有 `selectedIndex` 和逐项 `selected` 两套写法,不照搬)。
- 触屏不显示悬停高亮;RTL 下左右方向键对调;减少动态效果按本库规范处理。
- 参照里选中行照常参与悬停高亮(叠在选中底色上)。本实现与参照一致,这一点和设计规范「选中项不参与悬停」不同,待确认。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | `Highlight` | `fast`,淡入 80ms、淡出 60ms | 高亮直接到位,淡入淡出保留 |
| 按压 | 无(行没有按压形变) | 无 | 无 |
| 焦点 | `Indicator`(一个共用的焦点环) | `fast`,淡出 60ms | 环直接到位 |
| 选中(整行底色) | `Indicator` | `moderate`,透明度 80ms | 直接到位 |
| 选中(圆点进入) | `Presence` | `fast`,从 scale 0.3 / opacity 0 | 只淡入 |
| 选中(圆点离开) | `Presence` | 40ms,缩到 0.3 并淡出 | 只淡出 |
| 选中(文字字重与颜色) | 无(过渡) | 80ms | 保留 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换 | 无 | 无 | 无 |
| 布局变化 | `Highlight` / `Indicator` 重新测量 | 直接到位 | 同左 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无(挂载时已选中的直接显示) | 无 | 无 |

## 细节

### 结构

- D1 组容器:纵向 flex,行间距 2px,宽 288px、`max-width:100%`,`position:relative`,`user-select:none`,无内边距。
- D2 层次从下到上:选中底色(整组一个)→ 悬停高亮 → 行(`z-index:10`)→ 焦点环(`z-index:20`)。底色与高亮 `pointer-events:none`。
- D3 每行:圆圈 + 间距 + 文字,垂直居中,整行可点,`cursor:pointer`。

### 尺寸

| 项 | default | compact |
|---|---|---|
| 行最小高度 | 36px | 28px |
| 行上下内边距 | 12px | 8px |
| 行左右内边距(`pad-control`) | 12px | 10px |
| 圆圈与文字间距(`gap`) | 8px | 4px |
| 圆圈 | 16×16 | 14×14 |
| 圆点 | 8×8 | 7×7 |
| 文字(body) | 13/20 | 12/18 |

| 圆角档 | 行、高亮、选中底色(`radius-item`) | 焦点环 |
|---|---|---|
| rounded | 8 | 10 |
| pill | 20 | 22 |
| sharp | 1 | 3 |

- D4 圆圈和圆点在任何圆角档下都是正圆。
- D5 行高是 `min-height`:长文字换行时行长高。

### 文字

- D6 body 字号行高;未选 `'wght' 400, 'opsz' 14`,选中 `'wght' 550, 'opsz' 18`。
- D7 字重只随选中变化;颜色在选中、悬停、焦点时都变为前景色。
- D8 两层文字叠在同一 grid 单元:底层常驻 semibold 且不可见(`aria-hidden`)撑住宽度,上层可见;切换字重不重排。
- D9 两层都做 `text-box: trim-both cap alphabetic`;`overflow-wrap:anywhere`、`min-width:0`。
- D10 字重与颜色过渡 80ms,曲线 `cubic-bezier(0.4,0,0.2,1)`。

### 颜色

| 行状态 | 圆圈边框(1.5px) | 圆点 | 文字 | 行底色 |
|---|---|---|---|---|
| 未选,静止 | `--zx-border` | 无 | `--zx-muted-foreground` | 无 |
| 未选,高亮 | `--zx-foreground` 40% | 无 | `--zx-foreground` | `--zx-hover` |
| 选中,静止 | 透明 | `--zx-foreground` | `--zx-foreground` | `--zx-active` |
| 选中,高亮 | 透明 | `--zx-foreground` | `--zx-foreground` | `--zx-hover` 叠在 `--zx-active` 上 |

- D11 40% 用 `color-mix(in oklab, var(--zx-foreground) 40%, transparent)`;边框色过渡 80ms。
- D12 选中后边框透明,只靠圆点表示状态。

### 圆点与选中底色

- D13 圆点进入:opacity 0→1、scale 0.3→1,`fast` 弹簧。
- D14 圆点离开:opacity→0、scale→0.3,40ms。离开比进入快,视线应跟着新选中的一项走。
- D15 挂载时已选中的项不播进入动画。
- D16 选中底色整组只有一个,换选项时用 `moderate`(无回弹)从旧行滑到新行,不做逐行淡出淡入。
- D17 首次出现(挂载时已选,或从无选中到有选中)直接放在目标行,不滑不淡入;`value` 变为无匹配项时立即消失。
- D18 选中状态、`aria-checked`、回调在输入当帧改变;动画中途换选,从当前位置改道。

### 悬停高亮

- D19 整组一个高亮,等于目标行的尺寸位置,`--zx-hover`,圆角 `radius-item`。
- D20 进入组时在目标行原地淡入(80ms),行间 `fast` 滑动,离开时原地淡出(60ms)。指针经过大于 4px 的空白后按重新进入处理。
- D21 行间缝隙(4px 以内)保持当前行,点在缝里等于点亮着的行。
- D22 只响应鼠标;指针移动按帧合并;进入时目标已被键盘点亮则直接接管。
- D23 测量用布局偏移量,量好之前不显示;布局变化直接到位;只重绘离开和到达的两行。

### 焦点环

- D24 整组共用一个 1px `--zx-focus-ring`,在行外扩 2px,圆角比行大 2px。只在 `:focus-visible` 时出现;首次直接到位,之后用 `fast` 滑动;焦点离开组后淡出 60ms。
- D25 鼠标按下时阻止默认焦点移动,由脚本把焦点放到行上且不画环(脚本 focus 会被判为 `:focus-visible`);行内可交互子元素不拦截。

### 键盘与 ARIA

- D26 Roving tabindex:选中项 `tabindex=0`,其余 `-1`;没有选中项时第一项为 `0`,否则整组无法用键盘进入。
- D27 四个方向键都是“移动焦点并选中”,首尾循环;`Down`、`Right` 向后,`Up`、`Left` 向前。
- D28 `Home` / `End`:到首项 / 末项并选中。
- D29 `Space` / `Enter`:选中当前项,阻止默认行为。
- D30 键盘选中与点击走同一条路径,回调一致。
- D31 焦点同时点亮悬停高亮;焦点离开整组时熄灭。
- D32 ARIA:容器 `role="radiogroup"`(名称用 `ariaLabel`);行 `role="radio"`、`aria-checked`、`aria-label` 为项文字。表单提交另放视觉隐藏的原生 radio(`name`、`value`、`required`),对辅助技术隐藏且不可聚焦。查询行只按行部件标记,不按 `[role=radio]`。
- D33 点击已选中项不改变状态,不回调;单选组无法靠点击清空。
- D34 `size` 传给组后所有行生效。

## 边界

- 快速切换:底色、圆点从当前位置继续,最终状态与最后一次输入一致,不残留多个圆点。
- 触屏:无悬停高亮;点按即选中。
- 长文字:换行,行长高,底色与高亮跟随实测尺寸。
- 禁用:参照没有单项或整组禁用,本组件不提供。
- 单项组:方向键停在原处。
- RTL:圆圈在右;`Left` 向后、`Right` 向前(与原生 radio 一致)。
- 减少动态效果:底色、高亮、焦点环直接到位,圆点不缩放只淡入淡出。

## 示例

- `basic`:三项 `Daily`、`Weekly`、`Monthly`(value 同小写),默认 `daily`;组的 `ariaLabel` 为 `Digest frequency`。
- `playground`:同上;只传取值不等于默认值的属性。

## 验证

| 细节 | 测试 |
|---|---|
| D1–D5 | `radio_group.layout_and_radius_per_shape_size` |
| D6–D10 | `radio_group.semibold_on_select_without_width_change` |
| D11 D12 | `radio_group.colors_per_row_state` |
| D13–D15 | `radio_group.dot_enter_exit_and_none_on_mount` |
| D16–D18 | `radio_group.single_selected_fill_glides_and_retargets` |
| D19 D20 D22 | `radio_group.single_highlight_fade_on_enter_glide_between` |
| D21 | `radio_group.gap_click_hits_lit_row` |
| D23 | `radio_group.remeasure_snaps_and_repaints_two_rows` |
| D24 D25 D31 | `radio_group.focus_ring_keyboard_only` |
| D26–D30 D33 | `radio_group.roving_tabindex_and_arrow_select` |
| D32 D34 | `radio_group.aria_form_and_size` |
| 快速切换、减少动态效果、RTL | `radio_group.rapid_switch_settles`、`radio_group.reduced_motion`、`radio_group.rtl_arrows` |
| 触屏、长文字 | 人工 |
