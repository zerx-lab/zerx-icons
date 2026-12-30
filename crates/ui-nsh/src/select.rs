//! Select:从弹出列表里选一个值的字段,手感记录见 `components/select/craft.md`。
//!
//! 弹层、行、键盘和打字定位用菜单引擎 [`crate::menu`]。NSH 没有原生表单,所以没有
//! `name` / `required`。

use std::rc::Rc;

use nsh_core::keymap::When;
use nsh_core::prelude::*;

use crate::dropdown::{divider, heading};
use crate::field::{faded, field_control};
use crate::glyphs::{Glyph, glyph_with, path_glyph, stroke_scope};
use crate::input::DIMMED;
use crate::menu::{Kind, Menu, Placing, RowConfig, Typeahead, popup_or, row};
use crate::primitives::{Tier, color_transition, fade};
use crate::theme::{Size, color, current_size, palette, radius, scope_size, sizes};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum SelectVariant {
    #[default]
    Bordered,
    Borderless,
}

#[derive(Clone, PartialEq)]
struct Item {
    value: Prop<SharedString>,
    label: Prop<SharedString>,
    icon: Prop<SharedString>,
    disabled: Prop<bool>,
}

/// 一个 [`Select`] 的值与选项,部件从 context 里拿。
#[derive(Clone)]
struct SelectState {
    value: Memo<SharedString>,
    pick: Rc<dyn Fn(SharedString)>,
    /// 全部选项,按创建顺序。弹层没打开过时也在(见 [`SelectContent`])。
    items: Signal<Vec<(u32, Item)>>,
    next: Stored<u32>,
}

impl SelectState {
    fn picked(&self) -> Option<Item> {
        let value = self.value.get();
        self.items.with(|items| {
            items
                .iter()
                .find(|(_, item)| item.value.get() == value)
                .map(|(_, item)| item.clone())
        })
    }

    /// 关闭态打字:按标签前缀直接换值,跳过禁用项。
    fn type_ahead(&self, typeahead: Typeahead, typed: &str) {
        let items: Vec<Item> = self.items.with_untracked(|items| {
            items
                .iter()
                .filter(|(_, item)| !item.disabled.get_untracked())
                .map(|(_, item)| item.clone())
                .collect()
        });
        let value = self.value.get_untracked();
        let current = items
            .iter()
            .position(|item| item.value.get_untracked() == value);
        let found = typeahead.find(typed, items.len(), current, |at| {
            items[at].label.get_untracked()
        });
        if let Some(at) = found {
            (self.pick)(items[at].value.get_untracked());
        }
    }
}

/// The props of [`Select`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectProps {
    /// Controlled value. Empty selects nothing.
    pub value: Prop<Option<SharedString>>,
    /// Initial value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Disables the whole control.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Pins rows and fields to one density step; otherwise inherited.
    pub size: Prop<Option<Size>>,
    /// A SelectTrigger and a SelectContent.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`Select`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectEvent {
    /// The user picks another value.
    ValueChange(SharedString),
    /// The popup opens or closes.
    OpenChange(bool),
}

/// A form field that picks one value from a popup list.
#[component]
pub fn Select(props: SelectProps, cx: Scope<SelectEvent>) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    provide_context(Menu::root(
        Kind::Select,
        props.open,
        props.default_open.get_untracked(),
        props.disabled,
        move |open| cx.emit(SelectEvent::OpenChange(open)),
    ));
    let own = signal(props.default_value.get_untracked());
    let source = props.value;
    let value = computed(move || source.get().unwrap_or_else(|| own.get()));
    provide_context(SelectState {
        value,
        pick: Rc::new(move |next: SharedString| {
            if next != value.get_untracked() {
                own.set(next.clone());
                cx.emit(SelectEvent::ValueChange(next));
            }
        }),
        items: signal(Vec::new()),
        next: stored(0),
    });
    view().flex_col().child(props.children)
}

/// 提供它的子树里,触发器不保留最小宽度、随内容收缩(命令菜单的筛选条)。
#[derive(Clone, Copy)]
pub(crate) struct FitContent;

/// The props of [`SelectTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectTriggerProps {
    /// Lets a label name and focus the field.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// Field style.
    #[prop(default)]
    pub variant: Prop<SelectVariant>,
    /// Icon before the value while the picked option has none.
    pub icon: Prop<Option<Slot>>,
    /// Shown while nothing is selected. Defaults to "Select…".
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Error message under the field; also tints the border. Empty means none.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Accessible name of the field.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// Disables the field.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The field that shows the value and opens the list.
#[component]
pub fn SelectTrigger(props: SelectTriggerProps) -> impl IntoElement {
    let (Some(menu), Some(state)) = (use_context::<Menu>(), use_context::<SelectState>()) else {
        return view();
    };
    let node = element_ref();
    menu.set_anchor(node);
    let off = {
        let menu = menu.clone();
        move || menu.is_disabled() || props.disabled.get()
    };
    let open = {
        let menu = menu.clone();
        computed(move || menu.is_open())
    };
    let focus_off = off.clone();
    let control = field_control(
        move || props.id.get(),
        move || {
            if !focus_off() {
                node.focus();
            }
        },
    );
    let focused = signal(false);
    let hovered = signal(false);
    effect(move || control.set_focused(focused.get()));
    let invalid = move || !props.error.get().is_empty();

    let (down, up) = menu.trigger_press(off.clone());
    menu.open_on_arrows(focused, off.clone());
    // 关着时直接打字换值
    let typeahead = Typeahead::new();
    let (typing_state, typing_off) = (state.clone(), off.clone());
    effect(move || {
        if !focused.get() || open.get() || typing_off() {
            return;
        }
        let state = typing_state.clone();
        on_key_char(
            KeyOptions {
                when: When::NotEditing,
                for_focus: true,
                ..Default::default()
            },
            move |c| state.type_ahead(typeahead, c),
        );
    });
    let space_state = state.clone();
    effect(move || {
        if focused.get() && !open.get() && typeahead.typing.get() {
            // 匹配中的空格算输入内容,不打开弹层
            let state = space_state.clone();
            on_key_with(
                "space",
                KeyOptions {
                    when: When::NotEditing,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| state.type_ahead(typeahead, " "),
            );
        }
    });

    // 图标默认线宽 1.5,悬停 2
    let stroke = stroke_scope();
    effect(move || {
        fade(
            &stroke,
            if hovered.get() { 2.0 } else { 1.5 },
            Tier::Fast,
        );
    });
    let mark = move || {
        let p = palette();
        rgba(if hovered.get() {
            p.foreground
        } else {
            p.muted_foreground
        })
    };

    let (shown, labelled) = (state.clone(), state);
    // 当前项的图标优先,否则用字段自己的
    let icon = dynamic(move || {
        let path = shown
            .picked()
            .map(|item| item.icon)
            .filter(|path| path.with(|path| !path.is_empty()));
        if path.is_none() && props.icon.get().is_none() {
            return view().hidden().into_element();
        }
        let slot = view()
            .flex_shrink_0()
            .accessibility_elements_hidden(true)
            .text_color(mark);
        match path {
            Some(path) => slot.child(path_glyph(move || path.get())),
            None => slot.child(props.icon.place(|slot| slot)),
        }
        .into_element()
    });
    let label = computed(move || labelled.picked().map(|item| item.label.get()));
    let value = text(move || {
        label.get().unwrap_or_else(|| {
            Some(props.placeholder.get())
                .filter(|placeholder| !placeholder.is_empty())
                .unwrap_or_else(|| SharedString::from("Select…"))
        })
    })
    .flex_auto()
    .min_w(px(0.0))
    .truncate()
    .text_color(move || {
        let p = palette();
        rgba(if label.with(Option::is_some) {
            p.foreground
        } else {
            p.muted_foreground
        })
    });

    let content = menu.popup_ref();
    let pressed_at = menu.clone();
    let (dim, blocked, unfocusable, stated) = (off.clone(), off.clone(), off.clone(), off.clone());
    let fit = use_context::<FitContent>().is_some();
    let field = view()
        .element_ref(&node)
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .h(move || -> Length { px(sizes(None).control).into() })
        .min_w(move || -> Length {
            px(match current_size() {
                _ if fit => 0.0,
                Size::Default => 160.0,
                Size::Compact => 128.0,
            })
            .into()
        })
        .px(move || -> Length {
            px(match current_size() {
                Size::Default => 12.0,
                Size::Compact => 10.0,
            })
            .into()
        })
        .gap(move || -> Length {
            px(match current_size() {
                Size::Default => 8.0,
                Size::Compact => 4.0,
            })
            .into()
        })
        .rounded(radius(|r| r.control))
        .border_1()
        .border_color(move || -> AdaptiveColor {
            let p = palette();
            rgba(if invalid() {
                faded(p.destructive, 0.5)
            } else if props.variant.get() == SelectVariant::Bordered {
                p.border
            } else {
                0
            })
            .into()
        })
        .bg(move || -> AdaptiveColor {
            rgba(if open.get() {
                palette().active
            } else if hovered.get() {
                palette().hover
            } else {
                0
            })
            .into()
        })
        .opacity(move || if dim() { DIMMED } else { 1.0 })
        .pointer_events(move || {
            if blocked() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .focusable(move || !unfocusable())
        .disabled(off)
        .role(AccessibilityRole::Combobox)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(open.get()),
            has_popup: true,
            invalid: invalid(),
            disabled: stated(),
            ..AccessibilityState::default()
        })
        .accessibility_controls(move || open.get().then_some(content))
        .optional_label(move || control.name(props.aria_label.get()))
        .optional_accessibility_description(move || control.description())
        .focus_visible(|style| {
            style
                .outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
                .outline_offset(px(0.0))
        })
        .on_press_down(move |event: &PressEvent| {
            pressed_at.press_at(event.page_position.y.0);
            down();
        })
        .on_press(move |_: &PressEvent| up())
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(icon)
        .child(value)
        .child(
            view()
                .flex_shrink_0()
                .accessibility_elements_hidden(true)
                .text_color(mark)
                .child(glyph_with(Glyph::ChevronDown, None, Some(2.0))),
        );

    view()
        .flex_col()
        .child(color_transition(typed(field, TextRole::Body, Weight::NORMAL)))
        .child(when(invalid, move || {
            typed(
                text(move || props.error.get()),
                TextRole::Caption,
                Weight::NORMAL,
            )
            .mt(px(4.0))
            .pl(px(12.0))
            .text_color(color(|p| p.destructive))
            .role(AccessibilityRole::Alert)
        }))
}

/// The props of [`SelectContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectContentProps {
    /// SelectItem, SelectGroup, SelectSeparator.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The popup list.
#[component]
pub fn SelectContent(props: SelectContentProps) -> impl IntoElement {
    let Some(menu) = use_context::<Menu>() else {
        return view();
    };
    let children = props.children;
    // 弹层没挂载时字段也要能显示标签、打字换值:内容藏在原处,选项照样登记自己
    view().child(popup_or(
        menu,
        Prop::from(false),
        Placing::default(),
        children,
        Some(move || vec![view().hidden().child(children).into_element()]),
    ))
}

/// The props of [`SelectItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectItemProps {
    /// Unique value of the option.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Text of the row and of the trigger; typeahead matches it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Icon before the label, also shown by the field once picked: SVG path data on a
    /// 24×24 grid. A node cannot be drawn in two places at once.
    #[prop(default)]
    pub icon: Prop<SharedString>,
    /// Disables this option.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// One option of the list.
#[component]
pub fn SelectItem(props: SelectItemProps) -> impl IntoElement {
    let (Some(menu), Some(state)) = (use_context::<Menu>(), use_context::<SelectState>()) else {
        return view().into_element();
    };
    register(
        state.clone(),
        Item {
            value: props.value,
            label: props.label,
            icon: props.icon,
            disabled: props.disabled,
        },
    );
    // 一份子节点从藏着的地方移进弹层时实例不重建,所以行跟着面板建、跟着面板拆
    dynamic(move || {
        let Some(panel) = menu.panel() else {
            return view().hidden().into_element();
        };
        provide_context(panel);
        let (value, current, pick) = (props.value, state.value, state.pick.clone());
        untracked(|| {
            row(RowConfig {
                label: props.label,
                icon: Prop::from(None),
                glyph: props.icon,
                leading: Prop::from(None),
                disabled: props.disabled,
                destructive: Prop::from(false),
                checked: Prop::bind(move || Some(current.get() == value.get())),
                shortcut: Prop::default(),
                close_on_click: Prop::from(None),
                sub: None,
                on_select: Rc::new(move || pick(value.get_untracked())),
                body: None,
                trailing: None,
            })
            .into_element()
        })
    })
    .into_element()
}

fn register(state: SelectState, item: Item) {
    let id = state.next.with(|next| {
        *next += 1;
        *next
    });
    let items = state.items;
    untracked(|| items.update(|items| items.push((id, item))));
    cleanup(move || {
        if items.try_get().is_some() {
            items.update(|items| items.retain(|(other, _)| *other != id));
        }
    });
}

/// The props of [`SelectGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectGroupProps {
    /// A SelectLabel and its items.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A group of options.
#[component]
pub fn SelectGroup(props: SelectGroupProps) -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(2.0))
        .role(AccessibilityRole::Group)
        .child(props.children)
}

/// The props of [`SelectLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectLabelProps {
    /// Group heading.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The heading of a group.
#[component]
pub fn SelectLabel(props: SelectLabelProps) -> impl IntoElement {
    heading(props.children)
}

/// The props of [`SelectSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectSeparatorProps {}

/// A line between groups of options.
#[component]
pub fn SelectSeparator(_props: SelectSeparatorProps) -> impl IntoElement {
    divider()
}
