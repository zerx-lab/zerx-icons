# AskUserQuestions

参照:Menu(行高亮与键盘移动)、Button(页脚);选中底的合并与 checkbox-group 用同一实现。行为与数值取自 Fluid Functionalism 的 AskUserQuestions。
不同之处:界面默认文案自拟。

结构自上而下:卡片 → 题号行 → 问题区(标题 + 选项行组,或自由输入框)→ 页脚(Back、错误信息 | Skip、Continue)。

## 状态变化
| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 行悬停 / 键盘移动 | `Highlight` | fast | 直接到位,淡入淡出保留 |
| 行、页脚按钮按压 | 页脚 `Press`;选项行无 | fast | 只换底色 |
| 键盘焦点环出现与移动 | `Highlight`(焦点环变体) | fast,淡入 80ms | 直接到位 |
| 选中底出现、消失、合并、拆分 | `Indicator`(合并选中底) | moderate,淡出 80ms | 直接到位 |
| 选项序号与复选框填充、标题加粗 | 无(过渡 80ms) | fast | 相同 |
| 序号 ⇄ 提交箭头 | `Swap` | fast | 只淡入淡出 |
| 换题:内容 | 无(当帧替换) | 无 | 无 |
| 换题 / 文本换行:问题区高度 | `Collapse` | slow | 直接到位 |
| 页脚按钮出现与消失 | `Presence` | fast | 只淡入淡出 |
| 页脚按钮补位 | 无(FLIP) | fast | 直接到位 |
| Other 输入提示底 | `Presence` | fast | 相同 |
| 错误信息出现 | `Presence`(y -2 → 0);消失无动画 | fast | 只淡入 |
| 打开与关闭、拖动、加载 | 无 | 无 | 无 |

## 细节

尺寸记作「默认 / 紧凑」。「≥640」指视口宽 ≥ 640px 时的值。圆角 rounded / pill / sharp:`radius-item` 8 / 20 / 1,`radius-container` 12 / 24 / 1,焦点环 `radius-focus` 10 / 22 / 3。

### 卡片与题号
- [C1] 宽 100%、最大 520,超出裁切(退场中的按钮不会飞出卡片),底 `surface-3`,1px `border`,圆角 `radius-container`。
- [C2] 题号行 `Question {i} of {n}`:caption(12/16 / 11/14)`muted-foreground`。内边距:左右 16 / 14(≥640:20 / 16),上 14 / 10(≥640:16 / 12),下 8 / 6。换题只变数字,位置不动。
- [C3] 问题区左右内边距同题号行;下内边距:有页脚 4;无页脚 10 / 8(≥640:12 / 10)。内部纵向间距 8。
- [C4] 标题:三级标题元素,title(16/22,两档相同),semibold,`foreground`。
- [C5] `questions` 为空:内边距 20 的卡片,body `muted-foreground` 文字 `No questions.`。

### 选项行
- [O1] 行组纵向间距 2,左右负外边距 12(悬停底比文字宽)。
- [O2] 行高下限与上下内边距:inline 40 / 32、6 / 4;stacked 56 / 48、8 / 6。序号在右:左内边距 12、右 6、间距 12;序号在左(`chipPosition=left`):左 6、右 6(多选时右 12)、间距 8。圆角 `radius-item`,指针光标,文字不可选。
- [O3] inline:内容垂直居中,标题 + 一个空格 + 描述,同一段落可换行。body(13/20 / 12/18);标题 `foreground`,描述 `muted-foreground`。
- [O4] stacked:内容顶对齐,标题一行,描述在下(间距 2),描述 caption(12/16 / 11/14)`muted-foreground`。
- [O5] 标题选中时 semibold,否则 normal,另放不可见的 semibold 同文占位,加粗不引起换行变化。
- [O6] 序号位:固定 28×28 / 24×24,不收缩;内部居中 20×20 / 18×18,micro(11/14),数字为序号 1 起。单选:无框,未选 `muted-foreground` normal,选中 `foreground` semibold。多选:方框圆角 `radius-item`,未选 1px `border` + `muted-foreground`,选中底 `foreground`、字 `background`、semibold。序号位在顶对齐行里上移:stacked -1,Other 多行时 -5。
- [O7] 单选且该行处于高亮(指针或键盘)时出现提交箭头:铺满 28×28 序号位,底 `foreground`、14px arrow-right(线宽 2)`background`、圆角 `radius-item`;进入 opacity 0 + scale 0.6 → 1(透明度 80ms),退出反向 60ms;同时序号淡出 80ms。
- [O8] 序号在左时,箭头不盖住序号,而是出现在行尾单独的 28×28 格(两档相同);多选没有这个格。

### 高亮、选中、焦点环
- [V1] 行组只有一个 `hover` 高亮块(圆角 `radius-item`),指针与键盘共用;选中行不显示高亮,但仍记为当前行(所以单选返回上一题时悬停已选行照样出现箭头)。在行间 2px 缝隙点击命中亮着的行。
- [V2] 选中底 `active`,圆角 `radius-item`,画在高亮之上、行内容之下。连续的选中行合并成一块;一组连续块有稳定身份,增减时平滑伸缩而不是重建。
- [V3] 合并:中间一行被选中、连起上下两块时,两块的内侧边缘同时移向该行中线,内角变直,变直比移动晚 70ms(靠下的行最多到 100ms);约 310ms 后换成一整块,换的一帧没有任何可见变化。拆分反向:先在中线处切成两块直角相接,下一帧分开。连点时从当前几何改目标,不跳。
- [V4] 键盘焦点环:全组一个,1px `focus-ring`,比行四周外扩 2px,圆角 `radius-focus`,画在最上层,行间移动用 fast,淡入 80ms、淡出 60ms。只在键盘焦点时出现:鼠标按下时阻止默认聚焦、用脚本把焦点放到行上,并标记为指针来源(浏览器会把脚本聚焦当作 focus-visible)。Other 行不画环。
- [V5] 焦点离开整个行组时清掉高亮与焦点环;行间移动不清。

### Other 行(`allowOther`)
- [T1] 追加在选项后的一行,序号为 n+1,内容是 1 行起的文本框:无边框无内边距,body 字号(粗指针设备 16px,上下各加 1px 内边距、负外边距抵消,行高不变),占位 `otherPlaceholder`,默认 `Type your own answer…`,无障碍名同占位。
- [T2] 高度每次内容变化先置 0 再取 `scrollHeight`;超过 1.5 倍行高时行改为顶对齐(否则垂直居中)。换题先复位为单行。
- [T3] 聚焦且为空时行底淡入 `surface-3` + 内侧 1px `border`(圆角 `radius-item`);一旦有字,去掉提示,改为并入选中底(与相邻选中行合并),序号按选中样式。
- [T4] 单选:Enter 提交,Shift+Enter 换行;有非空白文字且行被聚焦或悬停时出现箭头(14 / 12px),点箭头提交。多选:Enter 是换行,靠页脚按钮或 ⌘/Ctrl+Enter。点行任意处聚焦文本框。

### 自由输入(`freeText`)
- [F1] 整题只有一个文本框,`options` 与 `allowOther` 忽略。容器:上外边距 4,左右负外边距 12 / 10,左右内边距 12 / 10,上下 10 / 8,最小高 多行 76、单行(`freeTextMultiline=false`)40 / 32,圆角 `radius-item`,光标为文本光标,点任意处聚焦。
- [F2] 底色:空且静止透明;悬停 `hover`;聚焦 `surface-3` + 内侧 1px `border`;有字后 `active`(聚焦、悬停都不再改)。颜色过渡 150ms 内。
- [F3] 文本框随内容增高(同 T2),字号同 T1,占位默认 `Type your answer…`,名称取题目标题。题目出现时自动聚焦且不滚动页面(`preventScroll`)。
- [F4] 单行:Enter 提交,不插换行。多行:Enter 换行,⌘/Ctrl+Enter 或页脚按钮提交。
- [F5] `freeTextValidate` 只在提交时运行,返回字符串则拦下换题,错误显示在页脚左侧;一改文字立即清除。文本框置 `aria-invalid`,`aria-describedby` 指向错误。

### 页脚
- [B1] 有 Back、Skip 或提交按钮任一项才渲染。内边距:左右同题号行,上 4,下 8 / 6;内层左右负外边距 8(≥640:12),两端对齐,间距 8。
- [B2] Back:题数 >1 且不是第一题。Skip:题数 >1 且 `skippable ≠ false`,文字 `skipLabel`(默认 `Skip`)。提交按钮:多选或 freeText;文字 `nextLabel`,否则末题 `Finish`、其余 `Continue`。
- [B3] 按钮一律紧凑尺寸(高 28,左右 12,body 紧凑 12/18)。Back、Skip 为 ghost,提交为 primary。Back 带前置 arrow-left、Skip 带后置 arrow-right(14px,提示方向键),图标侧内边距 8;视口 <640 隐藏图标且内边距回 12。
- [B4] 提交按钮内文字后(间距 6)跟反色键帽 `⌘↵`(macOS)或 `⌃↵`,<640 隐藏;平台在首次渲染时判定。键帽高 18、圆角 2、底 `background` 15%。
- [B5] 没有选中项且 Other 文字为空(freeText:文字为空)时提交按钮禁用(透明度 0.5,不接指针)。
- [B6] 按钮进出 opacity 0 + scale 0.85,透明度 100ms;退出者先脱离布局流,其余按钮同时滑到新位置。首次挂载不播。
- [B7] 错误文字:caption(12/16)`destructive`,左右内边距 8(≥640:12),长文换行,左侧占满剩余宽度;有 Back 时排在其后。`role=alert`。

### 答题流程
- [A1] 单选点行:`answers[qid] = {questionId, selectedIds:[选项 id], otherText(非空才带), skipped:false}`,当帧进下一题,不等动画。
- [A2] 多选点行:在集合里增删,停在本题;Continue 进下一题。
- [A3] 文本提交:去首尾空白,空则忽略;过校验后存 `otherText` 并进下一题。
- [A4] Skip:保留已选与已填,置 `skipped:true`,调 `onSkip(qid, index)`,进下一题。Back:回上一题,答案保留并回显。
- [A5] 末题之后调 `onComplete(全部答案)`,停在末题。
- [A6] 题目无 `id` 用 `q-{下标}`,选项无 `id` 用 `o-{下标}`。`currentIndex` 越界时夹到合法范围。`currentIndex` / `answers` 均支持受控与非受控。
- [A7] 换题时清除高亮、焦点环与校验错误。
- [A8] 仅当换题前焦点环正显示(键盘操作)时,把焦点放到新题第一行;鼠标点击换题不恢复焦点,否则环会留在屏上。

### 键盘
- [K1] 数字 1–9(无修饰键,焦点不在输入框、文本框、可编辑区)全页面生效,对应选项:单选即提交,多选即切换;n+1 聚焦 Other。页面上有多个实例时只有一个响应:含焦点的那个;焦点不在任何实例内时取最后挂载者;焦点在包住若干实例的容器上时在这些里取最后挂载者。
- [K2] 行组内 ↑/↓ 移动高亮与焦点并首尾循环(含 Other,落到它时聚焦文本框);Home/End 首末行。← 上一题,→ 跳过(可跳且题数 >1)。处理过的键阻止默认行为和冒泡。
- [K3] 文本框内 ←/→/Home/End 移动光标;↑ 仅在光标位于最开头时离开,↓ 仅在最末尾时离开。
- [K4] 行上 Space / Enter(无 ⌘/Ctrl)选中或切换。多选与 freeText 时卡内任意处 ⌘+Enter(macOS)/ Ctrl+Enter 提交,有答案才生效,并阻止聚焦元素同时触发。
- [K5] Tab 顺序:行组只占一个停靠点(第一个已选行,否则第一行),Other 文本框单独可达,然后页脚按钮。

### 语义
- [N1] 行组 `role=radiogroup`(单选)/ `group`(多选),`aria-labelledby` 指向标题;行 `role=radio` / `checkbox` 带 `aria-checked`;Other 行无角色。箭头与键帽 `aria-hidden`(Other 的提交箭头可点,带按钮角色)。
- [N2] live region:只有错误信息(`role=alert`);换题不另行播报(键盘用户由新焦点行读出组名)。

## 边界
- [E1] 连续快速点选跨题:每次作用于当前显示的题,写入基于最新答案,不丢。
- [E2] 触屏:无悬停高亮和焦点环;单选点行即提交;Other / freeText 用软键盘 Enter,多选靠 Continue。
- [E3] 长标题、长描述换行;序号保持 28×28 并对齐首行(stacked)或行中线(inline)。
- [E4] RTL:序号、箭头位置与内边距按逻辑方向镜像,arrow-left / arrow-right 水平翻转;← 变为跳过、→ 变为上一题。
- [E5] 减少动态效果:无位移和缩放,高度直接到位,保留淡入淡出。
- [E6] 选项推荐 2–5 个;超过 9 个时第 10 个起没有数字快捷键。

## 示例数据
- multiple-questions:4 题单选(角色、常用工具、团队规模、从业年限),各 4 项带描述。
- multi-select:3 题多选(优先功能 4 项、目标平台 4 项、集成 5 项),首题 `nextLabel: Continue`。
- with-other:3 题单选带 Other(当前阻碍、最需改进处、怎样让本周更轻松),末题占位 `Anything else?`。
- free-text:工作区名称(单行)、想做什么(多行)、还有什么要说(不可跳,`Finish`)。
- free-text-validation:单行邮箱,校验 `^[^@\s]+@[^@\s]+\.[^@\s]+$`,错误 `Enter a valid email address.`
- skippable:3 题单选(使用时长、频率、是否推荐)。
- chip-left:5 题,序号在左,依次覆盖单选 inline、单选 stacked、多选、Other、不可跳。
- stacked:每题 `layout: stacked`,含单选、多选、Other、自定义 `nextLabel`、不可跳。
- controlled:外部持有 index 与 answers,`onComplete` 回到第一题。
- 每个示例带「重放」按钮(重建实例并清空受控状态),对齐到预览区底部。

## 验证
- C1–C5、O1–O6、O8、B1、B3、B4 → `ask_user_metrics_match_spec`
- O7 → `ask_user_submit_arrow_on_active_row`
- V1、V5 → `ask_user_single_highlight_skips_selected`
- V2、V3 → `ask_user_selection_runs_merge_and_split` + 人工(1/10 速度)
- V4 → `ask_user_focus_ring_keyboard_only`
- T1、T2 → `ask_user_other_autosize_and_align`
- T3、T4 → `ask_user_other_selected_and_submit`
- F1–F4 → `ask_user_free_text_states_autofocus_enter`
- F5、B7 → `ask_user_validation_blocks_and_clears`
- B2、B5、B6 → `ask_user_footer_visibility_and_disabled`
- A1、A2、A3 → `ask_user_single_multi_text_answers`
- A4、A5、A6 → `ask_user_skip_back_complete_controlled`
- A7、A8 → `ask_user_focus_restore_only_for_keyboard`
- K1 → `ask_user_digits_single_instance`
- K2、K3、K4、K5 → `ask_user_keyboard_map`
- N1、N2 → `ask_user_roles_and_alert`
- E1 → `ask_user_rapid_clicks_keep_answers`
- E2 → 人工(触屏)
- E3、E6 → `ask_user_long_text_and_many_options`
- E4 → `ask_user_rtl_mirrors_arrows`
- E5 → `ask_user_reduced_motion`
- 换题高度节奏 → 人工(逐帧看边框与页脚同步)
