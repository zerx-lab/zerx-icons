# Context menu

参照:[`dropdown`](../dropdown/craft.md);不同之处:没有可见的 trigger,菜单开在指针处。行、高亮、选中、子菜单、搜索框、typeahead、滚动、动效、ARIA、减少动态效果全部照 `dropdown`,本文只写差异。

## 组成

| 部件 | 作用 |
|---|---|
| `ContextMenu` | 根。一个根可以有多个触发区 |
| `ContextMenuTrigger` | 右键生效的区域(默认是一个块级容器,也可以把行为加到子元素上) |
| `ContextMenuContent` | 即 `DropdownContent`,锚点换成一个零尺寸的点 |

内容里直接使用 `MenuItem`、`DropdownLabel`、`DropdownSeparator`、`DropdownSub*`、`DropdownSearch`、`DropdownEmpty`。

## 状态变化

| 变化 | 原语 | 档 | 减少动态效果时 |
|---|---|---|---|
| 悬停(触发区) | 无(由使用者的样式决定) | 无 | 无 |
| 按压 | 无 | 无 | 无 |
| 焦点 | 同 `dropdown` | `fast` | 同 `dropdown` |
| 选中 | 同 `dropdown` | `moderate` | 直接到位 |
| 打开与关闭 | `Presence`,同 `dropdown`;关闭时不移动锚点 | `fast` | 只保留 opacity |
| 触发区的打开态 | 无,打开当帧挂上、关闭当帧撤掉 | 无 | 无 |
| 内容切换、布局变化 | 同 `dropdown` | 无 | 无 |
| 拖动 | 无 | 无 | 无 |
| 加载 | 无 | 无 | 无 |

## 细节

- C1 锚点是右键事件坐标上的 0×0 点,挂在页面根部(视口定位),不受祖先缩放和滚动影响。
- C2 `side` `bottom`、`align` `start`、`sideOffset` 2:菜单左上角在指针下方 2px,向右下展开;靠近窗口边缘时按 `dropdown` 的规则翻转和平移,transform-origin 跟实际侧走。
- C3 宽度默认 288(锚点宽 0),可用 `width` 改;示例用 224 和 192。
- C4 只在这些条件都满足时接管右键:根与触发区都没 `disabled`;事件没被内层触发区认领;目标不在 `input`、`textarea`、`select`、可编辑元素内(保留系统的粘贴、拼写菜单);给了 `filter` 时目标通过它。否则完全不拦,系统菜单照常弹出。
- C5 嵌套触发区:最内层生效,外层不再开。
- C6 键盘:焦点在触发区内某元素上时,`Shift+F10` 或 `Menu` 键在该元素下方打开,坐标为元素左边向内 8、底边(RTL:右边向内 8)。
- C7 打开后焦点落在第一个可用行(同 `dropdown` D2);右键的松手不激活任何行,没有按住拖选。
- C8 打开期间右键过的东西保持点亮:触发区带 `data-open`(原生目标给出等价状态),多行列表由使用者用 `onOpen` 记下是哪一行。页面其余部分因透明遮挡层不响应悬停。
- C9 打开时在别处按下(左键或右键)只关闭菜单,这次按压不传下去,系统菜单也不弹;要在新位置打开得再右键一次。
- C10 打开时滚动页面,菜单留在原视口坐标(锚点固定在视口)。
- C11 关闭后焦点回到打开前持有焦点的元素;打开前焦点在页面主体上时回到触发区。永远不会落到那个隐藏的锚点上。用户点了别处的可聚焦元素时不抢回。
- C12 每次打开都用新的坐标,退场中再次右键:旧菜单不飞过去,按新位置重新进场。
- C13 `filter` 是 Web 专有(参数是 DOM 元素)。原生目标要限定范围时,把每一行各自包成一个 `ContextMenuTrigger`,同一个 `ContextMenu` 根共用一份内容。

## 边界

- 触屏:使用平台的上下文菜单手势(浏览器发出的 `contextmenu`,Android 长按会发,iOS Safari 不发);组件不自己做长按计时。
- RTL:`align="start"` 使菜单向指针左侧展开;其余同 `dropdown`。
- 禁用:整根 `disabled` 或触发区 `disabled` 时右键给系统。
- 快速连续右键:以最后一次为准,不残留节点。

## 验证

测试待建;名称前缀 `context-menu/`。行、子菜单、搜索的测试沿用 `dropdown/`。

| 细节 | 验证 |
|---|---|
| C1 C2 指针处定位、缩放容器内、边缘翻转 | `opens-at-pointer`、`flips-at-edges` |
| C3 宽度 | `width-prop` |
| C4 C5 放行系统菜单、嵌套 | `native-menu-for-editable-and-filtered`、`nested-innermost-wins` |
| C6 键盘打开 | `shift-f10-position` |
| C7 右键松手不激活 | `no-activate-on-release` |
| C8 打开态 | `data-open-while-open` |
| C9 外部按压只关闭 | `outside-press-only-closes` |
| C10 滚动不跟随 | `stays-on-scroll` |
| C11 焦点归还 | `focus-return` |
| C12 重开 | `reopen-at-new-point` |
| C13 多触发区共用内容 | `multiple-triggers` |
| RTL、减少动态效果 | `rtl-mirror`、`reduced-motion` |
