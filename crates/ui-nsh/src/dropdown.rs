//! Dropdown:常驻面板或 trigger 弹出的菜单,手感记录见 `components/dropdown/craft.md`。
//!
//! 行、高亮、键盘、子菜单和搜索框的行为都在菜单引擎 [`crate::menu`] 里,这里是各部件的
//! 公开形态。弹层用原生 `overlay()`(定位、`Escape`、点外部),打开时的焦点与归还同
//! `nsh_base::menu`;没有直接用 `nsh_base::menu`,因为它没有常驻面板和搜索框,子菜单的
//! 开合时间固定,手机上换成底部面板。

use std::cell::Cell;
use std::rc::Rc;

use nsh_core::LiveRegion;
use nsh_core::prelude::*;

use crate::button::{ButtonSlot, Popup};
use crate::kbd::Keys;
use crate::menu::{
    Menu, PANEL_WIDTH, Panel, Placing, RowConfig, body, empty_height, popup, register_search, row,
    PopupCount, texts, trigger_box,
};
use crate::theme::{Size, color, palette, scope_size};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

/// `openOnHover` 默认的静止时间。
const HOVER_DELAY_MS: f32 = 100.0;

fn millis(value: f32) -> std::time::Duration {
    std::time::Duration::from_secs_f32(value.max(0.0) / 1000.0)
}

/// The props of [`Dropdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownProps {
    /// Accessible name of the always-rendered panel (the React `aria-label`).
    pub label: Prop<Option<SharedString>>,
    /// Checkable rows become checkboxes: the menu stays open and adjacent picks share one
    /// background.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Pins rows and fields to one density step; otherwise inherited from the ancestor setting.
    pub size: Prop<Option<Size>>,
    /// MenuItem, DropdownSub, DropdownSearch, DropdownLabel, DropdownSeparator.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A menu panel that is always on the page.
#[component]
pub fn Dropdown(props: DropdownProps) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    let panel = Panel::new(None, props.multiple);
    body(&panel, props.children)
        .role(AccessibilityRole::Group)
        .optional_label(props.label)
        .w(px(PANEL_WIDTH))
        .max_w_full()
}

/// The props of [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// The trigger cannot open the menu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Pins rows and fields to one density step; otherwise inherited from the ancestor setting.
    pub size: Prop<Option<Size>>,
    /// A DropdownTrigger and a DropdownContent.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuEvent {
    /// The popup opens or closes.
    OpenChange(bool),
}

/// The root of a popup menu.
#[component]
pub fn DropdownMenu(props: DropdownMenuProps, cx: Scope<DropdownMenuEvent>) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    provide_context(Menu::new(
        props.open,
        props.default_open.get_untracked(),
        props.disabled,
        move |open| cx.emit(DropdownMenuEvent::OpenChange(open)),
    ));
    trigger_box(props.children)
}

/// The props of [`DropdownTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownTriggerProps {
    /// Disables the trigger.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Also open while the pointer rests on the trigger, as a preview that does not move focus.
    #[prop(default)]
    pub open_on_hover: Prop<bool>,
    /// Rest time before a hover opens, in ms.
    pub delay: Prop<Option<f32>>,
    /// Delay before a hover-opened menu closes after the pointer leaves, in ms.
    #[prop(default)]
    pub close_delay: Prop<f32>,
    /// The pressable element that opens the menu, usually a Button.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Gives the button inside it the behavior of the menu's trigger.
#[component]
pub fn DropdownTrigger(props: DropdownTriggerProps) -> impl IntoElement {
    let children = props.children;
    if let Some(menu) = use_context::<Menu>() {
        wire(menu, props);
    }
    trigger_box(children)
}

fn wire(menu: Menu, props: DropdownTriggerProps) {
    let disabled = props.disabled;
    let mut slot = ButtonSlot::inherit();
    menu.set_anchor(slot.anchor());
    // 指针按下当帧就开合,随后的 press 不再处理。触摸时按下可能只是滚动,等 press。
    let (down, up) = menu.trigger_press(move || disabled.get_untracked());
    slot.on_press_down.push(Rc::new(down));
    slot.on_press.push(Rc::new(up));
    let hovered = menu.clone();
    slot.on_hover.push(Rc::new(move |entered| {
        if props.open_on_hover.get_untracked() && !disabled.get_untracked() {
            let delay = props.delay.get_untracked().unwrap_or(HOVER_DELAY_MS);
            hovered.hover_trigger(
                entered,
                millis(delay),
                millis(props.close_delay.get_untracked()),
            );
        }
    }));
    // trigger 上的 ↓ / ↑
    let focused = signal(false);
    slot.on_focus.push(Rc::new(move |on| focused.set(on)));
    menu.open_on_arrows(focused, move || disabled.get_untracked());
    let expanded = menu;
    slot.expanded = Some(Rc::new(move || expanded.is_open()));
    slot.popup = Some(Popup::Menu);
    slot.provide();
}

/// The props of [`DropdownContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownContentProps {
    /// Checkable rows become checkboxes: the menu stays open and adjacent picks share one
    /// background.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Preferred side of the anchor. Flips when it does not fit.
    #[prop(default = Placement::Bottom)]
    pub side: Prop<Placement>,
    /// Alignment along that side.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Gap to the anchor in px.
    pub side_offset: Prop<Option<f32>>,
    /// Minimum distance kept from the window edge in px.
    #[prop(default)]
    pub collision_padding: Prop<f32>,
    /// Panel width in px. Defaults to the wider of 288 and the trigger.
    pub width: Prop<Option<f32>>,
    /// Content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The popup panel of a menu.
#[component]
pub fn DropdownContent(props: DropdownContentProps) -> impl IntoElement {
    let Some(menu) = use_context::<Menu>() else {
        return view().into_element();
    };
    // 侧栏里的菜单左移 4px,图标与文字落在侧栏行的同两条竖线上
    let shift = use_context::<PopupCount>().map(|_| -4.0);
    popup(
        menu,
        props.multiple,
        Placing {
            side: props.side,
            align: props.align,
            align_offset: Prop::from(shift),
            offset: props.side_offset,
            margin: props.collision_padding,
            width: props.width,
            ..Placing::default()
        },
        props.children,
    )
    .into_element()
}

/// The props of [`DropdownSub`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownSubProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// A DropdownSubTrigger and a DropdownSubContent.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`DropdownSub`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownSubEvent {
    /// The submenu opens or closes.
    OpenChange(bool),
}

/// A submenu: its trigger row and its content.
#[component]
pub fn DropdownSub(props: DropdownSubProps, cx: Scope<DropdownSubEvent>) -> impl IntoElement {
    provide_context(Menu::new(
        props.open,
        props.default_open.get_untracked(),
        Prop::from(false),
        move |open| cx.emit(DropdownSubEvent::OpenChange(open)),
    ));
    view().flex_col().child(props.children)
}

/// The props of [`DropdownSubTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownSubTriggerProps {
    /// Stable, unique id of the row.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Row text.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Icon before the label.
    pub icon: Prop<Option<Slot>>,
    /// The submenu cannot open.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The row that opens a submenu.
#[component]
pub fn DropdownSubTrigger(props: DropdownSubTriggerProps) -> impl IntoElement {
    row(RowConfig {
        label: props.label,
        icon: props.icon,
        leading: Prop::from(None),
        disabled: props.disabled,
        destructive: Prop::from(false),
        checked: Prop::from(None),
        shortcut: Prop::from(Keys::default()),
        close_on_click: Prop::from(None),
        glyph: Prop::default(),
        sub: use_context::<Menu>().filter(Menu::is_sub),
        on_select: Rc::new(|| {}),
        body: None,
        trailing: None,
    })
}

/// The props of [`DropdownSubContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownSubContentProps {
    /// Checkable rows become checkboxes: the menu stays open and adjacent picks share one
    /// background.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Offset from the trigger row in px; 6 leaves 2px between the panels.
    pub side_offset: Prop<Option<f32>>,
    /// Cross-axis shift; -4 levels the first row with the trigger row.
    pub align_offset: Prop<Option<f32>>,
    /// Panel width in px.
    pub width: Prop<Option<f32>>,
    /// Content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The panel of a submenu.
#[component]
pub fn DropdownSubContent(props: DropdownSubContentProps) -> impl IntoElement {
    let Some(menu) = use_context::<Menu>().filter(Menu::is_sub) else {
        return view().into_element();
    };
    popup(
        menu,
        props.multiple,
        Placing {
            offset: props.side_offset,
            align_offset: props.align_offset,
            width: props.width,
            ..Placing::default()
        },
        props.children,
    )
    .into_element()
}

/// The props of [`DropdownSearch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownSearchProps {
    /// Controlled query.
    pub value: Prop<Option<SharedString>>,
    /// Initial query when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text.
    #[prop(default = "Search…".into())]
    pub placeholder: Prop<SharedString>,
    /// Focus the field when the menu opens.
    #[prop(default = true)]
    pub auto_focus: Prop<bool>,
    /// Reset the query when the menu closes.
    #[prop(default = true)]
    pub clear_on_close: Prop<bool>,
}

/// The events of a [`DropdownSearch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownSearchEvent {
    /// The query changes. Filter the rows you render with it.
    ValueChange(SharedString),
}

/// The search field pinned at the top of the panel.
#[component]
pub fn DropdownSearch(
    props: DropdownSearchProps,
    cx: Scope<DropdownSearchEvent>,
) -> impl IntoElement {
    let own = signal(props.default_value.get_untracked());
    let value = computed(move || props.value.get().unwrap_or_else(|| own.get()));
    let set = move |next: SharedString| {
        own.set(next.clone());
        cx.emit(DropdownSearchEvent::ValueChange(next));
    };
    if props.clear_on_close.get_untracked() {
        // 查询在下次打开时清掉,关闭动画里列表不会跳回全量。
        // 重新挂载时:受控的查询还留在使用者那里;组件函数体里 emit 时
        // 事件处理器还没接上,所以放到下一拍
        if props
            .value
            .get_untracked()
            .is_some_and(|value| !value.is_empty())
        {
            spawn(async move { set(SharedString::default()) });
        }
        // 关闭动画没走完就重新打开时面板不重新挂载
        if let Some(menu) = use_context::<Menu>() {
            let was_open = Cell::new(true);
            effect(move || {
                let open = menu.is_open();
                if !was_open.replace(open) && open {
                    untracked(|| set(SharedString::default()));
                }
            });
        }
    }
    register_search(
        move || value.get(),
        set,
        props.placeholder,
        props.auto_focus.get_untracked(),
    );
    view().hidden()
}

/// The props of [`DropdownEmpty`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownEmptyProps {
    /// Message shown when nothing matches.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The message shown when nothing matches; the panel keeps its height.
#[component]
pub fn DropdownEmpty(props: DropdownEmptyProps) -> impl IntoElement {
    let height = empty_height();
    typed(texts(props.children), TextRole::Body, Weight::NORMAL)
        .min_h(move || -> Length { px(height()).into() })
        .py(px(24.0))
        .px(px(8.0))
        .text_color(color(|p| p.muted_foreground))
        .role(AccessibilityRole::Status)
        .accessibility_live_region(|| LiveRegion::Polite)
}

/// The props of [`DropdownLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownLabelProps {
    /// Heading of the rows that follow.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A group heading.
#[component]
pub fn DropdownLabel(props: DropdownLabelProps) -> impl IntoElement {
    heading(props.children)
}

/// 分组标题的外观,选择器等列表框的标题也用它。
pub(crate) fn heading(children: Prop<Children>) -> View {
    typed(texts(children), TextRole::Caption, Weight::NORMAL)
        .justify_start()
        .flex_shrink_0()
        .py(px(6.0))
        .px(px(8.0))
        .text_color(color(|p| p.muted_foreground))
}

/// The props of [`DropdownSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownSeparatorProps {}

/// A line between groups of rows.
#[component]
pub fn DropdownSeparator(_props: DropdownSeparatorProps) -> impl IntoElement {
    divider()
}

/// 分组之间的分隔线。
pub(crate) fn divider() -> View {
    view()
        .flex_shrink_0()
        .h(px(1.0))
        .my(px(4.0))
        .mx(px(-4.0))
        .bg(move || -> AdaptiveColor {
            // border 的 60%
            let border = palette().border;
            let alpha = (border & 0xFF) * 3 / 5;
            rgba(border & !0xFF | alpha).into()
        })
}
