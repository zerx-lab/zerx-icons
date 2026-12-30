# InputGroup

参照:Fluid Functionalism 的 InputGroup;指针命中规则同 Menu 的 `Highlight`。不同之处:没有 `index` 属性(顺序由子节点决定);`onChange` 改为 `onValueChange`,并支持非受控的 `defaultValue`。

一组带标签的文本字段共用一个指针命中范围。**没有独立的高亮元素,高亮不在字段之间滑动**:每个字段画自己的状态。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停:字段底色、图标颜色与描边 | 无(只用 `Highlight` 的命中判定,外观是颜色过渡) | fast,80ms | 保留 |
| 按压 | 无 | 无 | 无 |
| 焦点:内环颜色、图标 | 无(颜色过渡) | fast,80ms | 保留 |
| 选中 | 无 | 无 | 无 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换(错误出现、消失) | 无,当帧挂载与卸载 | 无 | 无 |
| 布局变化(错误撑开) | 无,直接到位 | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

例外 M3:字段各自画悬停底色。字段是带内环的独立输入框,彼此隔 12px 且中间有标签,共用滑动高亮会划过标签和错误文字。

## 细节

### 结构

```
InputGroup(纵向,间距 12px,宽 288px,max-width 100%,position: relative)
└─ InputField(纵向,间距 4px,cursor: text)
   ├─ label
   ├─ 框(图标 + input)
   └─ 错误(图标 + 文字,有 error 时才有)
```

`data-part`:`input-group`、`input-field`、`input-field-label`、`input-field-control`、`input-field-error`。`InputField` 只能放在 `InputGroup` 里。

### 尺寸

| 项 | default | compact |
|---|---|---|
| 框高 | 36px(固定,不靠上下内边距撑) | 28px |
| 框左右内边距 | 12px | 10px |
| 图标与输入文字间距 | 8px | 4px |
| 图标 | 16px | 14px |
| 标签与输入文字 | `body` 13/20px | 12/18px |
| 错误文字 | `caption` 12/16px | 11/14px |
| 错误图标 | 14px,描边 2 | 12px,描边 2 |
| 错误图标与文字间距 | 8px | 4px |

- 框的线是 **1px 内环**(inset box-shadow),不是边框:不占布局,文字起点距框外缘正好 12 / 10px。静止时内环不移动、不变粗。
- 圆角 `radius-control`。过渡属性:`color`、`background-color`、`border-radius`、`box-shadow`,80ms。
- `size` 写在 `InputGroup` 上,组内所有字段一起变;不传跟随外层。
- 触屏:输入文字 16px,框高不变;标签不放大。

### 文字与颜色

- 标签:`fw-normal`。同一 grid 格子里叠一份不可见的 `fw-semibold`(550,opsz 18)文字占宽,可见标签字重始终 400,标签列宽等于粗体宽。颜色 `muted-foreground`;有 `error` 时 `destructive`。悬停和聚焦不改标签颜色。
- 输入文字:`fw-normal`,`foreground`;占位 `muted-foreground`;input 本身无边框无底色无圆角、`outline: none`,宽 100%。
- 错误:`destructive`,图标与文字整组垂直居中,左边缘与框齐平(不缩进)。文字很长换行时图标在整块文字旁垂直居中。

| 状态 | 内环 | 框底色 | 前置图标 |
|---|---|---|---|
| 静止 | `border` | 透明 | `muted-foreground`,描边 1.5 |
| 指针在该字段上(标签、框、错误任一处) | `border` | `hover` | `foreground`,描边 2 |
| 聚焦 | `foreground` 40% | 透明(指针在上面也一样) | `foreground`,描边 2 |
| 已填写 | 同静止 | 同静止 | 同静止 |
| 有 error | `destructive` 50% | 透明 / 悬停时 `hover` | 按悬停与聚焦规则 |
| 有 error 且聚焦 | `foreground` 40% | 透明 | `foreground`,2 |
| 禁用 | `border` | 透明 | `muted-foreground`,1.5;整个字段 `opacity: 0.5`、`pointer-events: none` |
| 只读 | 同静止 / 悬停 / 聚焦 | 同左 | 同左 |

失焦后仍有 error 就回到红色内环。

### 指针规则

- 字段"点亮" = 指针在它上面 **或** 它聚焦。所以 Tab 过去和鼠标移过去提示一样;可以同时有两个字段的图标点亮(一个聚焦、一个悬停)。
- 只认指针所在的字段;在 12px 缝隙或组外时没有字段悬停。
- 禁用字段永远不点亮。
- 在框内任意处(图标、内边距)按下鼠标:`preventDefault` 并聚焦 input。直接按在 input 上不干预,保持原生的光标定位。
- 点标签聚焦 input。整个字段 `cursor: text`。
- 布局变化或滚动后,指针下的字段即点亮的字段。触屏(`hover: none`)不显示悬停。

### 键盘与焦点

| 键 | 行为 |
|---|---|
| Tab / Shift+Tab | 按字段文档顺序移动 |
| Enter | 原生表单提交 |

其余为原生输入框行为。

### ARIA

- `label` 用 `for` 指向 input(自动生成 id,或用传入的 `id`)。`labelHidden` 时标签只做视觉隐藏(sr-only),名称与关联保留。
- 有 `error`:input `aria-invalid="true"`,错误节点 id 写进 `aria-describedby`;错误消失时一起移除。
- 错误图标与占宽文字 `aria-hidden`。

## 示例

组宽 288px。

- `basic`:一个字段,标签 `Search`,占位 `Search teamspaces…`,search 图标。
- `multiple-fields`:`Name`(占位 `Your name`,无图标);`Email`(占位 `you@example.com`,mail 图标)。
- `error-state`:`Email`,mail 图标,默认值 `bad@`,`error="Please enter a valid email address."`。

## 边界

- 快速划过多个字段:任一时刻最多一个字段有悬停底色;底色用 80ms 过渡淡出,不滑动。
- 输入内容很长:input 内横向滚动,图标不收缩。
- 标签很长:换行。
- 触屏:只有聚焦态,没有悬停态;点框内任意处聚焦。
- 有无图标混排:无图标字段的文字从内边距处开始,不为图标留位。
- RTL:图标在行首(右侧),内边距用逻辑属性。
- 减少动态效果:只有颜色与描边过渡,不变。

## 验证

| 细节 | 测试 |
|---|---|
| 间距 12 / 4px、宽 288px、两档框高 | `input_group_geometry_per_size` |
| 指针在字段任一处点亮,缝隙不点亮 | `input_group_hover_follows_pointer` |
| 聚焦点亮图标,与悬停可并存 | `input_group_focus_lights_icon` |
| 聚焦内环盖过 error,失焦恢复 | `input_group_focus_wins_over_error` |
| 禁用字段不亮、不可聚焦 | `input_group_disabled_never_lights` |
| 点图标 / 内边距聚焦,点 input 保留光标位置 | `input_group_frame_press_focuses_input` |
| 标签列宽按粗体预留 | `input_group_label_reserves_bold_width` |
| `labelHidden` 仍有名称 | `input_group_hidden_label_keeps_name` |
| error 的 aria-invalid 与 describedby | `input_group_error_wiring` |
| 触屏无悬停、16px 字号 | `input_group_touch` |
| 错误图标对齐与换行观感、RTL | 人工 |
