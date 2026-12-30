# Input

参照:Fluid Functionalism 的 Input(外框与 Select trigger 相同);标杆组件里没有文本输入框。不同之处:左右方向相关的样式一律用逻辑属性(RTL 时镜像);校验状态的属性名是 `invalid`。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | 无(颜色过渡:`background-color`、`border-color`) | fast,80ms,进出对称 | 保留 |
| 按压 | 无 | 无 | 无 |
| 焦点 | 无(颜色过渡:`border-color`、`background-color`) | fast,80ms | 保留 |
| 选中(文字选区) | 无 | 无 | 无 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换(file 选中文件后图标与文字变色) | 无(图标 `color` 过渡;文字颜色直接切换) | 图标 fast,80ms | 保留 |
| 布局变化 | 无(尺寸档、圆角切换直接到位) | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |
| 进入或离开 invalid | 无(`border-color` 过渡) | fast,80ms | 保留 |
| number 步进按钮悬停 | 无(按钮自己的 `color`、`background-color` 过渡) | fast,80ms | 保留 |

`Input` 不加任何缩放、位移、焦点环或外发光。

## 细节

### 结构

- 默认就是一个原生 `input`(原生目标:框架的无样式输入框),`data-part="input"`,宽 100%,`min-width: 0`。调用方的 class / style 落在 input 上。
- `type="file"`:外包一层 `position: relative` 的块级 wrapper(`data-part="input-file"`,宽 100%),里面是文件图标 + input。
- `type="number"`:外包同样的 wrapper(`data-part="input-number"`),里面是 input + 右端步进按钮组(顺序:减、加)。
- `type` 默认 `text`。

### 尺寸

| 项 | default | compact |
|---|---|---|
| 高(含 1px 边框,border-box) | `control` 36px | 28px |
| 左右内边距 | 12px | 10px |
| 文字 | `body` 13/20px | 12/18px |
| 字重 | `fw-normal`(400,opsz 14) | 同 |
| 图标 | 16px | 14px |

- 尺寸档:组件的 `size` > 祖先的 `data-zx-size` > `default`。
- 触屏(`@media (pointer: coarse)`):只把字号改成 16px,行高和控件高度不变,否则 iOS Safari 聚焦时会缩放页面。占位文字同样是 16px。
- 边框 1px,静止时就在,任何状态都不改粗细,所以与旁边的 Select 逐像素对齐。
- 圆角 `radius-control`(rounded 8px、pill 20px、sharp 1px)。

### 颜色

| 状态 | 边框 | 底色 | 文字 | 其他 |
|---|---|---|---|---|
| 静止 | `border` | 透明 | `foreground`;占位 `muted-foreground` | |
| 悬停 | `border`(不变) | `hover` | 同上 | |
| 聚焦(`:focus`,鼠标点击也算) | `foreground` 40% | 透明(即使指针还在上面) | 同上 | 无焦点环,`outline: none` |
| 已填写 | 同静止 | 同静止 | `foreground` | |
| invalid | `destructive` 50% | 同静止 / 悬停 | 同上 | |
| invalid + 聚焦 | `foreground` 40% | 透明 | 同上 | 失焦后仍 invalid 就回到红色 |
| 禁用 | `border` | 透明 | 同上 | 整体 `opacity: 0.5`,`pointer-events: none` |
| 只读 | 与静止、悬停、聚焦完全相同 | 同左 | `foreground` | 没有专门样式 |

- 焦点样式必须盖过 invalid:改值的时候不该一直亮红。CSS 里 `[aria-invalid]:focus` 的优先级要高于 `[aria-invalid]`。
- 选区底色跟全局 `::selection`:`accent` 浅色 25%、深色 40%,文字色不变。

### `type="file"`

- 图标:file 图标,描边 1.5,绝对定位在行首,距边 12px(compact 10px),垂直居中,`pointer-events: none`,`aria-hidden`。未选文件 `muted-foreground`,选了之后 `foreground`。
- input 上下内边距 7px(compact 4px):file input 从顶部排版,(36 − 2 − 20) / 2 = 7,(28 − 2 − 18) / 2 = 4。
- 行首内边距 36px(12 + 16 + 8),compact 28px(10 + 14 + 4);行尾仍是 12 / 10px。
- 未选文件时整个 input 的文字是 `muted-foreground`,选了文件变 `foreground`;清空选择后变回。
- 浏览器自带的「Choose File」按钮:无边框、透明底、内边距 0、行尾外边距 8px(两档相同)、`cursor: pointer`、字体字号继承、颜色 `foreground`(始终全对比度)。
- 原生目标:用系统文件对话框;显示内容为按钮文字「Choose File」+ 8px + 文件名或「No file chosen」,颜色规则同上。

### `type="number"`

- 隐藏浏览器自带的步进箭头(`appearance: textfield`,两个 webkit spin button 设 `appearance: none`)。
- input 行尾内边距 68px(4 + 28 + 28 + 8),compact 54px(2 + 24 + 24 + 4)。
- 按钮组绝对定位,距行尾 4px(compact 2px),撑满高度并垂直居中;两个按钮紧挨,间距 0。
- 按钮 28×28px(compact 24×24),圆角 = `radius-control` − 内缩量,小于 0 取 0(rounded 4 / 6,pill 16 / 18,sharp 0 / 0)。
- 图标 minus / plus,16 / 14px,描边 1.5。
- 静止 `muted-foreground`;悬停底 `hover`、字 `foreground`,80ms;按下没有额外样式。每个按钮画自己的悬停底(只有两个按钮,不共用高亮;要共用高亮的是 NumberField)。
- input 禁用或只读时两个按钮 `disabled`、`pointer-events: none`,外观不变淡。到达 min / max 时按钮**不**禁用,点了没有变化。
- 点击一次走一步,没有长按连发。按钮 `tabindex="-1"`,`mousedown` 时 `preventDefault`,焦点原来在 input 上就留在 input 上。
- 步进语义同原生 `stepUp()` / `stepDown()`:`step` 默认 1;步进基点是 `min`,没有 `min` 用初始值,再没有用 0;当前值不在步进网格上时,先对齐到所按方向的下一格;结果限制在 `[min, max]` 内的网格值;空值按 0 起步。`step="any"` 时步长为 1,结果限制在 `[min, max]`。
- 走完一步要派发 `input` 事件,让 `onValueChange` 收到新值,和手打的一样。

### 键盘与焦点

| 键 | 行为 |
|---|---|
| Tab / Shift+Tab | 按文档顺序进出;number 的步进按钮不在 Tab 顺序里 |
| ↑ / ↓(number) | 原生步进 |
| Enter | 原生行为(在表单里提交) |

其他键全部是原生输入框行为。

### ARIA

- `invalid` → `aria-invalid="true"`。
- 名称来自 `<label for>`、`FieldLabel` 或 `ariaLabel`;占位文字不能代替名称。
- 说明与错误文字由 `Field` 写进 `aria-describedby`。
- 步进按钮 `type="button"`,`aria-label` 为 `Increase` / `Decrease`;图标 `aria-hidden`。

## 示例

- `basic`:宽 320px,`type="email"`,占位 `you@company.com`,`ariaLabel="Email"`。
- `with-field`:宽 320px,标签 `Username`,占位 `ada`,说明 `Choose a unique username for your account.`
- `invalid`:宽 320px,invalid 的 Field,标签 `Work email address`,默认值 `ada@anthropic`,错误 `Enter a valid email address`。
- `disabled`:占位 `Read-only workspace`,禁用,`ariaLabel="Workspace"`。
- `types`:宽 320px,纵向间距 12px:password(占位 `Password`)、number(占位 `Seats`,`min=1`)、file(`ariaLabel="Attachment"`)。
- `with-button`:宽 384px,横向间距 8px:email 输入框 + Button `Subscribe`。

## 边界

- 内容过长:原生输入框横向滚动,不换行不省略号;占位文字过长直接裁掉。number 和 file 的内边距保证文字不钻到按钮或图标下面。
- 快速操作:指针反复进出时颜色过渡从当前值继续;连点步进按钮每次都走一步。
- 触屏:没有悬停底;字号 16px;步进按钮保持 28 / 24px。
- 禁用:不可聚焦、不响应指针;file 与 number 的图标、按钮按上文规则。
- RTL:内边距、图标、步进按钮组用逻辑属性镜像;步进按钮组内顺序仍是先减后加(随 flex 方向镜像)。
- 减少动态效果:只有颜色过渡,保持不变。

## 验证

| 细节 | 测试 |
|---|---|
| 两档高度、内边距、字号 | `input_sizes_follow_prop_and_context` |
| pointer coarse 字号 16px 且高度不变 | `input_touch_font_keeps_height` |
| 悬停只加底色 | `input_hover_fills_without_moving_border` |
| 聚焦边框 foreground 40%、底色透明 | `input_focus_darkens_border_and_drops_hover` |
| invalid 红边、聚焦盖过、失焦恢复 | `input_focus_wins_over_invalid` |
| 禁用半透明且不响应 | `input_disabled_ignores_pointer` |
| 只读无专门样式、不能编辑 | `input_readonly_rejects_typing` |
| file 图标位置、内边距、选前选后颜色 | `input_file_mutes_until_picked` |
| number 内边距、按钮尺寸与圆角 | `input_number_stepper_geometry` |
| 步进遵守 min / max / step,`any` 步长 1 | `input_number_steps_on_grid_and_clamps` |
| 步进触发 `onValueChange` | `input_number_step_emits_change` |
| 按钮不抢焦点、不在 Tab 顺序 | `input_number_buttons_keep_focus` |
| 禁用 / 只读时按钮无效 | `input_number_buttons_inert_when_locked` |
| RTL 镜像 | 人工 |
| 颜色过渡手感、与 Select 并排对齐 | 人工 |
