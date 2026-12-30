# CodeBlock

参照:Button(复制按钮);行为与数值取自 Fluid Functionalism 的 CodeBlock、ScrollArea 与 scroll-fade。
不同之处:参照不带高亮器,本库内置一个小型分词器(见下),`children` 仍可换成使用者自己高亮的内容;行号对内置高亮同样有效。

结构:块 → 头部(语言或标题 | 复制按钮)→ 可滚动代码区。

## 状态变化
| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 复制按钮悬停(底色、图标线宽 1.5 → 2) | Button ghost | fast(80ms) | 相同 |
| 复制按钮按压 | `Press` | fast | 只换底色 |
| 焦点(按钮焦点环、代码区内侧轮廓) | 无(直接出现) | 无 | 相同 |
| 复制图标 ⇄ 对勾 / 叉 | `Swap` | fast | 只淡入淡出 |
| 对勾 / 叉描画 | 路径长度 0 → 1 | fast(80ms) | 直接画完 |
| tooltip 出现与消失 | `Presence`(Tooltip 组件) | fast | 只淡入淡出 |
| 滚动条变宽、显隐 | 无(CSS 过渡) | 见 S3 | 显隐保留,变宽直接到位 |
| 选中、打开与关闭、拖动(滚动条除外)、加载、布局变化 | 无 | 无 | 无 |
| 展开 / 收起 | 无(超高内容用 `maxHeight` 滚动) | 无 | 无 |
| 代码内容变化(含流式追加) | 无(直接重画) | 无 | 无 |

## 细节

尺寸记作「默认 / 紧凑」。

### 外观
- [B1] 宽 100%、可收缩,超出裁切;底为 `foreground` 7% 的半透明色(页面和对话框里都成立),无边框无阴影;文字 `foreground`;圆角 `radius-item`(rounded 8 / pill 20 / sharp 1)。与正文排版里的 Markdown 代码块同一套样式。
- [B2] 头部高 36 / 32,两端对齐、间距 8,左内边距 1em(12 / 11px),右 6;无分隔线。标题:`title` 优先于 `language`,caption(12/16 / 11/14)`muted-foreground`,单行省略。
- [B3] 代码字体为等宽栈,caption 字号(12/16 / 11/14),normal。内边距左右 1em,上下 0.75em(默认 9px,紧凑 8.25px);有头部时上内边距 0。内容至少与视口等宽,随最长行加宽。
- [B4] `hideHeader`:复制按钮绝对定位在右上角(上 6、右 6),代码区右内边距 40,首行不会钻到按钮下面,按钮不需要底色;上内边距恢复 0.75em。
- [B5] 默认长行横向滚动(换行的代码容易读错);`wrap=true` 时按 pre-wrap 换行、长词可断。`maxHeight`(px)限制代码区高度,超出纵向滚动。

### 滚动
- [S1] 代码区两个方向都可滚。有 `maxHeight` 时做纵向边缘渐隐,否则横向;只在还有内容的那一侧渐隐,渐隐长 48px,滚到头的一侧保持清晰;聚焦行滚动时留出同样的 48px。浏览器不支持滚动驱动动画时不渐隐。
- [S2] 代码区可聚焦(`tabindex=0`),方向键、Page 键滚动;焦点轮廓 1px `focus-ring`,向内偏移 1px(外层会裁掉外侧轮廓)。
- [S3] 精细指针用细滚动条:轨道热区 10px 贴边,滑块离边 2px,静止宽 4、`overlay` 8%;悬停宽 6、12%;拖动 16%。淡入 160ms、淡出 120ms,隐藏时先延后 160ms 等滑块收窄。触屏用原生滚动。

### 行号
- [N1] `lineNumbers`:先去掉末尾一个换行再按 `\n` 分行;每行是一行 flex,行号右对齐,宽度 = 总行数的位数(单位 ch),右外边距 16,等宽数字,`muted-foreground`,不可选中、`aria-hidden`,所以框选与读屏只拿到代码。空行保持一行高。`wrap` 时续行对齐在代码列内。使用 `children` 时忽略。

### 复制
- [C1] 按钮:ghost 图标按钮 24×24,图标 14px,名称恒为 `Copy code`,tooltip 为 `Copy`。
- [C2] 写剪贴板;异步接口不可用或被拒时退回临时只读文本域 + 系统复制命令(文本域字号 16px,避免 iOS 放大)。复制的永远是 `code` 原文,与高亮和行号无关。成功才调 `onCopy`。
- [C3] 结果保持 2000ms:成功显示对勾,tooltip `Copied`;失败显示 `destructive` 的叉,tooltip `Copy failed`。淡出过程中保持原结果(失败的叉不会变成对勾)。窗口内再次复制:重置计时并重画。卸载时清定时器。
- [C4] 切换:两个图标叠在同一个 14×14 格。离开的 opacity 1 → 0、scale 1 → 0.6、blur 0 → 4px,60ms ease-in;到达的反向,80ms ease-out。出现总比消失长。
- [C5] 图形(20×16 坐标,等比缩到 14 宽,线宽 2、圆头圆角):对勾为折线 (6,12)→(10,16)→(18,8),视框 x 2–22、y 4–20;叉为两条线段 (9,9)–(15,15) 与 (15,9)–(9,15)。描画 80ms ease-out。
- [C6] 结果由按钮旁(不在按钮内,否则可能不播报)的仅读屏 `role=status`、`aria-live=polite` 区域念一次 `Copied` / `Copy failed`,2000ms 后清空。

### 高亮(内置分词器)
- [H1] `highlight`(默认 true)且 `language` 可识别时,按 token 上色;否则整段 `plain`。提供 `children` 时用 `children`,不分词;其中的 `pre` 去掉自带底色与内边距,沿用本块字体与换行设置。
- [H2] 接口:`tokenize(code, language) → [{ type, text }]`。所有 `text` 拼起来与输入完全一致;相邻同类 token 合并;跨行 token(块注释、模板串、三引号串)在渲染时按换行切开,保留类型。单次从左到右扫描,按下文列出的顺序取第一个匹配,否则吃一个字符记 `plain`;标识符整个读完再分类。各目标输出必须逐 token 相同。
- [H3] 语言名不分大小写:`ts typescript js javascript` → TS;`tsx jsx` → TSX;`json jsonc`;`bash sh shell zsh`;`css`;`html xml svg vue svelte` → HTML;`rust rs`;`python py`。其余 `plain`。
- [H4] 类型与颜色(浅 / 深),Web 变量名 `--zx-code-<type>`,Rust 同名常量;`plain`(含运算符、标点)用 `foreground`:

| type | 浅色 | 深色 |
|---|---|---|
| `keyword` | #D73A49 | #F97583 |
| `string` | #032F62 | #9ECBFF |
| `comment` | #6A737D | #6A737D |
| `number` `constant` `property` | #005CC5 | #79B8FF |
| `function` `type` `attribute` | #6F42C1 | #B392F0 |
| `tag` | #22863A | #85E89D |
| `variable` | #E36209 | #FFAB70 |

公共定义:标识符 `[\p{L}_$][\p{L}\p{N}_$]*`(`$` 只用于 TS)。数字 `0x… | 0b… | 0o… | 十进制[.小数][e±指数] | .小数`,允许 `_` 分隔。单行字符串未闭合时到行尾,块注释与多行串未闭合时到文末。`\` 转义下一个字符。「前一个 / 下一个字符」指跳过空白后的第一个字符。

- [H5] TS / TSX,顺序:`//` 与 `/* */` 注释;`'…'` `"…"`;模板串(`${…}` 内按花括号深度递归分词,`${` 和 `}` 为 plain);正则字面量(前一个记号为无、标点但非 `) ] }`、或关键字时)记 `string`;数字(可带 `n`);标识符。标识符依次判定:前一字符是 `.`(非 `...`)→ 后接 `(` 为 `function`,否则 `property`;前一字符是 `{` 或 `,` 且后接 `:` → `property`;关键字 → `keyword`;`true false null undefined NaN Infinity` → `constant`;`string number boolean object symbol bigint never unknown` → `type`;后接 `(` → `function`;首字母大写 → `type`;其余 `plain`。关键字:`abstract any as asserts async await break case catch class const continue debugger declare default delete do else enum export extends finally for from function get if implements import in infer instanceof interface is keyof let module namespace new of override private protected public readonly return satisfies set static super switch this throw try type typeof var void while with yield`。
- [H6] TSX 额外规则:`<` 后接标识符、`/` 或 `>`,且前一记号为无、`( { = , ? : && || =>`、`return`,或正处于 JSX 子内容时,进入标签;标识符后紧跟 `,` 或 ` extends` 的视为泛型。标签名(可含 `. - :`)小写开头记 `tag`,大写开头记 `type`;属性名 `attribute`;引号值 `string`;`{…}` 按 TS 递归;子内容文字 `plain`;闭合标签使深度减一,归零回到代码。
- [H7] JSON:`//`、`/* */` 注释;字符串后接 `:` 记 `property`,否则 `string`;可带负号的数字 `number`;`true false null` 为 `constant`。
- [H8] Bash:行首或前面是空白 / `;` 的 `#` 起注释;`'…'`(无转义,可跨行);`"…"`(其中 `$名`、`${…}` 仍记 `variable`);`$名` `${…}` `$1 $@ $? $# $*` → `variable`;`$(` 为 plain,内部按命令分词;关键字 `if then else elif fi for while until do done case esac in function return exit local export readonly unset set source`;`名=` 在命令位置记 `variable`;命令位置(行首,或 `| && || ; ( $(`、`then do else` 之后)的单词记 `function`;空白后以 `-` 开头的单词记 `constant`;数字 `number`。
- [H9] CSS:`/* */`;字符串;`@词` 与 `!important` → `keyword`;`--名` → `variable`。向后扫描先遇到 `{` 即处于选择器,先遇到 `;` 或 `}` 即处于声明。选择器中:元素名 `tag`,`.类` `#id` `:伪类` `::伪元素` `[属性]` → `attribute`。声明中:`:` 前的名字 `property`;值里 `#十六进制` → `constant`,带单位数字(`px em rem % vh vw ch fr ms s deg`)整体 `number`,后接 `(` 的词 `function`,其他词 `constant`。
- [H10] HTML:`<!-- -->` → `comment`;`<!DOCTYPE …>` → `keyword`;标签名 `tag`;属性名 `attribute`;引号或无引号属性值 `string`;`&…;` → `constant`;文本 `plain`;`<script>` 内容按 TS、`<style>` 内容按 CSS,直到对应闭合标签。
- [H11] Rust:`//` 注释、可嵌套的 `/* */`;`"…"`(可跨行)、`r"…"` `r#"…"#`(井号数匹配)、`b"…"` `br"…"`;字符 `'x'` `'\n'` → `string`;生命周期 `'a` → `type`;`#[…]` `#![…]` 整段 `attribute`(按方括号深度);`名!` 连同 `!` → `function`;数字可带 `u8 u16 u32 u64 u128 usize i8 … isize f32 f64`。标识符依次:关键字 `as async await break const continue crate dyn else enum extern fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait type unsafe use where while`;`true false None` → `constant`;基本类型 `bool char str u8…isize f32 f64` → `type`;后接 `(` → `function`;前一字符 `.` → `property`;长度 ≥ 2 的全大写 → `constant`;首字母大写 → `type`。
- [H12] Python:`#` 注释;字符串前缀 `r b f u rb br fr rf`,含三引号;f 串的 `{…}` 递归分词(`{{` 为字面量);行首 `@名` → `function`;数字可带 `j`。关键字 `and as assert async await break class continue def del elif else except finally for from global if import in is lambda nonlocal not or pass raise return try while with yield`;`match` `case` 仅当是行首单词且该行以 `:` 结尾时为关键字;`True False None` → `constant`;`self cls` → `variable`;`class` 后的名字 → `type`;后接 `(` → `function`;前一字符 `.` → `property`;首字母大写 → `type`。
- [H13] 用例(`类型:文本`,plain 省略类型):
  - ts `const a = fn(1) // x` → keyword:`const`,` a = `,function:`fn`,`(`,number:`1`,`) `,comment:`// x`
  - json `{"a": true}` → `{`,property:`"a"`,`: `,constant:`true`,`}`
  - bash `git commit -m "fix $x" # ok` → function:`git`,` commit `,constant:`-m`,` `,string:`"fix `,variable:`$x`,string:`"`,` `,comment:`# ok`
  - css `.a { color: var(--x); }` → attribute:`.a`,` { `,property:`color`,`: `,function:`var`,`(`,variable:`--x`,`); }`
  - html `<a href="/">x</a>` → `<`,tag:`a`,` `,attribute:`href`,`=`,string:`"/"`,`>x</`,tag:`a`,`>`
  - rust `let v = vec![1u8];` → keyword:`let`,` v = `,function:`vec!`,`[`,number:`1u8`,`];`
  - python `def f(x): return None` → keyword:`def`,` `,function:`f`,`(x): `,keyword:`return`,` `,constant:`None`

## 边界
- [E1] 连续点复制:每次重置 2000ms,结果以最后一次为准。
- [E2] 超长单行、上万行:分词一次线性扫描;只在 `code` 或 `language` 变化时重新分词。
- [E3] 触屏:按钮常显(本来就常显),原生滚动。
- [E4] 键盘:Tab 依次到复制按钮、代码区;按钮 Enter / Space 复制。
- [E5] RTL:代码区固定 `dir=ltr`(含行号在左);头部的标题与按钮位置随页面方向镜像,标题按自身文字定向;`hideHeader` 的按钮在行尾一侧,但因代码恒 LTR,固定在右上角。
- [E6] 减少动态效果:图标只淡入淡出,对勾直接画完。

## 示例数据
- basic:同一段 3 行的 TSX 问候组件两块,一块只标语言,一块标题 `greeting.tsx` 带行号;间距 12,最大宽 480。
- highlighted:TSX、Rust、Bash 三块内置高亮。
- output:构建日志约 9 行,`wrap`、`maxHeight=160`、`hideHeader`。

## 验证
- B1、B2、B3、B4 → `code_block_metrics_match_spec`
- B5、S1 → `code_block_wrap_max_height_and_fade_axis`
- S2、E4 → `code_block_keyboard_scroll_and_focus`
- S3 → 人工
- N1 → `code_block_line_numbers_gutter_and_not_selectable`
- C1、C2 → `code_block_copies_raw_code_with_fallback`
- C3、E1 → `code_block_copy_result_window_and_replay`
- C4、C5 → 人工(1/10 速度)
- C6 → `code_block_announces_copy_result`
- H1、H3、H4 → `code_block_highlight_toggle_alias_and_colors`
- H2、H13 → `tokenizer_vectors_roundtrip`(各目标用同一组向量)
- H5、H6 → `tokenizer_ts_tsx`
- H7、H8、H9、H10、H11、H12 → `tokenizer_json_bash_css_html_rust_python`
- E2 → `tokenizer_retokenizes_only_on_change`
- E3 → 人工(触屏)
- E5 → `code_block_rtl_keeps_code_ltr`
- E6 → `code_block_reduced_motion`
