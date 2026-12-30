# ColorPicker

参照:Menu(格式菜单、色板高亮)与 Button(按压);不同之处:多了二维拖动区和两条滑轨(跟手,不加缓动),数值框可横向拖动改数。

两个形态:内嵌面板 `ColorPicker`;触发器 + 弹层 `ColorPickerPopover`。另导出 `ColorSwatch`、`ColorTile`。

## 状态变化
| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停色板 | `Highlight`(xy) | fast | 直接到位 |
| 悬停格式菜单项 | `Highlight`(y) | fast | 直接到位 |
| 悬停移除型触发器的两段 | `Highlight`(x) | fast | 直接到位 |
| 悬停滑轨 | 无原语:预览条 150ms 淡入淡出,数值气泡走 `Presence` | fast | 只淡入淡出 |
| 悬停色彩方块 | 无(幽灵光标圈当帧跟手) | 无 | 同 |
| 按压色板 | `Press`(高亮与选中框每边收缩 1px) | fast | 只换色 |
| 焦点 | 无(1px 环直接出现);格式菜单的焦点环在行间滑动(`Highlight` 键盘分支) | fast | 直接到位 |
| 选中色板 | 无原语,透明度/内距 80ms | fast | 保留 |
| 格式菜单选中底色移动 | `Indicator` | moderate | 直接到位 |
| 打开 / 关闭(面板弹层、格式菜单、tooltip) | `Presence` | fast:80ms / 60ms | 只淡入淡出 |
| 内容切换(切格式换输入框) | 无(当帧替换) | 无 | 同 |
| 布局变化 | 无;滑轨宽度变化时滑块用 moderate 到位 | moderate | 直接到位 |
| 拖动色彩方块 | 无,1:1 | 无 | 同 |
| 拖动滑轨 | 按下时到落点(moderate),拖动 1:1,松手落到最后发出的值(moderate) | moderate | 直接到位 |
| 拖动数值框 | 无,1:1 | 无 | 同 |
| 加载 | 无 | 无 | 无 |

## 细节

### 结构(自上而下,纵向间距 8px)
- D1 面板:宽 280px,内边距 12px,内容宽 256px。依次:色彩方块、色相轨、透明度轨、一行两列(格式下拉 | 取色器按钮,列距 8px)、通道输入行、[色板条]。
- D2 面板背景 = `max(所在表面级, 3)` 级,阴影 1 级;弹层里 = `min(所在表面级+2, 8)`,阴影 3 级。面板内的弹层再往上升。
- D3 面板圆角 12 / 24 / 1px(rounded / pill / sharp)。色彩方块圆角 = 面板圆角 − 12px:rounded 0、pill 12px、sharp 0。改内边距必须同步改它,否则同心关系破坏。

### 尺寸(default / compact)
| 项 | default | compact |
|---|---|---|
| 色彩方块 | 256×156px | 256×156px |
| 每条滑轨行高;第二条上移 1px | 36px | 36px |
| 格式下拉、取色器、数值框高 | 36px | 28px |
| 格式下拉左右内距 / 间距 | 12px / 8px | 10px / 4px |
| 格式菜单项内距(高) | 12×8px(36px) | 10×6px(30px) |
| 取色器图标 | 16px | 14px |
| 触发器色块 | 20px | 16px |
| 色板块 / 色板格 | 28px / 36px | 28px / 36px |

### 文字
- D4 下拉、菜单项、数值框、触发器文字:body,normal(菜单选中项 semibold,宽度按 semibold 预留);数值等宽数字;触屏上数值框 16px。`#` 与触发器外侧 label:前者 caption、`muted-foreground`、右距 4px;后者 body、`muted-foreground`、左右 4px。

### 色彩方块
- S1 背景是两层渐变:横向 白 → `hsl(h,100%,50%)`,其上纵向由下往上 黑 → 透明。横轴饱和度 0→1,纵轴明度 1→0。
- S2 拇指:18px 圆(sharp 时方形),填当前不透明色,1px 白边 + 外圈 1px 纯黑;中心位于 `(s×宽, (1−v)×高)`,可超出方块边缘一半。位置不做任何过渡,永远不落后于指针。
- S3 指针在方块上时隐藏系统光标,换成 18px 空心幽灵圈:2px `rgba(255,255,255,0.55)` 边 + 1px `rgba(0,0,0,0.2)` 外圈,中心跟指针(夹在方块内),让人按下前就知道落点。拖动中隐藏幽灵圈。
- S4 只认主键。按下即取色(不需移动),并捕获指针:拖出方块外继续生效,坐标夹到 [0,1]。`s = clamp((x−左)/宽)`,`v = 1 − clamp((y−上)/高)`。只改 s、v,色相和透明度不动,所以拖到灰/黑边缘色相不丢。
- S5 键盘:←→ 改 s,↑↓ 改 v,步长 0.01,Shift 0.1,到边停住;阻止页面滚动。
- S6 键盘聚焦时 2px `focus-ring` 外环;指针按下不显示。触屏拖动不滚页面。
- S7 语义 `role="application"`,名称 `Saturation and brightness`,可 Tab 到。

### 滑轨(用 Slider 组件的紧凑引擎)
- H1 轨道:高 18px 胶囊(sharp 为直角),左右各缩 1px(实宽 254px),垂直居中于 20px 拇指行,上下各再留 8px 命中区(总高 36px),左右再向外扩 8px 命中区。光标 `ew-resize`。
- H2 拇指:20px 命中盒内 16px 圆钮,1px `rgba(255,255,255,0.9)` 边,阴影 `0 1px 2px rgba(0,0,0,0.1)`;行程 = 轨宽 − 20px(中心距两端各 10px)。
- H3 色相轨:0–360,步长 1,渐变 `hsl(0|60|120|180|240|300|360, 100%, 50%)`;边框透明;拇指色 `hsl(h,100%,50%)`。
- H4 透明度轨:0–100 整数;渐变从同色相 alpha 0 到当前不透明色(98% 处即全色,右端不留缝),底下 8px 棋盘格;无边框;拇指色为当前不透明色。透明端用同一 RGB 而不是透明黑,渐变不发灰。
- H5 按下:取最近步值,拇指用 `ease-moderate` 到落点,立即回调;拖动:直接跟手(吸附到步值),不缓动;松手:落到最后一次发出的值(moderate)。键盘与外部改值:moderate。首次挂载直接就位(量好宽度前轨道不可见)。
- H6 鼠标悬停(非触屏):预览条从拇指中心延伸到悬停步值(到最小/最大值时贴到轨端),色 = 中性灰 40%,远端圆角,150ms 淡入淡出,按住时隐藏;悬停满 100ms 后在上方 20px 处出数值气泡(`foreground` 底 `background` 字,caption,内距 8×4px,圆角同行高亮),随指针所在步值移动;进场 `y` 4→0 淡入(fast),退场 60ms。色相显示整数度数,透明度显示 0–100。
- H7 键盘(焦点在拇指):←↓ −1,→↑ +1,Shift+方向键或 PageUp/PageDown ±10,Home/End 到两端;RTL 时左右互换。键盘焦点时 24px 圆环(1px `focus-ring`)。名称 `Hue` / `Alpha`。
- H8 拖色相轨会丢弃记住的 OKLCH 色相(见 C5)。

### 格式下拉
- F1 触发器:左文字(`HEX`/`RGB`/`HSL`/`OKLCH`)右 14px chevron-down(线宽 1.5,`muted-foreground`),两端对齐;文字 `muted-foreground`,悬停 `hover` 底 + `foreground`,按下 `active`;打开时常亮 `active` + `foreground`,chevron 150ms 转 180°。圆角同输入框(8/20/1);颜色过渡 80ms;键盘焦点 1px 环。
- F2 菜单:下方左对齐、间距 6px、放不下翻上;宽 ≥ 触发器;内距 4px、项距 2px、圆角 12/12/1,项圆角 8/20/1;背景高 2 级、阴影 3 级。进退场同弹层(透明度、`y` ∓4、`scaleY` 0.96)。
- F3 四项单选:选中项常驻 `active` 底(在悬停高亮之下的独立一层,切换时滑动),悬停别的项时保留;文字 `muted-foreground`,高亮或选中时 `foreground`(80ms)。
- F4 键盘:Enter/Space/↓ 打开;↑↓ 循环移动,Home/End,首字母跳转;Enter/Space 选中并关闭;Escape 关闭;关闭后焦点回触发器。键盘焦点项外 2px 处画 1px `focus-ring`,在项间滑动;指针进入菜单后消失。非模态,页面可滚动,菜单跟着触发器。
- F5 `formatOpen` 受控时忽略用户开合;`defaultFormatOpen` 随页面打开时不得抢走页面焦点(直到用户自己进入菜单)。
- F6 选格式 → `onFormatChange`,随即用新格式重新回调一次 `onValueChange`(颜色不变),让存字符串的一方保持同步。

### 取色器按钮
- P1 只在平台提供屏幕取色时渲染(Web:`window.EyeDropper`,仅 Chromium;服务端与水合阶段视为不支持),`hideEyedropper` 强制隐藏。隐藏时右列留空,下拉宽度不变。
- P2 样式同 ghost 图标按钮:图标 `muted-foreground`,悬停 `foreground` + `hover`,按下 `active`;名称 `Pick color from screen`。取到的色按整色写入(同色板)。用户取消静默忽略。

### 通道输入行
| 格式 | 列 | 字段(范围) |
|---|---|---|
| HEX | 2 列,列距 8px | Hex(文本,前缀 `#`,大写 6 或 8 位)、Alpha `%` |
| RGB | 4 列,列距 4px | Red、Green、Blue(0–255)、Alpha |
| HSL | 4 列 | Hue(0–360 回绕)、Saturation、Lightness(0–100)、Alpha |
| OKLCH | 4 列 | Lightness(0–100,显示整数,无 `%`)、Chroma(0–0.4,两位小数)、Hue(0–360 回绕)、Alpha |

- I1 字段无边框无底色,悬停 `hover`、按下 `active`(80ms),聚焦 1px `focus-ring`;左右内距 8px(触屏 4px,否则 `100%` 放不下);通道值居中,HEX 左对齐。
- I2 字段不带文字标签,悬停 300ms 出 tooltip 写明通道名(上方,8px);RGB/HSL/OKLCH 四个字段同一 tooltip 组,气泡在字段间滑动。
- I3 Alpha 在所有格式下都是整数百分比(带 `%`);提交时取整并夹到 0–100。
- I4 数值框两种手势:静止时光标 `ew-resize`,按住横向拖 = 改数(锁定指针,显示 24×14 黑底白边 ↔ 虚拟光标带投影;每移动 1px 一个步长,按住 Shift 用大步长),松手后回到静止态并失焦;按下不拖就松开 = 编辑态(聚焦全选,光标变文本,再点可定位插入点)。键盘 Tab 进入直接是编辑态。滚轮不改值。
- I5 步长:1 / Shift 10;Chroma 0.01 / Shift 0.1。
- I6 编辑态:键入不即时生效,失焦或 Enter 才提交;↑↓、拖动即时提交;Home/End 到最小/最大(回绕字段无此项)。Escape 丢弃草稿并失焦,事件不传给外层弹层。
- I7 越界夹住;Hue 回绕:361→1、−1→359、恰好 360 保持 360。
- I8 HEX 字段:普通文本,无拖动、方向键移动插入点;失焦/Enter 提交,缺 `#` 自动补;3/4/6/8 位有效,命名色(`red`)无效;无效输入丢弃并还原显示。字段聚焦时外部改值不覆盖草稿。

### 色板条
- W1 可换行网格,整体外扩 −4px(让色块与上面字段左右对齐);格 36×36、内距 4px、格间无缝,所以一行正好 7 个。色块 28px,圆角 8/20/1,底为 8px 棋盘格,内描边 1px `rgba(127,127,127,0.25)`(白色、透明色不会融进面板)。
- W2 整个网格一个高亮,横竖都能滑;末行空位处熄灭。高亮面距格边 2px(3px 内缩 + 1px 同色外扩),圆角 9px / 全圆 / 0;按住时换 `active` 并每边收缩 1px,直到鼠标在任意处松开。
- W3 选中:格内 2px 处画 `foreground` 实心框(圆角 = 格圆角 − 内缩,格圆角 12/24/1),色块压在上面,形成 2px 边框,任何色都吞不掉它。指针在选中项上时框降到 80% 不透明(像实心按钮的悬停),按住时内缩到 3px、恢复 100%,此时高亮不再做按下变化。过渡 80ms。
- W4 选中判断:当前色与各色板都归一为小写 hex(含 alpha)再比较,`#FFF`、`#ffffff`、`rgb(255,255,255)` 算同一个;命名色先解析(原生目标内置 CSS 命名色表)。当前色不在色板里则无选中。
- W5 带 `label` 的色板:悬停 300ms 出名称 tooltip(距格 2px),同组气泡在色板间滑动;气泡不接收指针,不挡后面的色板。
- W6 点击:整色写入(含其 alpha),灰/白/黑保留原色相;无法解析则忽略。
- W7 每格是按钮,名称 `label` ?? `Select color <color>`,`aria-pressed`;Tab 逐个到达,键盘焦点 1px 环;Enter/Space 选取。
- W8 独立的 `ColorSwatch`(默认 28px,可传 `size`):色块 + 棋盘格 + 内描边;悬停外加 2px `background` 间隙和 2px `rgba(127,127,127,0.4)` 环;`selected` 时外环换 `accent`;阴影过渡 80ms(参照 100ms,取最近档)。`ColorTile`(默认 24px)只展示,不可交互。

### 颜色模型与换算
- C1 内部唯一状态是 HSV + alpha(h 0–360,s v a 0–1);所有格式都从它派生。
- C2 灰阶(s=0 或 v=0)时 RGB 没有色相:凡是从 RGB 反推出 `s=0`,一律保留当前 h。
- C3 解析(用于 `value`、色板、输入):hex 3/4/6/8 位,`#` 可省;`rgb()/rgba()` 数值 0–255;`hsl()/hsla()` 的 S、L 带 `%` 或 0–1;`oklch()` 的 L 带 `%` 或 0–1;分隔符空格、逗号、`/` 均可;alpha 为 0–1 或百分数;越界夹住。命名色只在色板和取色路径解析,`value` 里不解析。
- C4 输出:HEX 小写 `#rrggbb`,alpha<1 时追加两位;RGB `rgb(r, g, b)` / `rgba(r, g, b, a)`;HSL `hsl(h, s%, l%)` / `hsla(…)`;以上通道取整,a 最多三位小数且去尾零;OKLCH `oklch(L% C H)` / `oklch(L% C H / a)`,L 一位小数,C 三位,H 一位。
- C5 OKLCH 色相黏性:任何一次 OKLCH 字段编辑都记住 H,之后显示与 L/C 编辑都用它(色度调到 0 再调回色相不变,不会随取整漂移);色相轨、HSL 色相、RGB、HEX、色板、取色器、外部改值会清除它;色彩方块、透明度、HSL 的 S/L 不清除。
- C6 OKLCH ↔ sRGB 用 Björn Ottosson 的 OKLab 矩阵和 sRGB 传递函数;超出色域按通道裁剪(不降色度),字段随后显示裁剪后的实际值。
- C7 RGB/HSL/OKLCH 字段编辑:从当前取整后的 RGB 出发,在该空间改一个通道,转回 HSV。键入 HSL 色相时即使结果是灰色也记为当前 h。
- C8 受控 `value`:外部新值且能解析才同步;面板自己刚发出的字符串回传时不重新解析(否则取整会让拇指跳动、色相丢失);解析不了的值忽略,面板保持原色。初始值解析不了时从纯红开始。
- C9 回调参数:`(value, parsed)`,`value` 为当前格式字符串,`parsed = {h,s,v,a, r,g,b(整数), hex,rgb,hsl,oklch}`。所有改动都即时回调(拖动中每次变化)。

### 触发器(弹层形态)
- T1 普通:按钮高同控件,1px `border`,透明底,内距 8px(compact 6),间距 8px(4),圆角 8/20/1;内容依次 [label(左)] 色块 [6 位大写 hex] [label(右)];悬停 `hover`,打开时 `active`(80ms),键盘焦点 1px 环。hex 文本忽略格式和 alpha;色块保留 alpha。值解析不了时原样显示。
- T2 `triggerShowRemove`:边框移到外层字段(内距 2px,高同控件),内含两段:打开段(内距 6px,compact 4)与 X 按钮(宽 28/24,图标 14px,名称 `Remove color`,`muted-foreground`→悬停 `foreground`)。两段共享一个 x 向高亮,缝隙点击不代触发,段圆角 5/17/0。点 X 只触发 `onTriggerRemove`,不打开弹层。
- T3 弹层:下方、左对齐(T2 时对齐整个字段)、间距 6px、放不下翻上;进场透明度 0→1、`y` −4→0、`scaleY` 0.96→1,原点左上(翻上时左下、+4),fast;退场 60ms,播完卸载。
- T4 非模态;页面被透明遮罩挡住悬停与点击(滚轮仍可滚),点外部关闭;T2 的字段保持可点。打开后焦点进面板第一个可聚焦处(色彩方块),键盘打开才显示焦点环;Escape 关闭;焦点移出弹层关闭;关闭后焦点回触发器。格式菜单渲染在面板内部,点它不算点外部。
- T5 `size` 同时固定触发器与面板。

## ARIA
- 触发器 `aria-expanded`、`aria-haspopup="dialog"`,名称由可见内容组成;弹层 `role="dialog"`。
- 格式菜单 `menu` + `menuitemradio` + `aria-checked`。
- 滑轨拇指 `slider`(`aria-valuemin/max/now`);数值框名称即通道名。

## 触屏与 RTL
- U1 触屏:无幽灵圈、无悬停高亮与预览、无 tooltip;方块和滑轨拖动不滚页面;数值框仍可横向拖。
- U2 RTL:面板内行与色板顺序、触发器内容顺序镜像;滑轨的值方向随 RTL 翻转;色彩方块不翻转(饱和度恒左→右)。

## 示例数据
- 默认色 `#6B97FF`。色板:`#000000`、`#FFFFFF`、`#FF3B30`、`#F0F0F0`、`#E5E5E5`、`#D0D0D0`、`rgba(0,0,0,0.5)`。
- `controlled` 在面板下 12px 显示 `Current: <value>`(值用等宽字体)。
- `removable`:移除后显示虚线边框的 `+ Add fill` 按钮(高 36px,左右 12px,`muted-foreground`),点它恢复 `#6B97FF`。

## 边界
- E1 快速拖出方块/滑轨外再松开:值停在边界,拖动态复位。
- E2 连续开合弹层:最终状态与最后一次输入一致。
- E3 灰/黑/白之间往返:色相保持。
- E4 拖动中受控父组件回传同值:拇指不抖。
- E5 减少动态效果:无位移缩放,拖动仍跟手。

## 例外
- 滑轨预览条与气泡沿用 Slider 组件的实现(参照里预览色是中性灰 #E5E5E5 / #525252 的 40%,气泡等待 100ms),ColorPicker 不另写。
- 气泡等待、tooltip 延迟是交互延迟,不是动画时长。
- 与参照实现的差异:HEX 输入无效时还原显示(参照会把无效文字留在框里);字段里按 Escape 一律丢弃草稿且不关弹层;`ColorSwatch` 阴影过渡用 80ms(参照 100ms,不在档位表里)。

## 验证
| 条目 | 测试 |
|---|---|
| D1–D4、尺寸 | `color_picker_anatomy_sizes`、人工目视 |
| S1–S7 | `color_square_pointer_math`、`color_square_keyboard`、`color_square_ghost_cursor` |
| H1–H8 | `color_rails_drag_and_settle`、`color_rails_keyboard`、`color_rails_hover_preview` |
| F1–F6 | `color_format_menu`、`color_format_switch_reemits`、`color_format_open_keeps_page_focus` |
| P1–P2 | `color_eyedropper_support_and_cancel` |
| I1–I8 | `color_fields_scrub_and_edit`、`color_fields_commit_revert`、`color_fields_clamp_and_wrap`、`color_hex_field` |
| W1–W8 | `color_swatch_selection_normalized`、`color_swatch_highlight_press`、`color_swatch_tooltip`、`color_swatch_standalone` |
| C1–C4、C6 | `color_parse_table`、`color_format_rounding`、`color_oklch_roundtrip` |
| C2、C5、C7 | `color_hue_preserved_through_gray`、`color_sticky_oklch_hue` |
| C8–C9 | `color_controlled_echo`、`color_change_payload` |
| T1–T5 | `color_popover_trigger`、`color_popover_remove`、`color_popover_presence_and_focus` |
| ARIA、U1–U2、E1–E5 | `color_picker_aria`、`color_picker_touch`、`color_picker_rtl`、`color_picker_drag_out`、`color_popover_toggle_spam`、`color_picker_reduced_motion` |
