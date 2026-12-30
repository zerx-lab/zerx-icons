# Card

参照:Dropdown 一类列表的 `Highlight`;不同之处:高亮按二维(xy)移动;卡片默认透明无框;标题只在持久选中时变粗;`CardButton` 只有颜色变化,没有按压内缩。

## 结构

```
CardGroup(grid,定位容器)
├─ Highlight(一个,z 在卡片下方)
└─ Card × n(min-width: 0)
   ├─ 选中底色(仅 selected,内容之下)
   ├─ 分隔线(下 / 右,内容之下)
   ├─ 覆盖链接或按钮(仅可点击且未禁用;铺满整卡)
   ├─ CardImage?          顶部横幅(card)/ 左侧方图(inline)
   ├─ CardHeader          grid:[CardMedia?] CardTitle CardDescription | CardAction
   ├─ CardContent?        可含多个 CardFeature
   ├─ CardFooter?         CardButton × n
   └─ 关闭按钮(仅 dismissible)
```

- `orientation="card"`:纵向。`orientation="inline"`:横向,顺序 CardMedia、CardHeader、CardFooter。
- inline 且含 `CardImage`:图在左,其余部件包进一个垂直居中的列(`flex: 1`,`min-width: 0`)。
- 层级从下到上:高亮、选中底色与分隔线、内容、覆盖链接、`CardAction`/`CardFooter`/`CardButton`、关闭按钮。交互元素都在覆盖链接之上,不嵌套在它里面。

## 尺寸

| 项 | default | compact |
|---|---|---|
| Card 最小高 | 60 | 60 |
| card 方向底部 padding | 16 | 12 |
| inline 方向部件 gap | 12 | 10 |
| inline 起始侧 padding(文字开头) | 16 | 12 |
| inline 起始侧 padding(首个子元素是 CardMedia) | 14(分离且描边时 13) | 同左 |
| Header(card):左右 / 上 | 16 / 16 | 12 / 12 |
| Header(inline):上下 | 14 | 10 |
| Header 行间 gap | 4 | 4 |
| Content(card):左右 / 上 | 16 / 12 | 12 / 10 |
| Footer(card):左右 / 上 | 16 / 12 | 12 / 10 |
| Footer(inline):末端侧 padding | 16 | 12 |
| Footer 按钮间 gap | 4 | 4 |
| inline 图片卡文字列:上下 / 末端 / gap | 14 / 16 / 8 | 10 / 12 / 8 |
| CardImage(card) | 宽 100%,16:9 | 同 |
| CardImage(inline) | 160×160,贴齐起始边 | 同 |
| CardImage 圆角 | 固定 2px | 同 |
| CardMedia 图标块 / 图标 | 32×32 / 18 | 32×32 / 16 |
| CardMedia logo 边长 | 22(`size` 可改) | 同 |
| 关闭按钮 / 图标 | 28×28,距上、末端各 8 / 15 | 28×28 / 13 |

inline 的 Header `flex: 1`;inline(无图)的 Content 与 Footer 无上下 padding,Footer 推到末端、不收缩;card 方向与 inline 图片卡的 Footer 可换行。card 方向的 CardMedia 下外边距 8(加 Header gap 后离标题 12)。

### 圆角

| 部件 | token |
|---|---|
| 单独的 Card、高亮、选中底色、描边组外框、分离描边卡 | `radius-container` |
| CardMedia 图标块与 logo | `radius-item` |
| CardButton、关闭按钮 | `radius-control` |
| CardImage | 2px |

裁剪:单独的 Card 圆角并 `overflow: hidden`;分离 + 描边的卡各自圆角并裁剪;分离无框的卡不裁剪、无圆角;连续块靠组外框(仅描边时裁剪)。

## 文字

| 部件 | role | 字重 | 颜色 |
|---|---|---|---|
| CardTitle | `subtitle` 14/20(13/18) | `fw-normal`,selected 时 `fw-semibold` | `foreground` |
| CardDescription | `subtitle` 14/20(13/18) | normal | `muted-foreground` |
| CardFeature 标题 | `body` 13/20(12/18) | semibold | `foreground` |
| CardFeature 说明 | `caption` 12/16(11/14) | normal | `muted-foreground` |
| CardButton | `caption` 12/16(11/14) | normal | 见下表 |

## 颜色

| 状态 | 表现 |
|---|---|
| 静止 | 底色透明,无边框(继承所在表面) |
| 组内悬停(可点击) | 共用高亮,`hover` |
| 单独卡片悬停(可点击) | 自身底色 `hover`,80ms 过渡 |
| selected | 铺满整卡的 `active`,与悬停高亮叠加 |
| 按下 | 无 |
| focus-visible | 覆盖链接画 1px `focus-ring` **内侧**环(卡片会裁剪,外环看不见) |
| disabled | 整卡 `opacity: 0.5`,不接收指针 |
| 分隔线、描边 | `border` 的 60%(`color-mix(in oklab, border 60%, transparent)`),1px |

CardButton(高 28,左右 10,图标与文字 6;图标 14/12,线宽 1.5,本按钮悬停时 2):

| variant | 静止 | 悬停 | 按下 |
|---|---|---|---|
| `primary` | 底 `foreground`,字 `background` | 底 `foreground` 90% 透明度 | 80% |
| `secondary` | 底中性实色(浅 `#E5E5E5` / 深 `#525252`),字 `foreground` | 该色 80% 透明度 | 该色 100% |
| `ghost`(默认) | 透明,字 `muted-foreground` | 底 `hover`,字 `foreground` | 底 `active` |
| `link` | 字 `foreground`,无 padding、高随内容 | 下划线,偏移 4 | 同悬停 |

过渡 80ms;focus-visible 1px `focus-ring` 外环;disabled 50% 且不接收指针。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停(组内) | `Highlight`(xy) | 移动 `fast`;淡入 80ms、淡出 60ms | 位置直接到位,保留淡入淡出 |
| 悬停(单卡、CardButton、关闭按钮、图标线宽) | 无(颜色过渡) | `fast` | 保留 |
| 按压 | 无 | 无 | 无 |
| 焦点 | 无(焦点环当帧) | 无 | 无 |
| 选中 | 无(底色与分隔线当帧);标题字重过渡 | `fast` | 保留 |
| 打开与关闭(悬停才显示的 ✕) | 无(opacity) | `fast` | 保留 |
| 内容切换 | 无 | 无 | 无 |
| 布局变化 | 高亮直接到位;inline 可关闭卡的 Header 让位当帧 | 无 | 同 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 分组

- **D1** `CardGroup` 是 `columns` 列的 grid,列宽 `minmax(0,1fr)`;`separated` 时 gap 8,否则 0。
- **D2** `border="outlined"` 且不分离:整组一个 1px 框;分离时每张卡一个框。
- **D3** 只有带 `href` 或 `onClick` 的卡进入高亮:亮起来的卡承诺点了有反应。
- **D4** 一组只有一个高亮,二维跟随指针所在的卡;空白处熄灭,再进入时原地淡入。项间缝隙 ≤4px 时保持并把点击转给亮着的卡(连续块 gap 为 0;分离时 8px 缝隙不亮,点击无效)。`fluidHover=false` 时组内无任何悬停底色。
- **D5** 分隔线只在不分离时画:非末行画下线,非末列画右线。紧邻高亮卡或 selected 卡的线不画(第 i 张的下线在 i 或 i+columns 亮/选时隐藏,右线在 i 或 i+1 时隐藏),让高亮和选中底色边缘干净。下线与右线同时存在时右线短 1px,交叉像素只归横线,两条半透明线叠在一起会更亮。
- **D6** 组里多张卡标 `selected` 时,只有第一张的相邻分隔线被隐藏。

### 卡片

- **D7** 整卡可点击用一个铺满的链接(有 `href`)或按钮(只有 `onClick`),动作按钮放在它上面,不嵌套交互元素。
- **D8** disabled 时不渲染覆盖链接,键盘也到不了(只设 `pointer-events: none` 挡不住键盘);写 `aria-disabled="true"`。
- **D9** 标题靠两层叠放换字重:不可见的 semibold 副本占宽度,可见层在 400↔550(opsz 14↔18)间 80ms 过渡,宽度不变。悬停不加粗,悬停由高亮表达。
- **D10** inline 的标题用 `text-box: trim-both cap alphabetic`,card 方向保持行高盒。给标题设单行省略时,两层副本都要能省略。
- **D11** `CardMedia` 图标块底色 `hover`,图标 `muted-foreground`,线宽 1.5。`accent` 只在卡片没有悬停底色时生效(`fluidHover=false` 或不可点击,或禁用):底 `accent` 16%(oklab 混透明),图标 `accent`;有高亮时彩色块会抢眼,保持中性。
- **D12** logo 传两个时:图、6px、8×1 的 `border` 连线、6px、图。`object-fit: contain`。
- **D13** `CardImage` 与 logo 画 1px 内描边(`outline` + `offset -1`):浅色纯黑 10%,深色纯白 10%。浅色图不会和页面糊在一起,也不改变布局。`object-fit: cover`。
- **D14** `CardAction` 固定在 Header 右上列(跨两行);Header 只有在有它时才分两列(`1fr auto`)。
- **D15** `CardFeature`:图标 16/14,线宽 1.5,`muted-foreground`,下移 2;与文字列 gap 8/4;标题与说明间 2;标题做 `text-box` 裁剪。
- **D16** `CardButton`:`iconPosition` 缺省时 external 为 `end`,否则 `start`;`external` 在最后追加旋转 -45° 的右箭头(13,线宽 1.5→2),新标签打开。链接形式忽略 `disabled`(需要禁用就不要传 `href`)。

### 关闭按钮

- **D17** `dismissOnHover`(默认 true):平时 `opacity: 0` 且 `pointer-events: none`,卡片悬停、焦点在卡内或自身 focus-visible 时显示。看不见时不能吞掉本该给卡片的触摸点击;键盘仍可 Tab 到。
- **D18** 颜色 `muted-foreground`,悬停 `foreground` + 底 `hover`。卡内有图时底色 `surface-3` 70% + 8px backdrop blur,悬停 `surface-3` 实色,图标不会直接压在任意像素上。
- **D19** inline 且 dismissible:✕ 显示期间 Header 末端 padding 40(常显时一直是 40),平时标题占满整行。
- **D20** 按 ✕ 只调用 `onDismiss`,移除卡片由使用者做。

## ARIA 与键盘

- 覆盖元素:原生 `<a>` 或 `<button type="button">`,`aria-label` 取 `label`;按钮且 `selected` 时 `aria-pressed="true"`。没有 `label` 时用 `aria-labelledby` 指向 CardTitle。
- 关闭按钮 `aria-label="Dismiss"`。CardImage、logo 默认 `alt=""`。
- Tab 顺序按 DOM:覆盖元素 → 卡内按钮(按书写顺序)→ ✕ → 下一张卡。没有方向键导航;键盘焦点不点亮高亮。
- Enter 激活链接或按钮,Space 只激活按钮。
- `CardGroup` 无角色。

## 边界

- **E1** 快速划过网格:任意时刻最多一个高亮,停下后落在指针所在卡。
- **E2** 触屏:无高亮、无悬停;`dismissOnHover` 的 ✕ 只有卡内获得焦点时出现,需要触屏关闭时传 `dismissOnHover={false}`。
- **E3** 长标题、长描述:换行,卡片增高;网格同一行等高(grid 默认拉伸)。
- **E4** 列数大于卡片数:空位不画分隔线。
- **E5** RTL:起始/末端按逻辑属性镜像(padding、✕、Footer、分隔线的左右);external 箭头水平镜像。
- **E6** 布局变化(换列数、卡片增删、选中):高亮直接到位不播动画,量好之前不显示。
- **E7** 减少动态效果:见状态变化表。
- **E8** disabled 卡:不点亮;覆盖元素不存在。卡内的 CardButton 要一起禁用需各自传 `disabled`。

## 示例内容

四张功能卡(图标 / 标题 / 描述),除 `promo` 外复用:
- circle「Spring motion」「Three speed tiers shared by every component」
- shield「Keyboard ready」「Focus rings and ARIA roles built into each part」
- palette「Themeable」「Change radius, size and accent while it runs」
- moon「Dark theme」「Colors follow light and dark without extra work」

图片与 logo 用随示例附带的、按品牌色着色的 SVG。

- `basic`:最宽 520,inline,图标,尾部 ghost 按钮 `Open`,整卡可点。
- `grid`:最宽 560,2 列,分离 + 描边,顶部图,`primary` `Start` 与 `secondary` `Details`。
- `outlined`:最宽 520,inline,整组描边,logo,`primary` `Start`。
- `separated`:最宽 560,inline,分离,左侧图,`primary` `Start`、`secondary` `Details`、ghost `Open`(排在文字下方)。
- `promo`:最宽 300,单卡,自带 `border` 60% 边框与 `radius-container` 裁剪,可关闭:顶部图、标题「Try the new Card」、两个 CardFeature(画笔「Sharp at any size」「Built from tokens, so light, dark and every radius match」;方格「Three layouts」「Stacked, inline or grid from one set of parts」)、`primary` `Start` 与 ghost `Details`。关闭后原处显示下划线文字按钮 `Restore card`。
- `selected`:最宽 520,inline,四张可选(初始第 2 张),无 Footer,`label` 用标题。
- `playground`:最宽 560,最多 4 张(3 列时 6 张);卡片总是可点;`orientation="inline"` 强制 1 列;`media="image"` 强制分离;inline 且非图片时按钮顺序反转(primary 在末端);`coloredIcon` 只在 `fluidHover=false` 且 `media="icon"` 时生效;logo 用 32;`selected` 开启后点击切换选中。

## 验证

| 项 | 测试 |
|---|---|
| 尺寸表、圆角表 | `card_metrics_default_compact` |
| 文字、颜色 | `card_text_roles_and_colors`;两主题人工比对 |
| D1 D2 | `card_group_layout_and_frames` |
| D3 D4 | `card_highlight_only_clickable_and_gap_rules` |
| D5 D6 E4 | `card_dividers_hide_around_active_and_selected` |
| D7 D8 E8 | `card_overlay_link_button_disabled` |
| D9 D10 E3 | `card_title_weight_no_reflow` |
| D11 | `card_media_accent_only_without_hover` |
| D12 D13 D15 | `card_media_image_feature_geometry`,人工 |
| D14 | `card_action_column_clickable` |
| D16 | `card_button_variants_icon_position_external` |
| D17 D18 | `card_dismiss_reveal_and_pointer_events`,毛玻璃人工 |
| D19 D20 | `card_inline_dismiss_header_padding` |
| ARIA 与键盘 | `card_tab_order_and_names` |
| E1 | `card_highlight_fast_sweep_single` |
| E2 | `card_touch_no_highlight` |
| E5 | `card_rtl_mirrors` |
| E6 | `card_highlight_snaps_on_layout_change` |
| E7 | `card_reduced_motion_highlight_snaps` |
