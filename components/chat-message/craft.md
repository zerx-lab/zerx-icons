# ChatMessage

参照:Dialog(进场);行为与数值取自 Fluid Functionalism 的 ChatMessage。
不同之处:用 `animateEntrance` 属性代替外层的 `AnimatePresence initial={false}`;元信息行显隐用 moderate 档(参照 150ms)。

## 状态变化
| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 消息进场 | `Presence` | moderate | 只淡入 |
| 消息退场 | 无(直接移除) | 无 | 无 |
| 旧消息因新消息上移 | 无(FLIP,只动 translate) | moderate | 直接到位 |
| 元信息行显隐(悬停 / 焦点在内) | 无(透明度过渡) | moderate | 相同 |
| 气泡悬停、按压、选中 | 无 | 无 | 无 |
| 操作按钮悬停 | 无(颜色过渡,属于使用者传入的按钮) | fast | 相同 |
| 操作按钮按压 | `Press` | fast | 只换底色 |
| 焦点 | 只有操作按钮可聚焦,焦点环 1px `focus-ring` | 无 | 相同 |
| 打开与关闭、拖动 | 无 | 无 | 无 |
| 内容切换(流式追加文字) | 无(直接追加) | 无 | 无 |
| 加载 | 附件预览圆环,见 FileThumbnail | 1s 线性 | 不转 |

## 细节

尺寸记作「默认 / 紧凑」。

- [L1] 一条消息是纵向 flex:间距 6,最大宽为容器的 80%。`from=user` 靠行尾、子项靠行尾对齐;`from=assistant` 靠行首。自上而下:附件行、正文、元信息行。
- [L2] 附件行(`files` 非空才有):可换行,间距 6,向本侧对齐;每个是 FileThumbnail(见 input-message 的 A5),边长 `thumbnailSize` 默认 64,圆角 `radius-item`(rounded 8 / pill 20 / sharp 1)。远程图片按 url 显示,加载失败退回文档图标;其他远程类型直接文档图标;本地 PDF 渲染首页。
- [L3] 正文:保留换行与连续空格(pre-wrap),长词可断;上下内边距 8 / 6;字号角色 subtitle(14/20 / 13/18),字重 normal,颜色 `foreground`。内容缺省或空串时整个正文不渲染(纯附件消息)。
- [L4] user 气泡:圆角 `radius-item`,左右内边距 14 / 12,底色为 `tint` 的 55% 叠在所在背景上(页面底色上浅色约 #EEEEEE、深色约 #363636),无边框无阴影。
- [L5] assistant:无底色、无左右内边距,纯文本贴行首。
- [L6] 只有 user 气泡用均衡断行(`text-wrap: pretty`)。assistant 不用:流式追加时它会反复重排末几行,已经出现的词会跳到下一行。
- [L7] 元信息行:`time`(仅 user)或 `actions` 至少有一个时始终渲染并占高,悬停前后气泡间距不变。间距 8,左右内边距 4,字号 caption(12/16 / 11/14),`muted-foreground`,文字不可选中。时间在前、操作在后;时间用等宽数字,由使用者格式化;assistant 忽略 `time`。操作之间间距 2。
- [L8] 元信息行默认透明且不接指针;指针悬停整条消息,或焦点在消息内时显示。以触屏为主的设备常显。隐藏时按钮仍在 Tab 顺序里,聚焦即显示。
- [L9] 示例里的操作按钮:24×24,13px 图标(线宽 1.5),`muted-foreground`,悬停 `foreground` + `hover` 底(颜色 100ms 内),圆角 `radius-control`。名称 user:`Copy message`、`Edit message`;assistant:`Copy message`、`Regenerate response`。按钮只做展示。
- [L10] 进场:opacity 0 → 1、y 8 → 0、scale 0.96 → 1;变换原点 user 为右下角、assistant 为左下角,气泡像从输入框一侧长出来。
- [L11] `animateEntrance=false` 时直接处于终态。对话区首次挂载时已有的历史消息取 false;在 `MessageScrollerContent` 里首次挂载时已存在的行自动取 false,之后追加的取 true。
- [L12] 位置补间在本条进场结束后才启用:页面加载时列宽、字体还在变,进场中的消息不应同时横向滑动。滚动本身不得被当成位置变化。
- [L13] 消息之间的间距由容器决定,示例为 8。
- [L14] 尺寸:`size` 优先于外层设置。

## 边界
- [E1] 快速连续追加多条:每条独立进场,旧消息从当前位置改目标,不跳。
- [E2] 超长无空格内容在 80% 宽内断行,不撑宽容器;多行代码等富内容作为子节点时同样受 80% 限制。
- [E3] 触屏:元信息行常显;长按选词不受影响。
- [E4] RTL:对齐与缩放原点镜像(user 靠左、原点左下);时间与操作顺序随书写方向;正文 `dir="auto"`。
- [E5] 减少动态效果:进场只淡入(无 y、无缩放),旧消息直接换位。
- [E6] 读屏:组件自身没有 live region;播报由外层 `role=log` 负责,流式时外层置 busy。操作按钮必须有名称。
- [E7] 键盘:只有操作按钮与使用者放进正文的控件可聚焦,按文档顺序。

## 示例数据
- conversation:5 条交替消息(时间 `Monday 9:12 AM` 起,间隔一分钟),全部带操作,均为历史(`animateEntrance=false`),容器最大宽 576、间距 8。主题:用户问什么是好的设计,助手回答,用户追问形式与功能。
- roles:一条 `This one is from you.`,一条 `This one is from the assistant.`
- attachments:user 带一张 PNG + `Can you use this as my avatar?`,助手 `Yes, it crops cleanly into a circle.`

## 验证
- L1、L3、L4、L5、L7、L9、L13、L14 → `chat_message_metrics_match_spec`
- L2 → `chat_message_attachments_and_attachment_only`
- L6 → `chat_message_balances_user_text_only`
- L8、E3、E7 → `chat_message_meta_reveals_on_hover_focus_touch`
- L10、L11 → `chat_message_entrance_origin_and_history_skip`
- L12、E1 → `chat_message_append_shifts_without_jump` + 人工逐帧
- E2 → `chat_message_long_content_wraps_within_limit`
- E4 → `chat_message_rtl_mirrors`
- E5 → `chat_message_reduced_motion_fades_only`
- E6 → `chat_message_actions_have_names`
