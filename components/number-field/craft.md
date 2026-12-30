# NumberField

参照:Input(外框、颜色、尺寸完全沿用),步进按钮的悬停用 `Highlight`。不同之处:值是数字而不是字符串;步进按钮有长按连发、到边界禁用、按下底色和共用高亮;标签可以横向拖动改值。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停:输入框 | 无(颜色过渡,同 Input) | fast,80ms | 保留 |
| 悬停:步进按钮 | `Highlight`(横向,两项) | 滑动 fast 80ms;淡入 80ms,淡出 60ms | 不滑动,只淡入淡出 |
| 悬停:scrub 标签 | 无(`color` 过渡) | fast,80ms | 保留 |
| 按压:步进按钮 | 无缩放,底色变 `active`(当帧,按钮颜色过渡 80ms) | fast | 保留 |
| 焦点 | 无(边框颜色过渡) | fast,80ms | 保留 |
| 选中 | 无 | 无 | 无 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换:数值变化 | 无,文字当帧替换,**没有数字滚动** | 无 | 无 |
| 布局变化 | 无(等宽数字,数值变化不挪动任何东西) | 无 | 无 |
| 拖动:scrub | 值按指针位移离散步进,无惯性、无缓动;标签字重 400→550、颜色变 `foreground` | 字重与颜色 fast 80ms | 保留(不是位移动画) |
| 加载 | 无 | 无 | 无 |

## 细节

### 结构

```
NumberField(纵向,间距 4px,宽 100%,min-width 0,data-part="number-field")
├─ NumberFieldScrubArea(可选,是 label)
├─ NumberFieldGroup(相对定位的块;无子节点时自动渲染下面两项)
│  ├─ NumberFieldInput
│  └─ 步进按钮组:NumberFieldDecrement、NumberFieldIncrement(steppers=false 时没有)
└─ <input type="hidden">(传了 name 时)
```

不传 `children` 时只渲染一个 `NumberFieldGroup`。各部件离开 `NumberField` 使用要报错。

### 尺寸与颜色

输入框沿用 Input:高 36 / 28px,左右内边距 12 / 10px,`body` 13/20(12/18),`fw-normal`,触屏 16px,圆角 `radius-control`,1px 边框;另加 `font-variant-numeric: tabular-nums`。

| 状态 | 边框 | 底色 | 文字 |
|---|---|---|---|
| 静止 / 已填写 | `border` | 透明 | `foreground`;占位 `muted-foreground` |
| 悬停 | `border` | `hover` | 同上 |
| 聚焦 | `foreground` 40% | 透明 | 同上 |
| invalid | `destructive` 50%(聚焦时 `foreground` 40%) | 同上 | 同上 |
| 禁用 | `border`,`opacity: 0.5`,`pointer-events: none` | 透明 | 同上 |
| 只读 | 同静止 / 悬停 / 聚焦 | 同左 | `foreground` |

- 有步进按钮时输入框行尾内边距 68px(4 + 28 + 28 + 8),compact 54px(2 + 24 + 24 + 4)。
- 根节点带 `data-disabled`,自身不再加透明度(避免叠两次)。

步进按钮组与按钮:

- 绝对定位在输入框行尾,距边 4px(compact 2px),垂直居中;两个按钮 28×28(24×24),间距 0。
- 按钮圆角 = `radius-control` − 内缩量,最小 0:rounded 4(compact 6),pill 16(18),sharp 0。
- 图标 minus / plus,16 / 14px,描边 1.5,`aria-hidden`;部件的 `children` 可替换图标。
- 静止 `muted-foreground`;悬停 `foreground`(80ms);按下底色 `active`;禁用 `opacity: 0.5`,`pointer-events: none`。`cursor: pointer`。
- 按钮禁用的条件:整个字段禁用、只读、或该方向已到边界(值非空且 `value >= max` / `value <= min`)。
- 两个按钮共用一块 `hover` 色高亮,圆角同按钮,从 − 滑到 +;指针刚进入时原地淡入;禁用按钮不参与,高亮不会落在它上面。按钮放在 `NumberFieldGroup` 之外时没有共用高亮,各自用 `hover` 底色。

### 步进与长按

- `step` 默认 1;`format.style === "percent"` 时默认 0.01。`largeStep` 默认 `step × 10`,`smallStep` 默认 `step / 10`。
- 修饰键:Shift 用 `largeStep`,Alt 用 `smallStep`(同时按取 Shift)。键盘、按钮、scrub 一致。
- 走到所用步长的网格线上,网格原点是 `min`(没有则 0):
  - `amount` 为本次步长,`base = min ?? 0`,`from = 当前值 ?? 0`,`k = (from − base) / amount`
  - 加:`n = floor(k + 1e-9) + 1`;减:`n = ceil(k − 1e-9) − 1`
  - 结果 = `base + n × amount`,四舍五入到 `amount` 与 `base` 两者中较多的小数位,再限制到 `[min, max]`
  - 例:步长 5、无 min,从 12 加得 15,减得 10。
- "当前值"优先取还没提交的草稿(解析不了的草稿忽略,用原值;空草稿按空值)。
- 夹紧后与原值相同:不触发 `onValueChange`。
- 受控模式下以父级传回的值为下一步基准,父级拒绝的值不会成为基准。
- 按钮在 `pointerdown`(仅主键)时走一步,不等 `click`;同时对 `pointerdown` 和 `mousedown` 调 `preventDefault`,焦点留在原处。
- 长按:按下走 1 步 → 400ms 后开始每 60ms 一步,直到 `pointerup`、`pointercancel` 或窗口失焦(监听在 window 上,指针移出按钮不停)或组件卸载。修饰键以按下那一刻为准。到达边界后不再变化,按钮变禁用。
- `click` 事件的 `detail === 0`(辅助技术或键盘触发按钮)时走一步;鼠标点击的 `click` 忽略,避免走两步。

### scrub 标签(`NumberFieldScrubArea`)

- 是一个 `label`,`for` 指向输入框。`body` 字号(触屏不放大),`muted-foreground`,宽度随内容,`user-select: none`。
- 同一 grid 格子叠一份不可见的 `fw-semibold` 文字占宽:拖动时可见文字 400→550(80ms),下面的字段不动。
- 悬停 `foreground`;拖动中保持 `foreground` 并带 `data-scrubbing`。
- `cursor: ew-resize`;`touch-action: pan-y`:竖向滑动仍滚页面,横向滑动改值。
- 手势:主键按下时先提交草稿,记录起点,指针捕获;移动时累加水平位移,每满 `pixelsPerStep`(默认 4px)走一步并从累加值里扣掉,一次移动可走多步;向右加、向左减;修饰键按移动事件实时取。没有加速度和惯性,不锁定指针。
- 松开或取消:释放捕获。走过至少一步的拖动,吞掉随后的 `click`(不聚焦输入框);没拖动的单击像普通 label 一样聚焦输入框。
- 禁用或只读:`opacity: 0.5`,无 `ew-resize`、无悬停变色,拖动无效。

### 输入、解析、格式化

- 值类型 `number | null`,`null` 是空字段。显示文字 = `Intl.NumberFormat(locale, format).format(value)`,空值为空串。`locale` 默认 `en-US`(服务端与浏览器输出一致,hydration 不跳变)。`format` 里有运行环境不支持的选项时退回该 locale 的普通数字,不抛错。
- 打字时只保存草稿,原样显示,不校验、不触发事件。失焦或 Enter 时提交。
- 解析规则(按序):
  1. 去首尾空白;空串 → `null`。
  2. 删掉该 locale 的分组符(分组符是空白字符时删掉所有空白)。
  3. 文字里出现该 locale 的负号、`-` 或 `−` → 负数。
  4. 该 locale 的小数点换成 `.`。
  5. 删掉除数字和 `.` 之外的所有字符(货币符号、单位、`%` 都在这一步去掉)。
  6. 结果为空、只有 `.`、多于一个 `.` 或不是有限数 → 解析失败。
  7. 百分比格式除以 100(输入 `50` 或 `50%` 都是 0.5)。
- 解析成功:四舍五入到格式允许的最大小数位(`maximumFractionDigits`,百分比再加 2),夹紧到 `[min, max]`。例:step 为 1 时输入价格 19.99 保留 19.99。
- 解析失败:回到原值。Escape:丢弃草稿。
- 解析函数 `parseNumber(text, locale, percent)` 单独导出,返回 `number`、`null`(空)或 `undefined`(失败)。
- 原生目标按 en-US 规则实现同样的格式化与解析:分组 `,`、小数点 `.`;decimal 最多 3 位小数;currency USD 显示 `$24.00`;percent 显示 `25%`;unit millisecond 显示 `200 ms`。

### 键盘

| 键 | 行为 |
|---|---|
| ↑ / ↓ | 加 / 减一步;Shift 大步,Alt 小步;阻止默认 |
| PageUp / PageDown | 加 / 减 `largeStep`;阻止默认 |
| Home / End | 设了 `min` / `max` 且非只读时跳到边界并阻止默认;否则照常移动光标 |
| Enter | 提交草稿,不阻止默认(表单继续提交,提交时要拿到新值) |
| Escape | 有草稿时丢弃并阻止默认;没有草稿时放行(例如关闭对话框) |
| Tab | 只有输入框在 Tab 顺序里,步进按钮 `tabindex="-1"` |

- 输入法组字期间(`isComposing`)不处理。调用方在 `onKeyDown` 里 `preventDefault` 后内部不再处理。
- 长按方向键靠系统按键重复。鼠标滚轮不改值。

### ARIA

- 输入框 `type="text"`、`role="spinbutton"`、`aria-valuenow`(空值时省略)、`aria-valuemin`、`aria-valuemax`、`aria-valuetext` = 格式化文字(空时省略)。
- `autocomplete="off"`、`autocorrect="off"`、`spellcheck="false"`。
- `inputmode`:`min >= 0` 时,整数场景 `numeric`(步长是整数、非百分比、未设小数位)否则 `decimal`;其他情况 `text`(移动键盘要能输负号)。
- `invalid` → `aria-invalid`;`ariaLabel`、`ariaLabelledby`、`ariaDescribedby`、`placeholder`、`required`、`autoFocus` 都落在输入框上;`id` 是输入框的 id。放进 `Field` 时说明与错误自动关联到它。
- 按钮 `type="button"`,`aria-label` 为 `Increase` / `Decrease`,`aria-controls` 指向输入框。
- 隐藏 input 的值是原始数字(空值为空串),随字段禁用。

## 示例

宽 176px。

- `basic`:默认 3,`min=1`,`ariaLabel="Seats"`。
- `with-field`:标签 `Seats`,默认 5,1–50,说明 `One seat per person who edits.`
- `scrub-label`:scrub 标签 `Duration` + 字段,默认 200,0–1000,step 10,unit millisecond。示例上方说明文字:`Drag the label sideways to change the value, one step every 4px. Hold Shift for steps of ten, Alt for tenths.`
- `format`:纵向间距 12px:USD(24,min 0,`Price`);percent(0.25,0–1,`Opacity`);millisecond(200,min 0,step 50,`Duration`)。
- `min-max-step`:受控,初值 8,0–24,step 2,`Corner radius`;下方间距 8px 显示 `Value: 8`(13px,`muted-foreground`,等宽数字),空值显示 `Value: empty`。
- `states`:纵向间距 12px:默认 4 禁用(`Columns`);默认 2、`steppers={false}`(`Rows`)。

## 边界

- 快速连点:每次 `pointerdown` 都走一步,并先清掉上一轮连发计时器。
- 打字到一半直接按 ↑、点按钮或拖标签:从草稿的值起步。
- 空字段按加减:按 0 起算再夹紧(`min=5` 时加、减都得 5)。
- 很大的值或很长的单位:输入框内横向滚动,按钮不动。
- 浮点:步进结果按小数位舍入,0.1 + 0.2 显示 0.3。
- 触屏:无按钮高亮;按住按钮同样连发;标签横向滑动改值。
- 禁用:按钮、键盘、scrub 全部无效。只读:可聚焦可选中,不能改。
- RTL:按钮组与内边距用逻辑属性镜像;scrub 仍是向右加(物理方向)。
- 减少动态效果:高亮不滑动;其余只有颜色过渡。

## 验证

| 细节 | 测试 |
|---|---|
| 外框与 Input 一致、内边距、按钮几何、等宽数字 | `number_field_geometry_per_size` |
| 网格步进、浮点舍入、夹紧、空值起步 | `number_field_steps_on_grid` |
| Shift / Alt / PageUp / Home / End | `number_field_keyboard_map` |
| Enter 与失焦提交、Escape 丢弃、失败回退 | `number_field_draft_commit` |
| 解析:分组、货币、单位、百分比、各种负号、de-DE | `number_field_parse_number` |
| 长按 400ms / 60ms、停止条件 | `number_field_hold_repeats` |
| 一次鼠标点击只走一步,`detail=0` 走一步 | `number_field_click_steps_once` |
| 按钮不抢焦点、不在 Tab 顺序 | `number_field_buttons_keep_focus` |
| 边界处按钮禁用且不被高亮 | `number_field_bound_disables_button` |
| 高亮在两按钮间滑动 | `number_field_stepper_highlight` |
| scrub 每 4px 一步、吞 click、单击聚焦 | `number_field_scrub` |
| scrub 时标签加粗不挪布局 | `number_field_scrub_label_no_shift` |
| 受控拒绝值 | `number_field_controlled_rejects` |
| ARIA 值属性、inputmode、隐藏 input | `number_field_aria_and_form` |
| 长按与拖动手感 | 人工 |
