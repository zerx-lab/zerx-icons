# Textarea

参照:Input(同一套边框与颜色);不同之处:多行、高度随内容增长,pill 圆角降到 16px,内边距决定首行位置。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | 无(颜色过渡:`background-color`、`border-color`) | fast,80ms | 保留 |
| 按压 | 无 | 无 | 无 |
| 焦点 | 无(颜色过渡) | fast,80ms | 保留 |
| 选中 | 无 | 无 | 无 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换 | 无 | 无 | 无 |
| 布局变化(随内容增高、变矮) | 无,当帧直接到位 | 无 | 无 |
| 拖动 | 无(不能手动拖拽改大小) | 无 | 无 |
| 加载 | 无 | 无 | 无 |
| 进入或离开 invalid | 无(`border-color` 过渡) | fast,80ms | 保留 |

高度变化不加动画:打字时框追着光标动画会让文字上下晃。

## 细节

### 结构

- 单个原生 `textarea`(`data-part="textarea"`),宽 100%,`min-width: 0`,没有包裹层。`resize: none`。

### 尺寸

| 项 | default | compact |
|---|---|---|
| 文字 | `body` 13/20px,`fw-normal` | 12/18px |
| 上下内边距 | 7px | 4px |
| 左右内边距 | 12px | 10px |
| 最小高(3 行,含边框) | 76px = 3×20 + 14 + 2 | 64px = 3×18 + 8 + 2 |
| 最大高(10 行,含边框) | 216px = 10×20 + 14 + 2 | 190px = 10×18 + 8 + 2 |

- 上下内边距取 (36 − 2 − 20) / 2 = 7px、(28 − 2 − 18) / 2 = 4px:首行文字与同档 Input 里的文字位置相同。
- 高度随内容在最小与最大之间增长(`field-sizing: content`);超过 10 行后内部滚动,长段粘贴不会把表单顶出屏幕。
- 不支持 `field-sizing` 的浏览器停在最小高并滚动。
- 原生目标:高度 = 行数(含自动换行)× 行高 + 上下内边距 + 2,限制在最小与最大之间。
- 调用方传的 class 可以覆盖最大高。`rows` 在支持 `field-sizing` 的浏览器里不起作用。
- 触屏(`pointer: coarse`):字号 16px,行高仍是 20 / 18px,所以行数与高度不变。
- 边框 1px。圆角 `min(radius-control, 16px)`:rounded 8px、sharp 1px、pill 16px。多行大框用 20px 全圆角会像一团气泡。

### 颜色

| 状态 | 边框 | 底色 | 文字 | 其他 |
|---|---|---|---|---|
| 静止 | `border` | 透明 | `foreground`;占位 `muted-foreground` | |
| 悬停 | `border` | `hover` | 同上 | |
| 聚焦(`:focus`) | `foreground` 40% | 透明 | 同上 | `outline: none`,无焦点环 |
| 已填写 | 同静止 | 同静止 | `foreground` | |
| invalid | `destructive` 50% | 同静止 / 悬停 | 同上 | |
| invalid + 聚焦 | `foreground` 40% | 透明 | 同上 | 聚焦优先;失焦后回到红色 |
| 禁用 | `border` | 透明 | 同上 | `opacity: 0.5`,`pointer-events: none` |
| 只读 | 同静止 / 悬停 / 聚焦 | 同左 | `foreground` | 无专门样式 |

- 选区用全局 `::selection`(`accent` 浅色 25%、深色 40%)。
- 滚动条用系统原生样式。

### 键盘与焦点

| 键 | 行为 |
|---|---|
| Tab / Shift+Tab | 移出焦点(不插入制表符) |
| Enter | 换行,不提交表单 |

其余为原生多行输入行为,包括输入法组字。

### ARIA

- `invalid` → `aria-invalid="true"`。名称来自 `<label for>`、`FieldLabel` 或 `ariaLabel`;说明与错误由 `Field` 写进 `aria-describedby`。

## 示例

宽 384px。

- `basic`:占位 `Type your message here.`,`ariaLabel="Message"`。
- `with-field`:标签 `Feedback`,占位 `What worked, what didn’t?`,说明 `It grows with your text.`
- `invalid`:标签 `Bio`,默认值 `Hi`,错误 `Write at least 20 characters`。
- `disabled`:占位 `Comments are closed.`,禁用,`ariaLabel="Comment"`。
- `with-button`:纵向间距 8px,textarea(占位同 basic)+ Button `Send message`。

## 边界

- 长单词、长 URL:自动换行,不出现横向滚动。
- 一次粘贴几百行:当帧停在最大高,内部滚动,光标保持可见。
- 删空内容:回到最小高。
- 宽度变化导致换行数变化:高度直接跟上。
- 触屏:无悬停底;16px 字号。
- 禁用:不可聚焦、不可滚动(`pointer-events: none`)。
- RTL:左右内边距相同,文字方向跟随页面。
- 减少动态效果:只有颜色过渡,不变。

## 验证

| 细节 | 测试 |
|---|---|
| 最小 3 行、最大 10 行,两档高度 | `textarea_grows_between_three_and_ten_lines` |
| 超过 10 行内部滚动 | `textarea_scrolls_past_max` |
| 首行与 Input 对齐 | `textarea_first_line_matches_input` |
| pill 圆角 16px | `textarea_pill_radius_is_capped` |
| 颜色各状态、聚焦盖过 invalid | `textarea_focus_wins_over_invalid` |
| 禁用 | `textarea_disabled_ignores_pointer` |
| 触屏 16px 且高度不变 | `textarea_touch_font_keeps_height` |
| 高度变化无过渡 | `textarea_resizes_in_same_frame` |
| 长段粘贴、换行手感 | 人工 |
