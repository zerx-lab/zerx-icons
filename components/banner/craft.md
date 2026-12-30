# Banner

参照:Button(操作按钮直接用它)、Dialog(进退场);不同之处:占位高度与横幅本体分两条曲线运动,数值见“进退场”。

## 结构

```
外层行(单行 grid,轨道 0fr↔1fr,宽 100%;fixed 时 sticky top 0,z-sticky)
└─ 轨道项(min-height: 0)
   └─ 动画层(opacity / scale / translateY)
      └─ banner(4 列 grid:auto | minmax(0,1fr) | auto | auto)
         ├─ 图标盒        列1 行1
         ├─ BannerTitle    列2 行1
         ├─ BannerDescription? 列2 行2
         ├─ BannerActions? 列3 行1;有描述或窄时 列2 行3
         └─ 关闭按钮?      列4 行1
```

各列间距用子元素外边距,不用 grid gap,缺部件时不留空。

`Confirmation` 是一个 Banner:BannerTitle、BannerDescription?、BannerActions。

## 尺寸

| 项 | default | compact |
|---|---|---|
| 内边距(四边) | 16 | 12 |
| 图标盒高 / 图标 | 20 / 20 | 18 / 16 |
| 图标后间距 | 12 | 10 |
| 描述上间距 | 2 | 2 |
| 操作按钮高 | 28 | 28 |
| 操作间距 | 8 | 8 |
| 操作与标题间距(同行) | 12 | 10 |
| 操作与文字间距(换到下方) | 8 | 6 |
| 同行时操作、✕ 的上下负外边距 | -4 | -5 |
| ✕ 盒 / 图标 | 28×28 / 15 | 28×28 / 13 |
| ✕ 前间距 / 末端负外边距 | 8 / -6 | 6 / -6 |
| 单行总高 | 52 | 42 |

- 圆角:inline 为 `radius-container`;fixed 直角。✕ 与操作按钮 `radius-control`。
- 无边框。
- 只有标题时整行垂直居中;有描述时顶对齐(图标、✕ 对齐标题行)。
- 操作按钮与 ✕ 用负外边距收进内边距,所以有没有操作,单行高度都一样。

## 文字

| 部件 | role | 字重 | 颜色 |
|---|---|---|---|
| Title | `subtitle` 14/20(13/18) | semibold | `foreground` |
| Description | `subtitle` 14/20(13/18) | normal | `foreground` |
| Confirmation 结果 | `body` 13/20(12/18) | normal | `foreground` |

描述不用 `muted-foreground`:在浅色底和中性底上对比度低于 4.5:1,靠字重区分层次即可。

## 颜色

状态色(tone):`default`=`foreground`,`info`=`info`,`success`=`success`,`warning`=`warning`,`error`=`destructive`。

| contrast | 填充 |
|---|---|
| `low`(默认) | 一律 `hover`,只有图标带色 |
| `high` | tone 12% 混透明(oklab);`default` 用 8%(同比例下灰比彩色显得深) |

- 不提供实色填充,状态色不会以 100% 铺在文字后面。
- 填充半透明,inline 时跟随所在表面;fixed 先铺不透明 `background` 再叠填充,下面滚动的内容不会透出来。
- ✕:`muted-foreground`,悬停 `foreground` + 底 `hover`,80ms;focus-visible 1px `focus-ring`。
- 操作按钮是 compact 的 Button:`primary`、`secondary`(默认,半透明 `tint`,在任何填充上都变深/变浅)、`ghost`(文字 `foreground`,不是 Button 默认的 `muted-foreground`)。悬停、按下、焦点、禁用、loading 同 Button。

## 图标

- `default`:图标集的描边 info(线宽 1.5),`foreground`。
- 传 `icon`:任何状态都改用它,描边 1.5,tone 色。
- 其余四个状态:组件自带的实心图形(不随图标库变化),`viewBox 0 0 24 24`,形状填 tone 色,记号 `background` 色描边,线宽 2.25,圆头圆角:
  - info:圆 `r=10.5`;线 (12,16.5)→(12,11.5),点 (12,7.5)
  - success:圆;折线 (8.5,12.25)→(11,14.75)→(15.5,9.75)
  - error:圆;线 (12,7.5)→(12,12.5),点 (12,16.5)
  - warning:圆角三角 `m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z`(填充并描 1.5 同色圆角边);线 (12,9.5)→(12,13),点 (12,17)
- 图标 `aria-hidden`。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | 无(颜色过渡) | `fast` | 保留 |
| 按压 | `Press`(操作按钮);✕ 无按压几何 | 见 Button | 见 Button |
| 焦点 | 无 | 无 | 无 |
| 选中 | 无 | 无 | 无 |
| 打开 | `Collapse` + `Presence` | 见“进退场” | 行直接到位,只淡入 `fast` |
| 关闭 | `Collapse` + `Presence` | 见“进退场” | 只淡出 60ms,随后移除 |
| 内容切换(Confirmation 结果) | `Presence`(仅进场) | `fast` | 只淡入,不缩放 |
| 布局变化(窄屏换行、文字重排) | 无,直接到位 | 无 | 同 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 布局

- **D1** 操作区:只有标题时跟在标题后;有 `BannerDescription`,或 banner 内容框宽度小于 384px(容器查询)时换到文字下方、与标题左对齐。是否有描述由子元素判断并写成 `data-described`,不用 `:has()`(页面上任何弹层插入都会触发整页样式重算)。
- **D2** 操作按变体决定视觉顺序,与书写顺序无关:同行时 ghost、secondary、primary(最强的贴末端);换到下方时 primary、secondary、ghost。Tab 顺序按书写顺序,所以要先写 primary。
- **D3** 操作区可换行,最多放 3 个。
- **D4** fixed 是 `position: sticky` 不是 `fixed`:占自己的高度,把内容往下推;放在页头与滚动内容之间,左右顶到边。

### 进退场

两个进度驱动全部样式:行打开比例 `row`、横幅显示度 `shown`(另有 `scale`),同一帧渲染,不能用事件监听补写(会晚一帧,切掉约 24px)。

- **D5** 出现:行 0fr→1fr,弹簧 320ms(2×`moderate`),回弹 0。inline 横幅延迟 80ms(`fast`)后,opacity 0→1、scale 0.4→1,`transform-origin: top`,弹簧 `slow`(240ms,回弹 0.12)。
- **D6** fixed 横幅不缩放(缩放会让两端离开窗口边):`translateY((row−1)×100%)`,opacity = row,随行滑下并淡入;关闭时反向,走行的曲线。
- **D7** 关闭(inline):行当帧开始收,240ms(2×`moderate` 退场)easeInOut。行从当前值收到 0.6 的过程中,opacity 线性降到 0,scale = `min(起始 scale, max(row, 0.6))`,所以可见高度始终等于行高,不会被裁;其余时间横幅已不可见。
- **D8** 行用单行 grid 的 `fr` 轨道:静止时就是内容高度,文字换行不需要重新量,缩放过的父级也不会算错。
- **D9** 裁剪放在 grid 容器上,不放轨道项上(Chrome 在小于 1fr 时容器是内容的 f,轨道是 f²)。inline 出现时 `overflow: visible`,不切掉回弹的过冲;关闭时和 fixed 一直 `hidden`。
- **D10** 父级是带 `row-gap` 的纵向 flex 且不止一个子元素时,`margin-bottom = (row − 1) × gap`,挂载首帧前就量好;否则下方内容在挂载和卸载时跳一个 gap。
- **D11** 首次渲染就打开的横幅直接到位,不播进场。
- **D12** 打断:关到一半重新打开,从当前 opacity 和 scale 继续;进场中关闭,从当前值淡出,且横幅不超过正在收的行。父组件重渲染不重启动画。
- **D13** `shown ≤ 0.5` 时横幅不接收点击:出现中的不抢下面内容的点击,消失中的不会被点第二次。
- **D14** 关闭时焦点在横幅内:移到文档中其后的第一个可聚焦且可见的元素,没有则移到之前最后一个,`preventScroll`。不能掉回页面开头。
- **D15** 退场结束后才卸载。
- **D16** `motion` 属性整体替换默认值:`appear{ row, banner, fromScale: 0.4 }`、`dismiss{ row, shrinkTo: 0.6 }`,缺省值即上面的数;值在动画开始时读取,中途改不重启。`shrinkTo` 最大按 0.99 处理。

### 开关状态

- **D17** 不传 `open`:✕ 直接隐藏,并调用 `onDismiss`、`onOpenChange(false)`;`defaultOpen` 默认 true。传 `open`:只回调,显隐由外部决定。

### Confirmation

- **D18** `state="requested"` 显示 Approve(`primary`)和 Deny(`ghost`),Approve 写在前(Tab 先到)。
- **D19** `approved`/`denied`:按钮当帧移除,原位出现结果:高 28,图标(勾 / 叉,14,线宽 1.5)与文字间距 6;进场 opacity 0→1、scale 0.96→1,`fast`。高度与按钮相同,横幅高度不变,下方内容不跳。
- **D20** 一个视觉隐藏的 `role="status"` 从一开始就挂载,结果出现时写入文字;可见结果 `aria-hidden`,只播报一次。
- **D21** 标题写成按钮能回答的问句,描述说明批准后做什么;回答后保留在对话里,不移除。

## ARIA 与键盘

- banner:`error`、`warning` 为 `role="alert"`,其余 `role="status"`;可用 `role` 覆盖。
- Confirmation:`role="group"`,`aria-labelledby` 标题,有描述时 `aria-describedby` 描述(它是问题,不是要播报的状态)。
- ✕:`<button type="button">`,`aria-label` = `dismissLabel`(默认 `Dismiss`)。
- Tab 顺序:操作按钮(书写顺序)→ ✕。没有 Esc 关闭。

## 边界

- **E1** 长标题:换行;图标和 ✕ 在只有标题时相对整块居中,有描述时贴首行。
- **E2** 窄容器:见 D1;三个操作放不下时换行。
- **E3** 快速开关 ✕ / `open`:最终状态与最后一次输入一致,不残留节点。
- **E4** 触屏:✕ 与按钮无悬停样式,✕ 目标 28px。
- **E5** RTL:4 列整体镜像,图标在行内起始侧,✕ 在末端,负外边距用逻辑属性。
- **E6** 减少动态效果:见状态变化表;行直接到位。
- **E7** `size` 传了就固定该尺寸,并作用到子部件。
- **E8** Confirmation 回答后焦点所在按钮消失,焦点回到 `body`;需要保持焦点时由使用者处理。

## 示例内容

- `statuses`:最宽 560 的两列(窄时一列),每列一个小标题(`Low contrast` / `High contrast`,caption,`muted-foreground`)和五个只有标题的横幅(`Default` `Info` `Success` `Warning` `Error`),列距 12,项距 8。
- `actions`:最宽 520,间距 12,两个 `info`:①“Like the new components?” + primary `Star the repo`、secondary `Share`、ghost `Later`;②“New components are available” / “Run the install command again to get the latest versions.” + primary `Copy command`、secondary `Changes`、ghost `Later`。
- `fixed`:最宽 560、高 300 的模拟页面(`border` 60% 外框 + `radius-container`;44 高页头 + 底部分隔线;下面独立滚动的骨架条,`muted` 色),页头下 `fixed` `warning` 可关闭横幅“Scheduled maintenance tonight at 22:00 UTC” + secondary `Details`;带重播按钮恢复。
- `icon`:铃铛图标,“3 components added since your last visit”。
- `confirmation`:最宽 480,“Run cargo build?” / “Compiles the whole workspace. Takes about a minute.”;下方 compact ghost 按钮 `Ask again`,未回答时不可见但占位。
- `confirmation-ai-sdk`:同宽,一个待回答的 `searchDocs` 审批:搜索图标,“Run searchDocs?” / “Searches the project documentation.”;代码里展示用工具调用的审批状态驱动 `state`。
- `playground`:inline 时横幅上下各有骨架条,页面高度保持在打开时的最大值,关闭后显示 compact ghost 按钮 `Show banner`;fixed 时放进模拟页面(高 280)。文案按状态区分:每个状态一组标题、描述和三个按钮文字。

## 验证

| 项 | 测试 |
|---|---|
| 尺寸表 | `banner_metrics_single_line_height` |
| 文字、颜色、图标 | `banner_fills_and_tones`;两主题人工比对图形 |
| D1 E1 E2 | `banner_actions_move_below_when_described_or_narrow` |
| D2 D3 | `banner_action_visual_order_vs_tab_order` |
| D4 | `banner_fixed_sticky_pushes_content` |
| D5 D6 D7 D8 | `banner_motion_sampled_frames`;人工 1/10 速度 |
| D9 | `banner_no_clip_on_overshoot_clip_on_exit` |
| D10 | `banner_flex_gap_no_jump` |
| D11 | `banner_initial_open_no_animation` |
| D12 E3 | `banner_interrupt_and_rapid_toggle` |
| D13 | `banner_faded_ignores_clicks` |
| D14 D15 | `banner_dismiss_moves_focus_then_unmounts` |
| D16 | `banner_motion_override` |
| D17 | `banner_controlled_and_uncontrolled` |
| D18 D19 D20 | `confirmation_answer_keeps_height_announces_once` |
| D21 | 人工 |
| ARIA 与键盘 | `banner_roles_and_labels` |
| E4 | `banner_touch_no_hover` |
| E5 | `banner_rtl_mirrors` |
| E6 | `banner_reduced_motion` |
| E7 | `banner_size_override` |
| E8 | 人工 |
