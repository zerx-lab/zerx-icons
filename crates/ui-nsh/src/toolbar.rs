//! Toolbar。手感记录见 `components/toolbar/craft.md`。
//!
//! 项就是 ghost [`Button`],经 [`ButtonSlot`] 接进整条的高亮与单一 Tab 停靠点。没有用
//! `nsh_base::toolbar` 的焦点环:它只认不带外层回调的按钮(打开下拉菜单的项会漏掉),
//! 也不能在端点停住(`loop={false}`);角色与朝向沿用它的写法。

use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::element::{Owner, layout_rtl};
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::accordion::AccordionValue;
use crate::button::{ButtonSize, ButtonSlot, ButtonVariant, ToggleSlot, button};
use crate::kbd::Keys;
use crate::primitives::{Group, Highlight, Roving, group, highlight, roving};
use crate::theme::{
    RadiusStyle, Size, color, config, current_size, radius, scope_size,
};
use crate::tooltip::{TooltipSide, tooltip, tooltip_group};

#[cfg(test)]
mod tests;

/// 项间距。
const GAP: f32 = 2.0;
/// 外框内边距。
const PADDING: f32 = 4.0;
/// 分隔线两侧(沿工具栏方向)的外边距。
const SEPARATOR_MARGIN: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToolbarOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToolbarVariant {
    #[default]
    Outline,
    Ghost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum ToolbarGroupType {
    Single,
    Multiple,
}

type Activators = Stored<BTreeMap<usize, Rc<dyn Fn()>>>;

#[derive(Clone)]
struct BarContext {
    vertical: Memo<bool>,
    looping: Prop<bool>,
    side: Memo<TooltipSide>,
    items: Group,
    hover: Highlight,
    roving: Roving,
    /// 序号 → 是否禁用,决定唯一的 Tab 停靠点。增删后由位置测量触发重算。
    disabled: Stored<BTreeMap<usize, Prop<bool>>>,
    /// 上次聚焦或按过的项。
    last: Signal<Option<usize>>,
    stop: Memo<Option<usize>>,
    activators: Activators,
}

#[derive(Clone)]
struct GroupContext {
    kind: ToolbarGroupType,
    values: Memo<Vec<SharedString>>,
    toggle: Rc<dyn Fn(SharedString)>,
}

/// 可用的项,按画出的位置排。序号按组件创建顺序给,嵌在分组或下拉触发器里的项
/// 比后面的兄弟项创建得晚,不能当顺序用。
fn ordered(items: &Group, disabled: Stored<BTreeMap<usize, Prop<bool>>>, vertical: bool) -> Vec<usize> {
    let reverse = !vertical && layout_rtl();
    // 位置量到或项增删后重算
    items.rects.with(|_| ());
    let mut found: Vec<(f32, usize)> = disabled.with(|all| {
        all.iter()
            .filter(|(_, off)| !off.get())
            .map(|(&index, _)| {
                let at = items.rect(index).map_or(0.0, |rect| {
                    if vertical {
                        rect.y
                    } else if reverse {
                        -rect.x
                    } else {
                        rect.x
                    }
                });
                (at, index)
            })
            .collect()
    });
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    found.into_iter().map(|(_, index)| index).collect()
}

fn bar_context() -> BarContext {
    use_context::<BarContext>().expect("Toolbar 的部件要放在 <Toolbar> 里")
}

/// The props of [`Toolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarProps {
    /// Accessible name of the toolbar. Every toolbar needs one.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Stacking direction and which arrow keys move focus.
    #[prop(default)]
    pub orientation: Prop<ToolbarOrientation>,
    /// Arrowing past either end wraps to the other.
    #[prop(default = true)]
    pub r#loop: Prop<bool>,
    /// A hairline frame around the items, or none for use inside another surface.
    #[prop(default)]
    pub variant: Prop<ToolbarVariant>,
    /// Pins every item to 36px or 28px. Follows the surrounding setting when omitted.
    pub size: Prop<Option<Size>>,
    /// The side every tooltip opens on. Top for horizontal toolbars and right for vertical ones
    /// by default.
    pub tooltip_side: Prop<Option<TooltipSide>>,
    /// Buttons, toggles, groups and separators.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A row or column of controls with a single tab stop and one hover highlight.
#[component]
pub fn Toolbar(props: ToolbarProps) -> impl IntoElement {
    let _ = scope_size(move || props.size.get());
    let vertical = computed(move || props.orientation.get() == ToolbarOrientation::Vertical);
    let side = computed(move || {
        props.tooltip_side.get().unwrap_or(if vertical.get() {
            TooltipSide::Right
        } else {
            TooltipSide::Top
        })
    });
    let items = group();
    // 按下的开关不参与悬停,高亮也不从它身上滑过
    let hover = highlight(items.clone()).no_crossing();
    let roving = roving(items.clone());
    roving.light(hover.clone());
    let disabled = stored(BTreeMap::<usize, Prop<bool>>::new());
    let last = signal(None::<usize>);
    let stop = computed({
        let items = items.clone();
        move || {
            let last = last.get().filter(|index| {
                disabled.with(|all| all.get(index).is_some_and(|off| !off.get()))
            });
            last.or_else(|| ordered(&items, disabled, vertical.get()).first().copied())
        }
    });
    let activators: Activators = stored(BTreeMap::new());
    provide_context(BarContext {
        vertical,
        looping: props.r#loop,
        side,
        items: items.clone(),
        hover: hover.clone(),
        roving,
        disabled,
        last,
        stop,
        activators,
    });

    let row = view()
        .flex_row()
        .items_center()
        .gap(px(GAP))
        .style_when(move || vertical.get(), |s| s.flex_col().items_stretch());
    let row = hover
        // 点在缝里等于点亮着的项
        .attach(row, move |index| {
            if let Some(activate) = activators.with(|all| all.get(&index).cloned()) {
                activate();
            }
        })
        .focusable(false)
        .child(
            hover
                .follower_view()
                .bg(color(|p| p.hover))
                .rounded(radius(|r| r.control)),
        )
        .child(props.children);
    let framed = computed(move || props.variant.get() == ToolbarVariant::Outline);
    // 高亮按内层容器量位置,边框放在外层
    let frame = view()
        .role(AccessibilityRole::Toolbar)
        .optional_label(move || Some(props.label.get()).filter(|label| !label.is_empty()))
        .accessibility_orientation(move || {
            Some(if vertical.get() {
                Axis::Vertical
            } else {
                Axis::Horizontal
            })
        })
        .style_when(
            move || framed.get(),
            |s| {
                s.p(px(PADDING))
                    .border_1()
                    .border_color(color(|p| p.border))
                    .rounded(move || -> Length {
                        px(match config().radius {
                            RadiusStyle::Sharp => 1.0,
                            RadiusStyle::Rounded => 13.0,
                            RadiusStyle::Pill => 9999.0,
                        })
                        .into()
                    })
            },
        )
        .child(row);
    // 整条共用一个气泡
    tooltip_group().child(frame)
}

/// The parts of an item shared by buttons and toggles.
struct Item {
    label: Prop<Option<SharedString>>,
    shortcut: Prop<Keys>,
    leading_icon: Prop<Option<Slot>>,
    trailing_icon: Prop<Option<Slot>>,
    loading: Prop<bool>,
    disabled: Prop<bool>,
    as_child: Prop<bool>,
    children: Prop<Children>,
}

/// 把一项接进工具栏。`toggle` 是开关状态,`activate` 是点按。
fn item(props: Item, toggle: Option<(bool, Memo<bool>)>, activate: impl Fn() + Clone + 'static) -> AnyElement {
    let bar = bar_context();
    let index = bar.roving.claim();
    let disabled = props.disabled;
    let pressed = computed(move || toggle.is_some_and(|(_, on)| on.get()));

    let mut slot = ButtonSlot::inherit();
    // 点在缝里时,外层触发器(如下拉菜单)的回调也要走到
    let (outer_down, outer_press) = (slot.on_press_down.clone(), slot.on_press.clone());
    let own = activate.clone();
    bar.activators.with(|all| {
        all.insert(
            index,
            Rc::new(move || {
                if disabled.get_untracked() {
                    return;
                }
                outer_down.iter().for_each(|handler| handler());
                outer_press.iter().for_each(|handler| handler());
                own();
            }),
        )
    });
    bar.roving.register(index, slot.anchor());
    // loading 中的按钮同样拿不到焦点,方向键与停靠点一并跳过
    let loading = props.loading;
    let skipped = Prop::bind(move || disabled.get() || loading.get());
    bar.disabled.with(|all| all.insert(index, skipped));
    let (registry, activators) = (bar.disabled, bar.activators);
    cleanup(move || {
        activators.try_with(|all| all.remove(&index));
        registry.try_with(|all| all.remove(&index));
    });
    let entry = bar.items.item(index, move || disabled.get(), move || pressed.get());

    let expanded = slot.expanded.clone();
    let hover = bar.hover.clone();
    slot.lit = Some(Rc::new(move || {
        pressed.get()
            || (!disabled.get() && hover.active() == Some(index))
            || expanded.as_ref().is_some_and(|open| open())
    }));
    let stop = bar.stop;
    slot.tab_stop = Some(Rc::new(move || stop.get() == Some(index)));
    slot.toggle = toggle.map(|(radio, on)| ToggleSlot {
        radio,
        on: Rc::new(move || on.get()),
    });
    let last = bar.last;
    slot.on_press_down.push(Rc::new(move || last.set(Some(index))));
    let (focus, owner) = (bar.roving.clone(), Owner::current());
    slot.on_focus.push(Rc::new(move |on| {
        if on {
            focus.has_focus(index);
            last.set(Some(index));
        } else {
            focus.lost_focus(index, &owner);
        }
    }));
    let (keys, items, vertical, looping, registry) = (
        bar.roving.clone(),
        bar.items.clone(),
        bar.vertical,
        bar.looping,
        bar.disabled,
    );
    slot.on_key_down.push(Rc::new(move |event: &KeyEvent| {
        let modifiers = event.modifiers;
        if modifiers.alt || modifiers.ctrl || modifiers.cmd || modifiers.shift {
            return;
        }
        let (back, forward) = if vertical.get_untracked() {
            ("ArrowUp", "ArrowDown")
        } else if layout_rtl() {
            ("ArrowRight", "ArrowLeft")
        } else {
            ("ArrowLeft", "ArrowRight")
        };
        let delta = match &*event.key {
            key if key == forward => Some(1),
            key if key == back => Some(-1),
            "Home" | "End" => None,
            _ => return,
        };
        let order = untracked(|| ordered(&items, registry, vertical.get()));
        let target = match delta {
            None if &*event.key == "Home" => order.first().copied(),
            None => order.last().copied(),
            Some(delta) => order.iter().position(|&at| at == index).and_then(|at| {
                let next = at as isize + delta;
                let count = order.len() as isize;
                // 不循环时停在端点
                if looping.get_untracked() {
                    order.get(next.rem_euclid(count) as usize).copied()
                } else {
                    usize::try_from(next).ok().and_then(|next| order.get(next).copied())
                }
            }),
        };
        if let Some(target) = target.filter(|&target| target != index) {
            // 不可停靠的项拿不到焦点:先把停靠点挪过去
            last.set(Some(target));
            keys.focus(target);
        }
    }));
    slot.provide();

    let Item {
        label,
        shortcut,
        leading_icon,
        trailing_icon,
        loading,
        as_child,
        children,
        ..
    } = props;
    let content = if as_child.get_untracked() {
        // 唯一子元素(如链接按钮)自己接住上面的回调
        children.into_element()
    } else {
        let mut control = button()
            .variant(ButtonVariant::Ghost)
            .disabled(disabled)
            .loading(loading)
            .active(move || pressed.get())
            .on_click(activate);
        let iconic = label.get_untracked().is_some();
        if iconic {
            control = control
                .size(move || {
                    Some(match current_size() {
                        Size::Default => ButtonSize::Icon,
                        Size::Compact => ButtonSize::IconCompact,
                    })
                })
                .label(label)
                .leading_icon(view().child(children));
        } else {
            if leading_icon.get_untracked().is_some() {
                control = control
                    .leading_icon(view().child(leading_icon.place(|place| place.flex_shrink_0())));
            }
            if trailing_icon.get_untracked().is_some() {
                control = control
                    .trailing_icon(view().child(trailing_icon.place(|place| place.flex_shrink_0())));
            }
            control = control
                .shortcut(shortcut)
                .child(text("").whitespace_nowrap().child(children));
        }
        if iconic {
            let expanded = use_context::<ButtonSlot>().and_then(|slot| slot.expanded);
            let side = bar.side;
            tooltip()
                .content(move || label.get().unwrap_or_default())
                .shortcut(shortcut)
                .side(move || side.get())
                // 自己的菜单开着时不叠气泡
                .open(move || {
                    expanded
                        .as_ref()
                        .is_some_and(|open| open())
                        .then_some(false)
                })
                .child(control)
                .into_element()
        } else {
            control.into_element()
        }
    };
    entry
        .attach(view().flex_col().flex_shrink_0())
        .child(content)
        .into_element()
}

/// The props of [`ToolbarButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarButtonProps {
    /// Makes it an icon button: its accessible name and tooltip, with the icon as children.
    pub label: Prop<Option<SharedString>>,
    /// Key caps in an icon button's tooltip or at the end of a text button. Display only.
    #[prop(default)]
    pub shortcut: Prop<Keys>,
    /// Icon before the label of a text button.
    pub leading_icon: Prop<Option<Slot>>,
    /// Icon after the label of a text button.
    pub trailing_icon: Prop<Option<Slot>>,
    /// Shows the button's busy state.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Dimmed, not clickable, and skipped by the arrow keys.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Makes the single child, such as a link button, the item.
    #[prop(default)]
    pub as_child: Prop<bool>,
    /// Label text, or the icon of an icon button.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`ToolbarButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolbarButtonEvent {
    /// Click, Enter or Space.
    Click,
}

/// A button in a toolbar.
#[component]
pub fn ToolbarButton(props: ToolbarButtonProps, cx: Scope<ToolbarButtonEvent>) -> impl IntoElement {
    item(
        Item {
            label: props.label,
            shortcut: props.shortcut,
            leading_icon: props.leading_icon,
            trailing_icon: props.trailing_icon,
            loading: props.loading,
            disabled: props.disabled,
            as_child: props.as_child,
            children: props.children,
        },
        None,
        move || cx.emit(ToolbarButtonEvent::Click),
    )
}

/// The props of [`ToolbarToggle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarToggleProps {
    /// Controlled pressed state outside a typed group.
    pub pressed: Prop<Option<bool>>,
    /// Initial pressed state when uncontrolled.
    #[prop(default)]
    pub default_pressed: Prop<bool>,
    /// Its value inside a group that has a type.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Accessible name and tooltip of an icon toggle.
    pub label: Prop<Option<SharedString>>,
    /// Key caps in the tooltip or at the end of the label.
    #[prop(default)]
    pub shortcut: Prop<Keys>,
    /// Dimmed, not clickable, and skipped by the arrow keys.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Icon or label text.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`ToolbarToggle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolbarToggleEvent {
    /// Called on press, before the state changes.
    Click,
    /// The new pressed state.
    #[args(pressed)]
    PressedChange(bool),
}

/// A button that stays pressed.
#[component]
pub fn ToolbarToggle(props: ToolbarToggleProps, cx: Scope<ToolbarToggleEvent>) -> impl IntoElement {
    let grouped = use_context::<GroupContext>().filter(|_| !props.value.get_untracked().is_empty());
    let own = signal(props.default_pressed.get_untracked());
    let on = computed({
        let grouped = grouped.as_ref().map(|group| group.values);
        move || match grouped {
            Some(values) => {
                let value = props.value.get();
                values.with(|values| values.contains(&value))
            }
            None => props.pressed.get().unwrap_or_else(|| own.get()),
        }
    });
    let radio = grouped
        .as_ref()
        .is_some_and(|group| group.kind == ToolbarGroupType::Single);
    let activate = move || {
        cx.emit(ToolbarToggleEvent::Click);
        match &grouped {
            Some(group) => (group.toggle)(props.value.get_untracked()),
            None => {
                let next = !on.get_untracked();
                if props.pressed.get_untracked().is_none() {
                    own.set(next);
                }
                cx.emit(ToolbarToggleEvent::PressedChange(next));
            }
        }
    };
    item(
        Item {
            label: props.label,
            shortcut: props.shortcut,
            leading_icon: Prop::default(),
            trailing_icon: Prop::default(),
            loading: Prop::default(),
            disabled: props.disabled,
            as_child: Prop::default(),
            children: props.children,
        },
        Some((radio, on)),
        activate,
    )
}

/// The props of [`ToolbarGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarGroupProps {
    /// Makes the toggles share one value: single acts as a radio group that never empties,
    /// multiple allows any number. Read once.
    pub r#type: Prop<Option<ToolbarGroupType>>,
    /// Controlled value: a string for single, an array for multiple.
    pub value: Prop<Option<AccordionValue>>,
    /// Initial value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<AccordionValue>,
    /// Accessible name of the group, such as Alignment.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Items in the group.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`ToolbarGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolbarGroupEvent {
    /// The value changed.
    #[args(value)]
    ValueChange(AccordionValue),
}

/// A run of related items, optionally sharing one value.
#[component]
pub fn ToolbarGroup(props: ToolbarGroupProps, cx: Scope<ToolbarGroupEvent>) -> impl IntoElement {
    let vertical = bar_context().vertical;
    let kind = props.r#type.get_untracked();
    if let Some(kind) = kind {
        let own = signal(props.default_value.get_untracked().values().to_vec());
        let values = computed(move || match props.value.get() {
            Some(value) => value.values().to_vec(),
            None => own.get(),
        });
        let toggle = move |value: SharedString| {
            let mut next = values.get_untracked();
            let on = next.contains(&value);
            let emitted = match kind {
                // 单选组不会清空
                ToolbarGroupType::Single if on => return,
                ToolbarGroupType::Single => {
                    next = vec![value.clone()];
                    AccordionValue::One(value)
                }
                ToolbarGroupType::Multiple => {
                    if on {
                        next.retain(|other| *other != value);
                    } else {
                        next.push(value);
                    }
                    AccordionValue::Many(next.clone())
                }
            };
            if props.value.get_untracked().is_none() {
                own.set(next);
            }
            cx.emit(ToolbarGroupEvent::ValueChange(emitted));
        };
        provide_context(GroupContext {
            kind,
            values,
            toggle: Rc::new(toggle),
        });
    }
    view()
        .flex_row()
        .items_center()
        .gap(px(GAP))
        .style_when(move || vertical.get(), |s| s.flex_col().items_stretch())
        .role(if kind == Some(ToolbarGroupType::Single) {
            AccessibilityRole::Radiogroup
        } else {
            AccessibilityRole::Group
        })
        .optional_label(move || Some(props.label.get()).filter(|label| !label.is_empty()))
        .child(props.children)
}

/// The props of [`ToolbarSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarSeparatorProps {}

/// A hairline between runs of items.
#[component]
pub fn ToolbarSeparator(_props: ToolbarSeparatorProps) -> impl IntoElement {
    let vertical = bar_context().vertical;
    let length = || -> Length {
        px(match current_size() {
            Size::Default => 20.0,
            Size::Compact => 16.0,
        })
        .into()
    };
    let thickness = move |across: bool| -> Length { if across { length() } else { px(1.0).into() } };
    view()
        .flex_shrink_0()
        .self_center()
        .w(move || thickness(vertical.get()))
        .h(move || thickness(!vertical.get()))
        .mx(move || -> Length { px(if vertical.get() { 0.0 } else { SEPARATOR_MARGIN }).into() })
        .my(move || -> Length { px(if vertical.get() { SEPARATOR_MARGIN } else { 0.0 }).into() })
        .bg(color(|p| p.border))
}
