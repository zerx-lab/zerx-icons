# Calendar

参照:Menu(整组一个悬停高亮)与 Button(按压);不同之处:网格是二维高亮并带范围带;换月是整块平移,位移超出 4/8/16px 表(见「例外」)。

本文里的「格」指一个日期单元格,「起点/终点」指范围两端。所有日期是 `YYYY-MM-DD`,按本地日历日比较(换算成 epoch 日序号,不带时刻和时区)。

## 状态变化
| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停日期格 | `Highlight`(xy,整个日历一个) | fast | 直接到位,只留 80ms 淡入淡出 |
| 悬停翻页按钮 | `Highlight`(x,两个按钮共用,与日期高亮互不相干) | fast | 同上 |
| 按压日期格 / 翻页按钮 | `Press` | fast | 只换色,由 `Press` 原语决定 |
| 焦点(焦点环跟着格子走) | `Highlight` 的键盘分支 | fast | 直接到位,80ms 淡入,60ms 淡出 |
| 选中单日 | 无(当帧填色;数字颜色 80ms) | fast | 同 |
| 拾取范围终点时实心块跟随指针 | `Highlight` | fast | 直接到位 |
| 范围带随指针变化 | 无(当帧重画) | 无 | 同 |
| 已提交的范围被新一次拾取替换 | `Presence`(只用退场:透明度 1→0) | moderate 退场 120ms | 保留 |
| 打开与关闭 | 无 | 无 | 无 |
| 换月(标题与周网格) | `Swap`(带方向位移,新旧同时进行) | moderate | 只交叉淡化:进场 `ease-moderate`,退场 120ms |
| 月份高度在 4/5/6 周间变化 | `Collapse` | moderate | 直接到位 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 结构
- D1 层级:`root`(宽 = 内容,`fill` 时 100%)> `calendar`(内边距 8px)> `months`(一个悬停域,横向 `gap-x` 24px、换行时 `gap-y` 16px;纵向堆叠时 `gap` 16px)> `month`×1/2 > `caption` + `weeks`(`rowgroup`)> 星期行 + 周行 > `gridcell` > 日按钮。翻页按钮在 caption 内(堆叠时浮在 `months` 上)。
- D2 三个覆盖层绝对定位在 `months` 上,自下而上:悬停高亮(在日按钮之下)、实心格内描边层(在日按钮之上)、焦点环(最上)。日按钮层级高于范围带和高亮,因此数字永远压在填色上。
- D3 日历本身没有背景、边框、阴影;堆叠时的粘性星期行继承所在表面的背景色,用来遮住滚到下面的内容。
- D4 没有月份/年份选择视图,caption 不可点击。换月只靠两个箭头、键盘和 `month` 属性。

### 尺寸(default / compact)
| 项 | default | compact |
|---|---|---|
| 格边长 `cellSize` | 36px | 32px |
| 星期行高 = `floor(cellSize*0.8)` | 28px | 25px |
| caption 行高 = `cellSize`,下外边距 4px | 36px | 32px |
| 周数列宽 = `cellSize*0.75` | 27px | 24px |
| 翻页按钮 = `min(列宽, cellSize)` 见方,图标 14px | 36px | 32px |
| 单月总宽(含 8px 内边距,不带 / 带周数) | 268 / 295px | 240 / 264px |

- D5 `cellSize` 传了值就以它为准,上表里从它派生的量跟着变;数字和文字的字号不变。
- D6 星期行高必须取整到整像素:高亮按整像素的行偏移定位,36×0.8=28.8 会让下面每一行的高亮和内描边偏零点几像素,看起来内圈不均匀。
- D7 `fill`:7 个日列等分容器宽(周数列固定不变),格保持正方形但高度上限 `cellSize`;翻页按钮列宽取实测日列宽(小数,不取整),按钮本身仍不超过 `cellSize`。

### 文字
| 文字 | 字号角色 | 字重 | 颜色 |
|---|---|---|---|
| 日期数字 | body(13/20,compact 12/18) | normal;今天 semibold | 见「颜色」 |
| 月份标题 | body | semibold | `foreground` |
| 星期缩写(Su Mo …) | caption(12/16,11/14) | normal | `muted-foreground` |
| 周数 | caption,等宽数字 | normal | `muted-foreground`,整体 60% 透明度 |
| `dayDetail` | caption | normal | `muted-foreground` |

- D8 数字用等宽数字(tabular)。标题、数字、`dayDetail` 都按大写高度裁掉行距(cap-alphabetic)后居中,保证视觉居中。
- D9 选中永远不改字重;整个日历里只有「今天」是 semibold。

### 颜色(按状态,优先级从上到下)
| 状态 | 背景 | 文字 | 其他 |
|---|---|---|---|
| 单选选中、范围起点/终点(非拾取中的终点) | `foreground` | `background` | 无 |
| 拾取中的候选终点 | 由高亮提供 `foreground` | `background` | 指针光标 |
| 不可用(`disabled` / 不在 `available` / `booked`) | 无 | `muted-foreground` 50% 透明度 | 默认光标;只有 `booked` 加删除线 |
| 邻月日期(outside) | 无 | `muted-foreground` 60% | 指针光标 |
| 普通日、范围中段、拾取中的起点以外 | 无(中段的底由范围带画) | `foreground` | 指针光标 |
| 悬停 | 高亮 `hover` | 不变 | |
| 按住(空格子) | 高亮 `active` | 不变 | 每边收缩 1px |

- D10 不使用品牌色:今天没有彩色,选中是中性的反色实心。
- D11 今天:数字下方 4px 圆点,水平居中,底边距格底 14% 格高,颜色 = 当前文字色(所以选中今天时圆点变成 `background`)。有 `dayDetail` 内容时不画圆点,只靠字重。
- D12 颜色过渡:平时 `color`、`background-color`、字重 80ms;拾取范围终点期间只过渡 `color` 80ms(与高亮到达同步,数字不会在错误的底色上出现);提交终点的那一格本帧无任何过渡(接过高亮的实心,渐变会闪一下空格),约 220ms 后恢复。

### 圆角
| 部位 | rounded | pill | sharp |
|---|---|---|---|
| 日格填色与高亮 | 8px | 全圆 | 1px |
| 实心格内描边 | 7px | 全圆 | 0 |
| 焦点环 | 10px | 全圆 | 3px |
| 翻页按钮及其高亮 | 8px | 20px | 1px |
| 范围带的行端角 | 2px | 2px | 2px |

### 悬停高亮
- H1 整个日历(含两个月)只有一个高亮,走 `Highlight` 原语的全部规则。高亮项 = 本月内可用的日按钮;邻月日期、隐藏占位、不可用日、标题、星期行、周数都不参与:指针经过时高亮淡出,进入下一个可用日时淡入。60ms 退场未完就进入下一格时,从当前位置接着滑过去。
- H2 邻月日期可点击但从不亮(单月且显示邻月时)。
- H3 高亮矩形 = 日按钮矩形;画法是向内 1px 的面加同色 1px 外扩,按住时外扩收为 0、颜色换成 `active`(即每边收缩 1px)。按下的时长与缓动由 `Press` 决定(参照值:按下 80ms,松开 180ms `cubic-bezier(0.23,1,0.32,1)`,颜色 80ms)。在网格外松开鼠标也要复位。
- H4 实心格(单选选中、起点、终点)被点亮时,高亮在它下面看不见,于是上层的内描边层同步显示:矩形同高亮,向内 1px 处画 1px `background` 色边框,透明度 0.4;按住时 1.0;不在实心格上时 0;透明度过渡 80ms。内描边层与高亮同一矩形、同一弹簧滑动。
- H5 换月时高亮与焦点环直接跳到新格子(不从旧网格的坐标滑过去),下一帧恢复滑动。
- H6 高亮跟随键盘焦点;焦点移出整个日历时高亮和焦点环清掉。触屏不显示悬停高亮。

### 焦点环
- F1 1px `focus-ring` 色边框,矩形 = 日按钮四周各外扩 2px,在格子间用 `ease-fast` 滑动;出现 80ms 淡入,消失 60ms 淡出。
- F2 只在键盘操作时出现:按过导航键(方向键、Home、End、PageUp、PageDown、Tab),或焦点由键盘从外部进入。`autoFocus` 的脚本聚焦不算(除非打开它的触发器本身是键盘激活的)。指针一移动或按下就清掉。

### 单选与范围选择(状态机)
状态:`empty`(无值)、`picking(from)`(有起点无终点)、`complete(from,to)`。

单选:
- S1 点可用日 → 选中它。`required=false` 时再点选中日 → 清空;`required=true` 时保持。

范围(拾取方式固定为「第一下开新范围,第二下定终点」):
- S2 `empty` 或 `complete` 点任意可用日 d → `picking(d)`,回调 `{from:d}`。例外:当前是单日范围(`from==to`)且 `required=false` 且点的就是它 → 清空。进入 `picking` 时记下原值 `previous`。
- S3 `picking(f)` 点 d:`d>f` → `complete(f,d)`;`d<f` → `complete(d,f)`;`d==f` 且 `min=0` → `complete(f,f)`;`d==f` 且 `min>0` → `required` 时保持 `picking(f)`,否则清空。
- S4 定终点后检查:间隔晚数 `to-from` 超过 `max`(>0),或小于 `min`(>1)→ `picking(d)`。范围内含任何不可用日 → `picking(d)`。
- S5 `picking` 时按 Escape(焦点在日历内)→ 回到 `previous`(可能是空),事件不再向外冒泡。
- S6 每一步都同帧回调 `onValueChange`,`picking` 阶段回调的值没有 `to`。

预览:
- R1 `picking` 时候选终点 = 当前高亮项(指针悬停或键盘焦点所在)。范围带立即画到它(任一方向、可跨两个月)。
- R2 `from..候选` 之间(含两端)有不可用日 → 不画范围带,候选也不变实心(与 S4 一致)。预览不检查 `min`/`max`(与参照一致)。
- R3 候选 ≠ 起点时,高亮本身换成实心:`foreground` 底、外加 H4 的内描边(0.4),用 `ease-fast` 滑向指针,与单选高亮同一手感;格子只换数字颜色。
- R4 指针重新进入(新的悬停会话)且处于 `picking` 时,实心高亮在起点格原位、不透明地出现,再滑到指针下,看起来是从起点里滑出来的,而不是在落点淡入。
- R5 提交终点的点击或回车:当帧把该格填实(无淡入),随后高亮回到普通悬停样式。
- R6 `complete` 被新拾取替换(或被清空)时,旧范围的带和两端实心块一起 1→0 淡出(120ms,缓出),压在所有现行内容下面。Escape 恢复原值不产生淡出残影。

### 范围带几何
- B1 颜色 `hover`(最淡的一档:长条比小块显重),按格分段绘制,每段高 = 格高。`from==to` 不画。
- B2 一格的那段:起侧 = 若 `n>from` 则贴格边,否则从格中线开始;止侧 = 若 `n<to` 则贴格边,否则到格中线结束。即起点画右半、终点画左半(LTR),中间整格。行内相邻格无缝连成一条。
- B3 行端:该侧带子在本行被截断时(起侧:`n>from` 且(是本行第 1 列,或是当月 1 号且邻月日期隐藏);止侧:`n<to` 且(是第 7 列,或是当月末日且邻月隐藏)),这一侧的两个角为 2px。
- B4 但若正上方(n−7)或正下方(n+7)那格在同一网格里可见、且它的带子贴到了同一侧边缘,则对应的上角或下角为 0,让叠起来的几行看成一整块。「贴到左侧边缘」= `from < m ≤ to`;「贴到右侧边缘」= `from ≤ m < to`。
- B5 左右一律按逻辑方向(inline-start/end),RTL 时镜像。

### 标题与翻页
- N1 单月与堆叠:标题靠左(左内边距 8px),两个箭头在第一个 caption 右端。横向双月:两个标题各自居中,「上一月」在第一个月左端,「下一月」在第二个月右端。
- N2 显示周数时,标题从周一列开始:左内边距 = 周数列宽 + 8px;横向双月时左内边距 = 周数列宽(标题仍在 7 个日列上居中),左箭头也右移一个周数列。
- N3 箭头是 ghost 图标按钮(文字 `muted-foreground`,悬停 `foreground`,图标线宽 1.5→2),各占一个日列宽并在列内居中,和日期列对齐;按钮间无缝。悬停底色只用共享高亮,按钮自身不画悬停底;按压反馈保留。缝隙点击不代触发。
- N4 图标是向右的 chevron:上一月转 180°、下一月不转;堆叠时上一月 −90°(朝上)、下一月 90°(朝下);RTL 时左右两个互换朝向。
- N5 tooltip:`Previous month` / `Next month`,延迟 200ms;两个按钮同一 tooltip 组,气泡在两者间滑动。
- N6 到达 `startMonth` / `endMonth` 时对应箭头禁用(50% 透明度,不响应,`aria-disabled`)。`hideNavigation` 去掉两个箭头。
- N7 每次翻一个月(双月时也是),不设上下限时无限翻。初始月:`month` ?? `defaultMonth` ?? 今天;不会自动跳到选中日期所在月。
- N8 点邻月日期只选中它,不换月。

### 换月动画
设 `W` = 单个月宽,方向 `d` = 向后翻 +1、向前翻 −1。进场从 `d×距离` 到 0,退场从 0 到 `−d×距离`;RTL 时 x 取反。进出都用 `ease-moderate` 160ms(位移时退场也用弹簧,不用缓出,否则新旧两块速度不一致会对不上)。
| 布局 | 轴 | 距离 | 透明度 |
|---|---|---|---|
| 单月 | x | `(W+24)/3`(36px 格时 92px) | 新 0→1,旧 1→0 |
| 横向双月 | x | `W+24` | 恒为 1 |
| 纵向双月 | y | 两个月槽的顶部间距(约一个月高 + 16px,换月前实测) | 恒为 1 |

- M1 星期行随各自的周网格一起移动(堆叠时除外,只有一行粘性的)。
- M2 横向与纵向双月:同一个月从一个槽退出、从相邻槽进入时走同一条路径,看起来是一整条带子在滑;仍在屏幕上的那个月,退场副本整个隐藏(半透明范围带叠两层会闪深一下)。
- M3 横向时裁剪区比两个月左右各外扩 8px,两边缘用 8px 渐变遮罩淡出:静止时只盖住留白,滑动时内容在边缘消融而不是被切断。单月同样处理。
- M4 标题单独一层滑动,绝不从箭头下面穿过:单月时该层左右各伸出一个步长,箭头(2 个日列)及其右侧完全透明,往左 24px 渐入;横向双月时左标题层在左箭头(1 个日列,带周数时再加周数列)下透明、右标题层在右箭头下透明,各接 24px 渐变。标题不做硬裁剪(裁到大写高度后硬裁会切掉字母上下沿)。
- M5 纵向堆叠的遮罩:粘性星期行下沿往下 16px 完全透明,再在 `cellSize/4` 内渐显;底部多出 24px 做淡出(静止时只是留白)。浮动箭头处挖一个软洞:宽 = 2 列 + 16px(左缘 16px 渐变),高 = `cellSize+4px`(底缘 4px 渐变),滑动的月份从箭头和星期行「下面」消融。星期行因滚动而粘住时,遮罩上沿每帧至多读一次并跟随它。
- M6 外扩区域不接收指针事件,只有月份本身接收,避免盖住日历下方的内容。
- M7 周网格高度只在换月时用 `ease-moderate` 在 4/5/6 周之间过渡,过渡期间裁掉纵向溢出(堆叠时不裁);首次挂载、字体加载、容器缩放引起的高度变化直接到位。新旧两个面板叠在同一网格单元,新月份的日期在最终位置测量。
- M8 横向双月时两个月都取行数较多者的高度(最小高 = `cellSize × 行数`,`fill` 时不做),滑动中途谁都不变高。
- M9 动画期间不屏蔽输入;连点箭头从当前位置改目标。

### 布局选择
- L1 `orientation="auto"`(只对双月有效):需要宽度 = `(7 + 周数?0.75:0) × cellSize × 2 + 24 + 16`(36px 时 544px);父容器内容宽 ≥ 它则横向,否则纵向,容器变化时重判。
- L2 双月时一律隐藏邻月日期(同一天不能出现两次);单月默认显示,`showOutsideDays=false` 时占位留空。
- L3 周行数按当月实际 4–6 行,不补满 6 行。
- L4 `showWeekNumber`:未指定 `weekStartsOn` 或指定为 1 时用 ISO 8601 周数并以周一起始;指定周日起始时用 locale 自己的周数规则。周数显示 `1` 而不是 `01`。

### dayDetail
- T1 数字下方一行 caption,与数字间距 8px(两者都已裁到大写高度,所以就是 8px),不换行。给它留高度需要 `cellSize` ≥ 56。
- T2 实心格上 detail 整行改用填色上的文字色,覆盖调用方给的语气色,彩色价格不会在反色底上消失。不可用日上跟随格子的灰色。
- T3 邻月日期不渲染 detail;按日缓存,拾取范围时指针移动不重复调用。

### locale 与周起始
- I1 `locale`(BCP 47,默认 `en-US`)决定标题(`October 2026`)、星期缩写(两字母,`Su`)、完整星期名、日期朗读文本。
- I2 `weekStartsOn` 0=周日…6=周六;不传时取 locale 的周起始(`en-US` 周日,`zh-CN`/`en-GB` 周一)。
- I3 原生目标至少支持 `en-US`、`en-GB`、`zh-CN`,其他回退 `en-US`。
- I4 「今天」取本地日期,可用 `today` 覆盖。服务端渲染时水合结束前两端都按 UTC 日期,之后换成本地日期。

### 可用性规则
- A1 匹配器:单个日期;`{from,to}`(含两端);`{before}`(严格早于);`{after}`(严格晚于);`{before,after}`(`before` 晚于 `after` 时表示两者之间的开区间,否则表示 `before` 之前或 `after` 之后);`{dayOfWeek:[0..6]}`;`(date) => boolean`;以及它们的数组(任一命中)。
- A2 `booked` 与 `available` 之外的日子并入不可用:不能选、不能聚焦、不进高亮。`booked` 额外加删除线,朗读名追加 `, booked`。

## 键盘
| 按键 | 行为 |
|---|---|
| ← / → | 前 / 后一天(RTL 互换) |
| ↑ / ↓ | 前 / 后一周 |
| Shift+← / → | 前 / 后一个月 |
| Shift+↑ / ↓ | 前 / 后一年 |
| PageUp / PageDown | 上 / 下一个月;加 Shift 按年 |
| Home / End | 本周首日 / 末日 |
| Enter / Space | 选中焦点日 |
| Escape | 范围拾取中:恢复原范围;否则不处理 |
| Tab | 网格整体只占一个 Tab 停靠点;另有两个箭头按钮 |

- K1 目标日不可用时沿同一方向、同一步长继续找;到 `startMonth`/`endMonth` 停在边界。
- K2 目标日不在显示中的月(含落到邻月灰色格)→ 视图换到以它所在月开头,走换月动画,焦点落在目标日。双月间移动不换月。
- K3 漫游 tabindex 的落点优先级:当前焦点日 > 上次焦点日 > 选中日 > 今天 > 第一个可用日(只考虑本月、可用、可见的格)。

## ARIA
- 每个周网格 `role="grid"`,名称为月份标题,范围模式加 `aria-multiselectable`;`rowgroup` > `row` > `gridcell`(带 `aria-selected`)。
- 星期头 `columnheader`,名称为完整星期名;周数列头名称 `Week Number`,周数 `rowheader`。
- 日按钮名称是完整日期(`Wednesday, October 21st, 2026`),今天加前缀 `Today, `,选中加后缀 `, selected`,booked 再加 `, booked`;有 detail 时用 `aria-describedby` 指向它。
- 标题是 `status` 的 polite live region;退场中的旧标题和旧网格 `aria-hidden`,退场网格的按钮移出 Tab 序列。
- 箭头名称 `Go to the Previous Month` / `Go to the Next Month`。

## 示例数据
- `booked`:今天起第 4、5、6、12、19、20 天 booked,今天之前禁用,范围模式。
- `available`:只开放周一到周五。
- `cell-size`:`cellSize=56`;价格 `seed = 年*400 + 月序号(0 起)*32 + 日`,`hash = (seed*2654435761) mod 2^32`,价格 `99 + ((hash>>>8) % 10)*10` 美元,≤119 用 success 色。
- playground 的 `days`:`all` 不限制;`booked` 同上;`weekdays` 同 `available`。

## 边界
- E1 快速划过:任意时刻最多一个高亮;停下后在指针所在的可用日。
- E2 连点翻页:动画从当前位置改向;最终月份与点击次数一致,不残留旧面板。
- E3 触屏:无悬停高亮、无范围预览;点两下完成范围,第二下之前只有起点实心。
- E4 RTL:网格列序镜像、←→ 互换、箭头朝向互换、换月 x 方向取反、范围带和圆角按逻辑方向。
- E5 减少动态效果:无任何位移和高度过渡,只有淡入淡出;功能不变。
- E6 受控值从外部改变:当帧反映,范围带直接重画;外部把完整范围清掉时也走 R6 淡出。
- E7 父容器放不下横向双月:`auto` 下改纵向;显式 `horizontal` 时允许换行。
- E8 弹层里滚动(堆叠双月):星期行粘顶,月份从它下面淡出。

## 例外
- 换月位移((W+24)/3、W+24、整月高)超出 4/8/16px 表,原因:按参照做整月平移,表示「时间上的前后」。
- `Swap` 原语需要支持「带方向的整块位移」,需用户确认后扩展原语。
- 与参照实现的差异:参照在 RTL 下换月方向和范围带用的是物理左右,本库按逻辑方向镜像;`dayDetail` 返回文本加语气色,不接受任意节点(Rust builder 和模板框架都要能表达)。

## 验证
| 条目 | 测试 |
|---|---|
| D1–D4 | `calendar_anatomy`(结构与层级)、人工 |
| D5–D9、尺寸表、文字表 | `calendar_sizes_default_compact`、`calendar_cell_size_derives_rows`、`calendar_fill_columns` |
| D10–D12、颜色表、圆角表 | `calendar_day_state_tokens`、人工(浅色/深色目视) |
| H1–H2 | `calendar_highlight_skips_inert_and_outside`、`calendar_highlight_single_across_months` |
| H3–H4 | `calendar_press_shrinks_and_ring_opacity` |
| H5–H6、F1–F2 | `calendar_focus_ring_keyboard_only`、`calendar_month_change_snaps_highlight` |
| S1 | `calendar_single_toggle_and_required` |
| S2–S6 | `calendar_range_state_machine`、`calendar_range_escape_restores`、`calendar_range_min_max_and_unavailable_restart` |
| R1–R6 | `calendar_preview_band_follows`、`calendar_preview_blocked_by_unavailable`、`calendar_preview_end_slides_from_start`、`calendar_commit_end_no_fade`、`calendar_ghost_range_fades` |
| B1–B5 | `calendar_band_slices_and_corners`、`calendar_band_rtl` |
| N1–N8 | `calendar_nav_layouts`、`calendar_nav_bounds`、`calendar_outside_day_keeps_month` |
| M1–M9 | `calendar_month_slide_samples`(逐帧)、`calendar_month_slide_interrupt`、`calendar_week_height`、人工(遮罩) |
| L1–L4 | `calendar_auto_orientation`、`calendar_week_numbers` |
| T1–T3 | `calendar_day_detail`、`calendar_day_detail_memoized` |
| I1–I4 | `calendar_locale_and_week_start`、`calendar_today_override` |
| A1–A2 | `calendar_matchers` |
| 键盘、K1–K3 | `calendar_keyboard_map`、`calendar_keyboard_skips_unavailable`、`calendar_roving_target` |
| ARIA | `calendar_aria` |
| E1–E8 | `calendar_pointer_sweep`、`calendar_nav_spam`、`calendar_touch_range`、`calendar_rtl`、`calendar_reduced_motion`、`calendar_controlled_update`、`calendar_stacked_scroll` |
