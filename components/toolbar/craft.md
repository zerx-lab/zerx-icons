# Toolbar

参照:`Button`(按压、图标描边)与 `Menu`(整组一个高亮);不同之处:整条只有一个 Tab 停靠点,按下的开关不参与悬停,tooltip 全组共用一个气泡。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | `Highlight`(整条一个);图标描边加粗 | `fast` | 高亮不滑动 |
| 按压 | `Press`(Button 的 1px 内缩) | `fast` | 不变 |
| 焦点 | Button 的 1px ring,无动画 | 无 | 无 |
| 选中(开关按下) | `active` 底直接切换 | `fast`(颜色) | 不变 |
| 打开与关闭(tooltip、菜单) | 见 `Tooltip`、Dropdown | 见各自 | 见各自 |
| 内容切换(按钮 loading) | Button 自带 | 见 Button | 见 Button |
| 布局变化(增删项、换尺寸档) | 无,高亮直接到位 | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | Button 自带 `loading` | 见 Button | 见 Button |

## 细节

### 结构与尺寸

- A1 部件:`Toolbar`(`role="toolbar"`)、`ToolbarButton`、`ToolbarToggle`、`ToolbarGroup`、`ToolbarSeparator`。容器 `inline-flex`,宽度贴合内容;`orientation="vertical"` 时纵向,子项拉伸到同宽。项间距 2px。
- A2 `variant="outline"`(默认):1px `border` 框,内边距 4px;外框圆角 = 项圆角 + 5px(rounded 13;sharp 保持 1;pill 为全胶囊 9999)。`variant="ghost"`:不画框、无内边距,用在别的表面里。
- A3 `size` 固定全部项的档位,不传跟随环境。
- A4 项就是 ghost `Button`。图标按钮(给了 `label`):36×36,图标 16(compact 28×28,图标 14),描边 1.5,悬停 2。文字按钮:高 36 / 28,左右 16 / 12,图标与文字间距 6 / 4;有 `leadingIcon` 时该侧 12 / 8;有 `trailingIcon` 或末尾 KeyCap 时该侧 12 / 8;文字 role `body`。
- A5 颜色:静止 `muted-foreground`,悬停 `foreground`;按下的开关与打开着菜单的触发项为 `active` 底 + `foreground`。圆角 `radius-control`。
- A6 `ToolbarSeparator`:1px `border`,横条里竖线长 20px(compact 16),左右外边距各 4px(加上项间 2px);竖条里横线长 20 / 16,上下各 4px;交叉轴居中。
- A7 `ToolbarGroup`:与工具栏同向,内部间距 2px,不加任何外观。

### 高亮

- H1 整条一个 `Highlight`,`hover` 底,圆角 `radius-control`,轴向随 `orientation`。2px 缝内保持高亮并滑过去,点缝命中亮着的项。按钮自身的悬停填充在工具栏里关闭(按下与保持态的填充保留),指针下永远只有一层底。
- H2 按下状态的开关不参与悬停:指针移到它上面时高亮就地淡出;移到下一项时在那里原地淡入,不从它身上滑过。
- H3 禁用项不亮、点缝不命中。
- H4 打开菜单的触发项(`aria-expanded="true"`)保持按下外观。

### 开关与分组

- S1 `ToolbarToggle` 单独使用:受控 `pressed` + `onPressedChange`,或 `defaultPressed`;`aria-pressed`。放在带 `type` 的组里时状态归组,用 `value` 标识。
- S2 `type="single"`:组 `role="radiogroup"`,项 `role="radio"` + `aria-checked`;任意时刻恰好保持选中值,点已选项不取消、不触发 `onValueChange`。
- S3 `type="multiple"`:组 `role="group"`,项 `aria-pressed`,值是数组。
- S4 不给 `type`:组只用来命名一组项(`label`)。
- S5 项的 `onClick` 调用了 `preventDefault` 时不切换状态。

### Tooltip 与快捷键

- T1 给了 `label` 的项:`label` 同时是 `aria-label` 与 tooltip 文字,`shortcut` 画在气泡里。整条工具栏共用一个 `TooltipGroup`,气泡在项间滑动。
- T2 全部气泡同一侧:`tooltipSide` 默认横向 `top`、纵向 `right`,气泡不会跨过按钮。
- T3 文字按钮的 `shortcut` 画在按钮末尾(非 primary 色调的 KeyCap),以 `aria-keyshortcuts` 暴露,不进可访问名称。快捷键只显示,按键绑定由使用者做。

### 键盘

- K1 整条一个 Tab 停靠点:上次聚焦过的项,否则第一个可用项。其余 `tabindex=-1`。项增删、禁用状态变化后重新保证恰好一个。
- K2 横向用 `ArrowLeft` / `ArrowRight`,纵向用 `ArrowUp` / `ArrowDown`;`Home` / `End` 到首末;`loop`(默认 `true`)首尾相接,`false` 时停在端点。跳过禁用项;带 `Alt`、`Ctrl`、`Meta`、`Shift` 的按键不处理;事件已被 `preventDefault` 时不处理。
- K3 只有事件源就是某个项时才处理:工具栏里的输入框内打字、移动光标不被抢走。
- K4 嵌套工具栏各管各的项。任何带 `data-toolbar-item` 的元素都可加入焦点环。
- K5 `Enter` / `Space` 触发项,按压反馈与指针一致。radio 组里方向键只移动焦点,不自动选中。

## 边界

- E1 快速扫过整条:任意时刻最多一个高亮、一个气泡。
- E2 全部项禁用:没有 Tab 停靠点。当前停靠项被禁用:停靠点移到第一个可用项。
- E3 触屏:无悬停高亮、无 tooltip;点按直接触发。
- E4 内容过宽:不换行、不自动收进更多菜单;由使用者减少项或放进可横向滚动的容器(容器需给焦点 ring 留 1px 余量)。
- E5 RTL:横向时项从右到左排,`ArrowLeft` 到下一项、`ArrowRight` 到上一项;`Home` 仍到第一项。
- E6 ARIA:工具栏与每个组都要有名称(`label`);纵向时 `aria-orientation="vertical"`;分隔线 `role="separator"` 且方向与工具栏垂直。
- E7 减少动态效果:高亮与气泡不滑动,淡入淡出保留。
- E8 与 Dropdown 组合:`ToolbarButton` 作下拉触发器时仍是工具栏项,参与 K1、K2;菜单弹层不属于工具栏的高亮范围。

## 验证

- A1 → `toolbar_structure_orientation`
- A2 → `toolbar_frame_radius_by_shape`、`toolbar_ghost_no_frame`
- A3 → `toolbar_size_pins_items`
- A4 → `toolbar_item_geometry`
- A5 → `toolbar_item_colors`
- A6 → `toolbar_separator_geometry`
- A7 → `toolbar_group_layout`
- H1 → `toolbar_highlight_glide_and_gap_click`
- H2 → `toolbar_pressed_item_skips_hover`
- H3 → `toolbar_disabled_not_lit`
- H4 → `toolbar_expanded_trigger_held`
- S1 → `toolbar_toggle_controlled_uncontrolled`
- S2 → `toolbar_group_single_never_empties`
- S3 → `toolbar_group_multiple`
- S4 → `toolbar_group_label_only`
- S5 → `toolbar_toggle_prevent_default`
- T1 → `toolbar_icon_button_tooltip`
- T2 → `toolbar_tooltip_side`
- T3 → `toolbar_text_button_shortcut`
- K1 → `toolbar_single_tab_stop`
- K2 → `toolbar_arrow_home_end_loop`
- K3 → `toolbar_field_keeps_keys`
- K4 → `toolbar_nested_and_custom_items`
- K5 → `toolbar_keyboard_press`
- E1 → `toolbar_sweep`
- E2 → `toolbar_all_disabled`
- E3 → `toolbar_touch`
- E4 → 人工
- E5 → `toolbar_rtl_arrows`
- E6 → `toolbar_aria`
- E7 → `toolbar_reduced_motion`
- E8 → `toolbar_dropdown_trigger_item`
