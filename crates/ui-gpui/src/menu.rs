//! 弹出菜单引擎:行、面板、高亮与焦点、键盘与 typeahead、子菜单与安全区、弹层与关闭途径。
//! 手感记录见 `components/dropdown/craft.md`。
//!
//! `Dropdown`、`ContextMenu`、`Select`、`Combobox`、`Autocomplete`、`CommandMenu` 共用:
//! - 锚点:[`popup`] 按一个矩形定位,在坐标处打开就传零尺寸矩形;
//! - 焦点:行取得真实焦点(roving);或焦点留在输入框,只移动高亮([`ListOptions::virtual_focus`]);
//! - 过滤:引擎只画传进来的行,过滤由调用方做。

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::input::{
    Enter, Escape, IndentInline, Input, InputAccessibility, InputEvent, InputState, MoveDown,
    MoveUp, OutdentInline,
};
use gpui_kit::base::{
    A11yDisabledExt as _, Align, LayoutDirection, POPUP_PRIORITY, Placement, Positioner,
    TestSupportExt as _, layer_priority,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Anchor, AnyElement, App, AppContext as _, BorderStyle, Bounds, Context, DispatchPhase, Div,
    ElementId, Entity, FocusHandle, Focusable as _, Global, Hsla, InteractiveElement as _,
    IntoElement, KeyBinding, KeyDownEvent, LineCap, LineJoin, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, PathBuilder, PathStyle, Pixels, Point,
    Role, ScrollHandle, SharedString, Stateful, StatefulInteractiveElement as _, StrokeOptions,
    Styled, Subscription, Task, Toggled, Window, canvas, deferred, div, fill, linear_color_stop,
    linear_gradient, outline, point, px, size,
};
use web_time::Instant;

use crate::glyphs::{Glyph, glyph};
use crate::icons::{Art, ColorIcon, MonoIcon, ZerxIcon};
use crate::kbd::{KbdGroup, KbdKeys};
use crate::primitives::{
    Group, Highlight, Indicator, Merge, PresenceSample, Reveal, Shift, Side, SpringValue,
    TextExt as _, TextRole, Tier, Weight, ease, presence, timed, wheel_area,
};
use crate::theme::{
    ActiveZx as _, POPUP_SHADOW, Radius, SurfaceExt as _, ZxSize, color, color_alpha,
    popup_level, scoped, surface_level,
};
use crate::tokens::{Curve, EASE_EXIT, Radii, Timing};

/// 弹层与常驻面板的默认宽度。
pub(crate) const WIDTH: f32 = 288.0;
/// 子菜单的默认宽度。
pub(crate) const SUB_WIDTH: f32 = 224.0;
/// 弹层与锚点的默认间距。
pub(crate) const SIDE_OFFSET: f32 = 6.0;
/// 子菜单的默认交叉轴偏移:首行与触发行齐平。
pub(crate) const SUB_ALIGN_OFFSET: f32 = -4.0;
const MAX_HEIGHT: f32 = 480.0;
const PADDING: f32 = 4.0;
const ROW_GAP: f32 = 2.0;
/// 键盘移动时目标行离上下边的距离,也是渐隐区的长度。
const SCROLL_PADDING: f32 = 32.0;
/// 以下是交互时限,不是动效时长。
const TYPEAHEAD_RESET: Duration = Duration::from_millis(500);
const SUB_OPEN_DELAY: Duration = Duration::from_millis(100);
/// 按住超过这么久后在某一行上松开才算拖选;更短的是一次普通点击。
const DRAG_SELECT_AFTER: Duration = Duration::from_millis(200);
const SAFE_IDLE: Duration = Duration::from_millis(40);
/// 安全区里指针慢于这个速度(px/ms)就认为停下来了。
const SAFE_SPEED: f32 = 0.1;

gpui_kit::actions!(
    zx_menu,
    [
        MenuUp,
        MenuDown,
        MenuLeft,
        MenuRight,
        MenuHome,
        MenuEnd,
        MenuEscape,
        MenuTab,
        MenuTabPrev
    ]
);

struct KeysBound;

impl Global for KeysBound {}

/// 按键绑在菜单自己的 key context 上,比 `Root` 的 Tab、`Dialog` 的 Escape 更深,所以菜单先处理。
fn bind_keys(cx: &mut App) {
    if cx.has_global::<KeysBound>() {
        return;
    }
    cx.set_global(KeysBound);
    let mut bindings = Vec::new();
    for context in ["ZxMenu", "ZxMenuInline"] {
        bindings.extend([
            KeyBinding::new("up", MenuUp, Some(context)),
            KeyBinding::new("down", MenuDown, Some(context)),
            KeyBinding::new("left", MenuLeft, Some(context)),
            KeyBinding::new("right", MenuRight, Some(context)),
            KeyBinding::new("home", MenuHome, Some(context)),
            KeyBinding::new("pageup", MenuHome, Some(context)),
            KeyBinding::new("end", MenuEnd, Some(context)),
            KeyBinding::new("pagedown", MenuEnd, Some(context)),
        ]);
    }
    bindings.extend([
        KeyBinding::new("escape", MenuEscape, Some("ZxMenu")),
        KeyBinding::new("tab", MenuTab, Some("ZxMenu")),
        KeyBinding::new("shift-tab", MenuTabPrev, Some("ZxMenu")),
    ]);
    cx.bind_keys(bindings);
}

/// 高亮走到首尾之后去哪。
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Ends {
    /// 首尾相接;有搜索框时回到搜索框。
    #[default]
    Auto,
    /// 停住。
    Clamp,
    /// 经过输入框:清掉高亮,再按从另一端进。
    Through,
}

/// 各组件对列表行为的选择;默认即下拉菜单。
#[derive(Clone, Copy, Default)]
pub(crate) struct ListOptions {
    /// 焦点留在输入框:行不可聚焦,高亮由输入框的按键移动。
    pub virtual_focus: bool,
    /// listbox / option 语义。
    pub listbox: bool,
    /// `virtual_focus` 时:行集合变化后高亮首行,否则没有高亮。
    pub auto_highlight: bool,
    pub ends: Ends,
    /// 选中不加粗。
    pub plain_weight: bool,
    /// 打开时停在已选行。
    pub initial_selected: bool,
    /// 弹层里也画键盘焦点环。
    pub ring: bool,
    /// 宽度随内容增长,给定宽度作最小值。
    pub fit: bool,
    /// 键盘移动时把目标行滚到中央,和高亮同速。
    pub center: bool,
    /// 指针离开列表后高亮留在原处。
    pub sticky: bool,
}

type Action = Rc<dyn Fn(&mut Window, &mut App)>;
pub(crate) type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
pub(crate) type QueryChange = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// 行的图标。单色图标与内置图标跟随行的文字颜色,高亮或选中时线宽从 1.5 变 2。
pub enum MenuIcon {
    Art(Art),
    Glyph(Glyph),
    Element(AnyElement),
}

impl MenuIcon {
    /// 任意元素;颜色由行的文字颜色传下去。
    pub fn element(element: impl IntoElement) -> Self {
        Self::Element(element.into_any_element())
    }
}

impl From<Art> for MenuIcon {
    fn from(art: Art) -> Self {
        Self::Art(art)
    }
}

impl From<MonoIcon> for MenuIcon {
    fn from(icon: MonoIcon) -> Self {
        Self::Art(icon.into())
    }
}

impl From<ColorIcon> for MenuIcon {
    fn from(icon: ColorIcon) -> Self {
        Self::Art(icon.into())
    }
}

impl From<Glyph> for MenuIcon {
    fn from(glyph: Glyph) -> Self {
        Self::Glyph(glyph)
    }
}

impl MenuIcon {
    /// 能复制的图标;任意元素只能画一次。
    pub(crate) fn copy(&self) -> Option<Self> {
        match self {
            Self::Art(art) => Some(Self::Art(*art)),
            Self::Glyph(glyph) => Some(Self::Glyph(*glyph)),
            Self::Element(_) => None,
        }
    }
}

/// 菜单里的一行。
pub struct MenuItem {
    pub(crate) value: SharedString,
    pub(crate) label: Option<SharedString>,
    pub(crate) icon: Option<MenuIcon>,
    checked: Option<bool>,
    on_select: Option<Action>,
    pub(crate) disabled: bool,
    destructive: bool,
    close_on_click: Option<bool>,
    leading: Option<AnyElement>,
    shortcut: Option<KbdKeys>,
    /// 代替行文字的内容。
    pub(crate) content: Option<AnyElement>,
    /// 标签后面的说明。
    pub(crate) description: Option<SharedString>,
    /// 行尾固定槽里的图标,只在高亮行露出。
    pub(crate) hint: Option<Glyph>,
    /// 选中只靠常驻底色和字重,不画勾。
    unmarked: bool,
    /// 给行元素再挂事件(拖动换序、组合键)。
    pub(crate) decorate: Option<Decorate>,
}

/// 见 [`MenuItem`] 的 `decorate`。
pub(crate) type Decorate = Rc<dyn Fn(Stateful<Div>) -> Stateful<Div>>;

impl MenuItem {
    /// `value` 在面板内唯一;没给 [`Self::label`] 时它就是行文字。
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: None,
            icon: None,
            checked: None,
            on_select: None,
            disabled: false,
            destructive: false,
            close_on_click: None,
            leading: None,
            shortcut: None,
            content: None,
            description: None,
            hint: None,
            unmarked: false,
            decorate: None,
        }
    }

    pub(crate) fn unmarked(mut self) -> Self {
        self.unmarked = true;
        self
    }

    /// 行文字,也用于 typeahead 和可访问名称。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<MenuIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 传了它(哪怕是 `false`)即为可选行:单选,在 `multiple` 面板里是复选。
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// 激活后是否关闭菜单。默认关闭,复选行默认不关。
    pub fn close_on_click(mut self, close: bool) -> Self {
        self.close_on_click = Some(close);
        self
    }

    /// 图标之前的控件(如拖动手柄),它上面的点击不触发行。
    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    /// 行尾的按键提示。只显示,绑定由使用者完成。
    pub fn shortcut(mut self, keys: impl Into<KbdKeys>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    fn text(&self) -> SharedString {
        self.label.clone().unwrap_or_else(|| self.value.clone())
    }
}

/// 子菜单:触发行与它的面板。
pub(crate) struct SubMenu {
    pub trigger: MenuItem,
    pub content: PanelSpec,
    pub side_offset: Pixels,
    pub align_offset: Pixels,
    pub width: Pixels,
    pub open: Option<bool>,
    pub default_open: bool,
    pub on_open_change: Option<OpenChange>,
}

/// 搜索框的配置。
pub(crate) struct SearchField {
    pub value: Option<SharedString>,
    pub default_value: SharedString,
    pub on_value_change: Option<QueryChange>,
    pub placeholder: SharedString,
    pub auto_focus: bool,
    pub clear_on_close: bool,
}

pub(crate) enum Entry {
    Item(MenuItem),
    Sub(Box<SubMenu>),
    Label(AnyElement),
    Separator,
    Search(SearchField),
    Empty(AnyElement),
    /// 一组行:可访问角色 group,`label` 是它的名称。
    Section {
        label: Option<SharedString>,
        entries: Vec<MenuEntry>,
    },
    /// 列表末尾原样画出的内容(状态行),排在空状态后面。
    Footer(AnyElement),
}

/// 面板里的一个子节点,由各部件转换而来。
pub struct MenuEntry(pub(crate) Entry);

impl From<MenuItem> for MenuEntry {
    fn from(item: MenuItem) -> Self {
        Self(Entry::Item(item))
    }
}

pub(crate) struct PanelSpec {
    pub entries: Vec<MenuEntry>,
    pub multiple: bool,
    pub list: ListOptions,
}

/// 面板的外框。
pub(crate) struct Frame {
    pub size: ZxSize,
    pub width: Pixels,
    pub max_height: Option<Pixels>,
    /// 面板所在表面的层级。
    pub substrate: u8,
    pub label: Option<SharedString>,
    /// 嵌在外层面板里的列表(command menu):不画表面,高度跟着内容走。
    pub bare: Option<Bare>,
}

#[derive(Clone, Copy)]
pub(crate) struct Bare {
    /// 列表下面接着页脚:画下沿分隔线。
    pub footer: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PanelKind {
    Inline,
    Popup,
    Sub,
}

/// 一个面板在菜单树里的位置。
#[derive(Clone)]
pub(crate) struct Link {
    /// 常驻面板为 `None`。
    pub menu: Option<Entity<MenuState>>,
    pub panel: Entity<PanelState>,
    /// 子菜单的父面板与触发行。
    pub parent: Option<(Rc<Link>, SharedString)>,
    pub kind: PanelKind,
}

impl Link {
    /// 弹层的根面板。
    pub(crate) fn root(menu: &Entity<MenuState>, cx: &App) -> Self {
        Self {
            menu: Some(menu.clone()),
            panel: menu.read(cx).root.clone(),
            parent: None,
            kind: PanelKind::Popup,
        }
    }

    /// 焦点不进面板:悬停打开的预览,或焦点留在输入框。
    fn keeps_focus(&self, cx: &App) -> bool {
        self.panel.read(cx).list.virtual_focus
            || self
                .menu
                .as_ref()
                .is_some_and(|menu| menu.read(cx).preview.is_some())
    }

    /// 移动高亮(焦点留在输入框的列表)。
    pub(crate) fn step(&self, movement: Move, window: &mut Window, cx: &mut App) {
        step(self, movement, window, cx);
    }

    /// 当前亮着的行。
    pub(crate) fn highlighted(&self, cx: &App) -> Option<SharedString> {
        let panel = self.panel.read(cx);
        let active = panel.group.as_ref()?.active(cx)?;
        panel.rows.get(active).map(|row| row.value.clone())
    }

    /// 执行亮着的行;没有时返回 `false`。
    pub(crate) fn activate_highlighted(&self, window: &mut Window, cx: &mut App) -> bool {
        let Some(index) = self
            .panel
            .read(cx)
            .group
            .as_ref()
            .and_then(|group| group.active(cx))
        else {
            return false;
        };
        activate(self, index, true, window, cx);
        true
    }

    /// 输入变了:高亮回到首行(`first`)或撤掉,滚回顶部。
    pub(crate) fn rest_cursor(&self, first: bool, cx: &mut App) {
        let (group, index, scroll) = {
            let panel = self.panel.read(cx);
            (
                panel.group.clone(),
                first
                    .then(|| panel.rows.iter().position(|row| !row.disabled))
                    .flatten(),
                panel.scroll.clone(),
            )
        };
        scroll.set_offset(Point::default());
        if let Some(group) = group {
            group.set_active(index, cx);
            self.panel.update(cx, |panel, cx| {
                panel.synced = index;
                panel.glide = None;
                cx.notify();
            });
        }
    }

    fn is_shown(&self, cx: &App) -> bool {
        self.menu.as_ref().is_none_or(|menu| {
            let state = menu.read(cx);
            state.shown && !state.closing
        })
    }
}

#[derive(Clone)]
struct SubControl {
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
}

/// 本帧一行的行为数据,事件处理从这里取。
#[derive(Clone)]
struct Row {
    value: SharedString,
    label: SharedString,
    disabled: bool,
    selected: bool,
    on_select: Option<Action>,
    close: bool,
    sub: Option<SubControl>,
}

struct Slot {
    focus: FocusHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Initial {
    First,
    Last,
    /// 没有任何行亮着。
    Nothing,
}

/// 按下 trigger 拖到行上松手的防误选:移动够远或按得够久才算。
#[derive(Clone, Copy)]
pub(crate) struct DragGuard {
    pub travel: Pixels,
    pub after: Duration,
}

struct SearchState {
    input: Entity<InputState>,
    placeholder: SharedString,
    on_value_change: Option<QueryChange>,
    clear_on_close: bool,
    hovered: bool,
    _subscription: Subscription,
}

/// 覆盖式滚动条。
#[derive(Clone, Copy)]
struct Bar {
    reveal: Reveal,
    offset: Pixels,
    scrolled: Option<Instant>,
    /// 拖动滑块时:按下处的指针纵坐标与滚动偏移。
    grab: Option<(Pixels, Pixels)>,
    over: bool,
}

/// 一个面板(根面板或子菜单)跨帧的状态。
pub(crate) struct PanelState {
    focus: FocusHandle,
    scroll: ScrollHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    /// 实际落在锚点的哪一侧。
    placement: Rc<Cell<Placement>>,
    rows: Vec<Row>,
    slots: HashMap<SharedString, Slot>,
    filled: bool,
    group: Option<Group>,
    /// 每次重新打开加一,高亮与选中背景从头开始。
    session: u64,
    initial: Option<Initial>,
    /// 上一次与焦点对齐过的高亮行。
    synced: Option<usize>,
    typeahead: Typeahead,
    subs: HashMap<SharedString, Entity<PanelState>>,
    open_sub: Option<SharedString>,
    sub_task: Option<Task<()>>,
    safe: Option<SafeArea>,
    over_trigger: bool,
    search: Option<SearchState>,
    /// 最后一次有结果时列表区域的高度。
    list_height: Rc<Cell<Pixels>>,
    bar: Option<Bar>,
    ring: Option<([SpringValue; 4], Reveal)>,
    list: ListOptions,
    /// 打开时要滚到的行,量到位置之后执行一次。
    reveal_row: Option<usize>,
    /// 滚动动画和它上一帧写下的偏移;对不上说明被别处滚过,动画作废。
    glide: Option<(SpringValue, Pixels)>,
    /// 嵌入列表的高度动画。
    height: Option<SpringValue>,
    _focus_out: Option<Subscription>,
}

impl PanelState {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            bounds: Rc::default(),
            placement: Rc::new(Cell::new(Placement::Bottom)),
            rows: Vec::new(),
            slots: HashMap::new(),
            filled: false,
            group: None,
            session: 0,
            initial: None,
            synced: None,
            typeahead: Typeahead::default(),
            subs: HashMap::new(),
            open_sub: None,
            sub_task: None,
            safe: None,
            over_trigger: false,
            search: None,
            list_height: Rc::default(),
            bar: None,
            ring: None,
            list: ListOptions::default(),
            reveal_row: None,
            glide: None,
            height: None,
            _focus_out: None,
        }
    }

    /// 嵌入的列表:第一次画出时按 `initial` 放高亮。
    pub(crate) fn embedded(initial: Initial, cx: &mut Context<Self>) -> Self {
        let mut this = Self::new(cx);
        this.initial = Some(initial);
        this
    }

    /// 常驻面板:焦点离开后高亮和焦点环消失。
    pub(crate) fn inline(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut this = Self::new(cx);
        let panel = cx.entity().downgrade();
        this._focus_out = Some(window.on_focus_out(&this.focus, cx, move |_, _, cx| {
            panel
                .update(cx, |panel, cx| {
                    panel.synced = None;
                    if let Some(group) = panel.group.clone() {
                        group.set_active(None, cx);
                    }
                    cx.notify();
                })
                .ok();
        }));
        this
    }

    /// 新的一次打开:除了搜索框,一切从头开始。
    fn reset(&mut self) {
        self.session += 1;
        self.filled = false;
        self.rows.clear();
        self.slots.clear();
        self.group = None;
        self.synced = None;
        self.typeahead.clear();
        self.subs.clear();
        self.open_sub = None;
        self.sub_task = None;
        self.safe = None;
        self.bar = None;
        self.scroll.set_offset(Point::default());
        self.list_height.set(px(0.));
        self.reveal_row = None;
        self.glide = None;
        self.height = None;
    }

    fn focused_index(&self, window: &Window) -> Option<usize> {
        self.rows.iter().position(|row| {
            self.slots
                .get(&row.value)
                .is_some_and(|slot| slot.focus.is_focused(window))
        })
    }

    fn position(&self, value: &str) -> Option<usize> {
        self.rows.iter().position(|row| row.value == value)
    }

    /// 打开着的子菜单(受控值优先)。
    fn open_sub_value(&self) -> Option<SharedString> {
        self.rows
            .iter()
            .filter_map(|row| {
                let sub = row.sub.as_ref()?;
                sub.open
                    .unwrap_or_else(|| self.open_sub.as_ref() == Some(&row.value))
                    .then(|| row.value.clone())
            })
            .last()
    }

    fn set_query(&mut self, query: &str, window: &mut Window, cx: &mut App) {
        let Some(search) = &self.search else {
            return;
        };
        search.input.update(cx, |input, cx| {
            if input.value() != query {
                input.set_value(query.to_owned(), window, cx);
            }
        });
    }

    /// 关闭后清空查询(`clear_on_close`),重开是完整列表。
    fn clear_query(&mut self, window: &mut Window, cx: &mut App) {
        let Some(search) = &self.search else {
            return;
        };
        if !search.clear_on_close || search.input.read(cx).value().is_empty() {
            return;
        }
        let handler = search.on_value_change.clone();
        self.set_query("", window, cx);
        if let Some(handler) = handler {
            window.defer(cx, move |window, cx| handler("", window, cx));
        }
    }
}

/// 一次弹出菜单的状态。
pub(crate) struct MenuState {
    /// 非受控时的开合。
    open: bool,
    /// 上一帧实际的开合。
    pub shown: bool,
    /// 已经请求关闭、还没重新渲染。
    closing: bool,
    mounted: bool,
    pub controlled: Option<bool>,
    pub on_open_change: Option<OpenChange>,
    pub disabled: bool,
    /// trigger 与弹层的外层焦点范围,焦点离开它就关闭。
    pub scope: FocusHandle,
    pub trigger: FocusHandle,
    pub trigger_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub root: Entity<PanelState>,
    /// 悬停打开的时间;点击固定后清掉。
    pub preview: Option<Instant>,
    /// 在 trigger 上按下的时间。
    press: Option<Instant>,
    initial: Option<Initial>,
    /// 不是用键盘打开时高亮放在哪。
    pub rest: Initial,
    hover_task: Option<Task<()>>,
    close_task: Option<Task<()>>,
    safe: Option<SafeArea>,
    over_trigger: bool,
    /// 悬停预览不拿焦点,`Escape` 只能全局截。
    escape: Option<Subscription>,
    /// 焦点留在输入框:关闭时只有焦点在面板里才收回。
    pub virtual_focus: bool,
    /// 点外部关闭时焦点回 `trigger`,而不是交出去。
    pub restore_on_outside: bool,
    pub drag_guard: Option<DragGuard>,
    /// 按下后指针纵向累计移动。
    travel: Pixels,
    pointer_y: Pixels,
    _focus_out: Subscription,
}

impl MenuState {
    pub(crate) fn new(default_open: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let scope = cx.focus_handle();
        let menu = cx.entity().downgrade();
        let focus_out = window.on_focus_out(&scope, cx, move |_, window, cx| {
            if let Some(menu) = menu.upgrade()
                && menu.read(cx).preview.is_none()
            {
                close(&menu, CloseReason::FocusOut, window, cx);
            }
        });
        Self {
            open: default_open,
            shown: false,
            closing: false,
            mounted: false,
            controlled: None,
            on_open_change: None,
            disabled: false,
            scope,
            trigger: cx.focus_handle().tab_stop(true),
            trigger_bounds: Rc::default(),
            root: cx.new(PanelState::new),
            preview: None,
            press: None,
            initial: Some(Initial::First),
            rest: Initial::First,
            hover_task: None,
            close_task: None,
            safe: None,
            over_trigger: false,
            escape: None,
            virtual_focus: false,
            restore_on_outside: false,
            drag_guard: None,
            travel: px(0.),
            pointer_y: px(0.),
            _focus_out: focus_out,
        }
    }

    /// 下一次打开时高亮放在哪。
    pub(crate) fn open_at(&mut self, initial: Initial) {
        self.initial = Some(initial);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CloseReason {
    Select,
    Escape,
    Outside,
    FocusOut,
    /// 在 trigger 之外松开拖选,或再按一次 trigger。
    Release,
    Tab {
        back: bool,
    },
    Hover,
}

pub(crate) fn close(menu: &Entity<MenuState>, reason: CloseReason, window: &mut Window, cx: &mut App) {
    let restore = menu.read(cx).restore_on_outside;
    let Some((on_change, scope, trigger)) = menu.update(cx, |state, cx| {
        if !state.shown || state.closing {
            return None;
        }
        state.closing = true;
        if state.controlled.is_none() {
            state.open = false;
        }
        state.press = None;
        state.hover_task = None;
        state.close_task = None;
        state.safe = None;
        state.escape = None;
        cx.notify();
        Some((
            state.on_open_change.clone(),
            state.scope.clone(),
            state.trigger.clone(),
        ))
    }) else {
        return;
    };
    match reason {
        CloseReason::Select | CloseReason::Escape | CloseReason::Release => {
            if scope.contains_focused(window, cx) {
                window.focus(&trigger, cx);
            }
        }
        CloseReason::Tab { back } => {
            window.focus(&trigger, cx);
            if back {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
        }
        CloseReason::Outside if restore => window.focus(&trigger, cx),
        // 焦点留在用户去的地方。
        CloseReason::Outside => window.blur(cx),
        CloseReason::FocusOut | CloseReason::Hover => {}
    }
    if let Some(handler) = on_change {
        handler(false, window, cx);
    }
}

/// 打开菜单。`preview` 是悬停预览:不移动焦点,没有遮挡层。
pub(crate) fn open(
    menu: &Entity<MenuState>,
    initial: Initial,
    preview: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(on_change) = menu.update(cx, |state, cx| {
        if state.disabled {
            return None;
        }
        state.hover_task = None;
        state.preview = preview.then(|| cx.background_executor().now());
        // 悬停打开时指针正停在 trigger 上,离开时要能进安全区。
        state.over_trigger = preview;
        state.safe = None;
        state.escape = preview.then(|| {
            let menu = cx.entity().downgrade();
            cx.intercept_keystrokes(move |event, window, cx| {
                if event.keystroke.key == "escape"
                    && let Some(menu) = menu.upgrade()
                {
                    cx.stop_propagation();
                    close(&menu, CloseReason::Hover, window, cx);
                }
            })
        });
        state.initial = (!preview).then_some(initial);
        if state.controlled.is_none() {
            state.open = true;
        }
        state.closing = false;
        cx.notify();
        Some((!state.shown).then(|| state.on_open_change.clone()).flatten())
    }) else {
        return;
    };
    if let Some(handler) = on_change {
        handler(true, window, cx);
    }
}

/// 悬停预览被点击或按键固定为普通打开。
fn pin(menu: &Entity<MenuState>, initial: Initial, cx: &mut App) {
    menu.update(cx, |state, cx| {
        state.preview = None;
        state.safe = None;
        state.close_task = None;
        state.escape = None;
        state.initial = Some(initial);
        cx.notify();
    });
}

/// 渲染开头调用:对齐开合状态,返回弹层的进退场。
pub(crate) fn reconcile(menu: &Entity<MenuState>, window: &mut Window, cx: &mut App) -> PresenceSample {
    let shown = {
        let state = menu.read(cx);
        !state.disabled && state.controlled.unwrap_or(state.open)
    };
    let sample = presence(
        ("zx-menu-presence", menu.entity_id()),
        shown,
        Tier::Fast,
        window,
        cx,
    );
    let (root, scope, trigger) = {
        let state = menu.read(cx);
        (state.root.clone(), state.scope.clone(), state.trigger.clone())
    };
    let (was_shown, was_mounted) = {
        let state = menu.read(cx);
        (state.shown, state.mounted)
    };
    if shown && !was_shown {
        let preview = menu.read(cx).preview.is_some();
        let initial = menu.update(cx, |state, _| state.initial.take());
        root.update(cx, |panel, cx| {
            if was_mounted {
                // 退场途中重新打开:面板从当前状态继续,查询按新的一次打开清空。
                panel.clear_query(window, cx);
                if let Some(group) = panel.group.clone() {
                    group.set_locked(false, cx);
                }
                panel.synced = None;
            } else {
                panel.reset();
            }
            panel.initial = if preview {
                None
            } else {
                initial
            };
        });
    }
    if !shown && was_shown {
        // 高亮停在原处随面板淡出。
        if let Some(group) = root.read(cx).group.clone() {
            group.set_locked(true, cx);
        }
        // 焦点留在输入框的菜单,字段里的其他按钮可以拿焦点。
        let lost = if menu.read(cx).virtual_focus {
            root.read(cx).focus.contains_focused(window, cx)
        } else {
            scope.contains_focused(window, cx)
        };
        if lost && !trigger.is_focused(window) {
            window.focus(&trigger, cx);
        }
    }
    if was_mounted && !sample.mounted && !shown {
        root.update(cx, |panel, cx| {
            panel.clear_query(window, cx);
            panel.reset();
        });
    }
    menu.update(cx, |state, _| {
        state.shown = shown;
        state.mounted = sample.mounted;
        state.closing = false;
        if !shown {
            state.initial = Some(state.rest);
            state.preview = None;
            state.safe = None;
            state.escape = None;
        }
    });
    sample
}

/// 在 `window` 上延后执行;丢掉返回的任务即取消。
pub(crate) fn after(
    delay: Duration,
    window: &mut Window,
    cx: &mut App,
    f: impl FnOnce(&mut Window, &mut App) + 'static,
) -> Task<()> {
    window.spawn(cx, async move |cx| {
        cx.background_executor().timer(delay).await;
        cx.update(f).ok();
    })
}

/// trigger 的交互选项。
#[derive(Clone, Copy)]
pub(crate) struct TriggerOptions {
    pub open_on_hover: bool,
    pub delay: Duration,
    pub close_delay: Duration,
}

/// 给 trigger 加上按下即开、悬停打开、键盘打开和拖选。返回的元素贴着 `child` 的大小。
pub(crate) fn trigger_area(
    menu: &Entity<MenuState>,
    child: AnyElement,
    options: TriggerOptions,
    cx: &App,
) -> Div {
    let bounds = menu.read(cx).trigger_bounds.clone();
    let inner = div()
        .id(("zx-menu-trigger", menu.entity_id()))
        .relative()
        .flex()
        .on_mouse_down(MouseButton::Left, {
            let menu = menu.clone();
            move |_: &MouseDownEvent, window, cx| {
                let (disabled, shown, preview) = {
                    let state = menu.read(cx);
                    (state.disabled, state.shown, state.preview.is_some())
                };
                if disabled {
                    return;
                }
                if preview {
                    pin(&menu, Initial::First, cx);
                } else if shown {
                    // 打开时遮挡层盖着 trigger,走到这里只可能是还没画出遮挡层。
                    close(&menu, CloseReason::Release, window, cx);
                    return;
                } else {
                    open(&menu, Initial::First, false, window, cx);
                }
                // 触屏不支持按下拖选。
                if !window.last_input_was_touch() {
                    let at = window.mouse_position().y;
                    menu.update(cx, |state, cx| {
                        state.press = Some(cx.background_executor().now());
                        state.travel = px(0.);
                        state.pointer_y = at;
                    });
                }
            }
        })
        .on_mouse_move({
            let menu = menu.clone();
            move |_: &MouseMoveEvent, window, cx| {
                let state = menu.read(cx);
                if !options.open_on_hover
                    || state.shown
                    || state.disabled
                    || window.last_input_was_touch()
                {
                    return;
                }
                // 指针静止满 `delay` 才打开,每次移动重新计时。
                let task = after(options.delay, window, cx, {
                    let menu = menu.clone();
                    move |window, cx| open(&menu, Initial::First, true, window, cx)
                });
                menu.update(cx, |state, _| state.hover_task = Some(task));
            }
        })
        .on_hover({
            let menu = menu.clone();
            move |hovered: &bool, _, cx| {
                if !hovered {
                    menu.update(cx, |state, _| state.hover_task = None);
                }
            }
        })
        .child(child)
        .child(
            canvas(
                move |rect, window, _| {
                    if bounds.replace(rect) != rect {
                        // 弹层按上一帧的锚点定位,锚点动了就再画一帧。
                        window.request_animation_frame();
                    }
                },
                {
                    let menu = menu.clone();
                    move |_, _, window, _| track_trigger(&menu, options.close_delay, window)
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );
    let scope = menu.read(cx).scope.clone();
    div()
        .flex()
        .track_focus(&scope)
        .on_key_down({
            let menu = menu.clone();
            move |event: &KeyDownEvent, window, cx| {
                let (focused, shown, preview, disabled) = {
                    let state = menu.read(cx);
                    (
                        state.trigger.is_focused(window) || state.scope.is_focused(window),
                        state.shown,
                        state.preview.is_some(),
                        state.disabled,
                    )
                };
                if !focused || disabled || event.keystroke.modifiers.modified() {
                    return;
                }
                let initial = match event.keystroke.key.as_str() {
                    "down" | "enter" | "space" => Initial::First,
                    "up" => Initial::Last,
                    _ => return,
                };
                if preview {
                    pin(&menu, initial, cx);
                } else if !shown {
                    open(&menu, initial, false, window, cx);
                } else {
                    return;
                }
                cx.stop_propagation();
            }
        })
        .child(inner)
}

/// 挂在窗口上的指针监听:拖选的松手,以及悬停预览的安全区。
fn track_trigger(menu: &Entity<MenuState>, close_delay: Duration, window: &mut Window) {
    window.on_mouse_event({
        let menu = menu.clone();
        move |event: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            let Some(at) = menu.update(cx, |state, _| state.press.take()) else {
                return;
            };
            let (shown, trigger, root) = {
                let state = menu.read(cx);
                (state.shown, state.trigger_bounds.get(), state.root.clone())
            };
            if !shown {
                return;
            }
            let held = cx.background_executor().now().duration_since(at);
            let mut links = vec![Link {
                menu: Some(menu.clone()),
                panel: root,
                parent: None,
                kind: PanelKind::Popup,
            }];
            while let Some(link) = links.last() {
                let panel = link.panel.read(cx);
                let Some((value, child)) = panel
                    .open_sub_value()
                    .and_then(|value| Some((value.clone(), panel.subs.get(&value)?.clone())))
                else {
                    break;
                };
                links.push(Link {
                    menu: Some(menu.clone()),
                    panel: child,
                    parent: Some((Rc::new(link.clone()), value)),
                    kind: PanelKind::Sub,
                });
            }
            let position = event.position;
            let over = links
                .iter()
                .rev()
                .find(|link| link.panel.read(cx).bounds.get().contains(&position));
            let (guard, travel) = {
                let state = menu.read(cx);
                (state.drag_guard, state.travel)
            };
            match over {
                Some(link)
                    if held > guard.map_or(DRAG_SELECT_AFTER, |guard| guard.after)
                        || guard.is_some_and(|guard| travel >= guard.travel) =>
                {
                    let panel = link.panel.read(cx);
                    let index = panel.rows.iter().position(|row| {
                        panel
                            .slots
                            .get(&row.value)
                            .is_some_and(|slot| slot.bounds.get().contains(&position))
                    });
                    // 有防误选时,已选行只认按住时长。
                    if let Some(index) = index
                        && guard.is_none_or(|guard| held > guard.after || !panel.rows[index].selected)
                    {
                        activate(link, index, false, window, cx);
                    }
                }
                Some(_) => {}
                None if !trigger.contains(&position) => {
                    close(&menu, CloseReason::Release, window, cx);
                }
                None => {}
            }
        }
    });
    window.on_mouse_event({
        let menu = menu.clone();
        move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            if menu.read(cx).press.is_some() {
                let y = event.position.y;
                menu.update(cx, |state, _| {
                    state.travel += (y - state.pointer_y).abs();
                    state.pointer_y = y;
                });
            }
            if menu.read(cx).preview.is_none() {
                return;
            }
            track_preview(&menu, event.position, close_delay, window, cx);
        }
    });
}

/// 悬停预览:指针离开 trigger 与菜单后关闭,斜着移向面板时由安全区保护。
fn track_preview(
    menu: &Entity<MenuState>,
    position: Point<Pixels>,
    close_delay: Duration,
    window: &mut Window,
    cx: &mut App,
) {
    let (trigger, root, shown) = {
        let state = menu.read(cx);
        (state.trigger_bounds.get(), state.root.clone(), state.shown)
    };
    if !shown {
        return;
    }
    let (popup, side, child_open) = {
        let panel = root.read(cx);
        (
            panel.bounds.get(),
            panel.placement.get(),
            panel.open_sub_value().is_some(),
        )
    };
    let now = cx.background_executor().now();
    let verdict = menu.update(cx, |state, _| {
        if trigger.contains(&position) {
            state.over_trigger = true;
            state.safe = None;
            return Verdict::Keep;
        }
        if state.safe.is_none() {
            if popup.contains(&position) {
                return Verdict::Keep;
            }
            if !state.over_trigger {
                return Verdict::Close;
            }
            state.over_trigger = false;
            state.safe = Some(SafeArea::new(position, now));
        }
        match &mut state.safe {
            Some(safe) => safe.judge(side, trigger, popup, position, now, child_open),
            None => Verdict::Keep,
        }
    });
    match verdict {
        Verdict::Keep => menu.update(cx, |state, _| state.close_task = None),
        Verdict::Close if close_delay.is_zero() => close(menu, CloseReason::Hover, window, cx),
        Verdict::Close | Verdict::Arm => {
            let delay = if verdict == Verdict::Arm {
                SAFE_IDLE
            } else {
                close_delay
            };
            // 已经在等 `close_delay` 时不重新计时;安全区的停顿计时每次移动重置。
            if verdict == Verdict::Close && menu.read(cx).close_task.is_some() {
                return;
            }
            let task = after(delay, window, cx, {
                let menu = menu.clone();
                move |window, cx| close(&menu, CloseReason::Hover, window, cx)
            });
            menu.update(cx, |state, _| state.close_task = Some(task));
        }
    }
}

/// 激活一行:点击、缝隙点击、拖选松手都走这里。
fn activate(link: &Link, index: usize, keyboard: bool, window: &mut Window, cx: &mut App) {
    let (row, blocked) = {
        let panel = link.panel.read(cx);
        let Some(row) = panel.rows.get(index).cloned() else {
            return;
        };
        // 安全区生效期间同级的其他行不响应指针。
        let blocked = !keyboard
            && panel.safe.is_some()
            && panel.open_sub_value().is_some_and(|open| open != row.value);
        (row, blocked)
    };
    if row.disabled || blocked || !link.is_shown(cx) {
        return;
    }
    if let Some(menu) = &link.menu {
        // 悬停打开后 200ms 内的松手不选任何行。
        if menu
            .read(cx)
            .preview
            .is_some_and(|at| cx.background_executor().now().duration_since(at) < DRAG_SELECT_AFTER)
        {
            return;
        }
    }
    if row.sub.is_some() {
        open_sub(link, &row.value, keyboard, window, cx);
        return;
    }
    if let Some(handler) = &row.on_select {
        handler(window, cx);
    }
    if row.close
        && let Some(menu) = &link.menu
    {
        close(menu, CloseReason::Select, window, cx);
    }
}

/// 打开 `value` 行的子菜单。`keyboard` 时焦点进子菜单第一行。
fn open_sub(link: &Link, value: &SharedString, keyboard: bool, window: &mut Window, cx: &mut App) {
    let (control, already) = {
        let panel = link.panel.read(cx);
        let Some(index) = panel.position(value) else {
            return;
        };
        let row = &panel.rows[index];
        if row.disabled {
            return;
        }
        (
            row.sub.clone(),
            panel.open_sub_value().as_ref() == Some(value),
        )
    };
    let Some(control) = control else {
        return;
    };
    // 指针停在触发行上打开时,斜着离开要能进安全区。
    let resting = !keyboard
        && link
            .panel
            .read(cx)
            .slots
            .get(value)
            .is_some_and(|slot| slot.bounds.get().contains(&window.mouse_position()));
    let child = sub_state(link, value, !already, cx);
    if keyboard {
        child.update(cx, |child, cx| {
            child.initial = Some(Initial::First);
            cx.notify();
        });
    }
    link.panel.update(cx, |panel, cx| {
        panel.sub_task = None;
        panel.safe = None;
        panel.over_trigger = resting;
        if control.open.is_none() {
            panel.open_sub = Some(value.clone());
        }
        cx.notify();
    });
    if !already && let Some(handler) = control.on_open_change {
        handler(true, window, cx);
    }
}

/// 子菜单的状态;`fresh` 且上一次的已经收起时换一份新的。
fn sub_state(link: &Link, value: &SharedString, fresh: bool, cx: &mut App) -> Entity<PanelState> {
    let existing = link.panel.read(cx).subs.get(value).cloned();
    if let Some(child) = existing
        && (!fresh || !child.read(cx).filled)
    {
        return child;
    }
    let child = cx.new(PanelState::new);
    link.panel
        .update(cx, |panel, _| panel.subs.insert(value.clone(), child.clone()));
    child
}

fn close_sub(link: &Link, value: &SharedString, window: &mut Window, cx: &mut App) {
    let (control, child, trigger_focus, group, index) = {
        let panel = link.panel.read(cx);
        let Some(index) = panel.position(value) else {
            return;
        };
        (
            panel.rows[index].sub.clone(),
            panel.subs.get(value).cloned(),
            panel.slots.get(value).map(|slot| slot.focus.clone()),
            panel.group.clone(),
            index,
        )
    };
    let Some(control) = control else {
        return;
    };
    let focus_inside = child
        .as_ref()
        .is_some_and(|child| child.read(cx).focus.contains_focused(window, cx));
    link.panel.update(cx, |panel, cx| {
        panel.sub_task = None;
        panel.safe = None;
        panel.over_trigger = false;
        if panel.open_sub.as_ref() == Some(value) {
            panel.open_sub = None;
        }
        cx.notify();
    });
    if let Some(group) = group {
        group.set_locked(false, cx);
        if focus_inside {
            // 焦点在子菜单里:交还触发行,高亮跟着焦点。
            group.set_active(Some(index), cx);
            link.panel.update(cx, |panel, _| panel.synced = Some(index));
        }
    }
    if focus_inside && let Some(focus) = trigger_focus {
        window.focus(&focus, cx);
    }
    if let Some(handler) = control.on_open_change {
        handler(false, window, cx);
    }
}

/// 父面板里的指针监听:子菜单打开期间判断安全区。
fn track_sub(link: &Link, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
    let (value, trigger, child, group, index) = {
        let panel = link.panel.read(cx);
        let Some(value) = panel.open_sub_value() else {
            return;
        };
        let (Some(slot), Some(child), Some(index)) = (
            panel.slots.get(&value),
            panel.subs.get(&value),
            panel.position(&value),
        ) else {
            return;
        };
        (
            value.clone(),
            slot.bounds.get(),
            child.clone(),
            panel.group.clone(),
            index,
        )
    };
    let Some(group) = group else {
        return;
    };
    let (popup, side, child_open) = {
        let child = child.read(cx);
        (
            child.bounds.get(),
            child.placement.get(),
            child.open_sub_value().is_some(),
        )
    };
    let now = cx.background_executor().now();
    let verdict = link.panel.update(cx, |panel, _| {
        if trigger.contains(&position) {
            panel.over_trigger = true;
            panel.safe = None;
            panel.sub_task = None;
            return None;
        }
        if panel.safe.is_none() {
            if !panel.over_trigger {
                return None;
            }
            panel.over_trigger = false;
            panel.safe = Some(SafeArea::new(position, now));
        }
        panel
            .safe
            .as_mut()
            .map(|safe| safe.judge(side, trigger, popup, position, now, child_open))
    });
    match verdict {
        None => group.set_locked(false, cx),
        Some(Verdict::Close) => close_sub(link, &value, window, cx),
        Some(verdict) => {
            // 高亮锁在触发行上,指针真正离开安全区后才换行。
            if group.active(cx) != Some(index) {
                group.set_active(Some(index), cx);
                link.panel.update(cx, |panel, _| panel.synced = Some(index));
            }
            group.set_locked(true, cx);
            let task = (verdict == Verdict::Arm).then(|| {
                let link = link.clone();
                after(SAFE_IDLE, window, cx, move |window, cx| {
                    close_sub(&link, &value, window, cx);
                })
            });
            link.panel.update(cx, |panel, _| panel.sub_task = task);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Verdict {
    Keep,
    /// 在安全区里但还没进面板:停下来就关闭。
    Arm,
    Close,
}

/// 指针离开触发元素后斜着移向面板的判定。坐标换算到"面板在 +x 方向"上计算。
struct SafeArea {
    origin: Point<Pixels>,
    last: Point<Pixels>,
    at: Instant,
    landed: bool,
}

/// 朝面板方向为第一轴。
fn orient(side: Placement, p: Point<Pixels>) -> (f32, f32) {
    let (x, y) = (f32::from(p.x), f32::from(p.y));
    match side {
        Placement::Right => (x, y),
        Placement::Left => (-x, y),
        Placement::Bottom => (y, x),
        Placement::Top => (-y, x),
    }
}

/// (近边, 远边, 上, 下)。
fn orient_box(side: Placement, bounds: Bounds<Pixels>) -> (f32, f32, f32, f32) {
    let a = orient(side, bounds.origin);
    let b = orient(side, bounds.bottom_right());
    (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1))
}

fn inside_polygon(points: &[(f32, f32)], p: (f32, f32)) -> bool {
    let mut inside = false;
    let mut previous = points[points.len() - 1];
    for &current in points {
        if (current.1 > p.1) != (previous.1 > p.1)
            && p.0
                < (previous.0 - current.0) * (p.1 - current.1) / (previous.1 - current.1)
                    + current.0
        {
            inside = !inside;
        }
        previous = current;
    }
    inside
}

impl SafeArea {
    fn new(origin: Point<Pixels>, now: Instant) -> Self {
        Self {
            origin,
            last: origin,
            at: now,
            landed: false,
        }
    }

    /// 调用方已经排除了指针在触发元素内的情况。
    fn judge(
        &mut self,
        side: Placement,
        trigger: Bounds<Pixels>,
        popup: Bounds<Pixels>,
        position: Point<Pixels>,
        now: Instant,
        child_open: bool,
    ) -> Verdict {
        if popup.contains(&position) {
            self.landed = true;
            return Verdict::Keep;
        }
        if child_open {
            return Verdict::Keep;
        }
        let from = orient_box(side, trigger);
        let to = orient_box(side, popup);
        let a = orient(side, self.origin);
        let p = orient(side, position);
        // 从背向面板的一侧离开。
        if a.0 <= from.0 + 1.0 {
            return Verdict::Close;
        }
        // 两个面板之间的窄带。
        let (from_height, to_height) = (from.3 - from.2, to.3 - to.2);
        let short = if to_height < from_height { to } else { from };
        if p.0 >= from.1 - 1.0 && p.0 <= to.0 + 1.0 && p.1 >= short.2 && p.1 <= short.3 {
            return Verdict::Keep;
        }
        if self.landed {
            return Verdict::Close;
        }
        let elapsed = now.saturating_duration_since(self.at).as_secs_f32() * 1000.0;
        let travelled = orient(side, self.last);
        let travelled = (p.0 - travelled.0).hypot(p.1 - travelled.1);
        self.last = position;
        self.at = now;
        if elapsed > 0.0 && travelled / elapsed < SAFE_SPEED {
            return Verdict::Close;
        }
        let taller = to_height > from_height;
        let spread = if taller { 0.25 } else { 2.0 };
        let below = a.1 > (to.2 + to.3) / 2.0;
        let near = to.0 + 0.5;
        let polygon = [
            (a.0 - 0.5, a.1 + if taller || below { spread } else { -spread }),
            (a.0 - 0.5, a.1 - if taller || !below { spread } else { -spread }),
            (if !taller && !below { to.1 } else { near }, to.2),
            (if !taller && below { to.1 } else { near }, to.3),
        ];
        if inside_polygon(&polygon, p) {
            Verdict::Arm
        } else {
            Verdict::Close
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Move {
    Next,
    Previous,
    First,
    Last,
}

/// 把焦点和高亮移到某一行,并滚进可视区。
fn focus_row(link: &Link, index: usize, window: &mut Window, cx: &mut App) {
    let (handle, bounds, group, scroll, list) = {
        let panel = link.panel.read(cx);
        let Some(slot) = panel.rows.get(index).and_then(|row| panel.slots.get(&row.value)) else {
            return;
        };
        (
            slot.focus.clone(),
            slot.bounds.get(),
            panel.group.clone(),
            panel.scroll.clone(),
            panel.list,
        )
    };
    if let Some(group) = group {
        group.set_active(Some(index), cx);
    }
    link.panel.update(cx, |panel, cx| {
        panel.synced = Some(index);
        cx.notify();
    });
    if !list.virtual_focus {
        window.focus(&handle, cx);
    }
    if list.center {
        // 移到第一行时直接回顶,分组标题一起露出来。
        if index == 0 {
            scroll.set_offset(Point::default());
            link.panel.update(cx, |panel, _| panel.glide = None);
        } else if let Some(target) = centered_offset(&scroll, bounds) {
            let from = scroll.offset().y;
            link.panel.update(cx, |panel, cx| {
                let (mut spring, _) = panel
                    .glide
                    .filter(|(_, at)| *at == from)
                    .unwrap_or_else(|| (SpringValue::pixels(from.into(), Tier::Fast, cx), from));
                spring.set_target(target.into(), cx);
                panel.glide = Some((spring, from));
            });
        }
    } else {
        scroll_into_view(&scroll, bounds);
    }
}

/// 让 `row` 落在可视区中央的滚动偏移;内容不够滚时为 `None`。
fn centered_offset(scroll: &ScrollHandle, row: Bounds<Pixels>) -> Option<Pixels> {
    let view = scroll.bounds();
    let max = scroll.max_offset().y;
    if row.size.height == px(0.) || max <= px(0.) {
        return None;
    }
    let offset = scroll.offset().y + (view.center().y - row.center().y);
    Some(offset.min(px(0.)).max(-max))
}

/// 就近对齐,并停在渐隐区之外。
fn scroll_into_view(scroll: &ScrollHandle, row: Bounds<Pixels>) {
    let view = scroll.bounds();
    let max = scroll.max_offset().y;
    if row.size.height == px(0.) || max <= px(0.) {
        return;
    }
    let pad = px(SCROLL_PADDING);
    let mut offset = scroll.offset();
    if row.top() - pad < view.top() {
        offset.y += view.top() - (row.top() - pad);
    } else if row.bottom() + pad > view.bottom() {
        offset.y -= row.bottom() + pad - view.bottom();
    }
    offset.y = offset.y.min(px(0.)).max(-max);
    scroll.set_offset(offset);
}

/// 焦点回到搜索框。
fn focus_search(link: &Link, window: &mut Window, cx: &mut App) {
    let (input, group) = {
        let panel = link.panel.read(cx);
        let Some(search) = &panel.search else {
            return;
        };
        (search.input.clone(), panel.group.clone())
    };
    if let Some(group) = group {
        group.set_active(None, cx);
    }
    link.panel.update(cx, |panel, cx| {
        panel.synced = None;
        cx.notify();
    });
    input.update(cx, |input, cx| input.focus(window, cx));
}

fn step(link: &Link, movement: Move, window: &mut Window, cx: &mut App) {
    let (target, searching, open_sub, ends) = {
        let panel = link.panel.read(cx);
        let ends = panel.list.ends;
        let wraps = panel.search.is_none() && ends == Ends::Auto;
        let current = panel
            .focused_index(window)
            .or_else(|| panel.group.as_ref().and_then(|group| group.active(cx)));
        let mut enabled = panel
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| !row.disabled)
            .map(|(i, _)| i);
        let target = match movement {
            Move::First => enabled.next(),
            Move::Last => enabled.next_back(),
            Move::Next => match current {
                Some(current) => enabled.clone().find(|&i| i > current).or_else(|| {
                    // 搜索菜单里末行再往下回到输入框,否则首尾相接。
                    wraps.then(|| enabled.next()).flatten()
                }),
                None => enabled.next(),
            },
            Move::Previous => match current {
                Some(current) => enabled.clone().rfind(|&i| i < current).or_else(|| {
                    wraps.then(|| enabled.next_back()).flatten()
                }),
                None => enabled.next_back(),
            },
        };
        (target, panel.search.is_some(), panel.open_sub_value(), ends)
    };
    if let Some(open) = open_sub {
        let position = link.panel.read(cx).position(&open);
        if target != position {
            close_sub(link, &open, window, cx);
        }
    }
    match target {
        Some(index) => focus_row(link, index, window, cx),
        None if searching => {
            link.panel.read(cx).scroll.set_offset(Point::default());
            focus_search(link, window, cx);
        }
        // 经过输入框:这一站没有高亮。
        None if ends == Ends::Through => link.rest_cursor(false, cx),
        None => {}
    }
}

/// `→`(RTL 下 `←`):打开子菜单并聚焦首行。
fn step_in(link: &Link, window: &mut Window, cx: &mut App) {
    let value = {
        let panel = link.panel.read(cx);
        panel
            .focused_index(window)
            .and_then(|i| panel.rows.get(i))
            .filter(|row| row.sub.is_some())
            .map(|row| row.value.clone())
    };
    match value {
        Some(value) => open_sub(link, &value, true, window, cx),
        None if link.kind == PanelKind::Inline => step(link, Move::Next, window, cx),
        None => {}
    }
}

/// `←`(RTL 下 `→`):只关子菜单,焦点回触发行。
fn step_out(link: &Link, window: &mut Window, cx: &mut App) {
    match &link.parent {
        Some((parent, value)) => close_sub(parent, value, window, cx),
        None if link.kind == PanelKind::Inline => step(link, Move::Previous, window, cx),
        None => {}
    }
}

fn leave_by_tab(link: &Link, back: bool, window: &mut Window, cx: &mut App) {
    if let Some(menu) = &link.menu {
        close(menu, CloseReason::Tab { back }, window, cx);
        return;
    }
    if let Some((parent, value)) = &link.parent {
        close_sub(parent, value, window, cx);
    }
    if back {
        window.focus_prev(cx);
    } else {
        window.focus_next(cx);
    }
}

/// 打字定位的缓冲:500ms 内连续输入拼在一起。
#[derive(Default)]
pub(crate) struct Typeahead {
    buffer: String,
    typed_at: Option<Instant>,
}

impl Typeahead {
    /// 还在匹配中:这时空格算输入内容。
    pub(crate) fn active(&self, now: Instant) -> bool {
        !self.buffer.is_empty()
            && self
                .typed_at
                .is_some_and(|at| now.duration_since(at) <= TYPEAHEAD_RESET)
    }

    /// 接上刚打的字,从 `current` 的下一项起按前缀找。`rows` 是(标签, 禁用)。
    pub(crate) fn matching<'a>(
        &mut self,
        typed: &str,
        now: Instant,
        current: Option<usize>,
        rows: impl ExactSizeIterator<Item = (&'a str, bool)> + Clone,
    ) -> Option<usize> {
        if !self.active(now) {
            self.buffer.clear();
        }
        self.typed_at = Some(now);
        self.buffer.push_str(&typed.to_lowercase());
        let first = self.buffer.chars().next()?;
        // 连续按同一个字母:在以它开头的项之间轮换;多个字母时当前项仍算数。
        let repeated = self.buffer.chars().all(|c| c == first);
        let needle = if repeated {
            &self.buffer[..first.len_utf8()]
        } else {
            &self.buffer[..]
        };
        let count = rows.len();
        let current = current.unwrap_or(count.wrapping_sub(1));
        (1..=count)
            .map(|offset| current.wrapping_add(offset) % count)
            .find(|&i| {
                rows.clone().nth(i).is_some_and(|(label, disabled)| {
                    !disabled && label.to_lowercase().starts_with(needle)
                })
            })
    }

    pub(crate) fn clear(&mut self) {
        self.buffer.clear();
        self.typed_at = None;
    }
}

/// 按键里能打出来的字;带修饰键的不算。
pub(crate) fn typed_text(keystroke: &gpui_kit::Keystroke) -> Option<&str> {
    let modifiers = keystroke.modifiers;
    if modifiers.control || modifiers.platform || modifiers.alt || modifiers.function {
        return None;
    }
    let key = keystroke.key.as_str();
    keystroke
        .key_char
        .as_deref()
        .or_else(|| (key.chars().count() == 1).then_some(key))
        .filter(|text| !text.is_empty() && !text.chars().any(char::is_control))
}

fn typeahead(link: &Link, typed: &str, window: &mut Window, cx: &mut App) {
    let now = cx.background_executor().now();
    let target = link.panel.update(cx, |panel, cx| {
        let current = panel
            .focused_index(window)
            .or_else(|| panel.group.as_ref().and_then(|group| group.active(cx)));
        panel.typeahead.matching(
            typed,
            now,
            current,
            panel.rows.iter().map(|row| (&*row.label, row.disabled)),
        )
    });
    if let Some(index) = target {
        focus_row(link, index, window, cx);
    }
}

/// 行上的可打印字符:搜索菜单里回到输入框接着打,否则是 typeahead。
fn key_on_row(link: &Link, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    let keystroke = &event.keystroke;
    let modifiers = keystroke.modifiers;
    if modifiers.control || modifiers.platform || modifiers.alt || modifiers.function {
        return;
    }
    let (on_row, searching) = {
        let panel = link.panel.read(cx);
        (panel.focused_index(window).is_some(), panel.search.is_some())
    };
    if !on_row {
        return;
    }
    let key = keystroke.key.as_str();
    let typed = typed_text(keystroke);
    if searching {
        let (input, handler) = {
            let panel = link.panel.read(cx);
            let Some(search) = &panel.search else {
                return;
            };
            (search.input.clone(), search.on_value_change.clone())
        };
        let mut query = input.read(cx).value().to_string();
        match typed {
            _ if key == "backspace" => {
                query.pop();
            }
            // 空格仍然是激活当前行。
            Some(text) if text != " " => query.push_str(text),
            _ => return,
        }
        cx.stop_propagation();
        window.prevent_default();
        focus_search(link, window, cx);
        input.update(cx, |input, cx| input.set_value(query.clone(), window, cx));
        if let Some(handler) = handler {
            handler(&query, window, cx);
        }
        return;
    }
    if link.kind == PanelKind::Inline {
        return;
    }
    let Some(typed) = typed else {
        return;
    };
    if typed == " " {
        // 正在匹配时空格算输入内容,不触发行。
        let now = cx.background_executor().now();
        if !link.panel.read(cx).typeahead.active(now) {
            return;
        }
    }
    cx.stop_propagation();
    window.prevent_default();
    typeahead(link, typed, window, cx);
}

fn row_data(entry: &Entry, multiple: bool) -> Option<Row> {
    match entry {
        Entry::Item(item) => Some(Row {
            value: item.value.clone(),
            label: item.text(),
            disabled: item.disabled,
            selected: item.checked == Some(true),
            on_select: item.on_select.clone(),
            close: item
                .close_on_click
                .unwrap_or(!(multiple && item.checked.is_some())),
            sub: None,
        }),
        Entry::Sub(sub) => Some(Row {
            value: sub.trigger.value.clone(),
            label: sub.trigger.text(),
            disabled: sub.trigger.disabled,
            selected: false,
            on_select: None,
            close: false,
            sub: Some(SubControl {
                open: sub.open,
                on_open_change: sub.on_open_change.clone(),
            }),
        }),
        _ => None,
    }
}

/// 换上本帧的行。行的集合或顺序变了:高亮和背景直接到位,高亮按 `value` 跟着走。
fn reconcile_rows(link: &Link, group: &Group, rows: Vec<Row>, window: &mut Window, cx: &mut App) {
    let active = group.active(cx);
    let (changed, filled, previous, focused) = {
        let panel = link.panel.read(cx);
        let changed = panel.rows.len() != rows.len()
            || panel.rows.iter().zip(&rows).any(|(a, b)| a.value != b.value);
        let value = |index: Option<usize>| {
            index
                .and_then(|i| panel.rows.get(i))
                .map(|row| row.value.clone())
        };
        (
            changed,
            panel.filled,
            value(active),
            value(panel.focused_index(window)),
        )
    };
    link.panel.update(cx, |panel, cx| {
        for row in &rows {
            if !panel.slots.contains_key(&row.value) {
                panel.slots.insert(
                    row.value.clone(),
                    Slot {
                        focus: cx.focus_handle(),
                        bounds: Rc::default(),
                    },
                );
            }
        }
        panel.filled = true;
        panel.rows = rows;
    });
    if !changed || !filled {
        return;
    }
    group.jump(cx);
    let list = link.panel.read(cx).list;
    if list.virtual_focus {
        link.rest_cursor(list.auto_highlight, cx);
        return;
    }
    let (focused_now, active_now) = {
        let panel = link.panel.read(cx);
        (
            focused.as_deref().and_then(|value| panel.position(value)),
            previous.as_deref().and_then(|value| panel.position(value)),
        )
    };
    let next = focused_now.and(active_now);
    group.set_active(next, cx);
    link.panel.update(cx, |panel, _| panel.synced = next);
    if focused.is_some() && focused_now.is_none() {
        // 有焦点的行被过滤掉了,焦点不能跟着它消失。
        let (search, panel_focus) = {
            let panel = link.panel.read(cx);
            (panel.search.is_some(), panel.focus.clone())
        };
        if search {
            focus_search(link, window, cx);
        } else {
            window.focus(&panel_focus, cx);
        }
    }
}

/// 打开时的焦点。
fn apply_initial(link: &Link, auto_focus_search: Option<bool>, window: &mut Window, cx: &mut App) {
    let (list, waiting) = {
        let panel = link.panel.read(cx);
        (panel.list, panel.rows.is_empty())
    };
    // 结果还没到时留着,等有行了再放高亮。
    if list.virtual_focus && waiting {
        return;
    }
    let Some(initial) = link.panel.update(cx, |panel, _| panel.initial.take()) else {
        return;
    };
    let panel_focus = link.panel.read(cx).focus.clone();
    match auto_focus_search {
        // 有搜索框时焦点进搜索框,没有任何行亮起。
        Some(true) => return focus_search(link, window, cx),
        Some(false) => return window.focus(&panel_focus, cx),
        None => {}
    }
    let index = {
        let rows = &link.panel.read(cx).rows;
        let selected = list
            .initial_selected
            .then(|| rows.iter().position(|row| row.selected && !row.disabled))
            .flatten();
        selected.or_else(|| match initial {
            Initial::First => rows.iter().position(|row| !row.disabled),
            Initial::Last => rows.iter().rposition(|row| !row.disabled),
            Initial::Nothing => None,
        })
    };
    match index {
        Some(index) => {
            focus_row(link, index, window, cx);
            // 第一帧还没量过行的位置,量到了再滚。
            link.panel
                .update(cx, |panel, _| panel.reveal_row = Some(index));
        }
        None if !list.virtual_focus => window.focus(&panel_focus, cx),
        None => {}
    }
}

/// 指针或滚动改了高亮时,焦点跟过去:亮着的就是会被点中的。
fn sync_focus(link: &Link, group: &Group, window: &mut Window, cx: &mut App) {
    let active = group.active(cx);
    if active == link.panel.read(cx).synced {
        return;
    }
    link.panel.update(cx, |panel, _| panel.synced = active);
    if !link.keeps_focus(cx) {
        let (own, inside, handle, panel_focus) = {
            let panel = link.panel.read(cx);
            let on_row = panel.focused_index(window).is_some();
            let own = on_row
                || panel.focus.is_focused(window)
                || panel.search.as_ref().is_some_and(|search| {
                    search.input.read(cx).focus_handle(cx).is_focused(window)
                });
            let handle = active
                .and_then(|i| panel.rows.get(i))
                .and_then(|row| panel.slots.get(&row.value))
                .map(|slot| slot.focus.clone());
            (
                own,
                panel.bounds.get().contains(&window.mouse_position()),
                handle,
                panel.focus.clone(),
            )
        };
        let tree = link
            .menu
            .as_ref()
            .is_some_and(|menu| menu.read(cx).scope.contains_focused(window, cx));
        match handle {
            Some(handle) if own || (inside && tree) => window.focus(&handle, cx),
            None if own && link.panel.read(cx).focused_index(window).is_some() => {
                window.focus(&panel_focus, cx)
            }
            _ => {}
        }
    }
    // 指针移到同级的另一行上:收起打开着的子菜单。
    let open = {
        let panel = link.panel.read(cx);
        panel.open_sub_value().filter(|open| {
            panel.safe.is_none() && active.is_some() && panel.position(open) != active
        })
    };
    if let Some(open) = open {
        close_sub(link, &open, window, cx);
    }
}

/// 弹层的圆角最多到 rounded。
fn radii(kind: PanelKind, cx: &App) -> &'static Radii {
    let theme = cx.zx();
    if kind != PanelKind::Inline && theme.radius() == Radius::Pill {
        &Radii::ROUNDED
    } else {
        theme.radii()
    }
}

fn row_id(panel: &Entity<PanelState>, name: &'static str, value: &SharedString) -> ElementId {
    ElementId::NamedChild(
        std::sync::Arc::new((name, panel.entity_id()).into()),
        value.clone(),
    )
}

/// 打勾:描画 80ms ease-out,擦除 40ms ease-in。
fn check_mark(progress: f32, color: Hsla, side: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            if progress <= 0.0 {
                return;
            }
            // 24 网格里的 `M4 12 L9 17 L20 6`,按长度画出前 `progress` 段。
            const FIRST: f32 = 7.071;
            const SECOND: f32 = 15.556;
            let scale = side / 24.0;
            let at = |x: f32, y: f32| bounds.origin + point(px(x * scale), px(y * scale));
            let width = 2.0 * scale;
            let mut path = PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(
                StrokeOptions {
                    line_width: width,
                    line_cap: LineCap::Round,
                    line_join: LineJoin::Round,
                    ..Default::default()
                },
            ));
            let length = progress.min(1.0) * (FIRST + SECOND);
            path.move_to(at(4.0, 12.0));
            if length <= FIRST {
                let t = length / FIRST;
                path.line_to(at(4.0 + 5.0 * t, 12.0 + 5.0 * t));
            } else {
                path.line_to(at(9.0, 17.0));
                let t = (length - FIRST) / SECOND;
                path.line_to(at(9.0 + 11.0 * t, 17.0 - 11.0 * t));
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(side))
    .flex_none()
}

/// 量出元素的位置。
fn measure(bounds: Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement {
    canvas(move |rect, _, _| bounds.set(rect), |_, _, _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

/// 一行的外观部分。
struct RowParts {
    item: MenuItem,
    /// 子菜单触发行:子菜单是否开着。
    expanded: Option<bool>,
    multiple: bool,
    list: ListOptions,
}

#[allow(clippy::too_many_arguments)]
fn row_element(
    link: &Link,
    group: &Group,
    index: usize,
    parts: RowParts,
    size: ZxSize,
    rtl: bool,
    tab_stop: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let RowParts {
        item,
        expanded,
        multiple,
        list,
    } = parts;
    let label = item.text();
    let MenuItem {
        value,
        icon,
        checked,
        disabled,
        destructive,
        leading,
        shortcut,
        content,
        description,
        hint,
        unmarked,
        decorate,
        ..
    } = item;
    let sizes = size.sizes();
    let theme = cx.zx();
    let colors = theme.colors();
    let (foreground, muted, danger) = (
        color(colors.foreground),
        color(colors.muted_foreground),
        color(colors.destructive),
    );
    let selected = checked == Some(true);
    let highlighted = group.active(cx) == Some(index);
    let lit = highlighted || selected;
    let ink = match (destructive, lit) {
        (true, true) => danger,
        (true, false) => danger.opacity(0.8),
        (false, true) => foreground,
        (false, false) => muted,
    };
    let ink = ease(
        row_id(&link.panel, "zx-menu-ink", &value),
        ink,
        Tier::Fast,
        window,
        cx,
    );
    let stroke = ease(
        row_id(&link.panel, "zx-menu-stroke", &value),
        if lit { 2.0_f32 } else { 1.5 },
        Tier::Fast,
        window,
        cx,
    );
    // 图标按线宽缓存位图,过渡只取几档。
    let stroke = (stroke * 8.0).round() / 8.0;
    let check = checked.filter(|_| !unmarked).map(|checked| {
        let timing = if checked {
            Timing {
                duration: Tier::Fast.token().duration,
                curve: Curve::Bezier(EASE_EXIT),
            }
        } else {
            Timing::RETRACT
        };
        let progress = timed(
            row_id(&link.panel, "zx-menu-check", &value),
            if checked { 1.0 } else { 0.0 },
            timing,
            window,
            cx,
        );
        check_mark(progress, foreground, sizes.icon)
    });
    let slot = &link.panel.read(cx).slots[&value];
    let (mut focus, bounds) = (slot.focus.clone(), slot.bounds.clone());
    focus = focus.tab_stop(tab_stop == Some(index));
    let role = match checked {
        _ if list.listbox => Role::ListBoxOption,
        _ if expanded.is_some() => Role::MenuItem,
        Some(_) if multiple => Role::MenuItemCheckBox,
        Some(_) => Role::MenuItemRadio,
        None => Role::MenuItem,
    };
    let icon_size = px(sizes.icon);
    let icon = icon.map(|icon| match icon {
        MenuIcon::Art(art) => ZerxIcon::new(art)
            .stroke_width(stroke)
            .size(icon_size)
            .into_any_element(),
        MenuIcon::Glyph(name) => glyph(name)
            .stroke_width(stroke)
            .size(icon_size)
            .into_any_element(),
        MenuIcon::Element(element) => div()
            .flex_none()
            .size(icon_size)
            .child(element)
            .into_any_element(),
    });
    // 叠一份看不见的 semibold 副本占宽,改字重时行宽和勾的位置不动。
    let cell = |weight: Weight| {
        div()
            .col_start(1)
            .row_start(1)
            .zx_weight(weight)
            .truncate()
            .when(rtl, |d| d.text_right())
            .child(label.clone())
    };
    let text = if let Some(content) = content {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .when(rtl, |d| d.flex_row_reverse())
            .items_center()
            .gap(px(sizes.gap))
            .child(content)
    } else if let Some(description) = description {
        // 标签与说明按基线对齐;放不下时说明先让。
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .when(rtl, |d| d.flex_row_reverse())
            .items_baseline()
            .gap(px(8.))
            .child(div().min_w_0().truncate().child(label.clone()))
            .child(
                div()
                    .min_w_0()
                    .flex_shrink(1000.)
                    .truncate()
                    .text_color(muted)
                    .child(description),
            )
    } else {
        div()
            .map(|d| if list.fit { d.flex_auto() } else { d.flex_1() })
            .min_w_0()
            .grid()
            .grid_cols(1)
            .child(cell(if list.plain_weight {
                Weight::Normal
            } else {
                Weight::Semibold
            })
            .invisible())
            .child(cell(if selected && !list.plain_weight {
                Weight::Semibold
            } else {
                Weight::Normal
            }))
    };
    let hint = hint.map(|name| {
        let (slot, size) = match size {
            ZxSize::Default => (16., 13.),
            ZxSize::Compact => (14., 12.),
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(slot))
            .text_color(muted)
            .when(highlighted, |d| {
                d.child(glyph(name).size(px(size)))
                    .debug_selector(|| "zx-menu-hint".into())
            })
    });
    let keeps_focus = link.keeps_focus(cx);
    let selector = value.clone();
    let row = div().id(ElementId::Name(value.clone()));
    // 在包上测试支持之前挂,闭包只认元素本身。
    let row = match &decorate {
        Some(decorate) => decorate(row),
        None => row,
    };
    let row = row
        .test_support()
        .debug_selector(move || format!("zx-menu-row-{selector}"))
        .when(!list.virtual_focus, |row| row.track_focus(&focus))
        .role(role)
        .aria_label(label.clone())
        .when(list.listbox, |row| {
            // 可选行报选中态,其余(建议、命令)报高亮行。
            row.aria_selected(if checked.is_some() {
                selected
            } else {
                highlighted
            })
        })
        .when_some(checked.filter(|_| !list.listbox), |row, checked| {
            row.aria_toggled(if checked {
                Toggled::True
            } else {
                Toggled::False
            })
        })
        .when_some(expanded, |row, expanded| row.aria_expanded(expanded))
        .relative()
        .flex()
        .when(rtl, |row| row.flex_row_reverse())
        .flex_shrink_0()
        .items_center()
        .h(px(sizes.control))
        .px(px(sizes.pad_row))
        .gap(px(sizes.gap))
        .rounded(px(radii(link.kind, cx).item))
        .zx_text(TextRole::Body, size)
        .text_color(ink)
        .child(measure(bounds))
        .children(leading.map(|leading| {
            div()
                .id("leading")
                .flex_none()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(leading)
        }))
        .children(icon)
        .child(text)
        .children(shortcut.map(|keys| KbdGroup::new(keys).aria_hidden(true)))
        .children(check)
        .children(hint)
        .when(expanded.is_some(), |row| {
            row.child(
                glyph(if rtl {
                    Glyph::ChevronLeft
                } else {
                    Glyph::ChevronRight
                })
                .stroke_width(stroke)
                .size(icon_size),
            )
        });
    let row = if disabled {
        row.opacity(0.5)
    } else {
        let click = link.clone();
        let row = row
            .on_mouse_down(MouseButton::Left, move |_, window, _| {
                if keeps_focus {
                    window.prevent_default();
                }
            })
            .on_click(move |event, window, cx| {
                activate(&click, index, event.is_keyboard(), window, cx);
            })
            .on_key_down(|event, window, _| {
                // 回车归这一行,外层对话框不把它当确认。
                if event.keystroke.key == "enter" && !event.keystroke.modifiers.modified() {
                    window.prevent_default();
                }
            });
        if expanded == Some(false) {
            let (hover, leave, sub) = (link.clone(), link.panel.clone(), value.clone());
            row.on_mouse_move(move |_, window, cx| {
                if hover.panel.read(cx).safe.is_some() || window.last_input_was_touch() {
                    return;
                }
                // 指针静止 100ms 后打开。
                let task = after(SUB_OPEN_DELAY, window, cx, {
                    let (link, sub) = (hover.clone(), sub.clone());
                    move |window, cx| open_sub(&link, &sub, false, window, cx)
                });
                hover.panel.update(cx, |panel, _| panel.sub_task = Some(task));
            })
            .on_hover(move |hovered, _, cx| {
                if !hovered {
                    leave.update(cx, |panel, _| panel.sub_task = None);
                }
            })
        } else {
            row
        }
    };
    group
        .item(index, row.a11y_disabled(disabled))
        .selected(selected)
        .disabled(disabled)
        .into_any_element()
}

/// 画面板,打开着的子菜单递归画在它里面。
pub(crate) fn panel(
    link: Link,
    spec: PanelSpec,
    frame: Frame,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    bind_keys(cx);
    let PanelSpec {
        entries,
        multiple,
        list: options,
    } = spec;
    let Frame {
        size,
        width,
        max_height,
        substrate,
        label,
        bare,
    } = frame;
    let mut search = None;
    let mut empty = None;
    let mut footer = None;
    let mut body = Vec::with_capacity(entries.len());
    let mut rows = Vec::with_capacity(entries.len());
    for MenuEntry(entry) in entries {
        match entry {
            Entry::Search(field) => search = Some(field),
            Entry::Empty(message) => empty = Some(message),
            Entry::Footer(content) => footer = Some(content),
            Entry::Section { label, entries } => {
                rows.extend(
                    entries
                        .iter()
                        .filter_map(|MenuEntry(entry)| row_data(entry, multiple)),
                );
                body.push(Entry::Section { label, entries });
            }
            other => {
                rows.extend(row_data(&other, multiple));
                body.push(other);
            }
        }
    }
    link.panel.update(cx, |panel, _| panel.list = options);
    let auto_focus = search.as_ref().map(|field| field.auto_focus);
    match search.take() {
        Some(field) => sync_search(&link, field, window, cx),
        None => link.panel.update(cx, |panel, _| panel.search = None),
    }
    let group_id = {
        let panel = link.panel.read(cx);
        ("zx-menu-group", link.panel.entity_id().as_u64() << 24 | panel.session)
    };
    let group = Group::new(group_id, window, cx);
    link.panel
        .update(cx, |panel, _| panel.group = Some(group.clone()));
    reconcile_rows(&link, &group, rows, window, cx);
    apply_initial(&link, auto_focus, window, cx);
    sync_focus(&link, &group, window, cx);

    let inline = link.kind == PanelKind::Inline;
    let rtl = LayoutDirection::global(cx).is_rtl();
    let radius = radii(link.kind, cx);
    let level = if bare.is_some() {
        substrate
    } else {
        popup_level(substrate)
    };
    let theme = cx.zx();
    let colors = theme.colors();
    let surface = color(colors.surface(level));
    let hover = color(colors.hover);
    let active = color(colors.active);
    let line = color(colors.border).opacity(0.6);
    let muted = color(colors.muted_foreground);
    let sizes = size.sizes();

    let (scroll, focus, bounds, list_height, open_sub, has_rows, tab_stop) = {
        let panel = link.panel.read(cx);
        // 常驻面板整组只有一个 Tab 停靠点:选中行,没有则第一个可用行。
        let tab_stop = (inline)
            .then(|| {
                panel
                    .rows
                    .iter()
                    .position(|row| row.selected && !row.disabled)
                    .or_else(|| panel.rows.iter().position(|row| !row.disabled))
            })
            .flatten();
        (
            panel.scroll.clone(),
            panel.focus.clone(),
            panel.bounds.clone(),
            panel.list_height.clone(),
            panel.open_sub_value(),
            !panel.rows.is_empty(),
            tab_stop,
        )
    };

    let mut children = Vec::with_capacity(body.len() + 1);
    let mut popups = Vec::new();
    let mut index = 0;
    // 分组就地展开:`sections` 里记着每组在 `children` 中的起点。
    let mut queue: Vec<_> = body.into_iter().rev().map(Some).collect();
    let mut sections: Vec<(Option<SharedString>, usize)> = Vec::new();
    while let Some(next) = queue.pop() {
        let Some(entry) = next else {
            if let Some((label, start)) = sections.pop() {
                let section = div()
                    .id(("zx-menu-section", start))
                    .role(Role::Group)
                    .when_some(label, |d, label| d.aria_label(label))
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .gap(px(ROW_GAP))
                    // 组与组之间隔 4。
                    .when(start > 0, |d| d.mt(px(PADDING - ROW_GAP)))
                    .children(children.drain(start..))
                    .into_any_element();
                children.push(section);
            }
            continue;
        };
        match entry {
            Entry::Section { label, entries } => {
                sections.push((label, children.len()));
                queue.push(None);
                queue.extend(entries.into_iter().rev().map(|entry| Some(entry.0)));
            }
            Entry::Item(item) => {
                let parts = RowParts {
                    item,
                    expanded: None,
                    multiple,
                    list: options,
                };
                children.push(row_element(
                    &link, &group, index, parts, size, rtl, tab_stop, window, cx,
                ));
                index += 1;
            }
            Entry::Sub(sub) => {
                let SubMenu {
                    trigger,
                    content,
                    side_offset,
                    align_offset,
                    width: sub_width,
                    default_open,
                    open,
                    ..
                } = *sub;
                let value = trigger.value.clone();
                if default_open && open.is_none() && !link.panel.read(cx).subs.contains_key(&value) {
                    link.panel
                        .update(cx, |panel, _| panel.open_sub = Some(value.clone()));
                    sub_state(&link, &value, false, cx);
                }
                let expanded = open
                    .unwrap_or_else(|| link.panel.read(cx).open_sub.as_ref() == Some(&value));
                let shown = expanded && link.is_shown(cx) && !trigger.disabled;
                let parts = RowParts {
                    item: trigger,
                    expanded: Some(expanded),
                    multiple,
                    list: options,
                };
                children.push(row_element(
                    &link, &group, index, parts, size, rtl, tab_stop, window, cx,
                ));
                index += 1;
                let sample = presence(
                    row_id(&link.panel, "zx-menu-sub", &value),
                    shown,
                    Tier::Fast,
                    window,
                    cx,
                );
                if !sample.mounted {
                    continue;
                }
                let child = sub_state(&link, &value, false, cx);
                let anchor = {
                    let mut rect = link.panel.read(cx).slots[&value].bounds.get();
                    rect.origin.y += align_offset;
                    rect
                };
                if anchor.size.width == px(0.) {
                    window.request_animation_frame();
                    continue;
                }
                let placement = child.read(cx).placement.clone();
                let child_link = Link {
                    menu: link.menu.clone(),
                    panel: child,
                    parent: Some((Rc::new(link.clone()), value)),
                    kind: PanelKind::Sub,
                };
                let max = px(MAX_HEIGHT).min(window.viewport_size().height);
                let content = self::panel(
                    child_link,
                    content,
                    Frame {
                        size,
                        width: sub_width,
                        max_height: Some(max),
                        substrate: level,
                        label: None,
                        bare: None,
                    },
                    window,
                    cx,
                );
                let side = if rtl {
                    Placement::Left
                } else {
                    Placement::Right
                };
                let mut positioner = Positioner::side(anchor)
                    .placement(side)
                    .align(Align::Start)
                    .offset(side_offset)
                    .margin(px(0.))
                    .on_position(move |resolved| {
                        placement.set(resolved.placement.unwrap_or(side));
                    })
                    // 横向展开只淡入淡出,不位移。
                    .child(div().opacity(sample.opacity()).child(content));
                if shown {
                    positioner = positioner.occlude();
                }
                popups.push(
                    deferred(positioner)
                        .with_priority(layer_priority(POPUP_PRIORITY))
                        .into_any_element(),
                );
            }
            Entry::Label(content) => children.push(
                div()
                    .flex_shrink_0()
                    .px(px(8.))
                    .py(px(6.))
                    .zx_text(TextRole::Caption, size)
                    .text_color(muted)
                    .when(rtl, |d| d.text_right())
                    .child(content)
                    .into_any_element(),
            ),
            Entry::Separator => children.push(
                div()
                    .id(("zx-menu-separator", index << 8 | children.len()))
                    .role(Role::Splitter)
                    .flex_shrink_0()
                    .h(px(1.))
                    .my(px(4.))
                    .mx(px(-PADDING))
                    .bg(line)
                    .into_any_element(),
            ),
            Entry::Search(_) | Entry::Empty(_) | Entry::Footer(_) => {}
        }
    }
    if let Some(message) = empty
        && !has_rows
    {
        // 面板保持最后一次有结果时的高度,提示在其中垂直居中。
        let height = list_height.get() - px(PADDING * 2.0);
        children.push(
            div()
                .id("zx-menu-empty")
                .debug_selector(|| "zx-menu-empty".into())
                .role(Role::Status)
                .flex()
                .items_center()
                .justify_center()
                .px(px(8.))
                .py(px(24.))
                .when(height > px(0.), |d| d.py_0().h(height))
                .zx_text(TextRole::Body, size)
                .text_color(muted)
                .text_center()
                .child(message)
                .into_any_element(),
        );
    }
    children.extend(footer);
    let ring = (inline && !options.virtual_focus || options.ring)
        .then(|| focus_ring_layer(&link, window, cx));
    tick_scroll(&link, &scroll, window, cx);

    let highlight = Highlight::new()
        .color(hover)
        .radius(px(radius.item))
        .over_selected()
        .follow_scroll();
    let container = group.container().highlight(if options.sticky {
        highlight.keep_on_leave()
    } else {
        highlight
    });
    let container = if multiple {
        container.merge(Merge::new().color(active).radius(px(radius.item)))
    } else {
        container.indicator(Indicator::fill().color(active).radius(px(radius.item)))
    };
    let gap_link = link.clone();
    let list = container
        .on_gap_click(move |index, window, cx| activate(&gap_link, index, false, window, cx))
        .relative()
        .flex()
        .flex_col()
        .gap(px(ROW_GAP))
        .p(px(PADDING))
        .children(children)
        .children(popups)
        .children(ring)
        // 嵌入列表的高度跟内容走:量内容本身,不量被限高的可视区。
        .when(bare.is_some() && has_rows, |list| {
            let height = list_height.clone();
            list.child(
                canvas(
                    move |rect, window, _| {
                        if height.replace(rect.size.height) != rect.size.height {
                            window.request_animation_frame();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
        });

    let band = sizes.control + 8.0 + 1.0;
    let searching = auto_focus.is_some();
    let scroller = div()
        .id(("zx-menu-scroll", link.panel.entity_id()))
        .track_scroll(&scroll)
        .overflow_y_scroll()
        .when(bare.is_some(), |d| d.size_full())
        .when_some(max_height, |d, max| {
            d.max_h(if searching { max - px(band) } else { max })
        })
        .child(list);
    // 嵌入列表的高度弹到内容的实测高度;外层限高时可视区收缩,列表滚动。
    let height = bare.and_then(|_| {
        let natural = f32::from(list_height.get());
        if natural <= 0.0 {
            return None;
        }
        Some(link.panel.update(cx, |panel, cx| {
            panel
                .height
                .get_or_insert_with(|| SpringValue::pixels(natural, Tier::Moderate, cx))
                .tick(natural, window, cx)
        }))
    });
    let area = div()
        .relative()
        .when(bare.is_some(), |d| {
            d.debug_selector(|| "zx-menu-list".into()).min_h_0()
        })
        .when_some(height, |d, height| d.h(px(height)))
        .child(scroller)
        .child(fade_layer(
            &scroll,
            surface,
            px(if bare.is_some() { 0. } else { radius.container }),
            !searching,
        ))
        .child(scrollbar(&link, &scroll, window, cx))
        .child(wheel_area(&scroll))
        .children(bare.map(|bare| dividers(&scroll, bare, cx)))
        .when(has_rows && bare.is_none(), |d| {
            d.child(
                canvas(
                    {
                        let height = list_height.clone();
                        move |rect, _, _| height.set(rect.size.height)
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
        })
        .when(open_sub.is_some(), |d| {
            let link = link.clone();
            d.child(
                canvas(
                    |_, _, _| {},
                    move |_, _, window, _| {
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            if phase == DispatchPhase::Capture {
                                track_sub(&link, event.position, window, cx);
                            }
                        });
                    },
                )
                .absolute()
                .size_0(),
            )
        });
    let search_band = searching.then(|| search_band(&link, size, surface, line, radius, window, cx));

    let panel_id = link.panel.entity_id();
    let base = div()
        .id(("zx-menu-panel", panel_id))
        .debug_selector(move || match inline {
            true => "zx-menu-inline".into(),
            false => "zx-menu-panel".into(),
        })
        .key_context(if inline { "ZxMenuInline" } else { "ZxMenu" })
        .role(if options.listbox {
            Role::ListBox
        } else if inline {
            Role::Group
        } else {
            Role::Menu
        })
        .when_some(label, |d, label| d.aria_label(label))
        .relative()
        .flex()
        .flex_col()
        .map(|d| {
            if options.virtual_focus {
                // 按在面板任何地方都不拿走输入框的焦点。
                d.capture_any_mouse_down(|_, window, _| window.prevent_default())
            } else {
                d.track_focus(&focus)
            }
        })
        .map(|d| match bare {
            Some(_) => d.w_full().min_h_0().flex_shrink(1.),
            None => d
                .map(|d| if options.fit { d.min_w(width) } else { d.w(width) })
                .when(inline, |d| d.max_w_full())
                .rounded(px(radius.container))
                .zx_surface(level, POPUP_SHADOW, cx),
        })
        .child(measure(bounds))
        .children(search_band)
        .child(area)
        // 指针进出面板决定滚动条是否显示。
        .on_hover({
            let panel = link.panel.clone();
            move |_, _, cx| panel.update(cx, |_, cx| cx.notify())
        });

    let up = link.clone();
    let down = link.clone();
    let left = link.clone();
    let right = link.clone();
    let home = link.clone();
    let end = link.clone();
    let keys = link.clone();
    let mut base = base
        .on_action(move |_: &MenuUp, window, cx| step(&up, Move::Previous, window, cx))
        .on_action(move |_: &MenuDown, window, cx| step(&down, Move::Next, window, cx))
        .on_action(move |_: &MenuHome, window, cx| step(&home, Move::First, window, cx))
        .on_action(move |_: &MenuEnd, window, cx| step(&end, Move::Last, window, cx))
        .on_action(move |_: &MenuLeft, window, cx| {
            if rtl {
                step_in(&left, window, cx);
            } else {
                step_out(&left, window, cx);
            }
        })
        .on_action(move |_: &MenuRight, window, cx| {
            if rtl {
                step_out(&right, window, cx);
            } else {
                step_in(&right, window, cx);
            }
        })
        .capture_key_down(move |event, window, cx| key_on_row(&keys, event, window, cx));
    if !inline {
        let escape = link.clone();
        let tab = link.clone();
        let tab_back = link.clone();
        base = base
            .on_action(move |_: &MenuEscape, window, cx| match (&escape.parent, &escape.menu) {
                (Some((parent, value)), _) => close_sub(parent, value, window, cx),
                (None, Some(menu)) => close(menu, CloseReason::Escape, window, cx),
                (None, None) => {}
            })
            .on_action(move |_: &MenuTab, window, cx| leave_by_tab(&tab, false, window, cx))
            .on_action(move |_: &MenuTabPrev, window, cx| {
                leave_by_tab(&tab_back, true, window, cx);
            });
    }
    scoped(base).size(size).surface(level).into_any_element()
}

/// 打开时滚到目标行,以及键盘移动的滚动动画。
fn tick_scroll(link: &Link, scroll: &ScrollHandle, window: &mut Window, cx: &mut App) {
    let (reveal, glide) = {
        let panel = link.panel.read(cx);
        (panel.reveal_row, panel.glide)
    };
    if let Some(index) = reveal {
        let bounds = {
            let panel = link.panel.read(cx);
            panel
                .rows
                .get(index)
                .and_then(|row| panel.slots.get(&row.value))
                .map(|slot| slot.bounds.get())
        };
        match bounds {
            Some(bounds) if bounds.size.height > px(0.) && scroll.bounds().size.height > px(0.) => {
                scroll_into_view(scroll, bounds);
                link.panel.update(cx, |panel, _| panel.reveal_row = None);
                window.request_animation_frame();
            }
            Some(_) => window.request_animation_frame(),
            None => {}
        }
    }
    if let Some((mut spring, at)) = glide {
        let next = (scroll.offset().y == at).then(|| {
            let value = px(spring.tick(spring.target(), window, cx));
            scroll.set_offset(point(px(0.), value));
            (spring, value)
        });
        let next = next.filter(|(spring, _)| !spring.is_resting());
        link.panel.update(cx, |panel, _| panel.glide = next);
    }
}

/// 嵌入列表上下的分隔线:内容滚到线下面时加深;下沿线只在下面接着页脚、且还有内容时画。
fn dividers(scroll: &ScrollHandle, bare: Bare, cx: &App) -> impl IntoElement + use<> {
    const FADE: f32 = 48.0;
    let scroll = scroll.clone();
    let line = color(cx.zx().colors().border);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let max = scroll.max_offset().y;
            let scrolled = (-scroll.offset().y).max(px(0.));
            let amount = |distance: Pixels| (f32::from(distance) / FADE).clamp(0.0, 1.0);
            let width = size(bounds.size.width, px(1.));
            window.paint_quad(fill(
                Bounds::new(bounds.origin, width),
                line.opacity(0.6 + 0.4 * amount(scrolled)),
            ));
            if bare.footer && max - scrolled > px(0.) {
                window.paint_quad(fill(
                    Bounds::new(point(bounds.left(), bounds.bottom() - px(1.)), width),
                    line.opacity(amount(max - scrolled)),
                ));
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// 创建或更新搜索框的状态。
fn sync_search(link: &Link, field: SearchField, window: &mut Window, cx: &mut App) {
    let SearchField {
        value,
        default_value,
        on_value_change,
        placeholder,
        clear_on_close,
        ..
    } = field;
    if link.panel.read(cx).search.is_none() {
        let initial = value.clone().unwrap_or(default_value);
        let hint = placeholder.clone();
        let input = cx.new(|cx| {
            let mut input = InputState::new(window, cx)
                .default_value(initial)
                .placeholder(hint.clone())
                .autocorrect(false);
            input.set_accessibility(
                InputAccessibility::new(Some(Role::SearchInput))
                    .with_label(Some(hint.clone()))
                    .with_placeholder(Some(hint)),
            );
            input
        });
        let panel = link.panel.downgrade();
        let subscription = window.subscribe(&input, cx, move |input, event: &InputEvent, window, cx| {
            if !matches!(event, InputEvent::Change) {
                return;
            }
            let query = input.read(cx).value();
            let handler = panel
                .update(cx, |panel, cx| {
                    // 在框里打字时没有任何行亮着。
                    if let Some(group) = panel.group.clone() {
                        group.set_active(None, cx);
                    }
                    panel.synced = None;
                    cx.notify();
                    panel
                        .search
                        .as_ref()
                        .and_then(|search| search.on_value_change.clone())
                })
                .ok()
                .flatten();
            if let Some(handler) = handler {
                handler(&query, window, cx);
            }
        });
        let placeholder = placeholder.clone();
        link.panel.update(cx, |panel, _| {
            panel.search = Some(SearchState {
                input,
                placeholder,
                on_value_change: None,
                clear_on_close,
                hovered: false,
                _subscription: subscription,
            });
        });
    }
    link.panel.update(cx, |panel, cx| {
        if let Some(search) = &mut panel.search {
            search.on_value_change = on_value_change;
            search.clear_on_close = clear_on_close;
            if search.placeholder != placeholder {
                search.placeholder = placeholder.clone();
                search.input.update(cx, |input, cx| {
                    input.set_placeholder(placeholder, window, cx);
                });
            }
        }
        // 受控值。
        if let Some(value) = value {
            panel.set_query(&value, window, cx);
        }
    });
}

/// 粘在顶部的搜索框。
fn search_band(
    link: &Link,
    size: ZxSize,
    surface: Hsla,
    line: Hsla,
    radius: &'static Radii,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (input, hovered) = {
        let panel = link.panel.read(cx);
        let Some(search) = &panel.search else {
            return div().into_any_element();
        };
        (search.input.clone(), search.hovered)
    };
    let focused = input.read(cx).focus_handle(cx).is_focused(window);
    let sizes = size.sizes();
    let theme = cx.zx();
    let colors = theme.colors();
    let (foreground, muted, hover) = (
        color(colors.foreground),
        color(colors.muted_foreground),
        color(colors.hover),
    );
    let fill = ease(
        ("zx-menu-search-fill", link.panel.entity_id()),
        if hovered && !focused {
            hover
        } else {
            hover.opacity(0.0)
        },
        Tier::Fast,
        window,
        cx,
    );
    let ink = ease(
        ("zx-menu-search-ink", link.panel.entity_id()),
        if hovered || focused { foreground } else { muted },
        Tier::Fast,
        window,
        cx,
    );
    let (font, line_height) = if window.last_input_was_touch() {
        (sizes.touch_field, sizes.body.line_height)
    } else {
        (sizes.body.size, sizes.body.line_height)
    };
    let line_height = if size == ZxSize::Default {
        line_height + 4.0
    } else {
        line_height + 2.0
    };
    let pad = if size == ZxSize::Default { 12.0 } else { 10.0 };

    let down = link.clone();
    let up = link.clone();
    let escape = link.clone();
    let tab = link.clone();
    let tab_back = link.clone();
    let panel = link.panel.clone();
    let click = input.clone();
    let composing = input.clone();
    let composing_up = input.clone();
    let composing_enter = input.clone();
    let composing_escape = input.clone();
    div()
        .id(("zx-menu-search", link.panel.entity_id()))
        .debug_selector(|| "zx-menu-search".into())
        .relative()
        .flex_none()
        .py(px(PADDING))
        .border_b_1()
        .border_color(line)
        .rounded_t(px(radius.container))
        .bg(surface)
        .on_hover(move |hovered, _, cx| {
            panel.update(cx, |panel, cx| {
                if let Some(search) = &mut panel.search {
                    search.hovered = *hovered;
                    cx.notify();
                }
            });
        })
        // 整条带子都是输入框的热区。
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            click.update(cx, |input, cx| input.focus(window, cx));
        })
        .capture_action(move |_: &MoveDown, window, cx| {
            if !composing.read(cx).is_composing() {
                cx.stop_propagation();
                step(&down, Move::First, window, cx);
            }
        })
        .capture_action(move |_: &MoveUp, window, cx| {
            if !composing_up.read(cx).is_composing() {
                cx.stop_propagation();
                step(&up, Move::Last, window, cx);
            }
        })
        // 回车什么也不选。
        .capture_action(move |_: &Enter, window, cx| {
            if !composing_enter.read(cx).is_composing() {
                cx.stop_propagation();
                window.prevent_default();
            }
        })
        .capture_action(move |_: &Escape, window, cx| {
            if composing_escape.read(cx).is_composing() {
                return;
            }
            match (&escape.parent, &escape.menu) {
                (Some((parent, value)), _) => close_sub(parent, value, window, cx),
                (None, Some(menu)) => close(menu, CloseReason::Escape, window, cx),
                (None, None) => return,
            }
            cx.stop_propagation();
        })
        .capture_action(move |_: &IndentInline, window, cx| {
            cx.stop_propagation();
            leave_by_tab(&tab, false, window, cx);
        })
        .capture_action(move |_: &OutdentInline, window, cx| {
            cx.stop_propagation();
            leave_by_tab(&tab_back, true, window, cx);
        })
        .child(
            div()
                .absolute()
                .top(px(PADDING))
                .bottom(px(PADDING))
                .left(px(PADDING))
                .right(px(PADDING))
                .rounded(px(radius.item))
                .bg(fill),
        )
        .child(
            div()
                .relative()
                .flex()
                .when(LayoutDirection::global(cx).is_rtl(), |d| {
                    d.flex_row_reverse()
                })
                .items_center()
                .h(px(sizes.control))
                .px(px(pad))
                .gap(px(sizes.gap))
                .child(
                    glyph(Glyph::Search)
                        .stroke_width(if focused { 2.0 } else { 1.5 })
                        .size(px(sizes.icon))
                        .text_color(ink),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .zx_text(TextRole::Body, size)
                        .text_size(px(font))
                        .line_height(px(line_height))
                        .h(px(line_height))
                        .text_color(foreground)
                        .child(Input::new(&input)),
                ),
        )
        .into_any_element()
}

/// 有内容可滚的那一边把 32px 淡到面板底色。
fn fade_layer(scroll: &ScrollHandle, surface: Hsla, corner: Pixels, top: bool) -> impl IntoElement {
    let scroll = scroll.clone();
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let max = scroll.max_offset().y;
            if max <= px(0.) {
                return;
            }
            let scrolled = -scroll.offset().y;
            let amount = |distance: Pixels| (f32::from(distance) / SCROLL_PADDING).clamp(0.0, 1.0);
            let height = px(SCROLL_PADDING);
            let clear = surface.opacity(0.0);
            if top && scrolled > px(0.) {
                let area = Bounds::new(bounds.origin, size(bounds.size.width, height));
                let gradient = linear_gradient(
                    180.,
                    linear_color_stop(surface.opacity(amount(scrolled)), 0.),
                    linear_color_stop(clear, 1.),
                );
                window.paint_quad(fill(area, gradient).corner_radii(gpui_kit::Corners {
                    top_left: corner,
                    top_right: corner,
                    ..Default::default()
                }));
            }
            if max - scrolled > px(0.) {
                let area = Bounds::new(
                    point(bounds.left(), bounds.bottom() - height),
                    size(bounds.size.width, height),
                );
                let gradient = linear_gradient(
                    180.,
                    linear_color_stop(clear, 0.),
                    linear_color_stop(surface.opacity(amount(max - scrolled)), 1.),
                );
                window.paint_quad(fill(area, gradient).corner_radii(gpui_kit::Corners {
                    bottom_left: corner,
                    bottom_right: corner,
                    ..Default::default()
                }));
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// 覆盖式滚动条:不占宽度;指针在面板上或正在滚动时显示,停下后淡出(`moderate`)。
fn scrollbar(link: &Link, scroll: &ScrollHandle, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let panel = link.panel.clone();
    let scroll = scroll.clone();
    let overlay = cx.zx().colors().overlay;
    let _ = window;
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| {
            let max = scroll.max_offset().y;
            // 触屏直接滑动内容,不画滚动条。
            if max <= px(0.) || window.last_input_was_touch() {
                return;
            }
            let now = cx.background_executor().now();
            let offset = -scroll.offset().y;
            let pointer = window.mouse_position();
            let track = Bounds::new(
                point(bounds.right() - px(12.), bounds.top() + px(4.)),
                size(px(10.), bounds.size.height - px(8.)),
            );
            let content = bounds.size.height + max;
            let length = (track.size.height * (bounds.size.height / content)).max(px(24.));
            let travel = track.size.height - length;
            let thumb_y = track.top() + travel * (offset / max).clamp(0.0, 1.0);
            let (opacity, over, held) = panel.update(cx, |state, cx| {
                let inside = state.bounds.get().contains(&pointer);
                let bar = state.bar.get_or_insert_with(|| Bar {
                    reveal: Reveal::new(false, Tier::Moderate, cx),
                    offset,
                    scrolled: None,
                    grab: None,
                    over: false,
                });
                if bar.offset != offset {
                    bar.offset = offset;
                    bar.scrolled = Some(now);
                }
                let recent = bar.scrolled.is_some_and(|at| {
                    now.saturating_duration_since(at) < Tier::Moderate.token().duration
                });
                let show = inside || recent || bar.grab.is_some();
                let opacity = bar.reveal.tick(show, window, cx).clamp(0.0, 1.0);
                if recent {
                    window.request_animation_frame();
                }
                bar.over = track.contains(&pointer);
                (opacity, bar.over, bar.grab.is_some())
            });
            let width = px(if over || held { 6. } else { 4. });
            let alpha = if held {
                0.16
            } else if over {
                0.12
            } else {
                0.08
            };
            let thumb = Bounds::new(
                point(track.left() + (track.size.width - width) / 2., thumb_y),
                size(width, length),
            );
            window.paint_quad(
                fill(thumb, color_alpha(overlay, alpha * opacity)).corner_radii(width / 2.),
            );
            window.on_mouse_event({
                let panel = panel.clone();
                move |event: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture
                        && event.button == MouseButton::Left
                        && opacity > 0.0
                        && track.contains(&event.position)
                    {
                        cx.stop_propagation();
                        window.prevent_default();
                        panel.update(cx, |state, cx| {
                            if let Some(bar) = &mut state.bar {
                                bar.grab = Some((event.position.y, offset));
                                cx.notify();
                            }
                        });
                    }
                }
            });
            window.on_mouse_event({
                let (panel, scroll) = (panel.clone(), scroll.clone());
                move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    panel.update(cx, |state, cx| {
                        let Some(bar) = &mut state.bar else {
                            return;
                        };
                        if let Some((start, from)) = bar.grab
                            && travel > px(0.)
                        {
                            let next = (from + max * ((event.position.y - start) / travel))
                                .max(px(0.))
                                .min(max);
                            scroll.set_offset(point(px(0.), -next));
                            cx.notify();
                        } else if bar.over != track.contains(&event.position) {
                            cx.notify();
                        }
                    });
                }
            });
            window.on_mouse_event({
                let panel = panel.clone();
                move |_: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        panel.update(cx, |state, cx| {
                            if let Some(bar) = &mut state.bar
                                && bar.grab.take().is_some()
                            {
                                cx.notify();
                            }
                        });
                    }
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// 常驻面板的键盘焦点环:比行四周各外扩 2,行间移动用 `fast`。
fn focus_ring_layer(link: &Link, window: &mut Window, cx: &mut App) -> AnyElement {
    let panel = link.panel.clone();
    let target = window
        .last_input_was_keyboard()
        .then(|| {
            let state = panel.read(cx);
            state
                .focused_index(window)
                .and_then(|i| state.slots.get(&state.rows[i].value))
                .map(|slot| slot.bounds.clone())
        })
        .flatten();
    let theme = cx.zx();
    let ring_color = color(theme.colors().focus_ring);
    let radius = px(theme.radii().focus);
    canvas(
        |_, _, _| {},
        move |container, _, window, cx| {
            // 行的位置在本帧 prepaint 时已经量好。
            let rect = target.as_ref().map(|bounds| {
                let row = bounds.get();
                [
                    f32::from(row.left() - container.left()) - 2.0,
                    f32::from(row.top() - container.top()) - 2.0,
                    f32::from(row.size.width) + 4.0,
                    f32::from(row.size.height) + 4.0,
                ]
            });
            let (values, opacity) = panel.update(cx, |state, cx| {
                let (axes, reveal) = state.ring.get_or_insert_with(|| {
                    (
                        [SpringValue::pixels(0.0, Tier::Fast, cx); 4],
                        Reveal::new(false, Tier::Fast, cx),
                    )
                });
                if let Some(rect) = rect {
                    for (axis, to) in axes.iter_mut().zip(rect) {
                        if reveal.is_hidden() {
                            axis.snap(to);
                        } else if axis.target() != to {
                            axis.set_target(to, cx);
                        }
                    }
                }
                let opacity = reveal.tick(rect.is_some(), window, cx).clamp(0.0, 1.0);
                let values = axes.each_mut().map(|axis| {
                    let target = axis.target();
                    axis.tick(target, window, cx)
                });
                (values, opacity)
            });
            if opacity > 0.0 {
                let [x, y, width, height] = values;
                let bounds = Bounds::new(
                    container.origin + point(px(x), px(y)),
                    size(px(width), px(height)),
                );
                window.paint_quad(
                    outline(bounds, ring_color.opacity(opacity), BorderStyle::Solid)
                        .corner_radii(radius),
                );
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

/// 弹层的摆放。
pub(crate) struct Placing {
    pub side: Placement,
    pub align: Align,
    pub side_offset: Pixels,
    pub collision_padding: Pixels,
    pub width: Option<Pixels>,
    pub label: Option<SharedString>,
    pub size: ZxSize,
    /// `None` 为菜单默认的 480。
    pub max_height: Option<Pixels>,
    pub shield: Shield,
}

/// 弹层后面的透明遮挡层:按在上面只关闭弹层,不传下去。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shield {
    Full,
    /// 在锚点(字段)处挖空,打开时字段照常可用。
    AroundAnchor,
    None,
}

/// 画弹层:透明遮挡层与按 `anchor` 定位的面板。返回的元素放进 trigger 的焦点范围里。
pub(crate) fn popup(
    menu: &Entity<MenuState>,
    anchor: Bounds<Pixels>,
    content: PanelSpec,
    placing: Placing,
    sample: PresenceSample,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let Placing {
        side,
        align,
        side_offset,
        collision_padding,
        width,
        label,
        size: zx_size,
        max_height,
        shield: shielding,
    } = placing;
    if anchor == Bounds::default() {
        window.request_animation_frame();
        return Vec::new();
    }
    let (root, shown, preview) = {
        let state = menu.read(cx);
        (state.root.clone(), state.shown, state.preview.is_some())
    };
    let viewport = window.viewport_size();
    let placement = root.read(cx).placement.clone();
    let room = match side {
        Placement::Top | Placement::Bottom => {
            let gap = side_offset + collision_padding;
            (viewport.height - anchor.bottom() - gap).max(anchor.top() - gap)
        }
        Placement::Left | Placement::Right => viewport.height - collision_padding * 2.,
    };
    let actual = placement.get();
    let actual = if sample.progress > 0.0 { actual } else { side };
    let link = Link {
        menu: Some(menu.clone()),
        panel: root,
        parent: None,
        kind: PanelKind::Popup,
    };
    let content = panel(
        link,
        content,
        Frame {
            size: zx_size,
            width: width.unwrap_or_else(|| px(WIDTH).max(anchor.size.width)),
            max_height: Some(max_height.unwrap_or(px(MAX_HEIGHT)).min(room)),
            substrate: surface_level(),
            label,
            bare: None,
        },
        window,
        cx,
    );
    // 从锚点一侧进入:向下展开的从上方 4px 处落下,横向展开只淡入淡出。
    let content = match actual {
        Placement::Bottom => sample.wrap(content, Side::Top, Shift::Text, cx),
        Placement::Top => sample.wrap(content, Side::Bottom, Shift::Text, cx),
        Placement::Left | Placement::Right => div().opacity(sample.opacity()).child(content),
    };
    let mut positioner = Positioner::side(anchor)
        .placement(side)
        .align(align)
        .offset(side_offset)
        .margin(collision_padding)
        .on_position(move |resolved| placement.set(resolved.placement.unwrap_or(side)))
        .child(content);
    let mut elements = Vec::with_capacity(2);
    if shown {
        positioner = positioner.occlude();
        if !preview && shielding != Shield::None {
            let close_on_press = menu.clone();
            let press = Rc::new(move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                cx.stop_propagation();
                window.prevent_default();
                let trigger = close_on_press.read(cx).trigger_bounds.get();
                // 再按 trigger 关闭时焦点还给它,按在别处则让焦点离开。
                let reason = if trigger.contains(&event.position) {
                    CloseReason::Release
                } else {
                    CloseReason::Outside
                };
                close(&close_on_press, reason, window, cx);
            });
            // 滚轮仍然传给底下本来会滚的容器。
            let block = |index: usize, area: Bounds<Pixels>| {
                let press = press.clone();
                div()
                    .id(("zx-menu-shield", index))
                    .absolute()
                    .left(area.left())
                    .top(area.top())
                    .w(area.size.width.max(px(0.)))
                    .h(area.size.height.max(px(0.)))
                    .block_mouse_except_scroll()
                    .on_any_mouse_down(move |event, window, cx| press(event, window, cx))
            };
            let whole = Bounds::new(Point::default(), viewport);
            let areas = if shielding == Shield::AroundAnchor {
                let corner = |x, y| point(x, y);
                vec![
                    Bounds::from_corners(Point::default(), corner(viewport.width, anchor.top())),
                    Bounds::from_corners(corner(px(0.), anchor.bottom()), whole.bottom_right()),
                    Bounds::from_corners(
                        corner(px(0.), anchor.top()),
                        corner(anchor.left(), anchor.bottom()),
                    ),
                    Bounds::from_corners(
                        corner(anchor.right(), anchor.top()),
                        corner(viewport.width, anchor.bottom()),
                    ),
                ]
            } else {
                vec![whole]
            };
            let shield = div()
                .w(viewport.width)
                .h(viewport.height)
                .relative()
                .children(
                    areas
                        .into_iter()
                        .enumerate()
                        .map(|(index, area)| block(index, area)),
                );
            elements.push(
                deferred(
                    Positioner::corner(Anchor::TopLeft, Point::default())
                        .margin(px(0.))
                        .child(shield),
                )
                .with_priority(layer_priority(POPUP_PRIORITY))
                .into_any_element(),
            );
        }
    }
    elements.push(
        deferred(positioner)
            .with_priority(layer_priority(POPUP_PRIORITY))
            .into_any_element(),
    );
    elements
}
