# Button

参照:本身是第一批标杆组件,对照 Fluid Functionalism 的 Button;不同之处:Enter 按住时与 Space 一样呈按下态;减少动态效果时按压内缩直接到位;链接写法用 `href`,不提供 `asChild`。

## 结构

```
button(根,定位容器,不画背景)
├─ surface      绝对定位,四边各内缩 1px,圆角继承根;底色与外扩阴影画在这里
└─ content      相对定位、行内 flex、居中,gap 继承根
   ├─ leading-icon?  
   ├─ label
   ├─ trailing-icon? / shortcut?
   └─ spinner?   loading 时绝对定位铺满 content,居中
```

`href` 存在时根是 `<a>`,内部结构相同。

## 尺寸

| size | 高 | 宽 | 左右 padding | 有图标一侧 padding | gap | 文字 role | 图标 |
|---|---|---|---|---|---|---|---|
| `default` | 36 | 随内容 | 16 | 12 | 6 | `body` 13/20 | 16 |
| `compact` | 28 | 随内容 | 12 | 8 | 4 | `body` compact 12/18 | 14 |
| `icon` | 36 | 36 | 0 | — | — | — | 16 |
| `icon-compact` | 28 | 28 | 0 | — | — | — | 14 |

字重一律 `fw-normal`。圆角 `radius-control`(sharp 1 / rounded 8 / pill 20)。不传 `size` 时跟随外层的尺寸设置(`compact` 区域内得到 `compact`),`icon` 与 `icon-compact` 只能显式指定。

## 颜色

表中“底色”画在 surface 上;“外环”是 surface 的 1px `box-shadow` 扩展。

| variant | 文字 | 静止 | 悬停 | 按下 | 保持按下(`active`) |
|---|---|---|---|---|---|
| `primary` | `background` | `foreground` | `foreground` 90% 混 `background`(oklab,不透明) | `foreground` 80% 混 `background` | 同按下色 |
| `secondary` | `foreground` | `tint` | `tint-hover`(比静止浅) | `tint` | `tint` |
| `tertiary` | `foreground` | 透明 + 1px `border` 环 | 底色 `hover`,环不变 | 底色 `active`,环内移 | 底色 `active` |
| `ghost` | `muted-foreground`,悬停时 `foreground` | 透明 | 底色与外环 `hover` | 底色与外环 `active` | 底色与外环 `active`;文字仍只在悬停时变 `foreground` |
| `destructive` | 浅色 red-700 `oklch(50.5% 0.213 27.518)`,深色 red-400 `oklch(70.4% 0.191 22.216)` | red-500 `oklch(63.7% 0.237 25.331)`:浅色 15% / 深色 20% 透明度 | 浅色 25% / 深色 30% | 回到 15% / 20% | 25% / 30% |

- disabled:整个按钮 `opacity: 0.5`,不接收指针事件;颜色保持静止值。
- loading:颜色保持静止值,不变淡(只是在忙,不是不可用)。
- focus-visible:根外侧 1px `focus-ring`(box-shadow,无偏移),圆角同按钮。鼠标点击不显示。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | 无(底色、文字色、图标线宽过渡) | `fast`(80ms) | 保留 |
| 按压 | `Press` | 按下 `fast`;松开 180ms `cubic-bezier(0.23,1,0.32,1)` | 内缩直接到位,颜色过渡保留 |
| 焦点 | 无,焦点环当帧出现 | 无 | 同 |
| 选中 | 无;`active` 只是固定成按下色 | `fast`(颜色) | 同 |
| 打开与关闭 | 无;由它打开的弹层打开时保持按下色 | `fast`(颜色) | 同 |
| 内容切换 | 无;loading 时内容当帧隐藏、spinner 当帧出现 | 无 | 同 |
| 布局变化 | 无 | 无 | 同 |
| 拖动 | 无 | 无 | 无 |
| 加载 | spinner 循环(见 D9) | 1s 一圈 | 2s 一圈,不停 |

## 细节

- **D1 静止几何**:surface 内缩 1px,再用同色 1px 外扩阴影补齐到根的边界,所以看到的外沿等于根的盒子;外沿圆角是 `radius-control` + 1(阴影扩展带来的),surface 自身圆角是 `radius-control`。
- **D2 按下几何**(`primary`/`secondary`/`ghost`/`destructive`):外扩阴影从 1px 收到 0,看到的底色四边各内缩恰好 1px,任何宽度都一样。不能用 `scale`:400px 宽的按钮缩 2% 横向 8px、纵向不到 1px,会变形。内容不动。
- **D3 `tertiary` 的环**:静止是 surface 外侧的 1px `border` 阴影(占根边界内最外 1px);按下时外阴影归零、同时出现 1px 内阴影,环整体向内移 1px。静止与按下两个阴影都要一直声明(另一个宽度为 0),否则无法过渡。
- **D4 时序**:`box-shadow` 按下时 80ms,松开时 180ms `cubic-bezier(0.23,1,0.32,1)`;`background-color` 两个方向都是 80ms `ease`。按得快、回得慢:两边一样快会显得抖。
- **D5 半透明底色**:`secondary` 与 `destructive` 的底色半透明,跟随所在表面或带色的 Banner;外扩阴影只画在 surface 盒子之外,两层不会叠深。
- **D6 图标**:比文字一侧少 4px padding(default 12、compact 8)。图标 `stroke-width` 静止 1.5,悬停 2,80ms 过渡;文字不变粗。`icon`/`icon-compact` 同样适用。图标颜色 `currentColor`。
- **D7 文字**:`text-box: trim-both cap alphabetic`,按大写高度与基线居中;按钮高度固定,裁剪不改变布局。`white-space: nowrap`,文字是按钮的最小宽度,一行放不下时整个按钮换行或溢出,不挤压文字。
- **D8 `shortcut`**:键帽见 `kbd`,键帽之间 2px,与 label 的间距用按钮 gap。占用尾部图标的位置与 padding(12 / 8),所以尾部要么是图标要么是快捷键;两者都传时仍按此顺序渲染:尾部图标在前,键帽在后。`primary` 上用 `inverted` 色调,其余用默认。字符串按字符拆键(`"⌘↵"` → `⌘` `↵`,`"Ctrl+K"` → `Ctrl` `K`),数组按项原样显示;**不做平台换算**。只显示,不绑定按键。`icon*` 尺寸忽略它。
- **D9 loading**:label、图标、键帽保留在原位但 `opacity: 0`,按钮宽度不变。spinner 尺寸同图标(16 / 14),`viewBox 0 0 16 16`,圆心 (8,8),`r=6.25`,`currentColor`,线宽 1.5,圆头线帽,`pathLength=100`,圆旋转 -90°。外层组绕中心 0→360°,弧长同步呼吸:0%/100% `dasharray 0.01 49.99; dashoffset -25`,50% `dasharray 26 24; dashoffset -12`;两个动画都是 1s `cubic-bezier(0.65,0,0.35,1)` 无限循环。效果是两段对称的弧在转得快时拉长到 26%、停顿时缩成两个点(左右各一)。dash 放在 25%/75% 处,避免跨过路径起点多出线帽;用 0.01 而不是 0,否则 Safari 画不出圆点。
- **D10 loading 的行为**:按钮禁用、`aria-busy="true"`、不响应悬停与按压,但不变淡。
- **D11 保持按下**:`active=true`,或按钮带 `aria-haspopup`(值不是 `dialog`)且 `aria-expanded="true"` 时,固定成“保持按下”色、尺寸为静止(1px 外扩仍在),悬停不再改底色;真正按下时仍内缩 1px。弹层打开后指针已离开,`:hover`/`:active` 无法表示“开着”。对话框盖住触发按钮,所以不算。同时 loading 时仍用“保持按下”色。
- **D12 指针**:`cursor: pointer`,`user-select: none`;命中区域等于根盒子,按下内缩不改变命中区域。
- **D13 链接**:有 `href` 时渲染 `<a>`,不加 `role="button"`,空格不触发;`external` 时 `target="_blank" rel="noopener noreferrer"`。
- **D14 默认类型**:原生按钮默认 `type="button"`,不意外提交表单。

## ARIA 与键盘

- 原生 `<button>`;Enter(按下时)与 Space(松开时)触发。按住期间呈按下态。
- Tab 顺序即 DOM 顺序;没有方向键行为。
- `shortcut`:键帽 `aria-hidden`,根上写 `aria-keyshortcuts`,按 `⌘→Meta`、`⇧→Shift`、`⌥/Option→Alt`、`⌃/Ctrl→Control`、`↵/⏎/Return→Enter`、`⌫→Backspace`、`⎋/Esc→Escape`、方向键 `→Arrow*`、`␣→Space`、`Cmd→Meta`,用 `+` 连接(`"⌘↵"` → `Meta+Enter`)。可访问名只含 label。
- 仅图标按钮必须传 `label`(写到 `aria-label`)。

## 边界

- **E1** 移出按钮后松开:不触发。
- **E2** 快速连点:每次按下当帧内缩,松开动画可被下一次按下打断并从当前值继续。
- **E3** 触屏:没有悬停样式(只在 `hover: hover` 下生效),按下态照常。
- **E4** disabled:不可聚焦、不触发、无悬停按压。`<a>` 禁用时去掉 `href` 并写 `aria-disabled="true"`。
- **E5** loading 中:原生按钮被禁用,不在 Tab 序列里,结束后恢复可聚焦。
- **E6** 宽度拉满(`width: 100%`):内容居中,按压仍是每边 1px。
- **E7** 长文字:不换行不省略,按钮变宽。
- **E8** RTL:leading/trailing 按行内起止镜像,少 4px 的 padding 跟着图标走;键帽组内部保持 `dir="ltr"`。
- **E9** 减少动态效果:见状态变化表。

## 示例内容

- `variants`:一行五个样式(Primary、Secondary、Tertiary、Ghost、Delete),下方间隔 32px 是同样五个、宽度拉满的纵排(间距 8px);容器收缩到上面一行的宽度。
- `icons`:`Add item`(前置加号)、`secondary` `Continue`(后置箭头)、`tertiary` `Filter`(前置搜索 + 后置箭头)。
- `shortcut`:`Insert` `⌘↵`;`secondary` `Find` `⌘K`;`tertiary` `Save` `["Ctrl","S"]`。
- `loading`:`Publish`(点击后 loading 2 秒)、`secondary` `Syncing`(常驻 loading,带前置图标)、`Unavailable`(disabled)。

## 验证

| 项 | 测试 |
|---|---|
| 尺寸表、颜色表 | `button_size_and_variant_metrics`(量高宽、padding、gap、计算样式);颜色两主题人工比对 |
| D1 D2 | `button_press_shrinks_surface_1px_each_side` |
| D3 | `button_tertiary_ring_moves_inward` |
| D4 | `button_press_release_timing`(逐帧采样);人工 1/10 速度 |
| D5 | `button_secondary_tint_on_tinted_surface`,人工 |
| D6 | `button_icon_side_padding_and_hover_stroke` |
| D7 E6 E7 | `button_label_nowrap_and_full_width` |
| D8 | `button_shortcut_caps_and_aria_keyshortcuts` |
| D9 | `button_loading_keeps_width`;弧形呼吸人工看 |
| D10 E5 | `button_loading_is_busy_disabled_not_dimmed` |
| D11 | `button_held_when_active_or_popup_expanded` |
| D12 D13 D14 | `button_element_semantics` |
| ARIA 与键盘 | `button_keyboard_press_feedback_matches_pointer` |
| E1 E2 | `button_release_outside_no_click`、`button_rapid_press_interruptible` |
| E3 | `button_touch_no_hover` |
| E4 | `button_disabled_not_focusable` |
| E8 | `button_rtl_mirrors_padding` |
| E9 | `button_reduced_motion_snaps_press_slows_spinner` |
