# CarouselDots

参照:`Highlight`(悬停)与 `Indicator`(当前项);不同之处:当前项不是滑动的指示器,而是该点自身拉长成胶囊;点没有按压几何。

例外 **M6**:用 `width` 做胶囊动画(6↔24),相邻点随之让位。这就是该组件要表达的变化;点很少,重排成本可忽略;用 `scale` 会压扁圆头。

## 结构

```
group(相对定位,行内 flex,宽随内容,子项 gap 0)
├─ Highlight(一个,x 轴)
└─ button × count(padding 6)
   └─ track(高 6,overflow hidden)
      └─ fill?(仅当前项,绝对定位铺满)
```

## 尺寸

| 项 | 值(default 与 compact 相同) |
|---|---|
| 点高 / 静止宽 | 6 / 6 |
| 当前项胶囊宽 | 24 |
| 按钮 padding | 6(四边) |
| 点击区 | 18×18,当前项 36×18 |
| 相邻点间距 | 12(两侧 padding 之和,按钮相接) |

圆角:点、胶囊、高亮、按钮焦点环全部全圆;`data-zx-radius="sharp"` 时全部直角。

## 颜色

| 部位 | 颜色 |
|---|---|
| track(所有点) | `foreground` 15% 透明度(`color-mix(in oklab, foreground, transparent 85%)`) |
| fill(当前项) | `foreground` 40% 透明度,叠在 track 上 |
| 悬停高亮 | `hover` |
| focus-visible | 按钮外 1px `focus-ring` |

静态时当前胶囊是实的(fill 满格);其他点只有 track,所以只有当前项显得深。无 disabled、loading 状态。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停 | `Highlight`(x) | 移动 `fast`;淡入 80ms、淡出 60ms | 位置直接到位,保留淡入淡出 |
| 按压 | 无 | 无 | 无 |
| 焦点 | 无(焦点环当帧) | 无 | 无 |
| 选中(换页) | 自身宽度动画 | `moderate`(160ms,回弹 0) | 当帧到位 |
| 打开与关闭 | 无 | 无 | 无 |
| 内容切换 | fill 当帧移到新当前项 | 无 | 同 |
| 布局变化 | 高亮直接到位 | 无 | 同 |
| 拖动 | 无 | 无 | 无 |
| 自动播放 | fill 按时间线性平移 | 时长 = `duration` | 不播放,无定时器 |

## 细节

- **D1** 点击区 18×18 且按钮之间无缝,高亮在点间滑动从不熄灭。
- **D2** fill 是与胶囊等大的圆头条,用 `translateX(calc((p − 1) × (100% − 6px)))` 平移,由 track 裁剪;不能用 `scaleX`(圆头会被压扁)。p=0 时露出一个完整的 6px 圆点,p=1 铺满,前缘始终是半圆。`p` 夹在 0..1。
- **D3** 静态(无 `autoplay`、无 `progress`):p 恒为 1。
- **D4** `autoplay`:逐帧按经过时间累加 `dt / duration`,`duration` 默认 3000ms。到 1 时调用一次 `onValueChange((value + 1) % count)`,然后停在满格,直到 `value` 变化才重新从 0 开始;父级没有响应时不重复调用。
- **D5** `value` 任何来源的变化(点击、自动播放、父级)都把 fill 归零重来。
- **D6** `paused` 停在当前进度,恢复后接着走。组件自己不因悬停或聚焦暂停,由使用者决定。
- **D7** `loop` 默认 true;false 时最后一页填满后停住,不再回调。
- **D8** 两帧间隔 ≥100ms 视为卡顿(后台标签页),该帧不计时。
- **D9** 重渲染不重启计时(最新属性从引用读取)。
- **D10** `progress`(0..1)由外部驱动,优先于 `autoplay`,此时不跑内部计时。外部每帧更新时只改 fill 的 transform,不能让整组重渲染。
- **D11** 宽度动画首次渲染不播。
- **D12** 减少动态效果:宽度当帧到位;`autoplay` 不启动,页面不会自己翻页,fill 保持 p=0(当前胶囊内只有起始处一个深色圆点)。`progress` 照常显示。
- **D13** 点击任意点(包括当前点)调用 `onValueChange(index)`。
- **D14** 受控 `value` 或非受控 `defaultValue`(默认 0);非受控时点击和自动播放自己更新。

## ARIA 与键盘

- 根 `role="group"`,`aria-label="Slides"`。
- 每个点是 `<button type="button">`,`aria-label = getLabel(i)`(默认 `Go to slide N`,N 从 1 起),当前项 `aria-current="true"`。
- Tab 依次经过每个点,Enter/Space 选中;没有方向键。
- fill `aria-hidden`。

## 边界

- **E1** 快速连续换页:宽度从当前值改向新目标,不跳回;最终只有一个胶囊。
- **E2** 触屏:无高亮;点击区 18px。
- **E3** `count` 为 0 时只渲染空 group;`value` 超出范围时没有胶囊。
- **E4** `count` 很大:不换行、不折叠,按内容变宽。
- **E5** RTL:顺序镜像,fill 从行内起始侧(右)进入,平移符号取反。
- **E6** 减少动态效果:见 D12。
- **E7** 自动播放无内置暂停按钮,需要时由使用者提供并绑定 `paused`。

## 示例内容

两个示例都是 160×160 的幻灯片框(`border` 60%、`background`、`radius-container`)在上,点在下,间距 12,4 页:`Home` `Search` `Library` `Settings`,`getLabel` 为 `Show <页名>`。

换页时页名水平过渡:新的从前进方向侧 24px 处淡入,旧的向反方向 24px 淡出,`moderate`(退场 `moderate` exit)。点击后退的点时向反方向;自动播放从末页回到首页仍算前进。减少动态效果时只淡入淡出。

- `static`:点击换页。
- `autoplay`:`duration` 3000,指针停在幻灯片框上时 `paused`。

## 验证

| 项 | 测试 |
|---|---|
| 尺寸与颜色 | `carousel_dots_metrics_and_colors` |
| D1 | `carousel_dots_highlight_no_gap` |
| D2 D3 | `carousel_dots_fill_transform` |
| D4 D5 | `carousel_dots_autoplay_advances_once` |
| D6 D7 D8 D9 | `carousel_dots_pause_loop_stall_rerender` |
| D10 | `carousel_dots_progress_overrides_clock` |
| D11 E1 | `carousel_dots_width_interruptible` |
| D12 E6 | `carousel_dots_reduced_motion` |
| D13 D14 | `carousel_dots_controlled_uncontrolled` |
| ARIA 与键盘 | `carousel_dots_keyboard_and_aria` |
| E2 | `carousel_dots_touch_no_highlight` |
| E3 E4 | `carousel_dots_edge_counts` |
| E5 | `carousel_dots_rtl` |
| E7 | 人工 |
