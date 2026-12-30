# Checkbox

参照:Fluid Functionalism 的 `Checkbox`(方框与 `CheckboxGroup` 行里的方框是同一个)。不同之处:见「边界」里的 RTL 与减少动态效果两条;其余一致。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停(方框或所在 Field 行) | 无(边框色过渡) | `fast` 时长 80ms | 保留(纯颜色) |
| 按压 | 无(没有按压形变) | 无 | 无 |
| 焦点 | 无(焦点环直接出现) | 无 | 无 |
| 选中(勾画出) | `Swap` | 80ms easeOut | 改为 80ms 淡入,不画线 |
| 取消选中(勾收回) | `Swap` | 40ms easeIn | 改为 60ms 淡出 |
| 勾与横线互换 | `Swap` | 旧图形立即移除,新图形按画出处理 | 直接换,80ms 淡入 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换 | 无 | 无 | 无 |
| 布局变化 | 无 | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无(挂载时已选中的不播动画) | 无 | 无 |

## 细节

### 结构与尺寸

- D1 结构:一个方框(可聚焦、`role="checkbox"`),里面绝对居中一个 SVG 图形;表单场景另有一个视觉隐藏的原生 input。隐藏 input 用 `position:absolute` 且不带偏移量,不能用 `fixed`:每个 fixed 元素单独成层,长表格里会把页面切成几百个图层;放到远处祖先的左上角时,点 label 会让页面滚过去。
- D2 尺寸:

| 项 | default | compact |
|---|---|---|
| 方框 | 16×16 | 14×14 |
| 边框 | 1.5px solid | 1.5px solid |
| 圆角(rounded 与 pill) | 5px | 4px |
| 圆角(sharp) | 0 | 0 |
| SVG 画布 | 18×18 | 16×16 |

- D3 圆角固定为上表数值,`pill` 不把方框变成圆,避免和 radio 混淆。
- D4 SVG 比方框大 2px,居中后四周各露出 1px;`viewBox="0 0 24 24"`,描边 2(视图单位,实际约 1.5px / 1.33px),`linecap`、`linejoin` 都是 `round`,`fill="none"`,颜色 `--zx-foreground`,不接收指针事件。
- D5 路径:勾 `M6 12L10 16L18 8`;横线(indeterminate)`M7 12H17`。`indeterminate` 优先于 `checked`。
- D6 方框背景始终透明。选中后靠勾表示状态,不填色块。
- D7 `cursor: pointer`;不随布局收缩(`flex-shrink:0`)。

### 颜色

| 状态 | 边框 | 图形 |
|---|---|---|
| 未选,静止 | `--zx-border` | 无 |
| 未选,悬停(方框或 Field 行) | `--zx-foreground` 40% | 无 |
| 选中 / 半选,静止 | 透明 | `--zx-foreground` |
| 选中 / 半选,悬停方框 | `--zx-foreground` 40%(框重新出现) | `--zx-foreground` |
| `invalid` 且未选或半选(含悬停) | `--zx-destructive` 50% | 半选时 `--zx-foreground` |
| `invalid` 且选中 | 同普通选中 | `--zx-foreground` |
| `disabled` | 同上各行,整体 `opacity:0.5` | 同左 |

- D8 40% 的前景色用 `color-mix(in oklab, var(--zx-foreground) 40%, transparent)`,和 Input 的焦点边框是同一个中性色。
- D9 边框色过渡 80ms,曲线 `cubic-bezier(0.4,0,0.2,1)`。只过渡 `border-color`。
- D10 悬停所在的 Field 行(点 label 能切换的整行)时,方框和直接悬停方框的表现一样:label 也是点击目标,看起来就应当是。Field 行悬停时,禁用且选中的框保持透明。
- D11 焦点环:`:focus-visible` 时在方框外画 1px `--zx-focus-ring`(`box-shadow: 0 0 0 1px`),无偏移,圆角同方框。鼠标点击不出现。

### 勾的动画

- D12 画出:`pathLength` 0 → 1,80ms,easeOut。
- D13 收回:`pathLength` 1 → 0,40ms,easeIn。收回比画出快一倍,取消不需要被"看完"。收回期间节点保留,结束后才移除。
- D14 挂载时已选中(含 `defaultChecked`)直接显示完整的勾,不播画出动画,避免页面一加载就闪一排动画。
- D15 状态在输入当帧就改变(`aria-checked`、回调),动画只是跟上;收回中途再次选中,从当前长度继续画。

### 行为

- D16 点击方框或它的 `label` 切换。按下后移出再松开不触发(原生点击语义)。
- D17 受控(`checked`)与非受控(`defaultChecked`)都支持;非受控时组件内部保留状态,因为进出场动画需要在渲染时知道值。`onCheckedChange` 只报告 `boolean`。
- D18 `indeterminate` 状态下点击报告 `true`。`indeterminate` 由使用者控制,点击本身不清除它。
- D19 键盘:`Space` 切换;`Enter` 不切换,留给表单提交(和原生 checkbox 一致),即使包在 `<label>` 里也一样。
- D20 例外:放在 choice card 里(`FieldLabel` 直接包住整个 `Field`)时,`Enter` 也切换(忽略 `repeat`),因为整张卡片读作一个可选项。判定用 Field 组件的部件标记:最近的 field-label 祖先是否有直接子元素 field。
- D21 ARIA:`role="checkbox"`,`aria-checked` 为 `true` / `false` / `mixed`;`invalid` 写 `aria-invalid="true"`;名称来自关联的 `label`(`id` + `for`)或 `aria-label`;描述与错误文字由 Field 通过 `aria-describedby` 关联。
- D22 表单:`name`、`value`、`required` 生效,选中时随原生表单提交(默认值 `on`)。
- D23 `disabled`:`opacity:0.5`,不接收指针事件,不可聚焦,不切换。
- D24 尺寸解析顺序:组件 `size` > 外层尺寸设置 > `default`。

### 和 Field 组合时(示例用到)

- D25 水平排列:方框与文字间距 `--zx-gap`(8px / 4px),文字为 body(13/20,compact 12/18)`--zx-foreground`。带描述时方框对齐首行,向下偏移 2px(16px 框在 20px 行里居中,14 在 18 里同理);标题与描述之间 4px,描述用 caption `--zx-muted-foreground`;`invalid` 的行标题变 `--zx-destructive`,错误文字同色。这些样式属于 Field 组件,本组件只保证尺寸对得上。

## 边界

- 快速连点:每次点击都生效;动画从当前进度反向,不排队、不屏蔽输入。
- 触屏:没有悬停边框;点击即切换。
- 内容过长:方框不缩小,文字在 Field 里换行,方框仍对齐首行。
- RTL:方框在文字右侧(随文档方向);勾和横线不做镜像。
- 减少动态效果:不画线,图形用淡入淡出;颜色过渡保留;功能不变。
- 强制颜色模式下边框与图形用系统色,选中仍靠勾区分。

## 示例

所有目标使用相同文案和初始值。

- `basic`:水平 Field,`Remember this device`,未选。
- `with-description`:宽 320px;`Weekly digest` + 描述 `A short summary every Monday.`,默认选中。
- `invalid-and-disabled`:两行,间距 20px;第一行 `invalid`,`I accept the community rules` + 错误 `Accept the rules to continue`;第二行默认选中且禁用,`Required by your workspace`。
- `playground`:水平 Field,`Remember this device`;只传取值不等于默认值的属性。

## 验证

| 细节 | 测试 |
|---|---|
| D1 | `checkbox.hidden_input_is_absolute_without_offsets` |
| D2 D3 D4 D7 | `checkbox.geometry_default_compact_sharp` |
| D5 D18 | `checkbox.indeterminate_shows_dash_and_reports_true` |
| D6 D8 D9 D10 | `checkbox.border_color_per_state`;过渡曲线人工 |
| D11 | `checkbox.focus_ring_keyboard_only` |
| D12 D13 D15 | `checkbox.check_draw_and_retract_timing`(可控时钟逐帧采样) |
| D14 | `checkbox.no_draw_on_mount` |
| D16 D17 | `checkbox.controlled_and_uncontrolled_toggle` |
| D19 D20 | `checkbox.enter_submits_except_in_choice_card` |
| D21 D22 D23 | `checkbox.aria_form_and_disabled` |
| D24 | `checkbox.size_prop_overrides_context` |
| D25 | 人工 |
| 快速连点 | `checkbox.rapid_toggle_matches_last_input` |
| 减少动态效果、RTL、触屏、强制颜色 | `checkbox.reduced_motion_fades_only`;其余人工 |
