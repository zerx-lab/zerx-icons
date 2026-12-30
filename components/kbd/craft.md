# Kbd

参照:无(全库唯一的键帽样式,Button、Tooltip、Command Menu 等都复用它);不同之处:无。

## 结构

- `Kbd`:一个 `<kbd>` 键帽。
- `KbdGroup`:行内 flex,键帽之间 2px,垂直居中,不收缩;每个键一个 `<kbd>`。
- `useKeyboardShortcut`:监听与 `KbdGroup` 相同写法的字符串,不渲染任何东西。

## 尺寸与字体

| 项 | 值 |
|---|---|
| 高 | 18(default 与 compact 相同) |
| 最小宽 | 18 |
| 左右 padding | 4 |
| 圆角 | 固定 2px,不随 `data-zx-radius` 变化 |
| 字号 / 行高 | `fs-micro` 11px / 1 |
| 字重 | `fw-normal` |
| 字体 | 含字母或数字(`a-z0-9`)的键用等宽字体;纯符号(⌘ ↵ ← 等)用无衬线字体 |

键帽内容居中,`flex-shrink: 0`,无描边。等宽字体里的 ⌘ 和箭头比字母小,换无衬线后和字母一样大。

## 颜色

| tone | 底色 | 文字 | 用在 |
|---|---|---|---|
| `default` | `foreground` 8% 透明度 | `muted-foreground` | 普通表面 |
| `inverted` | `background` 15% 透明度 | `background` | 深色表面:tooltip、toast、`primary` 按钮 |

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | 无 | 无 | 无 |
| 按压 | 无(按下实体键时键帽不变) | 无 | 无 |
| 焦点 | 无(不可聚焦) | 无 | 无 |
| 选中 | 无 | 无 | 无 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换 | 无;平台判断改变时字符当帧替换 | 无 | 同 |
| 布局变化 | 无 | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 快捷键写法

- **D1** 用 `+` 连接,修饰键在前,一个主键在后:`mod+shift+p`、`/`。末尾的 `+` 是主键本身(`mod++`)。大小写不敏感,每段去首尾空格。
- **D2** 修饰键别名:`mod`;`cmd command meta win super` → meta;`ctrl control`;`alt option opt`;`shift`。键名别名:`esc`→escape,`return`→enter,`space spacebar`→空格,`up down left right`→方向键,`del`→delete,`plus`→`+`。
- **D3** 已经画好的写法(整段由 `⌘⌃⌥⇧↵⌫⌦⇥↑↓←→` 组成,末尾可带一个字母或数字,如 `⌘K`)按字符拆成多个键帽原样显示,不换算。
- **D4** `KbdGroup` 显示(Mac / 其他):`mod` ⌘/Ctrl,meta ⌘/Win,ctrl ⌃/Ctrl,alt ⌥/Alt,shift ⇧/Shift,enter ↵/Enter,escape Esc,backspace ⌫/Backspace,delete ⌦/Del,tab ⇥/Tab,空格 Space,方向键 ↑↓←→。单字符转大写,其余首字母大写。显示顺序按书写顺序。
- **D5** `keys` 传数组时每项一个键帽,原样显示(键名带空格时用它,如 `["Page Up"]`)。空字符串不渲染键帽。
- **D6** 平台判断:`navigator.userAgentData.platform`,没有则 `navigator.platform`,匹配 `/mac|iphone|ipad|ipod/i`。服务端渲染默认按 Mac 画 ⌘;`ShortcutPlatform mac={…}` 可指定服务端用的值,避免水合后字符和宽度变化。猜错时水合后替换,不报不匹配警告。

### 监听

- **D7** 监听 `window` 的 `keydown`。事件已 `defaultPrevented` 时忽略;按住产生的重复事件忽略,除非 `repeat`。
- **D8** 匹配:`event.key` 小写等于主键。当组合里的主键是单个字母或数字,且按了 ⌥,或 `event.key` 不是拉丁字母/数字(俄文、希腊文布局)时,也接受物理键 `code`(`KeyK`、`Digit1`)。没按 ⌥ 时拉丁字母以 `key` 为准,Dvorak/AZERTY 不会被物理位置误判。
- **D9** `mod` 要求 meta 或 ctrl 任一(Mac 上按 Ctrl 也生效);没有 `mod` 时 meta、ctrl 必须与声明一致;alt 必须一致;只有声明了 `shift` 才要求 Shift(大写字母和上档符号本身带 Shift)。
- **D10** 带修饰键(mod/meta/ctrl/alt)的组合在输入框里也触发;不带修饰键的键(`/`)在 `input`、`textarea`、`select`、contenteditable 里不触发,打字不会误触。
- **D11** 传了 `scope`:只有焦点在该元素内才响应。没传:页面任何位置响应,但焦点在带 `data-keyboard-scope` 的区域内时不响应(嵌入式示例的按键归它自己)。
- **D12** 命中后调用 `preventDefault()` 再调 handler。`shortcut` 为 `null`、空或 `enabled=false` 时不监听。handler 更新不重新订阅。

## ARIA 与键盘

- 每个键帽是 `<kbd>`;单独使用时读屏会读出字符。放进控件当提示时,由控件给键帽加 `aria-hidden` 并写 `aria-keyshortcuts`(见 `button`)。
- 键帽不可聚焦,不在 Tab 序列中。

## 边界

- **E1** 文字中内联:键帽随行内排版,18px 高不撑开 24px 行高的段落。
- **E2** 长键名(`Backspace`):键帽按内容变宽,不换行不省略。
- **E3** 触屏:只是展示;没有实体键盘时仍显示。
- **E4** RTL:`KbdGroup` 固定 `dir="ltr"`,组合顺序不镜像。
- **E5** 减少动态效果:无动画,无区别。
- **E6** compact 区域:键帽尺寸和字号不变。

## 示例内容

- `key`:`Esc`、`↵`、`Tab`,间距 12。
- `combo`:`mod+k`、`mod+shift+p`、`alt+↑`、`["Page Up"]`,间距 16。
- `prose`:一段最宽 384px、14/24 的文字,内嵌 `mod+k` 组合和单个 `/` 键帽:“Open search with [mod+k], or tap [/] when no field has focus.”
- `inverted`:`primary` 按钮 `Send` 后接 `KbdGroup keys="mod+enter" tone="inverted"`。
- `listen`:标题输入框(值 `Weekly notes`,`aria-label="Title"`)+ `secondary` 按钮 `Save` 带 `mod+s` 键帽;下方 13px `muted-foreground` 计数文字(`aria-live="polite"`):`Nothing saved yet` / `Saved 1 time` / `Saved N times`。`mod+s` 的 `scope` 限定在示例容器内,点击按钮同样计数。

## 验证

| 项 | 测试 |
|---|---|
| 尺寸与字体、颜色 | `kbd_cap_metrics_and_font`;两主题人工比对 |
| D1 D2 D9 | `shortcut_parse_and_match` |
| D3 D4 D5 | `shortcut_format_mac_and_other` |
| D6 | `kbd_platform_server_value` |
| D7 D12 | `shortcut_listener_repeat_prevented_disabled` |
| D8 | `shortcut_non_latin_and_dvorak` |
| D10 | `shortcut_bare_key_ignored_in_fields` |
| D11 | `shortcut_scope_and_keyboard_scope_region` |
| E1 E2 E6 | `kbd_inline_and_long_key` |
| E4 | `kbd_group_stays_ltr` |
