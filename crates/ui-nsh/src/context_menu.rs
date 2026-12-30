//! Context menu:dropdown 的面板与行,开在右键位置。手感记录见
//! `components/context-menu/craft.md`。
//!
//! 内容里直接用 `MenuItem`、`DropdownSub*`、`DropdownSearch`、`DropdownLabel`、
//! `DropdownSeparator` 和 `DropdownEmpty`。Web 版的 `filter` 参数是 DOM 元素,这里没有
//! 对应:要限定范围时把每一行各自包一个 [`ContextMenuTrigger`],同一个根共用一份内容。

use nsh_core::element::layout_rtl;
use nsh_core::platform::Os;
use nsh_core::prelude::*;

use crate::menu::{Kind, Menu, Placing, Target, popup};
use crate::theme::{Size, scope_size};

/// 指针与菜单角之间的默认距离。
const OFFSET: f32 = 2.0;
/// 键盘打开时,面板起始边相对元素起始边向内的距离。
const KEY_INSET: f32 = 8.0;

/// The props of [`ContextMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuProps {
    /// Right-clicks keep the platform's own menu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Pins rows and fields to one density step; otherwise inherited from the ancestor setting.
    pub size: Prop<Option<Size>>,
    /// One or more ContextMenuTrigger and one ContextMenuContent.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`ContextMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContextMenuEvents {
    /// The menu opens or closes.
    OpenChange(bool),
}

/// The root of a menu opened where the pointer is.
#[component]
pub fn ContextMenu(props: ContextMenuProps, cx: Scope<ContextMenuEvents>) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    provide_context(Menu::root(
        Kind::Menu,
        Prop::from(None),
        false,
        props.disabled,
        move |open| cx.emit(ContextMenuEvents::OpenChange(open)),
    ));
    view().flex_col().child(props.children)
}

/// The props of [`ContextMenuTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuTriggerProps {
    /// Shrinks to the single child instead of rendering a block container.
    #[prop(default)]
    pub as_child: Prop<bool>,
    /// This area keeps the platform's menu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The area that opens the menu on right-click, Shift+F10 or the Menu key.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`ContextMenuTrigger`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContextMenuTriggerEvent {
    /// This area opened the menu; record what was clicked here.
    Open,
}

/// An area whose right-click opens the menu.
#[component]
pub fn ContextMenuTrigger(
    props: ContextMenuTriggerProps,
    cx: Scope<ContextMenuTriggerEvent>,
) -> impl IntoElement {
    let menu = use_context::<Menu>().expect("ContextMenuTrigger 要放在 <ContextMenu> 里");
    let area = element_ref();
    let (as_child, disabled, children) = (props.as_child, props.disabled, props.children);
    let off = {
        let menu = menu.clone();
        computed(move || menu.is_disabled() || disabled.get())
    };
    // 指针打开的菜单关闭后,焦点没有别处可还时落在区域自己身上:只在这段时间里可聚焦
    let armed = signal(false);
    // 监听器不能动态摘掉:禁用时换一个不带监听的容器,系统菜单才照常弹出
    dynamic(move || {
        let wrap = view()
            .flex_col()
            .element_ref(&area)
            .focusable(move || armed.get())
            .on_blur(move || armed.set(false))
            .when(as_child.get_untracked(), |wrap| wrap.items_start().self_start());
        if off.get() {
            return wrap.child(children);
        }
        let menu = menu.clone();
        wrap.on_context_menu(move |event: &ContextMenuEvent| {
            let mut at = event.page_position;
            let keyboard = event.pointer_type.is_none();
            // 键盘打开时坐标是元素起始边的底角
            if keyboard {
                let inset = if layout_rtl() { -KEY_INSET } else { KEY_INSET };
                at = point(px(at.x.0 + inset), at.y);
            } else if !matches!(os(), Os::MacOs | Os::Ios) {
                // 这两个平台按下不挪焦点,由核心还给原处
                armed.set(true);
            }
            menu.set_anchor(area);
            menu.set_point(at);
            // 键盘打开时焦点在区域里面,关闭后还回里面
            menu.return_into_anchor(keyboard && !armed.get_untracked());
            // 指针打开时记下原来的焦点,关闭时还给它
            area.focus_back_origin();
            cx.emit(ContextMenuTriggerEvent::Open);
            menu.show(Target::First, false);
        })
        .child(children)
    })
}

/// The props of [`ContextMenuContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuContentProps {
    /// Checkable rows become checkboxes: the menu stays open and adjacent picks share one
    /// background.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Gap between the pointer and the menu's corner in px.
    pub side_offset: Prop<Option<f32>>,
    /// Panel width in px.
    pub width: Prop<Option<f32>>,
    /// Minimum distance kept from the window edges in px.
    #[prop(default)]
    pub collision_padding: Prop<f32>,
    /// The same parts a Dropdown takes.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The panel of a context menu.
#[component]
pub fn ContextMenuContent(props: ContextMenuContentProps) -> impl IntoElement {
    let menu = use_context::<Menu>().expect("ContextMenuContent 要放在 <ContextMenu> 里");
    let side_offset = props.side_offset;
    popup(
        menu,
        props.multiple,
        Placing {
            offset: Prop::from(computed(move || Some(side_offset.get().unwrap_or(OFFSET)))),
            margin: props.collision_padding,
            width: props.width,
            ..Placing::default()
        },
        props.children,
    )
}
