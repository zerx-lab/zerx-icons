# DatePicker

参照:Menu(弹层与整组高亮);不同之处:触发器是分段字段(日期、时间、清除),弹层里嵌 `Calendar`,时间段是带输入框的 listbox。

日历本身的全部细节见 `components/calendar/craft.md`,本文只写选择器新增的部分。传给日历的属性(`booked`、`available`、`disabledDays`、`dayDetail`、`cellSize`、`showWeekNumber`、`weekStartsOn`)直接是 `DatePicker` 的属性;`disabledDays` 对应 Calendar 的 `disabled`。值:日期 `YYYY-MM-DD`,时间 `HH:mm`(与日期同一天)。没有分段式日期输入(年/月/日分别键入);`typeable` 是自由文本输入,按整串解析。

## 状态变化
| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停分段(日期 / 时间 / 清除) | `Highlight`(x;两行时 xy) | fast | 直接到位,淡入淡出保留 |
| 悬停时间列表行 / 预设行 | `Highlight`(y / xy) | fast | 同上 |
| 按压 | 无(分段与行不做收缩;日期格与翻页按钮按 Calendar) | 无 | 无 |
| 焦点(分段、预设行的 1px 环) | 无(直接出现) | 无 | 无 |
| 选中(预设行、时间行文字颜色与字重) | 无动画原语,颜色/字重 80ms | fast | 保留 |
| 打开 / 关闭弹层 | `Presence` | fast:进场 80ms,退场 60ms | 只淡入淡出,无位移缩放 |
| 清除按钮出现 / 消失 | `Presence`(仅透明度) | fast:80ms / 60ms | 保留 |
| 内容切换(换月、范围预览) | 见 Calendar | 见 Calendar | 见 Calendar |
| 布局变化(单行 ↔ 两行、横向 ↔ 堆叠) | 无(直接到位) | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 结构
- D1 `group`(可带 `aria-label`)内依次:隐藏的表单 input(有 `name` 时)、日期分段、[1px 分隔线]、时间分段或开始+结束分段、清除按钮。整组共用一个悬停高亮,缝隙点击不代触发。
- D2 日期弹层:内边距 4px,内容 = 预设列(可选)+ `Calendar`(自带 8px 内边距,所以内容距弹层边共 12px)。
- D3 时间弹层:滚动区 > `listbox`,与日期弹层各自独立,锚在自己的时间分段上。

### 尺寸(default / compact)
| 项 | default | compact |
|---|---|---|
| 字段高(含 1px 边框、2px 内距) | 36px | 28px |
| `outline` 最小宽 | 160px | 128px |
| 分段左右内距(两行时用 compact 值) | 8px | 6px |
| 图标与文字间距 | 6px | 4px |
| 日历/时钟/箭头/清除图标 | 16px,线宽 1.5 | 14px |
| 清除按钮宽 | 28px | 24px |
| 分隔线 | 1×16px,左右外距 2px | 同 |
| 时间行/预设行 | 高 36px,左右内距 8px,间隙 2px | 高 28px,内距 6px |
| 预设列宽(并排时) | 152px | 152px |

### 文字与颜色
| 部位 | 角色 / 字重 | 颜色 |
|---|---|---|
| 日期文字(有值 / 占位) | body,normal,等宽数字 | `foreground` / `muted-foreground` |
| 时间文字 | body,触屏 16px | `foreground`,占位 `muted-foreground` |
| 时长附注(结束分段内) | body(触屏也不放大),normal | `muted-foreground` |
| 图标 | 无 | `muted-foreground` |
| 清除按钮 | 无 | `muted-foreground`,悬停 `foreground` |
| 预设行 | body;选中 semibold | `muted-foreground`;高亮或选中 `foreground` |
| 时间行时间 | body,等宽数字;选中 semibold | 同上 |
| 时间行时长 | body,normal | `muted-foreground` 再乘 60% 透明度 |

- D4 `outline`(默认):1px `border` 边框、透明底,外观与 Select 一致,日期前有日历图标。`ghost`:无边框无内距无最小宽,日期前没有日历图标,不显示清除按钮;时间分段的时钟/箭头图标两种变体都有。
- D5 日期弹层打开时日期触发器常亮 `active` 底 + `foreground` 文字(指针已移进弹层,高亮不在它身上了)。
- D6 禁用:整组 50% 透明度且不响应。
- D7 文字按大写高度裁掉行距后居中;时间与时长共用同一条中线,间距 6px。

### 圆角
| 部位 | rounded | pill | sharp |
|---|---|---|---|
| `outline` 字段 | 8px | 20px | 1px |
| 分段与其高亮(`outline`:嵌在字段内 3px) | 5px | 17px | 0 |
| 分段与其高亮(`ghost`) | 8px | 20px | 1px |
| 弹层 | 12px | 12px | 1px |
| 弹层内层(距边 4px)、时间行、预设行 | 8px | 8px | 1px |

弹层不用 pill 大圆角:这个尺寸下会挤坏内距。

### 标签格式
- L1 单日:locale 的「短星期 短月 日」,去掉星期后的逗号:`Wed Oct 21`;不在当前年时带年 `Wed Oct 21, 2027`。
- L2 范围:`Oct 21 → Oct 24`;任一端不在当前年则两端都带年;只有起点时 `Oct 21 →`。
- L3 占位:单选 `Pick a date`,范围 `Pick dates`,可用 `placeholder` 覆盖;时间占位 `Time` / `Start` / `End`。
- L4 时间:12 小时制 `11:00 AM`,24 小时制 `11:00`(两位小时);`hourCycle` 不传时跟随 locale。
- L5 时长:不足 1 小时 `45min`;整小时 `2h`;否则 `1h 45min`。
- L6 `locale` 不传时标签与时间用系统 locale,弹层里的日历仍用 `en-US`;传了则两者都用它。

### 宽度固定
- W1 日期分段宽度恒为该格式下可能的最宽标签:逐段取最宽(所有星期名叠在一格、所有月名叠在一格、两位日、其余照写),再与占位比较;选 Oct 1 或 Oct 31 后面的内容都不动。`fitLabel=true` 时改为贴合当前文字(给本身会随内容伸缩的容器用)。
- W2 时间分段宽度恒为「列表里最长时间及其 AM/PM 对应串」与当前文字中的最宽者,文字左对齐;时间行里的时间也统一成这个宽度,时长才能排成一列。
- W3 时长在编辑结束时间(列表打开或有草稿)时变为不可见但占位保留,字段不缩。

### 两行布局
- T1 只在有时间时判断:单行内容宽大于父容器可用宽(超过 0.5px)就换两行:日期行(清除按钮紧跟日期)、1px 通栏分隔线(上下 4px)、时间行。单行宽度在单行状态下测一次并记住,避免来回抖。
- T2 两行时字段内距 4px(单行 2px);每行高 = 字段高 − 6px(`ghost` 为字段高);分段左右内距用 6px;悬停高亮按 xy。

### 弹层
- P1 位置:下方、起始边对齐、离锚点 6px、距视口至少 8px、放不下翻到上方;层级 `z-popover`;背景比所在表面高 2 级,阴影 3 级。
- P2 进场:透明度 0→1、`y` −4→0、`scaleY` 0.96→1,变换原点在靠锚点的一边(翻到上方时 `y` 从 +4、原点在底),`ease-fast` 80ms;退场反向 60ms;退场播完才卸载;退场中重新打开从当前状态继续。
- P3 非模态,但页面其余部分被一层透明遮罩挡住:悬停不亮别处,点遮罩 = 点外部关闭,右键菜单被吞掉,滚轮仍能滚到下面的可滚动区域。整行分段(锚点组)在遮罩上挖洞,开着日期弹层可直接点时间分段。
- P4 点日期触发器开 / 关。时间分段与 `typeable` 日期字段是「锚点」型:点字段本身不算外部点击。
- P5 打开日期弹层:日历翻到选中日期(范围取起点)所在月,否则当月;焦点放到选中日(否则今天)。`typeable` 时焦点留在输入框。
- P6 关闭后焦点回触发器(时间、`typeable` 焦点本来就在字段上)。
- P7 尺寸固定(`size`)时弹层内一起换档。

### 单选
- S1 点一个日期 → 立即回调 `onValueChange` 并填实,停 200ms(让人看到落点)后关闭。期间任何一次开/关操作取消这个延时。这是刻意停顿,不屏蔽输入。
- S2 单选时日历为 `required`:再点当前日期不清空,同样走 200ms 关闭。

### 范围
- R1 默认 2 个月;`orientation="auto"` 在打开时决定:视口宽 − 16 ≥ `(7+周数?0.75:0)×cellSize×2 + 48 + (有预设?152:0)` 则并排,否则堆叠。堆叠时弹层内容最高 `min(560px, 可用高)`,纵向滚动,星期行粘顶。
- R2 第一下只存在于选择器内部(草稿),不回调;外部 `value` 不变,触发器仍显示旧值。
- R3 第二下定出终点(与草稿起点有公共端点)→ 回调完整范围,200ms 后关闭。超 `min`/`max` 或跨不可用日 → 草稿换成新起点。
- R4 拾取中按 Escape:撤销草稿,回到原范围,弹层保持;再按一次才关闭。
- R5 拾取中关闭(点外部、点触发器)→ 丢弃草稿,值不变。
- R6 当前是单日范围且再点它(非拾取中)→ 清空并回调空值。

### 预设
- Q1 仅范围模式。并排时在日历左侧,右边 1px `border` 分隔、右内距 4px;堆叠时在日历下方,上边分隔线、上外距和内距各 4px(日历在阅读与 Tab 顺序上保持靠前)。列内边距 4px,行间 2px。
- Q2 点预设:丢弃草稿,立即回调该范围,日历翻到起始月,弹层不关。
- Q3 当前值两端与某预设完全相同 → 该行选中(semibold,`aria-pressed=true`)。
- Q4 行是普通按钮,用 Tab 逐个到达;键盘焦点带动同一个高亮,另有 1px `focus-ring`。组名 `Presets`。

### 时间分段
- M1 分段 = [图标][输入框][结束分段另有时长];整段可点,点任意处聚焦输入框。输入框获得焦点 → 全选文字并打开列表;已聚焦时点击也打开。键盘聚焦时整段画 1px 焦点环。
- M2 列表项间隔 `step` 分钟(默认 15,四舍五入且最小 1)。单一时间与开始时间:`00:00` 起全天。结束时间:从开始时间 + `step` 起到 23:59,每行带相对开始的时长;没有开始时间时以「当前时间向下取整到 step」为基准;一个都放不下时给一项 `23:59`。
- M3 打开时定位行:当前值所在行;没有值则最接近后备时间的行(单一/开始 = 现在,结束 = 开始或现在 + 60 分钟)。该行滚到列表正中(每次打开一次,布局未就绪则逐帧重试,最多 30 帧)。
- M4 列表最高 `min(240px, 可用高)`,上下边缘 32px 渐隐,最小宽 112px(带时长 180px),四周内距 4px。
- M5 输入时:草稿即时显示;列表若关着则打开;能解析就点亮最接近的行并滚到正中。解析不了时高亮停在原处。
- M6 ↓/↑:关着则打开;开着则高亮移到下/上一行(到头停住),输入框填入该行时间,行滚入视野(留 4px)。
- M7 Enter:草稿能解析 → 提交草稿;否则提交高亮行;然后关闭。点击行:提交并关闭。
- M8 Escape(列表开着或有草稿):丢弃草稿、关闭,事件不外传。
- M9 失焦(焦点没进列表)或点外部:提交能解析的草稿,否则还原;关闭。按在行上不会让输入框失焦(阻止默认),焦点始终在输入框,靠 `aria-activedescendant` 指示当前行。
- M10 结束时间里键入 ≤ 开始时间的值直接丢弃。
- M11 改开始时间保持时长:`新结束 = min(新开始 + (原结束 − 原开始), 23:59)`;原来没有结束时间则结束 = 开始 + 60(封顶 23:59)。没有开始时间时选结束时间,开始 = 结束 − 60(下限 00:00);结束 ≤ 开始则忽略。
- M12 时间只能靠清除按钮清掉;把输入框删空会还原原值。

### 时间解析
- N1 先转小写、去掉所有空白。接受:`H`/`HH`;小时后跟分隔符 `:` `.` `h`(分钟可省,`9h`=9:00)或直接两位分钟;可带 `a`/`am`/`p`/`pm`。`1130`→11:30,`930`→9:30,`123`→1:23,`11:30am`,`9pm`,`12am`→00:00,`12pm`→12:00。
- N2 无效:分钟 > 59;带后缀时小时不在 1–12;不带后缀时小时 > 23;其他任何形式。

### 手动输入日期(`typeable`)
- Y1 日期分段变成输入框(`combobox`,`aria-haspopup="dialog"`)。键盘进入画 1px 焦点环,指针点进不画。聚焦即全选并打开日历。
- Y2 边输边解析:解析成功时日历预览该日期/范围并翻到对应月;值不变。
- Y3 Enter 或焦点离开字段与弹层:提交;空串 → 清空值;无法解析 → 丢弃,显示回原值。Enter 同时关闭。Escape:丢弃草稿并关闭。在日历里点日期会清掉草稿,按正常点选处理。
- Y4 单日接受(先转小写、逗号当空格、合并空白):`today`/`yesterday`/`tomorrow`;`2026-11-04`(月日可一位);`11/4`、`4/11/26`、`11.4.2026`(月日顺序按 locale,两位年 +2000,无年取今年);含月名的词组如 `nov 4`、`4 november 2026`、`wed nov 4`、`nov 4th`(月名取前 ≥3 个字母,匹配 locale 与英语的长短月名,星期名忽略)。不存在的日期(2/30)无效。
- Y5 范围:用 `→`、`->`、`–`、`—`、单词 `to`、或两侧带空格的 `-` 分隔两天,顺序任意(自动排序);只写一天 = 单日范围;超过两段无效。
- Y6 手动输入不检查 `booked`/`disabled`/`available`(与参照一致)。

### 清除
- C1 只在 `outline` 且 `clearable` 且日期、时间任一有值时出现,靠右。淡入 80ms、淡出 60ms;首次挂载就有值时不淡入。
- C2 点它:日期、草稿、时间、时间范围全清并回调,不打开弹层,焦点移回日期触发器(按钮随后卸载,焦点不能丢)。
- C3 出现时加入分段高亮组,高亮能滑到它后面。

### 表单
- F1 有 `name` 时输出隐藏 input:`2026-10-21`;带时间 `2026-10-21T11:00`;时间范围 `2026-10-21T11:00/2026-10-21T12:45`;日期范围 `2026-10-21/2026-10-24`;不完整时为空串。

### 时间分段何时出现
- V1 传了 `time` 或 `defaultTime`(含 null)→ 单一时间分段;传了 `timeRange` 或 `defaultTimeRange`(含 null)→ 开始+结束分段;两者都传以单一时间为准。时间只用于单选日期。

## 键盘
| 位置 | 按键 | 行为 |
|---|---|---|
| 日期触发器 | Enter / Space | 开关弹层 |
| 日历 | 见 Calendar | |
| 弹层 | Escape | 范围拾取中先撤销;否则关闭并回焦 |
| 时间输入框 | ↓ ↑ Enter Escape | M6–M8 |
| 可输入日期框 | Enter / Escape | Y3 |
| 任意 | Tab | 日期 → 时间 → 清除;弹层内日历在前、预设在后;焦点离开弹层则关闭 |

## ARIA
- 整组 `role="group"`;有 `ariaLabel` 时组带名称,日期触发器名称为 `"<ariaLabel>: <日期文字>"`。`id` 落在日期触发器/输入框上,供 `<label for>`。
- 触发器 `aria-expanded`、`aria-haspopup="dialog"`,弹层 `role="dialog"`。
- 时间输入框 `role="combobox"`,名称 `Time` / `Start time` / `End time`,`aria-expanded`、`aria-controls`(打开时)、`aria-activedescendant`、`aria-autocomplete="list"`,关闭自动补全与拼写检查;列表 `listbox` 同名,行 `option` + `aria-selected`。
- 清除按钮名称 `Clear`。

## 触屏与 RTL
- U1 触屏无悬停高亮;可编辑字段字号 16px(否则 iOS 会放大页面)。
- U2 RTL:分段顺序、预设列侧、分隔线、弹层对齐按逻辑方向镜像;结束分段的箭头图标水平翻转;日历按其 RTL 规则。

## 示例数据
- 预设(从今天起):`Next 7 days`(今天~+6)、`Next 14 days`(+13)、`Next 30 days`(+29)、`This weekend`(下一个周六~周日;今天是周六则从今天)。
- `event-time`:`variant="ghost"`,日期今天,时间 11:00–12:45。`single-time`:`step=30`,初始空。
- `booked-days`:占位 `Check in → check out`,今天起第 3、4、5、11、12 天 booked,过去禁用。
- playground:booked 用 Calendar 的示例数据;时间默认 11:00 / 11:00–12:45;`auto` 表示不传该属性。

## 边界
- E1 100ms 内连点触发器 5 次:最终开合与最后一次一致,无残留节点,焦点正确。
- E2 单选后 200ms 内又点触发器:以新操作为准,不会被旧定时器关掉。
- E3 受控 `open`/`value`/`time`:内部不自行改值,只回调。
- E4 窄容器:时间换第二行;范围日历堆叠并滚动;不撑破父容器。
- E5 减少动态效果:弹层只淡入淡出,日历按其规则。

## 例外
- S1 的 200ms 停留是刻意让人看到落点,不是等动画结束(不属于 M8),期间不屏蔽输入。
- 与参照实现的差异:清除后焦点移回日期触发器(参照里焦点会丢),为满足「只用键盘走完全部操作」。

## 验证
| 条目 | 测试 |
|---|---|
| D1–D7、尺寸、颜色、圆角 | `date_picker_anatomy_variants`、`date_picker_sizes`、人工目视 |
| L1–L6 | `date_picker_labels`、`date_picker_time_format_and_duration` |
| W1–W3、T1–T2 | `date_picker_width_stable`、`date_picker_two_rows` |
| P1–P7 | `date_picker_popover_presence`、`date_picker_popover_outside_and_live_segments`、`date_picker_focus_open_close` |
| S1–S2 | `date_picker_single_closes_after_hold` |
| R1–R6 | `date_picker_range_draft_not_emitted`、`date_picker_range_escape_twice`、`date_picker_range_close_drops_draft`、`date_picker_range_layout` |
| Q1–Q4 | `date_picker_presets` |
| M1–M12 | `date_picker_time_slots`、`date_picker_time_list_opens_centered`、`date_picker_time_keyboard`、`date_picker_time_commit_and_revert`、`date_picker_shift_end` |
| N1–N2 | `parse_time_table` |
| Y1–Y6 | `parse_date_input_table`、`date_picker_typeable_flow` |
| C1–C3 | `date_picker_clear` |
| F1、V1 | `date_picker_form_value`、`date_picker_time_fields_presence` |
| 键盘、ARIA | `date_picker_keyboard_only`、`date_picker_aria` |
| U1–U2、E1–E5 | `date_picker_touch`、`date_picker_rtl`、`date_picker_toggle_spam`、`date_picker_controlled`、`date_picker_reduced_motion` |
