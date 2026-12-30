# Dialog

参照:Dialog 本身是进退场的标杆组件;不同之处:无。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停(关闭按钮、底部按钮) | 按钮自带(见 Button) | `fast` | 不变(只有颜色) |
| 按压(触发器、关闭按钮) | `Press` | `fast` | 不变 |
| 焦点 | 按钮自带的 1px ring,无动画 | 无 | 无 |
| 选中 | 无 | 无 | 无 |
| 打开 | `Presence`:scrim 淡入;面板淡入并由 0.97 放大到 1 | `slow` | 只淡入,不缩放 |
| 关闭 | `Presence`:原样反向,缓出曲线不回弹 | `exit-slow`(160ms) | 只淡出 |
| 内容切换(面板内部换页) | 无(Dialog 不管) | 无 | 无 |
| 布局变化(内容高度、窗口尺寸、尺寸档) | 无,直接到位 | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 结构

- A1 部件自外向内:`Dialog`(只持有状态,无 DOM)、`DialogTrigger`、`DialogContent`(portal + scrim + 面板 + 右上角关闭按钮)、面板里依次放 `DialogHeader`(内含 `DialogTitle`、`DialogDescription`)、任意内容、`DialogFooter`;`DialogClose` 可放任意位置。scrim 与面板是兄弟节点,不是父子:scrim 的透明度不能连带面板。
- A2 portal 到 `document.body`(原生目标:窗口最上层)。`contained` 时不 portal,scrim 与面板改用 `position:absolute`,限制在最近的已定位祖先内;该祖先应设 `overflow:hidden`,并配 `modal={false}`(用于预览区之类的局部对话框)。
- A3 层级:scrim 用 `z-overlay`(40),面板用 `z-modal`(50)。弹层(`z-popover` 60)与 tooltip(`z-tooltip` 70)在对话框内照常盖在面板上。

### 尺寸与间距

- S1 面板宽度 `calc(100% - 2rem)`,再按 `size` 封顶:default 档 `sm` 400、`lg` 540、`xl` 880;compact 档 360、480、800。compact 只收宽度,内边距不变。窄屏时左右各留 16px。
- S2 面板内边距 24px(四边)。`xl` 作画布用时内容自己把内边距置 0 并给固定高度。
- S3 `position="center"`(默认):面板中心对齐视口中心。`position="top"`:面板顶边固定在 `12dvh`,水平居中;内容高度变化时顶边不动(命令面板用)。
- S4 `DialogHeader`:纵向,子项间距 6px,下外边距 16px。`DialogFooter`:横向右对齐,间距 8px,上外边距 24px。这两处间距不随 compact 变化。
- S5 关闭按钮:ghost 图标按钮,28×28,图标 14px,`position:absolute`,距面板顶 12px、距行尾边 12px,与 `size` 无关。图标描边 1.5,悬停 2。`showCloseButton={false}` 时不渲染。
- S6 面板本身不限高、不自带滚动:内容超出视口时由使用者限高,推荐写法见 G1。

### 文字与颜色

- T1 `DialogTitle`:role `title`(16/22,compact 15/20),字重 `fw-semibold`(550,opsz 18),颜色 `foreground`。
- T2 `DialogDescription`:role `body`(13/20,compact 12/18),字重 `fw-normal`,颜色 `muted-foreground`。
- T3 面板文字默认 `foreground`。标题不为关闭按钮预留右侧内边距;标题可能很长时由使用者加(设置对话框的面板头用 48px)。
- T4 面板表面级别 = 所在表面级别 + 4,上限 8(页面上即 `surface-5`);阴影取同级 `shadow-N`。面板把这个级别传给子树,里面打开的弹层继续往上加。
- T5 面板圆角 `radius-container`(rounded 12、pill 24、sharp 1)。无边框,轮廓由阴影的 1px ring 给出。
- T6 scrim 颜色:浅色 `rgb(0 0 0 / 0.4)`,深色 `rgb(0 0 0 / 0.8)`,两种主题切换(含跟随系统)都要生效。不加背景模糊。

### 进出场

- M1 打开:scrim `opacity 0→1`;面板 `opacity 0→1`、`scale 0.97→1`,两者都走 `enter-slow`(240ms,bounce 0.12)。缩放原点是面板中心。没有位移:原点在触发处附近的「从触发点进入」对居中大面板不适用。
- M2 关闭:scrim 与面板 `opacity→0`,面板 `scale→0.97`,走 `exit-slow`(160ms,不回弹)。退场比进场快一档,关闭才显得干脆,而不是把进场倒放一遍。
- M3 退场结束后才从树里移除。动画回调可能在后台标签页停摆,所以另设兜底定时器(退场时长 + 100ms = 260ms),到点强制卸载;否则会留下一层看不见的全屏 scrim 和滚动锁。
- M4 退场途中重新打开:从当前透明度与缩放继续,不跳回 0.97;进场途中关闭同理。
- M5 关闭的那一帧起 scrim 与面板 `pointer-events:none`,焦点归还与滚动解锁立即进行,不等退场播完。

### 行为与无障碍

- B1 受控 `open` + `onOpenChange`,或非受控 `defaultOpen`(默认 `false`)。由外部把 `open` 置 `false` 时,退场同样要完整播放。
- B2 `modal`(默认 `true`):焦点困在面板内(Tab 与 Shift+Tab 循环),页面滚动锁定(补偿滚动条宽度,iOS 上阻止背景触摸滚动),面板外的内容对读屏隐藏。`modal={false}`:不困焦点、不锁滚动、背景可读可操作;scrim 照样画出。
- B3 打开时焦点移到面板内第一个可聚焦元素(关闭按钮在 DOM 末尾,所以优先落在表单字段或 Cancel 上);没有可聚焦元素时落在面板自身。触屏点开时焦点落在面板自身,避免直接弹出软键盘。面板自身不画焦点框。
- B4 关闭后焦点回到打开它的触发器;没有触发器(受控打开)时回到打开前的焦点元素。
- B5 关闭方式:`Escape`、按在 scrim(面板外)上、关闭按钮、任意 `DialogClose`。全部走 `onOpenChange(false)`。`modal={false}` 时面板外按下同样关闭。
- B6 嵌套对话框:`Escape` 与面板外按下只关最上面一层;内层不再叠一层 scrim;内层里面板外按下不会穿透到外层。
- B7 ARIA:面板 `role="dialog"`、`aria-modal`(仅 modal),`aria-labelledby` 指向 `DialogTitle`,`aria-describedby` 指向 `DialogDescription`。每个对话框都要有 Title;不想显示时视觉隐藏,不能删。关闭按钮的可访问名称是 "Close"。触发器带 `aria-haspopup="dialog"`、`aria-expanded`、`aria-controls`。
- B8 `DialogTrigger` / `DialogClose` 默认渲染 `<button type="button">`;`asChild` 时把行为合并到唯一子元素(通常是 Button),不多包一层。对话框触发器在打开时不保持按下外观:面板盖住了它,不是挂在它下面。

### 组合用法(示例与文档要照做)

- G1 新增条目的表单对话框:单列字段,不并排;只有标题,不写说明行;字段都可空(空名称存为 "Untitled",日期默认今天),每次打开都是空表单。单行字段里回车提交;提交按钮带 `shortcut`(Mac 显示 `⌘↵`,其他 `Ctrl ↵`),表单自己绑定该组合键,因此任何字段(含 textarea)里都能提交。
- G2 字段超出视口时标题和按钮不动、只滚字段:面板内边距置 0,最大高度 `min(720px, 100dvh - 4rem)`,内部纵向 flex,中间的滚动区 `flex:1; min-height:0`,带上下渐隐;滚动区内给字段留 2px 内边距,焦点框才不被裁掉。只设最大高度、不建 flex 链,滚动区会跟着内容长高而永远不滚。
- G3 设置对话框(示例 `with-sidebar`):`size="xl"`,内边距 0,横向 flex,固定高度 `min(640px, 100dvh - 4rem)`,`overflow:hidden`。左栏是宽 13rem 的 `Sidebar`(`collapsible="none"`,provider 设 `persist={false}`、`shortcut={null}`),栏底色为 `overlay` 3%;栏头内边距左右 16px、上 20px、下 8px,里面放 `DialogTitle`(常规字重,不抢导航)和视觉隐藏的 `DialogDescription`;导航 `SidebarMenu focusRing={false}`,键盘焦点只移动高亮。右栏:面板头内边距左右 24、上 20、下 16、右 48(让开关闭按钮),标题 role `title` 常规字重,说明 role `body` 的 `muted-foreground`;下面是带渐隐的滚动区,左右下各 24,组间距 24。每个设置行:左边 13px 标签 + 12px `muted-foreground` 说明(间距 2px),右边控件,左右间距 24,上下各 16,行间 1px `border` 分隔(末行无)。开关的自带标签视觉隐藏,避免与行标签重复。
- G4 宽度小于 640px 时设置对话框隐藏左栏,在面板头顶部显示可见的 "Settings" `h2`(下外边距 12)和一个切换分区的 `Select`。`DialogTitle` 仍在被隐藏的栏里:被引用的标题即使不可见也能给对话框命名。

## 边界

- E1 100ms 内连续开合 5 次:最终状态等于最后一次输入,没有残留节点,焦点在正确位置,滚动锁成对释放。
- E2 打开着的对话框被卸载(路由切换):滚动锁与焦点陷阱一并解除。
- E3 键盘:全部操作只用键盘可完成,每一步有可见焦点。
- E4 触屏:点 scrim 关闭;没有下滑关闭手势。
- E5 禁用:Dialog 没有禁用态;禁用的触发器打不开。
- E6 内容过长:标题换行不截断;超高内容按 G2 处理,否则溢出视口(面板居中,上下都超出)。
- E7 RTL:关闭按钮在行尾边(RTL 时左上角),Footer 按行尾对齐,缩放与居中不受影响。
- E8 减少动态效果:只剩淡入淡出,时长不变,功能不变。
- E9 `contained` + `modal={false}`:scrim 只盖住容器;页面其余部分照常滚动和点击。

## 验证

- A1 → `dialog_structure_scrim_sibling`
- A2 → `dialog_portal_and_contained`
- A3 → `dialog_layering_popup_above_panel`
- S1 → `dialog_width_by_size_and_density`
- S2 → `dialog_panel_padding`
- S3 → `dialog_position_top_edge_stable`
- S4 → `dialog_header_footer_spacing`
- S5 → `dialog_close_button_geometry`、`dialog_hide_close_button`
- S6 → 人工
- T1、T2 → `dialog_title_description_type`
- T3 → 人工
- T4 → `dialog_surface_level_plus_four`
- T5 → `dialog_radius_per_shape`
- T6 → `dialog_scrim_color_per_theme`
- M1 → `dialog_enter_samples_slow`
- M2 → `dialog_exit_samples_exit_slow`
- M3 → `dialog_exit_fallback_unmounts`
- M4 → `dialog_reopen_mid_exit_continuous`
- M5 → `dialog_exit_does_not_block_input`
- B1 → `dialog_controlled_close_plays_exit`
- B2 → `dialog_modal_trap_and_scroll_lock`、`dialog_non_modal_leaves_page_live`
- B3 → `dialog_initial_focus`、`dialog_touch_open_focuses_panel`
- B4 → `dialog_focus_returns`
- B5 → `dialog_dismiss_paths`
- B6 → `dialog_nested_closes_top_only`
- B7 → `dialog_aria_relations`
- B8 → `dialog_trigger_as_child`
- G1 → `dialog_form_submit_shortcut`
- G2 → `dialog_form_fields_scroll`
- G3 → `dialog_settings_layout`
- G4 → `dialog_settings_narrow`
- E1 → `dialog_rapid_toggle`
- E2 → `dialog_unmount_releases_lock`
- E3 → `dialog_keyboard_only`
- E4 → `dialog_touch_backdrop_dismiss`
- E5 → `dialog_disabled_trigger`
- E6 → 人工
- E7 → `dialog_rtl_close_position`
- E8 → `dialog_reduced_motion_no_scale`
- E9 → `dialog_contained_non_modal`
