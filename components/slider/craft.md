# Slider

参照:Fluid Functionalism 的 `Slider`。不同之处:

- 事件为 `onValueChange`,支持非受控。
- 轨道与填充的样式覆盖改为 `trackBackground`、`fillBackground` 两个属性(原生目标传不了 className)。
- 提供了 `formatValue` 时两版都写 `aria-valuetext`(参照只在 `steps` 模式写)。
- 点击编辑提交范围值时不允许越过另一个滑块。
- 悬停只认鼠标;RTL 下整体镜像;减少动态效果按本库规范处理。

## 两套设计

| 版本 | 何时使用 |
|---|---|
| 默认版(32px 带边框的一行;`pips` 或 `scrubber`) | 尺寸解析为 `default`,且没有任何紧凑版专属属性 |
| 紧凑版(药丸轨道 + 圆滑块) | 尺寸解析为 `compact`,或传了数组值,或传了任一专属属性 |

专属属性:`steps`、`showSteps`、`showValue`、`valuePosition`、`trackBackground`、`fillBackground`、`hideFill`、`thumbColor`、`thumbBorderColor`。判定看“传没传”,不看真假:`showValue={false}` 也走紧凑版,这样任何能力都不丢。布尔属性在 Vue 等框架里必须以“未传”为缺省值,不能默认成 `false`。`variant` 只影响默认版。紧凑版的几何在两个尺寸档下相同。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停:预览条 | 无(淡入淡出) | 150ms | 保留 |
| 悬停:数值提示 | `Presence`;步距够大时气泡滑动 | 延迟 100ms,`fast`,退出 60ms | 只淡入淡出 |
| 悬停:紧凑版步点放大、数值加粗 | 无 | 步点 `moderate`,字重 100ms | 步点直接变,字重过渡保留 |
| 悬停:默认版文字变色、标记线加高 | 无 | `fast` | 高度直接变,颜色过渡保留 |
| 按压与点击轨道 | 滑块 / 填充移到目标 | 紧凑版 `moderate`;默认版 `fast` | 直接到位 |
| 焦点 | 焦点环淡入 / 描边 | `fast` | 保留 |
| 选中(值由键盘或程序改变) | 滑块 / 填充移动 | 紧凑版 `moderate`;默认版 `fast` | 直接到位 |
| 打开与关闭(点击编辑数值) | 无(原地换成输入框) | 无 | 无 |
| 内容切换(数值文字) | 无,直接换 | 无 | 无 |
| 布局变化(轨道宽度改变) | 滑块移到新像素位置 | `moderate` | 直接到位 |
| 拖动 | 1:1 跟手(按步进吸附) | 紧凑版与 scrubber 直接赋值;pips 每跳一格 `fast`;松手 `moderate` | 全部直接到位 |
| 加载 | 无(量好轨道前隐藏,挂载时不动画) | 无 | 无 |

## 通用细节

- D1 值换算:`percent = (v − min) / (max − min)`,`max == min` 时为 0。步进吸附:`round((raw − min) / step) × step + min`,再夹在 `[min, max]`,结果按 `step` 的小数位舍入。
- D2 `steps`(任意间距的值列表):排序去重;少于 2 个时忽略,退回 `min/max/step`;否则 `min`、`max` 取两端,`step` 失效;吸附到最近的项,正中间时取较小的;滑块按数值比例定位,不按序号等分。
- D3 主键按下才响应(触摸和笔不限);按下后捕获指针,移出轨道仍可拖;根节点 `touch-action:none`、`user-select:none`。
- D4 指针坐标换算到布局像素:`(clientX − rect.left) / (rect.width / offsetWidth)`,祖先有缩放时仍对得上。
- D5 左右各外扩 8px 的命中区,按在里面得到 `min` / `max`,两端容易点中。光标 `ew-resize`。
- D6 `disabled`:`opacity:0.5`,不响应指针和键盘。
- D7 受控 `value` 与非受控 `defaultValue`(缺省 `min`)。拖动中忽略外部回流造成的动画,指针拥有位置。
- D8 数值提示气泡:底 `--zx-foreground`,字 `--zx-background`,caption 12/16(两个尺寸档相同),`tabular-nums`,不换行,字重 400,左右内边距 8px、上下 4px,圆角 `radius-item`,水平以锚点居中,不接收指针。进入 opacity 0→1、y 4→0(`fast`),退出反向 60ms。

## 紧凑版

### 结构与尺寸

- D9 根:`valuePosition` 为 `left` / `right` 时横排,垂直居中,间距 8px,下外边距 8px;其余纵排无间距。数值在轨道的左 / 右 / 上 / 下;`tooltip` 时不放静态数值。缺省 `left`,`showValue` 缺省 `true`。
- D10 轨道区高度:`left` / `right` 36px;`top` / `bottom` 20px;`tooltip` 36px,其中顶部 16px 内边距给气泡留位置。轨道区 `flex:1`、不裁切。
- D11 命中盒:高 36px(上下各 8px + 20px 行),外扩 D5 的 8px。
- D12 轨道药丸:左右各缩进 1px,顶部 9px,高 18px,1px `--zx-border` 边框,背景透明(或 `trackBackground`),裁切内容;圆角全圆,sharp 为 0。缩进 1px 使药丸两端圆心与滑块在两极时的圆心重合。
- D13 滑块占位盒 20×20,垂直中心在命中盒中线;`x = percent × (W − 20)`,`W` 为轨道布局宽。可见圆钮 16×16,纯白(`thumbColor` 可改),阴影 `0 1px 2px rgb(0 0 0/.1)`,`thumbBorderColor` 时加 1px 边框;圆角全圆,sharp 为 0。悬停和按压时圆钮大小不变。

### 填充与步点

- D14 填充在药丸内,高 100%:单值从 0 到 `x + 9`;范围从 `x0 + 9` 起,宽 `x1 − x0`。颜色:浅色 `--zx-selected` 50%,深色 `--zx-neutral` 40%(或 `fillBackground`)。`hideFill` 时不画。填充由滑块位置推导,弹簧和拖动中始终贴着滑块。
- D15 `showSteps`:每个步值一个圆点(`steps` 列表或 `min..max` 按 `step`),中心 `x = 10 + percent × (W − 20)`,垂直居中;直径 4px,悬停时 5px(`moderate`);`--zx-muted-foreground`,opacity 0.3,任何圆角档下都是圆。紧凑版的步点只按 D16 的遮罩隐藏(数值在轨道外,不挡点,两端的点照常显示)。默认版 pips 的步点除了被填充遮罩隐藏(D41),还会被文字占位的底色盖住(D42),盒内的部分看不见(与滑块位置无关):数值盒为 `[W − 8 − max(N ch, 数值文字宽 + 16), W − 8]`,`label` 盒为 `[8, 8 + 文字宽 + 16]`(没有 `label` 就没有这个盒),`W` 为边框内宽,`N` 见 D34。所以最右端的点总是藏在数值下,有 `label` 时最左端的点也藏住。
- D16 填充侧的步点用渐变遮罩藏掉,边缘 2px 羽化并跟着滑块走:单值时 `x + 10` 左侧透明、`x + 12` 起显示;范围时隐藏两滑块中心之间(`left − 2` 前显示,`left`…`right` 透明,`right + 2` 后显示)。

### 指针

- D17 按下:`px = clamp(本地 x − 10, 0, W − 20)`;范围模式取离得近的滑块(等距取第一个);吸附到步进值,换回像素,做范围限制,滑块用 `moderate` 弹过去;回调的值由限制后的像素反算。
- D18 移动:同样计算,直接赋值不加动画,滑块沿步进格跳,细步进看起来连续,粗步进看得出吸附;每次移动都回调。
- D19 松手或取消:滑块用 `moderate` 落到最后一次回调的值对应的像素(快速点击松手时弹簧还在途中,不能停在途中位置),并清掉预览条。
- D20 范围限制:两滑块中心最近 10px(半个占位盒),第一个 `x0 ≤ x1 − 10`,第二个 `x1 ≥ x0 + 10`,不能互换。

### 悬停预览与提示

- D21 鼠标在轨道区移动且未拖动时计算:指针 x 夹到 `[0, W]`;按 `x − 10` 求吸附值,其滑块中心 `sx = 10 + percent × (W − 20)`;取离 `sx` 近的滑块中心 `c`(等距取第一个);预览条另一端 `e`:值为 `min` 取 0,为 `max` 取 `W`(两端不留缝),否则 `sx`。预览条覆盖 `c` 到 `e`。
- D22 预览条在药丸内、盖在填充上:`--zx-neutral` 40%;只有远离滑块的一端是半圆,滑块端藏在圆钮下,sharp 为直角。opacity 0↔1 过渡 150ms,按下时隐藏。第一次移动就出现。
- D23 提示气泡悬停满 100ms 才出现(扫过时不闪),按下时隐藏,`valuePosition="tooltip"` 时不用。锚点在 `sx`(点击会落到的步),不是指针原始位置。
- D24 平均步距 = `(W − 20) / 步数`。小于 16px:一个气泡跟着锚点走,顶部相对命中盒 −20px。
- D25 平均步距 ≥ 16px:每步一个 Tooltip,同属一个 `TooltipGroup`,只挂当前和上一步两个。同一个气泡从旧步滑到新步,宽度随内容变化,旧文字 60ms 淡出、新文字 80ms 淡入(`fast`)。锚点高度等于轨道(命中盒内上下各缩 4px),气泡默认在上方,放不下时翻到轨道下方而不是盖住轨道。指针离开后气泡停留 150ms 再淡出。
- D26 `tooltip` 模式:悬停或按压时每个滑块上方各有一个气泡,立即出现(无 100ms 延迟);中心对准滑块中心 `x + 10`,顶部相对轨道区 −16px;随滑块逐帧移动。

### 数值显示与点击编辑

- D27 静态数值:13px(body 的 default 值,两个尺寸档相同),行高 1,`--zx-muted-foreground`,`tabular-nums`。有 `label` 时前缀 `label: `;范围时两值之间为 en dash `–`,左右各 4px。
- D28 悬停或按压时整段字重从 400 变为 550(`opsz` 14→18),过渡 100ms;只用字重表示正在操作,颜色不变。
- D29 宽度预留:同一 grid 单元叠两份不可见的 semibold 占位文字(分别用 `min`、`max`;范围时重复两次加分隔符),取较宽者,数值变化时轨道不挪动。
- D30 点击某个数值(光标 `text`)原地换成数字输入框:预填原始数字(不是 `formatValue` 结果),下一帧全选;框宽 5ch,居中,透明底,下边框 1px `--zx-border`,圆角 `radius-control`,文字 `--zx-foreground`、字重 400(整段数值加粗时也不跟着变),触屏字号 16px(防 iOS 缩放)。`label: ` 作为 muted 前缀保留,间距 4px;占位层用两端的格式化值预留宽度。
- D31 `Enter` 或失焦提交:解析失败则取消;否则夹到 `[min, max]`,吸附到步进或最近的 `steps` 项,范围时不越过另一个值。`Escape` 取消。只替换被编辑的那个值。

### 焦点

- D32 `:focus-visible` 时该滑块外画 24×24 的 1px `--zx-focus-ring` 环(圆钮外扩 4px),sharp 为直角,opacity 用 `fast` 淡入淡出。指针按下不出现。

## 默认版

### 结构与尺寸

- D33 一行:高 32px,宽 100%,1px `--zx-border`,圆角 `radius-item`(8 / 20 / 1),裁切内容,`cursor:ew-resize`,整行可拖。外扩 D5 的 8px。下面的纵向值以边框内 30px 高度计。
- D34 文字:body 13/20,字重 400;`label` 在左,数值在右,各距边框内沿 16px,两者至少相隔 16px(scrubber 为 24px);数值 `tabular-nums` 右对齐,最小宽度 = `min`、`max` 两端格式化结果的最大字符数 `N` 个 `ch`(负号会让 `min` 更长)。
- D35 悬停或键盘焦点时,`label` 和数值从 `--zx-muted-foreground` 变 `--zx-foreground`(`fast`)。
- D36 标记线:宽 2px,圆头,上下内缩 8px(高 14);悬停或焦点时内缩 7px(高 16),即高出 2px。颜色:静止前景 25%,悬停 50%,焦点 100%(`color-mix(in srgb, var(--zx-foreground) N%, transparent)`),`fast`。
- D37 填充色 `--zx-active`。内部记 `p`(0–1)与 `z`(处于 `min` 时的补偿,pips 8px、scrubber 17px,其余为 0),进出 `min` 时 `z` 用 `fast` 过渡,保证最小值时标记线仍可见。

### pips

- D38 步点:`round((max − min) / step) + 1` 个 5px 圆,首末点的外缘距两边各 12px(中心 14.5px),其间均匀分布,垂直居中;当前值的点为 `--zx-foreground` 不透明,其余 `--zx-muted-foreground` opacity 0.3(`fast`)。
- D39 标记线左缘 `calc(p×100% + (11 − 24p)px)`:两极时中心距两边各 12px(比首末步点的中心靠外 2.5px)。
- D40 填充宽 `calc(p×100% + (20 − 20p − 2.5z)px)`:边缘略超过当前步点,由标记线代替它;`min` 时宽度为 0。
- D41 步点用渐变遮罩:填充边缘左侧隐藏,2px 羽化。
- D42 文字不被步点穿过:在步点与填充之间放一层文字透明、底色 `--zx-background` 的 `label` 和数值占位,每个盒比可见文字左右各宽 8px(位置见 D15)。层序:步点 → 占位 → 填充与预览与标记线 → 文字。

### scrubber

- D43 填充宽 `p×100%`;标记线左缘 `calc(p×100% − 9px + z px)`(落在填充边缘内侧);无步点。
- D44 标记线处有一条 8px 宽、整行高的抓取条(左缘 `calc(p×100% − 8px + z px)`,盖在文字上):在它上面按下,从第一下起填充直接赋值、不弹。

### 指针与悬停

- D45 按下行内任意处:跳到吸附值(pips:`round(x/宽 × (点数−1))`;scrubber:按比例后步进吸附),回调,填充用 `fast` 弹过去。
- D46 拖动:scrubber 直接赋值,贴着指针;pips 每跨一格用 `fast` 弹一次。松手不再校正(每次移动已是合法值)。
- D47 悬停预览条:`--zx-neutral` 40%,整行高,直角(两端由行裁成圆),150ms 淡入淡出,按下时隐藏。从当前填充边缘(pips:`p×W + 20 − 20p − 2.5z`;scrubber:`p×W`)到吸附值的填充边缘位置(pips:`q×W + 20 − 20q`;scrubber:`q×W`,`q` 为吸附值的 percent);吸附到 `min` / `max` 时延到 0 / `W`。
- D48 提示气泡锚点在吸附值的标记线位置(pips:`q×W + 12 − 24q`;scrubber:`q×W`)。步距 `step/(max−min)×W` ≥ 16px 用 D25 的滑动气泡,锚点上下各超出行 6px;否则单气泡跟随,顶部相对行 −30px。100ms 延迟、按下隐藏同 D23。
- D49 键盘焦点时整行 `outline: 1px solid --zx-focus-ring`,`outline-offset:2px`(不会被行的裁切吃掉),`fast` 过渡。

## 键盘与 ARIA

- D50 每个滑块是一个 `role="slider"` 的 tab 停靠点,用视觉隐藏的原语提供;指针事件不经过它,所以按下时能做弹簧而不是跳变。
- D51 `←`/`↓` 减、`→`/`↑` 加一步;`PageUp`/`PageDown` 与 `Shift+方向键` 变化 10(数值单位);`Home`/`End` 到两端。`steps` 模式下内部按序号走(步长 1,大步 10 个序号),回调映射回实际值。
- D52 范围模式键盘同样不能越过对方(可以相等)。
- D53 名称:单值为 `label`;范围为 `<label> minimum` / `<label> maximum`,无 `label` 时 `Minimum` / `Maximum`。`aria-valuemin/max/now` 齐全,`aria-valuetext` 为 `formatValue` 结果。
- D54 编辑输入框名称 `Edit slider value`,范围时加 `(start)` / `(end)`。点击编辑只是指针快捷方式,键盘用户用方向键。

## 边界

- 快速点击与反向拖动:弹簧从当前位置改道;松手值与最后一次回调一致。
- 触屏:可直接拖动且页面不滚动;无悬停预览和延迟提示;`tooltip` 模式按住时仍显示气泡。
- 轨道宽度为 0 或未布局:不响应,紧凑版保持隐藏直到量到宽度。
- 范围两值相等时按下优先拿第一个滑块。
- 长 `label` / 长格式化值:数值区按最宽值预留,轨道收缩;默认版文字不换行。
- RTL:`min` 在右端,填充、步点、提示、拖动换算全部镜像,`←` 变为加。
- 减少动态效果:滑块、填充、步点大小、标记线高度直接变化;提示只淡入淡出不位移,气泡不滑动;颜色与淡入淡出保留。

## 示例

- `compact`:`size="compact"`,默认 25。
- `range`:默认 `[25, 75]`。
- `steps`:两个滑块上下排,默认都是 50,步长 25 与 10,都开 `showSteps`。
- `non-uniform-steps`:`steps [0.1, 0.5, 0.7, 1.1, 1.3]`,默认 0.7,`showSteps`,`label="Rating"`,格式 `<v> A`。
- `value-display`:三个滑块间距 24px:`left`(40,`Volume`)、`right`(60,`Volume`)、`tooltip`(50)。
- `format`:`size="compact"`,75,`label="Opacity"`,格式 `<v>%`。
- `disabled`:`size="compact"`,50,禁用。
- `default`:`size="default"`,`Roundness`,0–4,默认 2。
- `scrubber`:`size="default"`,`variant="scrubber"`,`Volume`,0–100,默认 50,格式 `<v>%`。
- `default-format`:`size="default"`,`Quality`,0–4,默认 2,格式依次为 `Off`、`Low`、`Medium`、`High`、`Ultra`。
- `default-disabled`:`size="default"`,`Roundness`,0–4,值 2,禁用。
- 宽度均为 288px。
- `playground`:`label` 默认空;只传取值不等于默认值的属性,否则专属属性会把默认版挤掉。

## 验证

| 细节 | 测试 |
|---|---|
| 版本选择 | `slider.engine_chosen_by_size_value_and_prop_presence` |
| D1 D2 | `slider.snapping_and_custom_steps` |
| D3–D7 | `slider.pointer_capture_edge_hit_disabled_controlled` |
| D8 D23 D24 D26 | `slider.tooltip_delay_position_and_hide_on_press` |
| D9–D13 | `slider.compact_layout_per_value_position` |
| D14–D16 | `slider.fill_and_dot_mask_follow_thumb` |
| D17–D19 | `slider.press_springs_drag_sets_release_settles` |
| D20 D52 | `slider.range_thumbs_never_cross` |
| D21 D22 | `slider.hover_preview_span` |
| D25 | `slider.step_bubble_glides_when_gap_at_least_16` |
| D27–D29 | `slider.value_width_stable_and_weight_on_interaction` |
| D30 D31 D54 | `slider.click_to_edit_commit_cancel_clamp` |
| D32 D49 | `slider.focus_ring_keyboard_only` |
| D33–D37 | `slider.row_layout_colors_and_handle_line` |
| D38–D42 | `slider.pips_positions_mask_and_min_offset` |
| D43 D44 | `slider.scrubber_fill_and_handle_drag_direct` |
| D45 D46 | `slider.row_press_and_drag` |
| D47 D48 | `slider.row_hover_preview_and_tooltip_anchor` |
| D50 D51 D53 | `slider.keyboard_and_aria` |
| RTL、减少动态效果 | `slider.rtl_mirrors`、`slider.reduced_motion_snaps` |
| 触屏、长文字 | 人工 |
