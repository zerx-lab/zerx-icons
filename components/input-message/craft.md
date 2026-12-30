# InputMessage

参照:Menu(建议列表的高亮与键盘移动)、Button(发送按钮与按压);行为与数值取自 Fluid Functionalism 的 InputMessage、MessageScroller、FileThumbnail 与 queued-stack。
不同之处:发文件选择器用部件 `InputMessageAttach` 代替 render prop;删除附件或队列项后焦点有明确去向;QueuedStack 的卡片可用键盘操作;空输入框默认文案自拟;滚动按钮按下用 `Press`(参照是 scale 0.96);PDF 在原生目标显示文档图标;NSH 应用的 `nsh.json` 若声明了 `capabilities`,其中要有 `"picker": true` 才能打开文件选择器(没声明则默认允许)。

组成:`InputMessage`(输入框)、`InputMessageAttach`(打开文件选择器)、`FileThumbnail`(附件缩略图,ChatMessage 共用)、`QueuedStack`(叠放的排队卡片)、`MessageScroller` / `Content` / `Item` / `Button`(上方对话区的滚动位置)。

## 状态变化
| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 输入框外框 悬停 / 焦点 / 拖入文件 | 无(box-shadow 换色,80ms) | fast | 相同 |
| 建议行 悬停 / 键盘高亮 | `Highlight` | fast | 位移直接到位,淡入淡出保留 |
| 按压:发送、移除、编辑、收起、回到底部 | `Press` | fast | 无形变,只换底色 |
| 焦点环(按钮、队列行、滚动区) | 无(直接出现) | 无 | 相同 |
| 选中指示器 | 无 | 无 | 无 |
| 发送 ⇄ 停止图标 | `Swap` | fast | 只淡入淡出 |
| 附件 / 队列 / 建议三个区域开合与高度变化 | `Collapse` | moderate(bounce 0) | 高度直接到位 |
| 附件缩略图进出 | `Presence` | fast | 只淡入淡出 |
| 缩略图补位、队列行换位 | 无(FLIP,只动 translate) | fast | 直接到位 |
| 队列行进出 | `Presence` | fast | 只淡入淡出 |
| 移除徽章、队列行移除按钮显隐 | 无(透明度 80ms) | fast | 相同 |
| 堆叠卡片展开、收起、进出、换位 | `Presence` + translate / scale 补间 | moderate | 位置直接到位,只淡入淡出 |
| 堆叠新增时回弹 | 专用弹簧(见 Q9) | 专用 | 无 |
| 拖动排序(队列行、堆叠卡片) | 1:1 跟手 | 无 | 相同 |
| 对话区滑到锚点 / 末尾 | 弹簧驱动 scrollTop | slow(bounce 0) | 直接跳到 |
| 回到底部按钮进出 | `Presence` | moderate | 只淡入淡出 |
| 加载(附件预览) | 旋转圆环 | 1s 线性循环 | 圆环不转 |
| 文字内容切换(占位文案、按钮模式名) | 无 | 无 | 无 |

## 细节

尺寸记作「默认 / 紧凑」。圆角记作 token 名,括号里是 rounded / pill / sharp 的像素值。

### 外框
- [C1] 纵向 flex,间距 4,内边距 8。背景 `surface-2`,阴影 `shadow-2`(自带 1px 外圈),圆角 `radius-container`(12 / 24 / 1)。内部子元素按 surface 2 层计算嵌套表面。宽度跟随父级。
- [C2] 外框那一圈 1px 只换颜色,不加第二层描边,所以任何状态下都不变粗。优先级:拖入文件 `0 0 0 1px accent` > 焦点 `0 0 0 1px`(`foreground` 20%)> 指针悬停 `0 0 0 1px border`(仅 `clickToFocus` 且未禁用)> 静止(`shadow-2`)。前三种同时保留 `0 1px 1px -0.5px` 阴影色,抬起感不闪。颜色过渡 80ms。
- [C3] 文本框的焦点在鼠标点击时同样算 `:focus-visible`,所以点进去就显示焦点色。
- [C4] `clickToFocus`(默认开):整个外框光标为文本光标;在非交互处按下鼠标时阻止默认行为并聚焦文本框。命中按钮、链接、输入控件、`contenteditable`、`role=button`、队列区域时不接管。
- [C5] `disabled`:整体透明度 0.5,不接收指针事件;文本框、发送按钮、拖放全部停用。

### 文本框
- [T1] 占满宽度,无边框、无拖拽手柄、透明底;文字 `foreground`,占位 `muted-foreground`;字号角色 subtitle(14/20 / 13/18),字重 normal;内边距 8 / 6。粗指针设备字号固定 16px、行高不变(避免 iOS 聚焦时放大页面)。
- [T2] 高度 = `clamp(scrollHeight, minRows×行高, maxRows×行高)`,`scrollHeight` 含上下内边距,盒模型为 border-box;原生 `rows = minRows`,所以实际下限是 `minRows×行高 + 2×内边距`。默认档单行 36px,`maxRows=8` 时上限 160px:7 行完整显示,第 8 行起出现纵向滚动。仅在 `scrollHeight > 上限` 时 `overflow-y: auto`,否则 `hidden`。高度变化不做动画。
- [T3] 值变化时在绘制前重新测量;宽度变化时也重测(只比宽度,避免自己写高度引起循环),否则挂载时宽度接近 0 会把高度钉在上限。行高按元素缓存。
- [T4] 默认占位 `Ask anything…`。无障碍名取 `label`,默认 `Message`。
- [T5] `dir="auto"`,混排时按首个强方向字符决定。

### 建议占位与 Tab
- [G1] `placeholderSuggestion` 有值、草稿为空、且没有正在拖入文件时,不用原生 placeholder,改画一层覆盖在文本框上的幽灵层:绝对定位铺满、不接指针、超出裁掉,字号、行高、内边距、触屏 16px 与文本框完全一致,颜色 `muted-foreground`,`aria-hidden`。它优先于 `placeholder`。
- [G2] 幽灵层内是一行 flex,间距 6:建议文字(单行省略号)+ `Tab` 键帽(上移 1px)。长建议只截文字,键帽永远完整。键帽:高 18、最小宽 18、左右内边距 4、圆角 2、等宽 11px、底 `foreground` 8%、字 `muted-foreground`。
- [G3] 另有仅读屏可见的 `Suggested prompt: {建议}. Press Tab to fill it in.`,通过 `aria-describedby` 挂到文本框(与使用者给的 describedby 并存)。
- [G4] 草稿为空时按 Tab(无 Shift):阻止默认行为,把建议填入草稿、聚焦、光标移到末尾,不发送。Shift+Tab 正常后移焦点;草稿非空时 Tab 正常走焦点顺序。

### 三个可折叠区域
- [V1] 附件预览、队列、建议三个区域都按量出的布局像素高度动画,不用 `height: auto`。出现:高度 0 → 实测值、opacity 0 → 1;打开期间内容增减(换行、加行)高度改到新值;moderate、bounce 0。首次挂载时已有内容的区域不播。
- [V2] 消失:附件与队列区是高度和透明度一起归零;建议区只收高度、不淡出,分隔线留到空间合上为止(同时淡出看起来像高度跳了一下)。

### 建议列表
- [S1] `suggestions` 非空且草稿为空时显示,位于操作行下方;一输入就收起。区域左右负外边距 8、上负外边距 4(抵消外框间距),内部 listbox 上外边距 8、上内边距 6、左右 6、顶部 1px 分隔线 `border` 60%。外框的 8px 下内边距保留。
- [S2] 行:高 32 / 28,左右内边距 10 / 8,间距 8,字号 subtitle(14/20 / 13/18),字重 normal;文字 `muted-foreground`,高亮行 `foreground`(颜色过渡 80ms);单行省略号。
- [S3] 尾部固定一个 13px 图标位:高亮行显示 ↵(corner-down-left);没有任何高亮时第 0 行显示 ↓(arrow-down,`muted-foreground`),提示可用方向键进入;其余行该位置透明。透明度过渡 80ms。
- [S4] 整个列表只有一个高亮块 `hover`,圆角 `radius-item`(8 / 20 / 1),指针与键盘共用,行为同 `Highlight`。每次打开重新测量行位置。
- [S5] 焦点始终在文本框:`role=listbox`,`aria-label="Suggested prompts"`,行 `role=option` + `aria-selected`,文本框用 `aria-activedescendant` 指向高亮行。
- [S6] 无修饰键时:↓ 进入第 0 行或下移,停在末行;高亮存在时 ↑ 上移,在第 0 行再按 ↑ 取消高亮;Enter 把高亮项填入草稿(不发送);Esc 取消高亮。没有高亮时 ↑ 落到历史回溯。输入任何字符、失焦、列表收起都取消高亮。点击行同 Enter。

### 操作行与发送按钮
- [B1] flex 两端对齐,间距 8 / 6。左组(`leftSlot`)间距 6,可收缩;右组(`rightSlot` + 发送)间距 6,不收缩。紧凑档把行内所有按钮(含插槽内容)压到高 24、方形图标按钮宽 24,字号 caption 紧凑(11/14)。
- [B2] 发送按钮:Button 的 primary 图标按钮,28×28 / 24×24,圆角 `radius-control`(8 / 20 / 1)。底 `foreground`、图标 `background`;悬停底为 `foreground` 90% 混 `background`,按下 80%;禁用透明度 0.5。图标 arrow-up 19px / 15px;停止为 12×12、圆角 3 的实心方块(当前色)。
- [B3] 三种模式:不忙 → send;忙且草稿可发且启用了队列 → queue;忙且提供了 `onStop` → stop;其余 → send。「忙」指 `status` 为 `streaming` 或 `submitted`。无障碍名依次为 `sendLabel`(默认 `Send`)、`Queue message`、`Stop`。
- [B4] send 与 queue 共用同一个箭头,只有 箭头 ⇄ 方块 有切换动画:两者叠在同一格,新图标 opacity 0→1、scale 0.6→1,旧图标反向,同时进行;首次挂载不播。
- [B5] 可发 = 未禁用 且(去首尾空白后的草稿非空 或 有附件)。send / queue 模式下不可发时禁用;stop 模式只在 `disabled` 时禁用,点击调 `onStop`。

### 发送、队列、播报
- [Q1] Enter 发送,Shift+Enter 换行;输入法组合中的按键全部忽略。
- [Q2] 不忙(或没启用队列)时:`onSend(去空白的草稿, files)`,组件不自己清空,由使用者清。
- [Q3] 启用队列 = `status` 有值且提供了 `onQueueChange` 或 `defaultQueue`。忙时提交:生成稳定 id,把 {id, text, files 快照} 追加到队尾,清空草稿与附件,焦点留在文本框。
- [Q4] 出队时机:忙 → 不忙且 `status ≠ error`,或 `error` → `idle`/`ready`。取队首,从队列移除,调 `onSend(text, files, { queuedId })`。一次只发一条,使用者在 `onSend` 里把状态置回忙,下一轮结束再发下一条。`error` 期间队列原地不动,失败的回复不会自动带出下一条;同时发生两次提交时读最新队列,不丢项。`status` 不传则完全没有忙态。
- [Q5] 出队后在常驻的仅读屏 `role=status`、`aria-live=polite` 区域写入 `Queued message sent.`,还有剩余时追加 ` {n} left in queue.`。
- [Q6] 内置队列行(`showQueue`,默认开):位于文本框上方,纵向间距 4、下内边距 4,队首在上。行高 32 / 28,左右内边距 10 / 8,间距 8,固定圆角 8(不随 shape 变),底 `muted`,字 body(13/20 / 12/18)`foreground`、normal,不可选中文字,光标 grab / grabbing,键盘焦点环 1px `focus-ring`。
- [Q7] 行内容:有附件时先放 13px 图片图标(有文字时再加等宽数字的附件数,间距 2,`muted-foreground`);文字单行省略;无文字时显示 `1 attachment` / `{n} attachments`。尾部 20×20 圆形移除按钮,13px ×(线宽 2),`muted-foreground`,悬停 `foreground` + `hover` 底,热区向外扩 6px 到 32×32;精细指针下悬停行或按钮获得键盘焦点才显示,触屏常显。按钮上按下不启动拖动,点击不触发编辑。
- [Q8] 行操作:双击、Enter、F2 → 编辑(草稿 = 该项文字,附件 = 该项附件并按 `maxFiles` 截断,该项出队,聚焦文本框末尾;原草稿被覆盖,再发送排到队尾);Delete / Backspace → 移除,焦点移到同下标的行,否则上一行,否则文本框;Alt+↑/↓ → 与邻项交换,焦点跟着该项;拖动可纵向重排。行 `tabindex=0`,名称 `Queued message {i} of {n}: {文字}`;移除按钮名 `Remove queued message: {文字}`。进出为 opacity + scale 0.97。
- [Q9] QueuedStack(`showQueue=false` 时由页面摆在输入框上方,底边距 = 输入框高 + 8,层级高于对话区):卡高 H = 44 / 38。收起时第 i 张(0 为队首)`translateY = -min(i,2)×12`、`scale = 1 - min(i,2)×0.05`、变换原点底边中点、`i>2` 透明;总高 `H + min(max(n-1,0),2)×12`。展开时第 i 张 `translateY = -i×(H+8)`、scale 1;总高 `n×H + (n-1)×8`。收起高度另以函数导出,供对话区预留下内边距。
- [Q10] 卡片:左右各留 40,不透明底(页面底色上叠 `tint` 的 32%),圆角 `radius-item`,阴影 `shadow-3`,字 subtitle(14/20 / 13/18)`muted-foreground`,单行省略,z 序 100-i。纯文字:左内边距 14 / 12,右 6 / 4;带附件:左 8 / 6。间距 8 / 6。附件最多显示 3 张 28 / 24 的缩略图(间距 4,圆角 = `radius-item` - 8 / - 7,不小于 0),其余用同尺寸 `+{k}` 块(`background` 40% 底,micro 11/14 等宽数字,`foreground`)。
- [Q11] 卡片上的 Edit(铅笔)、Remove(×)为 ghost 图标按钮 28×28(触屏 36×36),间距 4;悬停卡片或焦点在卡内时才进入布局,触屏常显;两者共用一组 tooltip(`Edit`、`Remove`,上方)。名称 `Edit queued message: {文字}` / `Remove queued message: {文字}`。
- [Q12] 展开条件:指针悬停(仅精细指针)、按下中、拖动中、卡内有键盘焦点、触屏点按收起的卡堆。触屏展开后固定,左侧 40px 槽底部出现收起按钮(ghost 图标 36×36,chevron-down,名称 `Collapse queued messages`,tooltip `Collapse` 左侧);队列清空时复位。触屏的点按会合成 mouseenter,不能当悬停处理。
- [Q13] 左侧槽(宽 40、高 H、贴底,内容靠右,右内边距 4,间距 4,`muted-foreground`):16px corner-down-right 图标(线宽 2),tooltip `{n} queued message(s)`(左侧)。仅当 n>3 时图标左侧出现总数(micro 紧凑 10px、semibold、等宽数字),opacity 0 + scale 0.6 → 1,fast;图标位置不动。
- [Q14] 回弹:条数增加、原来非空且当前收起时,整叠先置 `translateY -7`,再以时长 420ms、bounce 0.5 的弹簧回到 0。展开时和从 0 开始填充时不播。原因:超过 2 张露边后新消息看不见。
- [Q15] 新卡从 opacity 0、y 14、scale 0.96 进入;退出 opacity 0、scale 0.9、120ms。整叠首次出现与清空只淡入淡出,高度变化用 moderate、bounce 0。
- [Q16] 拖动仅在展开时、主键按下:移动超过 4px 才开始;目标槽 `floor((叠底 - 指针 y) / (H+8))` 夹在 [0, n-1],越过就实时重排;被拖卡 `translateY = clamp(指针 y - 叠底 + H/2, -(n-1)(H+8), 0)`、scale 1.03、z 200、零过渡,其余卡补位。监听挂在 window,任何位置松手都结束;展开时 `touch-action: none`,避免触屏拖动变成滚动。
- [Q17] 卡片可聚焦,按键同 Q8(双击同样进入编辑)。
- [Q18] 出队变气泡:纯文字且当前没有按下/拖动的队首卡,发出时它的矩形(位置与尺寸)连续过渡成对话区里新用户气泡,moderate;带附件的卡直接淡出,气泡按常规入场。过渡标记在 450ms 后清除,之后对话区重排不再重播。

### 附件
- [A1] 提供 `onFilesChange` 或 `defaultFiles` 时启用。`InputMessageAttach` 或隐藏的文件输入打开选择器;`accept` 默认 `image/png,image/jpeg,application/pdf`;`maxFiles == 1` 时单选,否则多选;部件的 `accept` 只收窄这一次。选完清空输入值,同一文件可再选。
- [A2] 过滤:`accept` 为空或含 `*/*` 收任意;`type/*` 按前缀;`.ext` 按扩展名(不分大小写);其余按 MIME 全等。去重键 = 名称 + 大小 + 修改时间。超过 `maxFiles` 保留前 `maxFiles` 个。
- [A3] 拖放:只响应类型含 `Files` 的拖动(拖文字、链接无反应),`dropEffect=copy`,外框换 `accent`,占位换成 `Drop files to attach them`(幽灵层隐藏);拖进子元素不算离开。禁用或未启用附件时不响应。
- [A4] 预览区在文本框上方:可换行,间距 8,下内边距 4。缩略图边长 `filePreviewSize`(默认 80),圆角 = `radius-container` - 8(4 / 16 / 0)。
- [A5] FileThumbnail:方形裁切,底 `tint`,内侧 1px 描边(浅色纯黑 10%、深色纯白 10%,画在图上,不占尺寸)。图片用 cover 铺满,`alt` = 文件名;PDF 在 Web 端按需加载 pdfjs 渲染首页(2 倍宽度,worker 地址可用 `setPdfWorkerSrc` 指定),原生端用文件对象自带的预览图,没有则文档图标。等待预览时显示 24px、边宽 2 的圆环(`border`,顶部四分之一 `muted-foreground`),1s 一圈,`role=status`、名称 `Loading preview`。不支持的类型、加载失败:带右上折角的文档图标,24 网格、线宽 1.5、边长 `max(16, 0.35×size)`、`muted-foreground`,`role=img`,名称为文件名。同一文件的 object URL 按引用计数,最后一个使用者卸载时撤销;改尺寸时旧渲染保留到新的就绪,不闪圆环。
- [A6] 移除徽章:20×20 圆,距右上各 4,底纯黑 90%、12px 白 ×(线宽 2),不随主题(下面是任意图片);热区外扩 6px 到 32×32。精细指针:悬停缩略图或徽章键盘焦点时显示,隐藏时不接指针;触屏常显。焦点环 1px `focus-ring`。名称 `Remove {文件名}`,tooltip `Remove`(上),整排共用一个气泡滑动。删除后焦点移到同下标缩略图的徽章,否则前一个,否则文本框。
- [A7] 进入 opacity 0 + scale 0.9 → 1;退出反向并立即离开布局流,兄弟缩略图同时滑到空位。key 只用文件身份,不含下标,删第一个不会重挂其余。缩略图上光标为默认箭头。

### 历史回溯
- [H1] `history`(旧 → 新)非空、无修饰键:光标前没有换行时 ↑ 取上一条(首次进入时暂存当前草稿),已在最旧一条时放行原生行为;处于回溯中且光标后没有换行时 ↓ 取下一条,越过最新一条恢复暂存草稿。回填后光标在末尾。任何真实输入、发送、编辑队列项都退出回溯。
- [H2] 按键优先级:输入法组合 → 建议列表 → Tab 填建议 → 历史 → Enter 发送。

### MessageScroller
- [M1] 只管滚动位置,不存消息。外层纵向 flex、`min-height 0`,由使用者给高度。滚动区 `role=region`、`aria-label`(默认 `Conversation`)、`tabindex=0`、纵向滚动、`overscroll: contain`、关闭浏览器滚动锚定;键盘焦点时内侧 1px `focus-ring`。`MessageScrollerContent` 是纵向列,`role=log`;回复流式到达时使用者设 `aria-busy`,读完整条再念。
- [M2] 距末尾 ≤ 24px 视为在末尾。在末尾且 `autoScroll` 时,内容或视口尺寸变化后直接写 scrollTop 到末尾,不做动画(弹簧追增长目标会落后)。任何非组件写入的滚动按实际位置更新是否跟随。
- [M3] 挂载时已有的行是历史:首帧绘制前直接停在末尾,不滑、不垫高。
- [M4] 带 `anchor` 的行(用户消息)后来出现时:在内容下方放一个垫高块,高度 `max(0, 行顶 - peek + 视口高 - (内容底 + 视口下内边距))`,`peek` 默认 16(露出上一条);然后用 slow、bounce 0 滑到末尾,每帧重读目标,回复中途变长也能追上。回复增长时垫高缩小,归零后回到普通跟随。锚点行移除时垫高清零。位置一律用布局偏移量,不用变换后的矩形。
- [M5] 滑动中发生滚轮、触摸开始、指针按下、↑ ↓ PageUp PageDown Home End 空格:原地停下,按当前位置决定是否仍跟随。减少动态效果时直接跳。
- [M6] `MessageScrollerButton` 只在不在末尾时存在(不会留下可 Tab 到的空按钮):水平居中、距底 12、浮在内容上;36 / 28 正圆,1px `border`,底 `background`,图标 arrow-down 16 / 14(线宽 1.5)`muted-foreground`,悬停 `foreground` + `hover` 底,阴影 `shadow-2`。进入 opacity 0、scale 0.9、y 4 → 原位;退出反向、120ms。名称 `Scroll to latest`。点击回末尾并恢复跟随。
- [M7] 组件句柄提供 `scrollToEnd()`,`onAtEndChange` 报告是否在末尾。

## 边界
- [E1] 快速连点发送 / 连续出队:队列以最新值为准,不重复发、不丢项;切换图标中途反向从当前值继续。
- [E2] 连续开合附件 / 建议区:高度从当前值改目标,最终状态等于最后一次输入;首次挂载已有内容时不播动画。
- [E3] 触屏:无悬停高亮;移除徽章、队列移除、卡片按钮常显;Enter 行为同桌面;建议行点按即填。
- [E4] 超长建议、超长队列文字、超长文件名:单行省略,不换行、不撑宽。
- [E5] RTL:左右插槽、内边距、移除徽章、堆叠的左侧槽、行尾图标位用逻辑方向镜像;↵ 与 corner-down-right 图标水平翻转,arrow-up / arrow-down 不变;历史与建议的 ↑↓ 语义不变。
- [E6] 减少动态效果:无位移、缩放和回弹,保留淡入淡出;滚动直接跳;功能不变。
- [E7] 嵌在缩放过的祖先里时高度按布局像素测量,不能用 `height: auto` 动画,否则先胀后缩。

## 示例数据(七个目标用同一套)
- 建议:`Summarize the last release notes` / `Draft a reply to the design review` / `Explain how the spring tiers differ` / `Plan the next sprint in five bullets`;占位建议 `What changed since yesterday?`。
- 预填历史消息:`Make this composer feel lighter`。附件:一张 PNG 照片 + 一份 PDF。
- queued-messages:加载即停在「回复思考中」且队列有 3 条:`Match these mockups`(带 2 个附件)、`Tighten the spacing`、`Check color contrast across the dashboard and propose token values that pass`;播放/暂停、重置按钮;假回复先想 4000ms,再每 150ms 出一个词,结束回到 idle。
- transcript:4 条历史,发送后 600ms 起每 45ms 出一个词,`submitted` 时在列表末尾显示 ThinkingIndicator,容器高 440、最大宽 520。

## 验证
- C1、C5、B2、S2、Q6、Q10、A4、M6(静态尺寸与颜色,默认/紧凑、三种圆角)→ `input_message_metrics_match_spec`
- C2、C3 → `input_message_edge_color_priority`
- C4 → `input_message_click_to_focus_skips_controls`
- V1、V2 → `input_message_region_collapse_from_to` + 人工(1/10 速度)
- T1、T5 → `input_message_textarea_type_and_touch_size`
- T2、T3、E7 → `input_message_autogrow_clamps_and_remeasures`
- T4 → `input_message_default_label_and_placeholder`
- G1、G2、G3 → `input_message_ghost_suggestion_layout_and_description`
- G4 → `input_message_tab_fills_suggestion_only_when_empty`
- S1、S3、S4 → `input_message_suggestions_region_and_single_highlight`
- S5、S6、H2 → `input_message_suggestion_keyboard_activedescendant`
- B1 → `input_message_compact_scales_footer_buttons`
- B3、B4、B5 → `input_message_send_stop_queue_modes`
- Q1 → `input_message_ime_enter_does_not_send`
- Q2、Q3 → `input_message_enqueues_while_busy`
- Q4、Q5、E1 → `input_message_queue_dispatch_on_release_and_error_hold`
- Q7、Q8 → `input_message_queue_row_keyboard_and_focus`
- Q9、Q10、Q13、Q15 → `queued_stack_geometry_collapsed_and_expanded`
- Q11、Q12、Q17 → `queued_stack_expand_triggers_touch_and_keyboard`
- Q14、Q18 → 人工(1/10 速度逐帧)+ `queued_stack_recoil_only_on_hidden_growth`
- Q16 → `queued_stack_drag_reorders_after_dead_zone`
- A1、A2、A3 → `input_message_accept_dedupe_maxfiles_and_drop`
- A5 → `file_thumbnail_preview_pending_and_fallback`
- A6、A7 → `input_message_remove_attachment_focus_and_touch`
- H1 → `input_message_history_recall_restores_draft`
- M1、M2、M3 → `message_scroller_follows_only_at_end`
- M4、M5、M7 → `message_scroller_anchor_spacer_and_interrupt`
- E2 → `input_message_regions_rapid_toggle_settles`
- E3 → 人工(触屏真机)
- E4 → `input_message_long_text_truncates`
- E5 → `input_message_rtl_mirrors`
- E6 → `input_message_reduced_motion_no_transforms`
