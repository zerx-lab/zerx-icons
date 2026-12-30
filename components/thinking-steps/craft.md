# ThinkingSteps

参照:Menu 的行悬停与手风琴的折叠;行为与数值取自 Fluid Functionalism 的 ThinkingSteps。
不同之处:步骤图标由使用者传节点(参照传图标名);图片淡入用 moderate 档(参照 200ms / 150ms)。

部件:`ThinkingSteps`(根)、`Header`、`Content`、`Step`、`StepDetails`(步骤内的二级折叠)、`StepSources` / `StepSource`、`StepImage`。

## 状态变化
| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 标题行悬停底色 | `Highlight`(单项,原地淡入淡出) | fast | 相同 |
| 标题行按压 | 无 | 无 | 无 |
| 焦点 | 焦点环 1px,直接出现 | 无 | 相同 |
| 标题文字颜色与字重、箭头线宽 | 无(过渡 80ms) | fast | 相同 |
| 箭头 0° → 90° | 无(旋转) | fast | 直接到位 |
| 面板开合 | `Collapse` | moderate(bounce 0) | 高度直接到位 |
| 步骤出现:撑开高度 | `Collapse` | slow | 直接到位 |
| 步骤出现:内容淡入 | `Presence` | slow 时长 240ms,延后 `delay` | 保留淡入 |
| 来源徽章出现 | `Presence`(opacity + scale 0.85 + blur 4) | moderate | 只淡入 |
| 图片出现 | `Presence`(opacity + blur 4) | moderate | 只淡入 |
| 进行中文字扫光 | 渐变位移循环 | 专用:1.5s | 静止纯色 |
| 选中、拖动、加载 | 无 | 无 | 无 |
| 步骤状态切换(图标、颜色、省略号) | 无(直接换) | 无 | 无 |

## 细节

尺寸记作「默认 / 紧凑」。

### 根与开合
- [R1] 根宽 320,最大 100%。
- [R2] 打开状态取值顺序:受控 `open` > 读者最后一次手动开合 > `running` > `defaultOpen`(默认 true)。每次渲染重新求值,所以后来才传入的 `running` 也会跟随。
- [R3] `running=true` 时展开且标题扫光,变 false 时自动收起;读者手动开合过就以他为准,流结束不再改。

### 标题行
- [H1] 标题行宽度随内容(不撑满)。按钮:横向 flex,间距 10,左右内边距 12 / 10,上下 8 / 6,圆角 `radius-item`(rounded 8 / pill 20 / sharp 1),指针光标,文字不可选。
- [H2] 悬停时按钮后面淡入 `hover` 底(80ms),移出 60ms 淡出;圆角同按钮。触屏不显示。
- [H3] 标签字号角色 body(13/20 / 12/18)。收起且未悬停:`muted-foreground`;悬停或展开:`foreground`。展开时字重 semibold,否则 normal;颜色与字重 80ms 过渡。另放一份不可见的 semibold 同文占宽,加粗不推动箭头。默认文字 `Thinking`。
- [H4] `meta`(时长、计数):标签后,同字号,`muted-foreground`,等宽数字,不收缩。
- [H5] 箭头 chevron-right 16 / 14px:线宽 1.5,悬停或展开为 2,颜色同标签;展开时旋转 90°。
- [H6] 按钮带 `aria-expanded` 与指向面板的 `aria-controls`;Enter、Space 切换;焦点环 1px `focus-ring`,偏移 0。

### 面板
- [P1] 内容区内边距:左右 12、上 4、下 12;字 body,`muted-foreground`。`Content` 里直接放文字即为推理过程展示;放步骤则纵向排列。
- [P2] 高度按量出的布局像素动画(0 ⇄ 内容高),裁剪超出,bounce 0。不用 `height: auto` 动画:祖先有缩放时会先胀后缩。
- [P3] 内容常驻挂载;收起动画结束后才对面板加 `hidden`,展开前先去掉。`aria-controls` 指向的元素一直存在。
- [P4] 挂载时就展开:直接到位,不播动画;内容高度量好一帧后,之后的高度变化按 `Collapse` 播放。面板隐藏时测到的 0 忽略。

### 步骤
- [S1] `status`:`complete`(默认)、`active`、`pending`、`upcoming`、`error`。`pending` 完全不渲染,改成其他值就是流式追加一步。
- [S2] 出现分两段:外层高度 0 → 实测高度(slow,裁剪);内层 opacity 0 → 1,240ms ease-out,延后 `delay`(默认 0.08s)。先腾出地方,再出内容。
- [S10] 高度在步骤第一次可见时撑开,只一次:面板收着时停在 0,展开时才长出来;挂载时就展开、或之后追加的步骤立即长。内层淡入从步骤创建起计时,面板晚开时内容已经是实的。结果与框架建父子节点行为的先后无关。
- [S3] 行:横向 flex,间距 10,内边距 8(左右)× 6(上下),圆角 `radius-item`。步骤行本身不可点、没有悬停底。
- [S4] 图标列宽 14,纵向居中:上内边距 2;图标 14 / 12px,线宽 1.5,`muted-foreground`。`showIcon=false` 时改为 14×14 格内一个直径 6 的圆点(`muted-foreground` 60%)。未提供 `icon` 时显示同样的圆点。
- [S5] 连接线:图标下 4px 起,宽 1,颜色 `border` 60%,伸到本步底部;`isLast` 不画。相邻步骤的线与下一个图标之间由行的上下内边距自然留白。
- [S6] 文字列:占剩余宽度,纵向间距 4。首行按基线对齐,间距 8:标签 + `meta`(body、`muted-foreground`、等宽数字、不收缩)。下面依次是 `description`(body、`muted-foreground`)和子内容。
- [S7] 标签:body 字号。`complete`、`active`、`error` 字重 semibold;`upcoming` 为 normal。颜色:默认 `foreground`;`upcoming` `muted-foreground` 且图标 60% 透明度;`error` 标签与图标 `destructive`。`error` 时文字本身也要写明失败(颜色不能单独表达状态)。
- [S8] `active`:标签扫光(同 thinking-indicator 的 I9)并在末尾追加 `…`。
- [S9] `href`:只有 `http://`、`https://` 开头,或以单个 `/` 开头的地址才成链接(值常来自模型,`javascript:`、`data:`、`//host` 一律当纯文本)。链接新窗口打开,`rel=noreferrer`,带仅读屏的 ` (opens in a new tab)`;悬停下划线(偏移 2),焦点环 1px `focus-ring`、圆角 4。

### 二级折叠、来源、图片
- [D1] `StepDetails`:上外边距 4,左负外边距 12(让按钮文字与步骤标签对齐)。标题行同 H1–H6,但内边距 12(左右)× 4(上下)、间距 6,文字为 `summary`,默认收起,状态独立于根。
- [D2] 面板同 P1–P4;内部纵向间距 2、上内边距 2;`details` 每行 caption(12/16 / 11/14)`muted-foreground`;其后接子内容。
- [O1] `StepSources`:可换行,间距 6,上外边距 4。
- [O2] `StepSource`:Badge 的 solid 紧凑样式(高 20,左右内边距 8,caption 紧凑 11/14,间距 4),默认 `gray`(底 `tint`,字 `foreground`),其他颜色为该色 15% 混 `background`。进场 opacity 0 → 1、scale 0.85 → 1、blur 4px → 0(blur 120ms),延后 `delay` 秒;连续几个按 0.05s 递增错开。
- [M1] `StepImage`:上外边距 6;图宽 100%、最大 200,cover,内侧 1px 描边(浅色纯黑 10%、深色纯白 10%),圆角 `radius-container`(12 / 24 / 1)。`caption` 在下方 4px,caption 字号,`muted-foreground`。进场淡入加 blur 4px → 0,延后 `delay`。

## 边界
- [E1] 快速连点标题:高度和箭头从当前值改目标;最终状态等于最后一次点击。收起途中再展开,`hidden` 不得出现。
- [E2] 流式中步骤连续追加:各步独立撑开;根面板高度直接跟随子级,不叠加第二段动画(叠两层会让两者分离几十像素)。
- [E3] 长描述、长来源名换行,不撑宽 320 的根。
- [E4] 键盘:Tab 依次到标题、步骤内链接、二级标题;收起后面板内控件不在 Tab 顺序。无方向键交互。
- [E5] 触屏:无悬停底;点按切换。
- [E6] RTL:图标列与连接线在右;收起箭头指向左,展开旋转后指向下(镜像后 -90°);二级折叠的负外边距在右。
- [E7] 减少动态效果:高度与旋转直接到位,无缩放与模糊,保留淡入;扫光静止。
- [E8] 读屏:组件不设 live region;放在对话区时由 `role=log` 播报。图标装饰性(`aria-hidden`),`StepImage` 用 `alt`。

## 示例数据
- basic:步骤 `Searched the web`、`Read 3 pages`(内含二级折叠 `Opened 6 files` + 6 行 `Read …`)、`Done`。
- minimal:两个圆点步骤 `Ran a command`、`Done`。
- streaming:第 400、1800、3200、4200、5200ms 依次推进 4 步(5200 时全部完成);首步后续带 3 个来源(错开 0.05s);页面提供播放/暂停与重置。
- streaming-text:6 个圆点步骤带长描述,第 400、6000、12000、18000、24000、30000、32000ms 推进,描述逐字出现。
- with-images:标题 `Vision agent`,4 步,第二步带图和说明;时刻 400、1800、3400、5000、6000ms。
- full-example:标题 `Research agent`,6 步,含来源、图片、描述、二级折叠;时刻 400、1600、2800、3800、5000、6200、7200ms。
- trace:三个列表。①`running` 推理(标题 `Thinking`,结束后 `Thought` + meta `12s`,按钮 `Think again` 重放 2400ms);②meta `3 steps` 标题 `Worked`,含 meta `0.4s`、链接、`error` 三步;③meta `1 of 3 done` 标题 `Plan`,完成、进行中、`upcoming` 三步。

## 验证
- R1、H1、H3、H4、H5、S3、S4、S6、S7、O1、O2、M1、D1、D2、P1 → `thinking_steps_metrics_match_spec`
- R2、R3 → `thinking_steps_open_precedence_with_running`
- H2 → `thinking_steps_header_hover_fill_no_touch`
- H6、E4 → `thinking_steps_header_keyboard_and_aria`
- P2、P3、P4、E1 → `thinking_steps_panel_collapse_interruptible`
- S1、S2、E2 → `thinking_steps_pending_hidden_and_two_phase_entry`
- S10 → `thinking_steps_entry_independent_of_creation_order`
- S5 → `thinking_steps_connector_hidden_on_last`
- S8 → `thinking_steps_active_label_shimmer_ellipsis`
- S9 → `thinking_steps_href_allows_only_web_and_paths`
- E3 → `thinking_steps_long_text_wraps`
- E5 → 人工(触屏)
- E6 → `thinking_steps_rtl_mirrors`
- E7 → `thinking_steps_reduced_motion`
- E8 → `thinking_steps_decorative_icons_hidden`
- 出场节奏与手感(S2、O2、M1)→ 人工(1/10 速度)
