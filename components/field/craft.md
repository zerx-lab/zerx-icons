# Field

参照:Fluid Functionalism 的 Field;标杆组件里没有对应物。不同之处:`data-invalid` 属性改名为 `invalid`;`aria-describedby` 的目标控件额外包括 Switch 与 Slider(参照漏掉了它们);尺寸与圆角一律走本库 token。

Field 只管布局、文字和一条无障碍关联:控件是放进去的任意组件(Input、Textarea、NumberField、Select、Checkbox、Switch、Slider 或原生表单控件)。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停(只有选择卡片) | 无(颜色过渡:`background-color`、`border-color`) | fast,80ms | 保留 |
| 按压 | 无 | 无 | 无 |
| 焦点(选择卡片的整卡焦点环) | 无,当帧出现 | 无 | 无 |
| 选中(卡片内控件选中后卡片边框加深) | 无(`border-color` 过渡) | fast,80ms | 保留 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换(错误信息出现、消失、文字变化) | 无,当帧挂载与卸载 | 无 | 无 |
| 布局变化(错误撑开高度、responsive 换方向) | 无,直接到位 | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |
| 标签变红 | 无,当帧 | 无 | 无 |

错误信息不做进出场动画:它出现时下面的内容要立即让位,动画只会让表单晃动。

## 细节

### 部件与结构

| 部件 | 元素 | 作用 |
|---|---|---|
| `FieldSet` | `fieldset` | 一组字段;无外边距、无边框、无内边距,纵向排列,`min-width: 0` |
| `FieldLegend` | `legend` | 组标题;`variant` 为 `legend`(默认)或 `label` |
| `FieldGroup` | `div` | 纵向排列多个 Field;宽 100%;同时是容器查询的容器 `zx-field-group` |
| `Field` | `div` | 一个字段;宽 100% |
| `FieldContent` | `div` | 横向布局时放标签与说明的那一列;`flex: 1`,`min-width: 0`,纵向 |
| `FieldLabel` | `label` | 控件标签;宽度随内容(`width: fit-content`);包住整个 Field 时变成选择卡片 |
| `FieldTitle` | `div` | 长得像标签但不指向控件的标题(选择卡片里用) |
| `FieldDescription` | `p` | 说明文字,`text-wrap: pretty` |
| `FieldSeparator` | `div` | 分隔线,可带居中文字 |
| `FieldError` | `div role="alert"` | 错误信息;没有内容时不渲染任何节点 |

各部件 `data-part` 为 `field`、`field-set`、`field-legend`、`field-group`、`field-content`、`field-label`、`field-title`、`field-description`、`field-separator`、`field-error`。

### 间距

| 位置 | default | compact |
|---|---|---|
| 纵向 Field 内:标签、控件、说明、错误之间 | 4px | 4px |
| `FieldContent` 内 | 4px | 4px |
| `FieldGroup` 里字段之间 | 12px | 12px |
| `FieldSet` 直接子元素之间 | 12px | 12px |
| `FieldLegend` 下方(与紧随其后的元素) | 4px(legend 的 margin-bottom;legend 不参与 flex gap) | 4px |
| 横向 Field:控件与标签 / 标签列之间 | 8px | 4px |
| 错误图标与文字之间 | 8px | 4px |
| 多条错误的列表项之间 | 4px | 4px |

### 文字与颜色

| 部件 | 字号角色 | 字重 | 颜色 |
|---|---|---|---|
| `FieldLegend` variant `legend` | `subtitle` 14/20(compact 13/18) | `fw-semibold`(550,opsz 18) | `foreground` |
| `FieldLegend` variant `label` | `body` 13/20(12/18) | `fw-normal` | `muted-foreground` |
| `FieldLabel`,纵向或 responsive | `body` | `fw-normal` | `muted-foreground`(responsive 排成一行时仍是弱化色) |
| `FieldLabel`,orientation `horizontal` | `body` | `fw-normal` | `foreground`:它读起来就是控件本身的文字 |
| `FieldLabel`,所在 Field 为 invalid | `body` | `fw-normal` | `destructive`,盖过上面两行 |
| `FieldTitle` | `body` | `fw-normal` | `foreground`(invalid 也不变红) |
| `FieldDescription` | `caption` 12/16(11/14) | `fw-normal` | `muted-foreground` |
| `FieldError` | `caption` | `fw-normal` | `destructive` |
| `FieldSeparator` 文字 | `caption` | `fw-normal` | `muted-foreground` |

- 标签、说明、错误都与控件左边缘齐平,不缩进到输入框的内边距位置。
- Field 自身不处理禁用:禁用态由控件自己画,标签和说明不变。

### 排列方向

- `vertical`(默认):纵向,间距 4px。控件撑满宽度(控件自己是 `width: 100%`)。
- `horizontal`:一行,垂直居中。如果直接子元素里有 `FieldContent`,改为顶部对齐,且直接子元素 Checkbox 下移 2px,对齐第一行文字(20px 行里放 16px 方框;compact 18px 行里放 14px)。控件宽度由控件自身决定(Select 随内容;Input 需要调用方给宽度)。
- `responsive`:默认同 `vertical`;当外层 `FieldGroup` 的宽度 ≥ 448px 时改成一行:垂直居中,直接子元素宽度 `auto`,有 `FieldContent` 时顶部对齐且 Checkbox 下移 2px,间距 8px(compact 4px)。看的是组的宽度,不是视口。原生目标用组的实际布局宽度判断。

### FieldError

- 内容来源:`children` 优先;`children` 是 `null`、`undefined`、`false` 或空字符串时改用 `errors`。
- `errors`:取每项的 `message`,丢掉空项,相同文字只留一条。剩一条直接显示文字;多条显示无项目符号的纵向列表,间距 4px。
- 两者都没内容:什么都不渲染,所以可以一直放在树里。
- 布局:图标 + 文字,顶部对齐。circle-alert 图标 14px(compact 12px),描边 2,下移 1px,使它在第一行 16px(14px)行高里居中;文字换行或多条时图标仍对着第一行。图标 `aria-hidden`,不收缩;文字 `min-width: 0`。

### FieldSeparator

- 高 20px,内容垂直居中。
- 一条 1px `border` 色横线,位于 50% 高度,横贯全宽,`aria-hidden`。
- 有文字时:文字居中(左右外边距 auto),左右内边距 8px,底色 `background` 把线遮断。放在其他表面上时调用方要把文字底色改成该表面色。

### 选择卡片

`FieldLabel` 的直接子元素是 `Field` 时:

- 标签变为块级、宽 100%,1px `border` 边框,内边距 12px(compact 10px),圆角 `radius-container`(rounded 12px、pill 24px、sharp 1px)。
- 悬停(含内边距区域):底色 `hover`,80ms;同时卡片里的 Checkbox 方框边框变 `foreground` 40%,与悬停在它那一行上一样。禁用或 invalid 的方框不变。
- 卡片里任何控件处于选中:卡片边框 `foreground` 40%。
- 卡片里的控件获得键盘焦点(`:focus-visible`):整张卡片外圈 1px `focus-ring` 环,控件自己的焦点环隐藏,焦点标记与点击目标一致。
- 点卡片任意处等于点控件(原生 label 行为),`htmlFor` 要写。
- invalid 时卡片边框不变红(只有控件变红)。
- 标题用 `FieldTitle`,不要再套一层 label。

### 无障碍关联

- 每个 `FieldDescription`、`FieldError` 都有 id(调用方可传,否则自动生成)。
- 每次内容变化后,Field 找到自己的控件:先找库控件(Input、Textarea、Checkbox、Switch、Slider 的滑块、`role="combobox"`),再找原生控件(非 hidden、非 `aria-hidden` 的 `input`,然后 `textarea`、`select`),取第一个。表单用的隐藏镜像 input 永远不算。
- 把本 Field 内说明与错误的 id 按文档顺序追加到控件的 `aria-describedby` 末尾,保留调用方自己写的 id;上次写进去、现在已消失的 id 删掉;结果为空时删掉该属性。
- 嵌套的 Field 只关联直接属于自己的部件和控件。
- `FieldLabel` 用 `htmlFor` 指向控件 id;Field 不自动生成这个关联。
- `Field` 只有在传了 `ariaLabel` 或 `ariaLabelledby` 时才加 `role="group"`(没名字的 group 只会让读屏每个字段多念一次"分组")。
- `invalid` 只让标签变红(Field 上 `data-invalid="true"`);控件要另外自己设 `invalid`。
- `FieldSet` + `FieldLegend` 用原生语义。
- 原生目标:用框架的无障碍接口提供同样的名称、描述与无效状态;点击标签聚焦(Checkbox 则切换)`htmlFor` 指向的控件。

### 键盘与焦点

Field 自身不可聚焦,不处理任何按键。焦点顺序就是控件的文档顺序;键盘行为归控件。

## 示例

宽 384px,`horizontal` 为 448px。

- `form`:`FieldSet` 标题 `Request to join`,说明 `We read every request before the event.`。字段依次:`Company *`;`Work email address *`(email,占位 `you@company.com`);`What stage is your company at?`(Select,占位 `Select an option`,选项 Pre-seed / Seed / Series A / Series B / Series C+ / Public,撑满宽);横向字段 Checkbox + `I agree to the code of conduct *`(错误放在 `FieldContent` 里);`Is there anything else you’d like us to know?`(Textarea)。下方间距 24px 放撑满宽的提交按钮 `Request to Join`。提交时校验:公司空 → `Company is required`;邮箱空 → `Work email is required`,格式不符(`^[^\s@]+@[^\s@]+\.[^\s@]+$`)→ `Enter a valid email address`;未勾选 → `Required to join the event`。全部通过后按钮下方 8px 居中显示 `Request sent.`(`role="status"`,说明文字样式)。
- `input`:`Username`,占位 `ada`,说明 `Choose a unique username for your account.`
- `textarea`:`Feedback`,占位 `What worked, what didn’t?`,说明 `It grows with your text.`
- `select`:`Department`,占位 `Choose a department`,选项 Design / Engineering / Research,说明 `Where you spend most of your week.`
- `checkbox`:`FieldSet`,legend(variant `label`)`Notify me about`;两行横向字段:`Replies to my comments`(默认勾选);`Mentions` + 说明 `Only from people in your workspace.`
- `choice-card`:两张卡片:`Kubernetes` / `Run GPU workloads on a K8s cluster.`(默认勾选);`Virtual machine` / `Access a cluster to run GPU workloads.`
- `fieldset`:legend `Address`,说明 `We need your address to deliver your order.`;`Street address`(占位 `123 Main St`);两列等宽(列间距 16px)`City`(占位 `Paris`)、`Postal code`(占位 `75001`)。
- `validation-and-errors`:invalid 字段 `Work email address`(值 `ada@anthropic`,错误 `Enter a valid email address`);下方间距 16px 一个独立 `FieldError`,两条:`At least 8 characters`、`One number`。
- `horizontal`:标签 `Language` + 说明 `Used across the app and in emails.` 在左,Select(English / Français,默认 English)在右。
- `separator`:`Work email` 输入框(占位 `you@company.com`)、分隔线文字 `Or continue with`、撑满宽的 secondary 按钮 `Continue with SSO`。

## 边界

- 标签很长:换行,宽度受容器限制;横向布局里 `FieldContent` 先收缩换行,控件不被挤扁。
- 错误很长:换行,图标留在第一行。
- 错误快速出现消失:当帧增删,`aria-describedby` 随之增删,不残留 id。
- 触屏:选择卡片无悬停底,整卡可点。
- 禁用控件:不会有悬停边框变化。
- RTL:整行镜像,图标在文字右侧;用逻辑属性。
- 减少动态效果:只有卡片颜色过渡,不变。

## 验证

| 细节 | 测试 |
|---|---|
| 各处间距两档取值 | `field_spacing_matches_size_step` |
| 标签颜色:纵向、横向、invalid | `field_label_color_by_orientation_and_validity` |
| 横向带 content 时顶部对齐、checkbox 下移 2px | `field_horizontal_aligns_control_to_first_line` |
| responsive 按组宽 448px 换向 | `field_responsive_switches_on_group_width` |
| errors 去重、单条、列表、children 优先、空则不渲染 | `field_error_content_rules` |
| 错误图标对第一行 | `field_error_icon_on_first_line` |
| describedby 追加、保留原 id、移除、嵌套隔离、忽略隐藏镜像 | `field_links_description_and_error_ids` |
| 仅命名时 role=group | `field_group_role_only_when_named` |
| 选择卡片悬停、选中边框、焦点环、点击切换 | `field_choice_card_states` |
| 分隔线与文字遮断 | `field_separator_masks_rule` |
| 错误进出无动画 | `field_error_mounts_in_same_frame` |
| 读屏朗读顺序、RTL | 人工 |
