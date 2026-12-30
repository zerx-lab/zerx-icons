# Badge

参照:Button(尺寸阶梯与圆角);不同之处:纯展示,没有任何交互状态与动画。

## 结构

```
span(根,行内 flex,垂直居中,min-width: 0,max-width: 100%,nowrap)
├─ dot?    仅 dot 与 ghost:正圆,不收缩
└─ label   独立的 span
```

## 尺寸

| size | 高 | 左右 padding | gap | 文字 role | dot 直径 |
|---|---|---|---|---|---|
| `default` | 24 | 10 | 6 | `caption` 12/16 | 7 |
| `compact` | 20 | 8 | 4 | `caption` compact 11/14 | 6 |

- `ghost` 的左右 padding 是 0。
- 字重 `fw-normal`。圆角 `radius-item`(sharp 1 / rounded 8 / pill 20,pill 下呈全圆)。
- 不传 `size` 时跟随外层尺寸设置。

## 颜色

| variant | 底色 | 边框 | 文字 | dot |
|---|---|---|---|---|
| `solid`,彩色 | 色值 15% 混 `background`(`color-mix(in srgb, …)`,不透明) | 无 | `foreground` | 无 |
| `solid`,`gray` | 中性实色:浅色 `#E5E5E5` / 深色 `#525252` | 无 | `foreground` | 无 |
| `dot` | 透明 | 1px `border`(计入高度) | `foreground` | 原色值;`gray` 用 `muted-foreground` |
| `ghost` | 透明 | 无 | 继承所在处的文字色 | 同 `dot` |

色值(浅深主题相同):

| 名称 | 值 | 名称 | 值 | 名称 | 值 |
|---|---|---|---|---|---|
| `accent` | token `accent` | `yellow` | `#eab308` | `blue` | `#3b82f6` |
| `gray` | `#a3a3a3`(只用于取名,实际按上表) | `lime` | `#84cc16` | `indigo` | `#6366f1` |
| `red` | `#ef4444` | `green` | `#22c55e` | `violet` | `#8b5cf6` |
| `orange` | `#f97316` | `emerald` | `#10b981` | `purple` | `#a855f7` |
| `amber` | `#f59e0b` | `teal` | `#14b8a6` | `fuchsia` | `#d946ef` |
| | | `cyan` | `#06b6d4` | `pink` | `#ec4899` |
| | | | | `rose` | `#f43f5e` |

默认 `variant="solid"`、`color="gray"`。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | 无 | 无 | 无 |
| 按压 | 无 | 无 | 无 |
| 焦点 | 无(不可聚焦) | 无 | 无 |
| 选中 | 无 | 无 | 无 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换 | 无 | 无 | 无 |
| 布局变化 | 无 | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

- **D1** 高度固定而不是靠 padding 撑,否则裁过的文字会让 badge 变矮。
- **D2** label 用 `text-box: trim-both cap alphabetic`,按字形居中。
- **D3** 文字永远不用彩色:任何色相上 `foreground` 的对比度都够。颜色只出现在 15% 的底色或 dot 上,同一个色值浅深主题通用。
- **D4** `gray` 不做 15% 混色,用中性实色,和周围的中性填充一致;它的 dot 用 `muted-foreground`,两个主题都看得见。
- **D5** `ghost` 去掉边框和左右 padding:表格里 dot 与列边缘对齐,文字继承行的颜色(默认弱、行高亮时变亮)。
- **D6** `accent` 跟随品牌色,用于 “New” 这类标记。

## ARIA 与键盘

- 普通 `span`,无角色、不可聚焦。含义必须由文字表达,dot 只是装饰(`aria-hidden`)。
- 根元素透传原生属性。

## 边界

- **E1** 内容过长:badge 收缩到所在盒子,label 单行省略号。只裁横向(`overflow-x: clip`),`overflow: hidden` 会切掉下伸部。dot 不收缩。
- **E2** 触屏、键盘、禁用:无区别,没有 disabled 属性。
- **E3** RTL:dot 在行内起始侧,自然镜像;省略号在行内末端。
- **E4** 减少动态效果:无动画,无区别。
- **E5** 放在父级为 flex 且空间不足处,`min-width: 0` 保证能收缩。

## 示例内容

- `solid`:violet `Design`、amber `Research`、green `Stable`、blue `Docs`、rose `Urgent`。
- `dot`:同上五个,`variant="dot"`。
- `ghost`:green `Passed`、blue `Running`、gray `Queued`、red `Broken`;外层文字 `muted-foreground`,间距 16。
- `colors`:全部 18 色按上表顺序(accent、gray、red、orange、amber、yellow、lime、green、emerald、teal、cyan、blue、indigo、violet、purple、fuchsia、pink、rose),文字为首字母大写的色名;一组 solid、一组 dot,组间距 12,组内 8,可换行。

## 验证

| 项 | 测试 |
|---|---|
| 尺寸表 D1 | `badge_size_metrics` |
| 颜色表 D3 D4 | `badge_variant_colors`;两主题人工比对 |
| D2 | 人工 |
| D5 | `badge_ghost_no_padding_inherits_color` |
| D6 | `badge_accent_follows_token` |
| E1 E5 | `badge_truncates_label_keeps_dot` |
| E3 | `badge_rtl_dot_at_start` |
