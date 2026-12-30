# Accordion

参照:`Menu`(列表悬停);不同之处:展开走 `Collapse`,打开项带中性底,独立使用与分组两种形态。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停(分组) | `Highlight` | `fast` | 不滑动,只淡入淡出 |
| 悬停(独立) | 本行底色淡入淡出 | `fast` / `exit-fast` | 不变 |
| 按压 | 无:整行点击即切换,展开本身就是反馈 | 无 | 无 |
| 焦点(键盘) | 分组:整组一个 ring 在行间移动;独立:本行 1px ring,无动画 | `fast` | ring 直接到位 |
| 选中(展开项底色) | 淡入淡出 | 进 `exit-moderate` 时长,出 `exit-moderate` | 不变 |
| 打开 | `Collapse` 展开到实测高度;chevron 转 90° | `fast` | 高度与旋转直接到位,内容仍淡入 |
| 关闭 | `Collapse` 收起;chevron 转回 | `exit-fast` | 高度直接到位,内容仍淡出 |
| 内容切换(展开项文字) | 颜色与字重过渡 | `fast` | 不变 |
| 布局变化(面板内容变高、嵌套折叠) | 无:直接跟上 | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

### 结构

- A1 两种容器:`Accordion`(每行各自悬停)与 `AccordionGroup`(整组共用高亮与焦点 ring)。二者都包 `AccordionItem` > `AccordionTrigger` + `AccordionContent`。行按 DOM 顺序登记,不需要 index。
- A2 容器纵向 flex,行间距 2px,宽 288px,最大 100%。
- A3 `type="single"`(默认)同时最多开一个;`type="multiple"` 任意个。`collapsible`(默认 `true`):single 下点已开的行能否收起;`false` 时点击无效,总保持一个打开。

### 触发行

- T1 整行是按钮,横向居中对齐:标签占满,chevron 在行尾。左右内边距 12(compact 10),上下 8(compact 4),图标与文字间距 8(compact 4),圆角 `radius-item`。行高因此是 36px(compact 26px)。
- T2 文字 role `body`(13/20,compact 12/18),左对齐(RTL 右对齐)。颜色:未开且未悬停 `muted-foreground`,展开或悬停 `foreground`。字重:只有展开时 `fw-semibold`(550,opsz 18),否则 `fw-normal`(400,opsz 14)。颜色与字重过渡 `enter-fast`。
- T3 标签叠放两份:一份不可见的 semibold 副本(`aria-hidden`)与可见文字同格,宽度按粗体预留,展开变粗时不引起任何重排。
- T4 chevron 是 chevron-right,16px(compact 14),收起指向右,展开 `rotate(90deg)`,开合都走 `enter-fast`。描边 1.5,展开或悬停时 2;颜色同标签。

### 内容区

- C1 内容内边距:上 4px,下 12px(compact 10px),左右与触发行相同。文字 role `body`,颜色 `muted-foreground`。
- C2 `Collapse`:高度 `0 ↔ 实测 offsetHeight`,绝不动画到 `auto`(祖先有缩放时会过冲再弹回)。展开 `enter-fast`(无回弹,与 chevron 同时落地),收起 `exit-fast`。外层 `overflow:hidden`。
- C3 透明度走在高度前面:展开时 60ms 内到 1,收起时 40ms 内到 0(由 `Collapse` 原语提供,组件不写数值)。内容是溶解掉的,不会被裁切边一刀切,下面的行也不像被推走。
- C4 嵌套保护:只有本项开合时才播放高度动画。面板内容自身变高变矮(嵌套手风琴、图片加载)时直接设到新高度;否则第二条弹簧追着子级跑,晚一拍落地并拖着下面所有行。
- C5 挂载时已展开的项不播动画。
- C6 收起的面板保持挂载(要量高度),退场动画结束后才加 `hidden`,从无障碍树与 Tab 顺序里移除;再次打开时先去掉 `hidden` 再播进场。

### 底色与高亮

- H1 `highlight="item"`(默认):展开项从触发行到面板底整块涂 `neutral` 20%(深色 12%;参照站的 `accent` 是中性灰,不是品牌色),圆角 `radius-item`;多开时每个展开项各一块。出现与消失都是纯淡化,几何位置直接贴合(面板正在展开时底色跟着长,不另走弹簧)。即使别的行被悬停,它保持原样。
- H2 `highlight="trigger"`:只涂触发行,并且只在指针停在该行时显示,面板保持页面本色(像侧栏父行高亮而不染子树)。
- H3 分组悬停:整组一个 `Highlight`,`hover` 底,`radius-item`,只覆盖触发行;在展开项的中性底之上。2px 行缝内保持高亮,点缝命中亮着的行。指针进入展开面板的内容区时高亮熄灭(内容区不可点)。
- H4 独立 `Accordion`:每行自己的 `hover` 底,淡入 `enter-fast`,淡出 `exit-fast`,不跨行滑动。`AccordionItem` 的 `highlight` 只在独立用法下生效,组内以 `AccordionGroup` 的为准。
- H5 分组焦点 ring:整组一个,比触发行四边各大 2px,1px `focus-ring`,圆角 `radius-focus`,行间移动走 `enter-fast`,淡出 `exit-fast`。只在 `:focus-visible` 时出现。独立用法:触发行 1px `focus-ring`,无偏移。

## 边界

- E1 动画中途反向点击:高度从当前值继续,chevron 从当前角度返回。
- E2 键盘:`Tab` 依次经过各触发行与打开面板内的控件;`Enter` / `Space` 切换;`ArrowDown` / `ArrowUp` 在触发行间移动并循环,`Home` / `End` 到首末,跳过禁用项。焦点移动时分组高亮与 ring 一起走。
- E3 触屏:无悬停高亮;点整行切换。
- E4 `disabled`:该行不能切换、不亮、键盘跳过,整行 50% 不透明,指针为默认箭头,`aria-disabled="true"`。
- E5 长标签换行,行高随之增加,chevron 垂直居中;高亮与 ring 按实际行框。
- E6 ARIA:触发按钮包在 `h3` 里(无默认外边距与字号),按钮带 `aria-expanded`、`aria-controls`;面板 `role="region"`、`aria-labelledby` 指向按钮。
- E7 RTL:chevron 收起时指向左,展开时逆时针转 90° 指向下;内边距用逻辑方向。
- E8 减少动态效果:高度、旋转、高亮位移直接到位;淡入淡出保留。
- E9 受控:`value` 由外部改变时同样走 C2;尺寸 `size` 固定整组档位,不传跟随环境。

## 验证

- A1 → `accordion_group_shares_highlight`
- A2 → `accordion_container_geometry`
- A3 → `accordion_single_multiple_collapsible`
- T1 → `accordion_trigger_height`
- T2 → `accordion_label_color_weight`
- T3 → `accordion_no_reflow_on_weight`
- T4 → `accordion_chevron_rotation`
- C1 → `accordion_content_padding`
- C2 → `accordion_height_samples`
- C3 → `accordion_opacity_leads_height`
- C4 → `accordion_nested_snaps`
- C5 → `accordion_initial_open_no_animation`
- C6 → `accordion_closed_panel_hidden_after_exit`
- H1 → `accordion_item_tint`
- H2 → `accordion_trigger_tint_hover_only`
- H3 → `accordion_highlight_seam_and_content_dark`
- H4 → `accordion_standalone_hover`
- H5 → `accordion_focus_ring_travel`
- E1 → `accordion_reverse_mid_flight`
- E2 → `accordion_keyboard`
- E3 → `accordion_touch_no_highlight`
- E4 → `accordion_disabled`
- E5 → 人工
- E6 → `accordion_aria`
- E7 → `accordion_rtl_chevron`
- E8 → `accordion_reduced_motion`
- E9 → `accordion_controlled_value_animates`
