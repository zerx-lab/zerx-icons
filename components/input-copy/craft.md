# InputCopy

参照:Fluid Functionalism 的 InputCopy;按钮语义参照 Button。不同之处:整行按钮没有按压收缩(参照没有按压反馈,反馈就是图标切换);左右内边距用逻辑属性。

显示一个值,点击整行即复制,结果在原地显示 2000ms。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停:值的文字底色、图标描边、操作区文字色 | 无(颜色与描边过渡) | fast,80ms | 保留 |
| 按压 | 无(按下没有任何视觉变化;松开即复制) | 无 | 无 |
| 焦点(键盘) | 无,焦点环当帧出现 | 无(`box-shadow` 过渡 80ms) | 保留 |
| 选中 | 无 | 无 | 无 |
| 打开与关闭(tooltip) | `Presence`(Tooltip 组件) | fast | 只淡入淡出 |
| 内容切换:copy ↔ check / × | `Swap` + 笔画描绘 | 进 fast 80ms,退 60ms | 只淡入淡出,不缩放;笔画直接画完 |
| 布局变化 | 无(状态切换时行宽、行高不变) | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 结构

```
root(纵向,间距 2px,data-part="input-copy")
├─ label(可选 span)
└─ button(整行;icon 变体时外面套 Tooltip)
   ├─ value  ── <mark> 值 </mark>
   └─ action ── icon:图标;button:图标 + 文字
```

- `align="right"`(默认):value 在前,action 在后。`align="left"`:action 在前,value 在后。
- button:`display: flex`,垂直居中,宽 100%,无边框、无底色,`cursor: pointer`,圆角 `radius-control`。
- value:`flex: 1`,`min-width: 0`,文字靠行首,等宽字体,`user-select: none`(按下是复制,不是开始选字),单行省略号。
- action:不收缩。

### 尺寸

| 项 | default | compact |
|---|---|---|
| 值与 `Copy` 文字、标签 | `body` 13/20px,`fw-normal` | 12/18px |
| value、action 上下内边距 | 8px | 4px |
| 行高(由内容撑出) | 36px | 26px |
| action 左右内边距 | 6px | 6px |
| action 内图标与文字间距(button 变体) | 6px | 6px |
| value 行首内边距 | `align="right"` 0;`"left"` 4px | 同 |
| label 行首内边距 | `align="right"` 0;`"left"` 4px | 同 |
| 图标(copy、check、×) | 14px | 14px |

- compact 行高是 26px(18 + 4 + 4),不是控件档的 28px,照参照实现。
- 触屏字号不放大(这里没有可编辑输入框)。

### 颜色

| 部位 | 静止 | 悬停整行 | 键盘焦点 | 禁用 |
|---|---|---|---|---|
| 标签 | `muted-foreground` | 不变 | 不变 | 随根节点半透明 |
| 值 | `foreground`,mark 透明底 | mark 底 = `accent` 20%(与透明混合),文字仍 `foreground` | 同静止 | 同静止,半透明 |
| 操作区(图标与文字) | `muted-foreground` | `foreground` | 同静止 | 同静止,半透明 |
| 外框 | 无 | 无 | 1px `focus-ring` 外环(仅 `:focus-visible`,随圆角) | 无 |

- mark 只包住文字本身,不铺满整行:看起来就是"会被复制的内容"。
- 复制失败的 × 图标为 `destructive`;button 变体里图标与 `Failed` 文字整组 `destructive`。成功的 check 用操作区颜色。
- 禁用:根节点 `opacity: 0.5`,`pointer-events: none`;button 带 `disabled`。
- 没有 filled、invalid、只读状态。

### 图标

- copy 图标:描边 1.5,整行悬停时 2,80ms。
- check:`viewBox="2 4 20 16"`,尺寸 14×14,路径 `M6 12L10 16L18 8`,圆头圆角,`currentColor`,无填充。
- ×:同样的画布,路径 `M9 9L15 15M15 9L9 15`。
- icon 变体里 check / × 描边 1.5,悬停 2(80ms);button 变体里固定 2。

### 复制与状态机

- 状态:`idle` / `copied` / `error`。
- 点击:先 `navigator.clipboard.writeText(value)`;失败时回退到 `execCommand("copy")`:临时 `textarea`(`readonly`、`position: fixed`、`opacity: 0`、字号 16px 避免 iOS 缩放),`select()` 后再 `setSelectionRange(0, 长度)`(iOS 上 `select()` 只移动光标),执行后移除。
- 原生目标:写系统剪贴板,失败进 `error`。
- 成功进 `copied` 并调用 `onCopy`;失败进 `error`,不调用。
- 2000ms 后回到 `idle`。2000ms 内再次点击重新计时。
- 每次复制都有一个递增计数作为 check / × 的 key:已经显示 `Copied` 时再点,新的 check 会重新进场并重画,不会毫无反应。
- 组件卸载时清掉计时器。

### 图标与文字的切换(`Swap`)

- 新旧叠在同一个 grid 格子里同时进行。
- 退场:透明度 1→0、缩放 1→0.8,60ms,无回弹缓出。
- copy 图标回来:透明度 0→1、缩放 0.8→1,fast 弹簧 80ms。
- check / × 进场:透明度 0→1、缩放 0.6→1,fast 弹簧 80ms;同时笔画 `pathLength` 0→1,80ms,缓出。
- 首次挂载不播动画。
- button 变体:图标 + 文字作为一组整体切换,缩放和透明度同上,文字为 `Copy` / `Copied` / `Failed`。每组文字下叠一份不可见的 `Copied` 占宽(文字靠行首),行宽与操作区宽度切换时不变。

### Tooltip(仅 icon 变体)

- 参数:延迟 500ms,距触发器 2px,默认在上方。内容:`idle` 时 `Copy to clipboard`,失败 `Copy failed`,成功 `Copied`;气泡里的文字直接替换。
- `pointerdown` 时先记下 tooltip 此刻是否可见(按下后它会立即关闭,事后读不到)。
- 复制后:按下时可见 → 强制打开并显示结果;不可见 → 强制关闭。点击从不凭空弹出用户没在看的提示。键盘激活视为不可见,保持关闭。
- 指针离开根节点:强制打开的提示关闭。指针重新进入:恢复正常的悬停提示(500ms)。
- 2000ms 到期后:强制关闭,直到指针离开再回来,避免在静止的指针下又冒出 `Copy to clipboard`;退场过程中不换文字。
- button 变体没有 tooltip。

### 键盘与焦点

| 键 | 行为 |
|---|---|
| Tab / Shift+Tab | 整行是唯一焦点目标 |
| Enter、Space | 复制(原生按钮) |
| Esc | 关闭 tooltip |

禁用时不在 Tab 顺序里。复制后焦点不动。

### ARIA

- button `type="button"`。
- 名称随状态:`Copied` / `Copy failed` / 有标签时 `Copy` / 无标签时 `Copy to clipboard`。
- 有标签时 `aria-labelledby="<按钮 id> <标签 id>"`,读作 "Copy <label>"。
- 装饰图标与占宽的不可见文字 `aria-hidden`。

## 示例

宽 288px。长值用 `npx shadcn@latest add https://www.fluidfunctionalism.com/r/input-copy.json`。

- `basic`:只有长值。
- `with-label`:标签 `Install command` + 长值。
- `button-variant`:`variant="button"` + 长值。
- `left-aligned`:纵向间距 16px,icon 与 button 两个变体都 `align="left"`。
- `disabled`:标签 `Invite code`,值 `ABCD-1234-EFGH`,禁用。
- `copy-callback`:标签 `Share link`,值 `https://fluidfunctionalism.com/r/input-copy`;下方间距 8px,说明文字(`caption`,`muted-foreground`,左内边距 4px)`Copied N times`,N 为 1 时用 `time`。

## 边界

- 值很长:单行省略号,复制的仍是完整值;操作区不被挤压。
- 连点:每次都写剪贴板、重播 check、重置 2000ms;状态以最后一次为准。
- 成功后失败(或反之):直接 `Swap` 到新图标。
- 触屏:点整行复制;无悬停底色;没有 hover tooltip。
- 禁用:不响应点击与键盘,`onCopy` 不触发。
- RTL:flex 顺序自然镜像,内边距用逻辑属性;值按页面文字方向显示。
- 减少动态效果:只保留淡入淡出,2000ms 时序不变。

## 验证

| 细节 | 测试 |
|---|---|
| 结构顺序随 `align` 变化 | `input_copy_align_orders_action` |
| 两档行高 36 / 26 | `input_copy_row_height_per_size` |
| 悬停 mark 底色、描边、操作区颜色 | `input_copy_hover_tints_value` |
| 焦点环只在键盘焦点出现 | `input_copy_focus_ring_keyboard_only` |
| 剪贴板写入与回退 | `input_copy_falls_back_to_exec_command` |
| 失败显示 × 且不调 `onCopy` | `input_copy_failure_state` |
| 2000ms 复位、连点重新计时 | `input_copy_resets_after_2000ms` |
| 重复复制重播描绘 | `input_copy_replays_check` |
| 行宽不随状态变化 | `input_copy_button_width_stable` |
| tooltip 强制开 / 关、离开与重入 | `input_copy_tooltip_choreography` |
| 无障碍名称随状态 | `input_copy_accessible_name_tracks_status` |
| 禁用 | `input_copy_disabled_is_inert` |
| 长值省略号、复制完整值 | `input_copy_truncates_and_copies_full_value` |
| 减少动态效果无缩放 | `input_copy_reduced_motion_fades_only` |
| 切换与描绘的观感(1/10 速度) | 人工 |
