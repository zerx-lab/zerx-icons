# Switch

参照:Fluid Functionalism 的 `Switch`。不同之处:

- 事件为 `onCheckedChange(next)`,支持非受控;不开放覆盖滑块弹簧的属性(禁止项 M1)。
- 按住 `Space` 时滑块呈按压形状(参照只有指针有按压反馈),以符合 `Press`“键盘触发时反馈相同”。
- RTL 下整体镜像;减少动态效果时滑块直接到位。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | `Press` 的悬停形态(滑块拉宽)+ 轨道颜色 | 形状 `moderate`,颜色 80ms | 形状直接变,颜色过渡保留 |
| 按压 | `Press`(滑块再拉宽并压扁) | `moderate` | 直接变 |
| 焦点 | 无(焦点环直接出现) | 无 | 无 |
| 选中 | `Indicator`(滑块移动)+ 轨道与文字颜色 | 移动 `moderate`,颜色 80ms | 滑块直接到位,颜色过渡保留 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换 | 无 | 无 | 无 |
| 布局变化(尺寸档切换) | 无 | `moderate` | 直接到位 |
| 拖动 | 滑块 1:1 跟手,松手交给弹簧 | `moderate` | 跟手照旧,松手直接到位 |
| 加载 | 无(挂载时直接到位) | 无 | 无 |

## 细节

### 结构

- D1 整行就是控件的指针区域:行内依次是轨道(可聚焦,`role="switch"`,内含滑块)和文字。行 flex 垂直居中,`cursor:pointer`、`user-select:none`、`touch-action:none`(否则浏览器把横向拖动当滚动,手势被取消)。行没有悬停底色。

### 尺寸

| 项 | default | compact |
|---|---|---|
| 行左右内边距 | 12px | 10px |
| 行上下内边距 | 8px | 4px |
| 轨道与文字间距 | 8px | 4px |
| 行高(由轨道决定) | 36px | 24px |
| 轨道 | 34×20 | 28×16 |
| 滑块(静止) | 16×16 | 12×12 |
| 滑块四周留白 | 2px | 2px |
| 行程 = 轨道宽 − 滑块 − 4 | 14px | 12px |
| 悬停加宽 | +2px | +2px |
| 按压加宽 | +4px | +3px |
| 按压压扁 | −4px | −3px |
| 文字(body) | 13/20 | 12/18 |

- D2 轨道和滑块圆角为全圆(rounded、pill);sharp 为 0。
- D3 compact 的悬停拉宽与 default 一样是 2px,只有按压幅度按滑块缩小,手感保持一致。

### 滑块几何(x、y 相对轨道左上角)

| 状态 | 宽 × 高 | x | y |
|---|---|---|---|
| 关,静止(default / compact) | 16×16 / 12×12 | 2 / 2 | 2 / 2 |
| 关,悬停 | 18×16 / 14×12 | 2 / 2 | 2 / 2 |
| 关,按压 | 20×12 / 15×9 | 2 / 2 | 4 / 3.5 |
| 开,静止 | 16×16 / 12×12 | 16 / 14 | 2 / 2 |
| 开,悬停 | 18×16 / 14×12 | 14 / 12 | 2 / 2 |
| 开,按压 | 20×12 / 15×9 | 12 / 11 | 4 / 3.5 |

- D4 开启状态下多出来的宽度向左长(x 减去多出的宽度),滑块外沿始终离轨道右端 2px,不会顶出去。
- D5 按压时 y 下移压扁量的一半,绕自身中线压扁。
- D6 按压优先于悬停。
- D7 x、y、宽、高全部用 `moderate`(无回弹)弹簧,可打断,从当前值继续。
- D8 挂载时直接放在目标位置,预先开启的开关不会滑一下。

### 颜色

| 项 | 静止 | 悬停 |
|---|---|---|
| 轨道,关 | `--zx-neutral` | `color-mix(in oklab, var(--zx-neutral), rgb(var(--zx-overlay)) 10%)`(浅色变深,深色变亮) |
| 轨道,开 | `--zx-accent` | `color-mix(in oklab, var(--zx-accent), black 8%)` |
| 滑块 | 纯白,阴影 `0 1px 3px 0 rgb(0 0 0/.1), 0 1px 2px -1px rgb(0 0 0/.1)` | 同左 |
| 文字,关 | `--zx-muted-foreground` | 同左 |
| 文字,开 | `--zx-foreground` | 同左 |

- D9 轨道与文字颜色过渡 80ms,曲线 `cubic-bezier(0.4,0,0.2,1)`;滑块两个主题下都是白色。
- D10 文字不换字重;做 `text-box: trim-both cap alphabetic` 使字形与轨道视觉居中,轨道比文字高,不改变布局。
- D11 焦点环:仅 `:focus-visible`,画在轨道上:2px `--zx-background` 间隔,外面 1px `--zx-focus-ring`,圆角同轨道。点击不出现。

### 悬停

- D12 悬停范围是整行,只认 `pointerType === "mouse"`;离开行即取消。触屏不会残留拉宽的滑块。

### 点击与拖动

- D13 点击行任意处(含文字、轨道)切换一次。轨道自身的切换事件不再冒泡到行,避免切两次。
- D14 主键按下(或触摸)即进入按压状态,捕获指针,记下按下点 x 和滑块**当前** x(弹簧途中按下也从当前位置起步,不跳)。
- D15 移动量 `|dx| < 2px` 仍算点击;达到 2px 进入拖动。
- D16 拖动中 `x = clamp(起始 x + dx, 2, 轨道宽 − 2 − 按压宽)`,即 default `[2, 12]`、compact `[2, 11]`,无缓动,1:1 跟手;滑块保持按压形状。指针移出行外仍跟手。
- D17 松手:中点 = (2 + 上限) / 2(default 7,compact 6.5)。当前 x 大于中点为开,否则为关,与从哪边拖起无关。与当前状态不同则切换,否则弹回静止位置;弹簧接过松手时的位置与速度。
- D18 拖动结束后同一次松手产生的 click 必须丢弃(标记保留到下一帧),不能二次切换。
- D19 系统取消手势(`pointercancel`)时弹回,不切换。
- D20 非主键按下不响应。

### 键盘与 ARIA

- D21 轨道是 tab 停靠点。`Space`:按住呈按压形状,松开切换;`Enter`:按下即切换。
- D22 `role="switch"`、`aria-checked`、`aria-labelledby` 指向文字。
- D23 受控(`checked`)与非受控(`defaultChecked`)。受控时只回调,不自己翻转;父级不更新则滑块弹回原位。
- D24 `disabled`:整行 `opacity:0.5`,不接收指针事件,不可聚焦,不回调。

## 边界

- 快速连点:每次都切换,滑块从当前位置反向。
- 触屏:点按和拖动都可用;在行上滑动不滚动页面。
- 长文字:文字换行,轨道不缩小、保持垂直居中。
- RTL:轨道在右,关在右端、开在左端;拖动方向与中点判断同步镜像。
- 减少动态效果:滑块位置与形状直接变化,颜色过渡保留。
- 强制颜色模式:轨道加系统色边框,滑块用系统前景色,开关状态可辨。

## 示例

- `basic`:`Sync in background`,默认关。
- `disabled`:`Beta features`,关且禁用。
- `playground`:`label` 默认 `Sync in background`;只传取值不等于默认值的属性(`label` 始终传)。

## 验证

| 细节 | 测试 |
|---|---|
| D1–D3 | `switch.geometry_per_size_and_shape` |
| D4–D6 | `switch.thumb_rect_rest_hover_press_on_off` |
| D7 D8 | `switch.thumb_spring_interruptible_and_still_on_mount` |
| D9–D11 | `switch.track_and_label_colors_and_focus_ring` |
| D12 | `switch.hover_ignores_touch` |
| D13 D18 | `switch.click_and_drag_toggle_exactly_once` |
| D14–D16 | `switch.dead_zone_and_clamped_tracking` |
| D17 D19 D20 | `switch.release_midpoint_and_cancel` |
| D21 D22 | `switch.keyboard_and_aria` |
| D23 D24 | `switch.controlled_reverts_and_disabled` |
| 快速连点、RTL、减少动态效果 | `switch.rapid_toggle`、`switch.rtl_mirrors`、`switch.reduced_motion` |
| 触屏滚动、长文字、强制颜色 | 人工 |
