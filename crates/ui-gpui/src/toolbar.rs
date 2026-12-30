//! `Toolbar`:一条只占一个 Tab 停靠点、共用一个悬停高亮的按钮条。手感记录见
//! `components/toolbar/craft.md`;项就是 ghost [`Button`],tooltip 整条共用一个气泡。

use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::base::LayoutDirection;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Axis, ElementId, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, Orientation, ParentElement as _, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div, px,
};

use crate::button::{Button, ButtonIcon, ButtonSize, ButtonVariant};
use crate::dropdown::{DropdownContent, DropdownMenu, DropdownTrigger};
use crate::glyphs::glyph;
use crate::kbd::KbdKeys;
use crate::primitives::{Group, Highlight, Side};
use crate::selection::child_id;
use crate::theme::{ActiveZx as _, Radius, ZxSize, color, resolve_size, scoped};
use crate::tooltip::{Tooltip, TooltipGroup};

/// 带框或嵌在别的表面里。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolbarVariant {
    #[default]
    Outline,
    Ghost,
}

/// 分组里开关的关系。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolbarGroupType {
    /// 恰好保持一个按下。
    Single,
    Multiple,
}

type Action = Rc<dyn Fn(&mut Window, &mut App)>;
type PressedHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ValuesHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// 工具栏里的按钮。给了 [`Self::label`] 即为图标按钮,名称同时是 tooltip。
pub struct ToolbarButton {
    value: SharedString,
    label: Option<SharedString>,
    text: Option<SharedString>,
    icon: Option<ButtonIcon>,
    leading_icon: Option<ButtonIcon>,
    trailing_icon: Option<ButtonIcon>,
    shortcut: Option<SharedString>,
    href: Option<SharedString>,
    disabled: bool,
    loading: bool,
    active: bool,
    menu: Option<DropdownContent>,
    on_click: Option<Action>,
}

impl ToolbarButton {
    /// `value` 在工具栏内唯一。
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: None,
            text: None,
            icon: None,
            leading_icon: None,
            trailing_icon: None,
            shortcut: None,
            href: None,
            disabled: false,
            loading: false,
            active: false,
            menu: None,
            on_click: None,
        }
    }

    /// 图标按钮的可访问名称与 tooltip。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 图标按钮的图标,配合 [`Self::label`]。
    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 文字按钮的文字。
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn leading_icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.leading_icon = Some(icon.into());
        self
    }

    pub fn trailing_icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.trailing_icon = Some(icon.into());
        self
    }

    /// `"mod+z"` 这样的写法:图标按钮画在 tooltip 里,文字按钮画在末尾。只显示,不绑定按键。
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// 变成链接。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// 打开下拉菜单。
    pub fn menu(mut self, content: DropdownContent) -> Self {
        self.menu = Some(content);
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// 可按下的开关。放在带 `kind` 的 [`ToolbarGroup`] 里时状态归组,用 `value` 标识。
pub struct ToolbarToggle {
    button: ToolbarButton,
    pressed: Option<bool>,
    default_pressed: bool,
    on_pressed_change: Option<PressedHandler>,
}

impl ToolbarToggle {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            button: ToolbarButton::new(value),
            pressed: None,
            default_pressed: false,
            on_pressed_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.button = self.button.label(label);
        self
    }

    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.button = self.button.icon(icon);
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.button = self.button.text(text);
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.button = self.button.shortcut(shortcut);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    /// 受控的按下状态。
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn default_pressed(mut self, pressed: bool) -> Self {
        self.default_pressed = pressed;
        self
    }

    pub fn on_pressed_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pressed_change = Some(Rc::new(handler));
        self
    }
}

/// 与工具栏同向的一组项。
pub struct ToolbarGroup {
    id: SharedString,
    kind: Option<ToolbarGroupType>,
    value: Option<Vec<SharedString>>,
    default_value: Vec<SharedString>,
    on_value_change: Option<ValuesHandler>,
    aria_label: Option<SharedString>,
    parts: Vec<ToolbarPart>,
}

impl ToolbarGroup {
    /// `id` 在工具栏内唯一。
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            kind: None,
            value: None,
            default_value: Vec::new(),
            on_value_change: None,
            aria_label: None,
            parts: Vec::new(),
        }
    }

    pub fn kind(mut self, kind: ToolbarGroupType) -> Self {
        self.kind = Some(kind);
        self
    }

    /// 受控的按下项。
    pub fn value<S: Into<SharedString>>(mut self, value: impl IntoIterator<Item = S>) -> Self {
        self.value = Some(value.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_value<S: Into<SharedString>>(
        mut self,
        value: impl IntoIterator<Item = S>,
    ) -> Self {
        self.default_value = value.into_iter().map(Into::into).collect();
        self
    }

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn child(mut self, part: impl Into<ToolbarPart>) -> Self {
        self.parts.push(part.into());
        self
    }
}

/// 与工具栏垂直的分隔线。
#[derive(Default)]
pub struct ToolbarSeparator;

impl ToolbarSeparator {
    pub fn new() -> Self {
        Self
    }
}

/// [`Toolbar`] 的子部件。
pub enum ToolbarPart {
    Button(Box<ToolbarButton>),
    Toggle(Box<ToolbarToggle>),
    Group(ToolbarGroup),
    Separator,
    /// 不参与游走焦点与高亮的任意元素,例如输入框。
    Element(AnyElement),
}

impl From<ToolbarButton> for ToolbarPart {
    fn from(button: ToolbarButton) -> Self {
        Self::Button(Box::new(button))
    }
}

impl From<ToolbarToggle> for ToolbarPart {
    fn from(toggle: ToolbarToggle) -> Self {
        Self::Toggle(Box::new(toggle))
    }
}

impl From<ToolbarGroup> for ToolbarPart {
    fn from(group: ToolbarGroup) -> Self {
        Self::Group(group)
    }
}

impl From<ToolbarSeparator> for ToolbarPart {
    fn from(_: ToolbarSeparator) -> Self {
        Self::Separator
    }
}

/// 工具栏。
///
/// ```ignore
/// Toolbar::new("format")
///     .aria_label("Text formatting")
///     .child(ToolbarButton::new("undo").label("Undo").icon(Glyph::Undo))
///     .child(ToolbarSeparator::new())
///     .child(ToolbarToggle::new("bold").label("Bold").icon(bold))
/// ```
#[derive(IntoElement)]
pub struct Toolbar {
    id: ElementId,
    aria_label: Option<SharedString>,
    orientation: Axis,
    loop_focus: bool,
    variant: ToolbarVariant,
    size: Option<ZxSize>,
    tooltip_side: Option<Side>,
    style: StyleRefinement,
    parts: Vec<ToolbarPart>,
}

impl Toolbar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            aria_label: None,
            orientation: Axis::Horizontal,
            loop_focus: true,
            variant: ToolbarVariant::Outline,
            size: None,
            tooltip_side: None,
            style: StyleRefinement::default(),
            parts: Vec::new(),
        }
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn orientation(mut self, orientation: Axis) -> Self {
        self.orientation = orientation;
        self
    }

    /// 方向键是否首尾相接,默认是。
    pub fn loop_focus(mut self, loop_focus: bool) -> Self {
        self.loop_focus = loop_focus;
        self
    }

    pub fn variant(mut self, variant: ToolbarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// 固定全部项的尺寸档;不传跟随所在区域。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 默认横向在上、纵向在右。
    pub fn tooltip_side(mut self, side: Side) -> Self {
        self.tooltip_side = Some(side);
        self
    }

    pub fn child(mut self, part: impl Into<ToolbarPart>) -> Self {
        self.parts.push(part.into());
        self
    }

    /// 不参与游走焦点与高亮的任意元素。
    pub fn element(mut self, element: impl IntoElement) -> Self {
        self.parts
            .push(ToolbarPart::Element(element.into_any_element()));
        self
    }
}

impl Styled for Toolbar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Default)]
struct State {
    focus: HashMap<SharedString, FocusHandle>,
    /// 上次聚焦过的项,它是唯一的 Tab 停靠点。
    current: Option<SharedString>,
    pressed: HashMap<SharedString, bool>,
    groups: HashMap<SharedString, Vec<SharedString>>,
    /// 菜单开着的项,它的 tooltip 收起。
    menu: Option<SharedString>,
    /// 上一帧键盘焦点所在的项。
    lit: Option<usize>,
}

/// 摊平后的一项。
struct Entry {
    value: SharedString,
    disabled: bool,
    focus: FocusHandle,
    /// 点缝命中时执行。
    activate: Option<Action>,
}

/// 布局树:叶子引用摊平后的项。
enum Node {
    Item(Box<ItemSpec>, usize),
    Group {
        id: SharedString,
        role: Role,
        label: Option<SharedString>,
        nodes: Vec<Node>,
    },
    Separator,
    Element(AnyElement),
}

struct ItemSpec {
    button: ToolbarButton,
    /// 开关:角色与按下状态。
    toggled: Option<(Role, bool)>,
}

struct Builder<'a> {
    state: &'a Entity<State>,
    entries: Vec<Entry>,
}

struct GroupScope {
    id: SharedString,
    kind: ToolbarGroupType,
    values: Vec<SharedString>,
    controlled: bool,
    on_change: Option<ValuesHandler>,
}

impl Builder<'_> {
    fn nodes(
        &mut self,
        parts: Vec<ToolbarPart>,
        group: Option<&Rc<GroupScope>>,
        cx: &mut App,
    ) -> Vec<Node> {
        parts
            .into_iter()
            .map(|part| match part {
                ToolbarPart::Button(button) => {
                    let activate = button.on_click.clone();
                    self.item(*button, None, activate, cx)
                }
                ToolbarPart::Toggle(toggle) => self.toggle(*toggle, group, cx),
                ToolbarPart::Group(inner) => {
                    let scope = inner.kind.map(|kind| {
                        let controlled = inner.value.is_some();
                        let values = inner.value.unwrap_or_else(|| {
                            let default = inner.default_value;
                            self.state.update(cx, |state, _| {
                                state
                                    .groups
                                    .entry(inner.id.clone())
                                    .or_insert(default)
                                    .clone()
                            })
                        });
                        Rc::new(GroupScope {
                            id: inner.id.clone(),
                            kind,
                            values,
                            controlled,
                            on_change: inner.on_value_change,
                        })
                    });
                    Node::Group {
                        role: match inner.kind {
                            Some(ToolbarGroupType::Single) => Role::RadioGroup,
                            _ => Role::Group,
                        },
                        label: inner.aria_label,
                        nodes: self.nodes(inner.parts, scope.as_ref(), cx),
                        id: inner.id,
                    }
                }
                ToolbarPart::Separator => Node::Separator,
                ToolbarPart::Element(element) => Node::Element(element),
            })
            .collect()
    }

    fn toggle(
        &mut self,
        toggle: ToolbarToggle,
        group: Option<&Rc<GroupScope>>,
        cx: &mut App,
    ) -> Node {
        let ToolbarToggle {
            mut button,
            pressed,
            default_pressed,
            on_pressed_change,
        } = toggle;
        let value = button.value.clone();
        let (role, on) = match group {
            Some(group) => (
                if group.kind == ToolbarGroupType::Single {
                    Role::RadioButton
                } else {
                    Role::Button
                },
                group.values.contains(&value),
            ),
            None => (
                Role::Button,
                pressed.unwrap_or_else(|| {
                    *self
                        .state
                        .read(cx)
                        .pressed
                        .get(&value)
                        .unwrap_or(&default_pressed)
                }),
            ),
        };
        let user = button.on_click.take();
        let state = self.state.clone();
        let activate: Action = match group.cloned() {
            Some(group) => {
                let value = value.clone();
                Rc::new(move |window, cx| {
                    if let Some(user) = &user {
                        user(window, cx);
                    }
                    let current = if group.controlled {
                        group.values.clone()
                    } else {
                        state.read(cx).groups.get(&group.id).cloned().unwrap_or_default()
                    };
                    let on = current.contains(&value);
                    let next = match group.kind {
                        // 单选组不会清空。
                        ToolbarGroupType::Single if on => return,
                        ToolbarGroupType::Single => vec![value.clone()],
                        ToolbarGroupType::Multiple if on => {
                            current.into_iter().filter(|v| *v != value).collect()
                        }
                        ToolbarGroupType::Multiple => {
                            current.into_iter().chain([value.clone()]).collect()
                        }
                    };
                    if !group.controlled {
                        state.update(cx, |state, cx| {
                            state.groups.insert(group.id.clone(), next.clone());
                            cx.notify();
                        });
                    }
                    if let Some(handler) = &group.on_change {
                        handler(&next, window, cx);
                    }
                })
            }
            None => {
                let value = value.clone();
                Rc::new(move |window, cx| {
                    if let Some(user) = &user {
                        user(window, cx);
                    }
                    let next = !pressed.unwrap_or_else(|| {
                        *state
                            .read(cx)
                            .pressed
                            .get(&value)
                            .unwrap_or(&default_pressed)
                    });
                    if pressed.is_none() {
                        state.update(cx, |state, cx| {
                            state.pressed.insert(value.clone(), next);
                            cx.notify();
                        });
                    }
                    if let Some(handler) = &on_pressed_change {
                        handler(next, window, cx);
                    }
                })
            }
        };
        button.active = on;
        button.on_click = Some(activate.clone());
        self.item(button, Some((role, on)), Some(activate), cx)
    }

    fn item(
        &mut self,
        button: ToolbarButton,
        toggled: Option<(Role, bool)>,
        activate: Option<Action>,
        cx: &mut App,
    ) -> Node {
        let value = button.value.clone();
        let focus = self.state.update(cx, |state, cx| {
            state
                .focus
                .entry(value.clone())
                .or_insert_with(|| cx.focus_handle())
                .clone()
        });
        self.entries.push(Entry {
            value,
            disabled: button.disabled || button.loading,
            focus,
            activate,
        });
        Node::Item(
            Box::new(ItemSpec { button, toggled }),
            self.entries.len() - 1,
        )
    }
}

impl RenderOnce for Toolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            aria_label,
            orientation,
            loop_focus,
            variant,
            size,
            tooltip_side,
            style,
            parts,
        } = self;
        let state = window.use_keyed_state(child_id(&id, "zx-toolbar"), cx, |_, _| State::default());
        let zx = resolve_size(size, cx);
        let vertical = orientation == Axis::Vertical;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let side = tooltip_side.unwrap_or(if vertical { Side::Right } else { Side::Top });

        let mut builder = Builder {
            state: &state,
            entries: Vec::new(),
        };
        let nodes = builder.nodes(parts, None, cx);
        let mut entries = builder.entries;

        // K1:整条一个 Tab 停靠点,上次聚焦过的项,否则第一个可用项。
        let focused = entries
            .iter()
            .position(|entry| entry.focus.is_focused(window));
        if let Some(index) = focused
            && state.read(cx).current.as_ref() != Some(&entries[index].value)
        {
            let value = entries[index].value.clone();
            state.update(cx, |state, _| state.current = Some(value));
        }
        let current = state.read(cx).current.clone();
        let stop = entries
            .iter()
            .position(|e| !e.disabled && Some(&e.value) == current.as_ref())
            .or_else(|| entries.iter().position(|e| !e.disabled));
        for (index, entry) in entries.iter_mut().enumerate() {
            entry.focus = entry.focus.clone().tab_stop(Some(index) == stop);
        }

        let group = Group::new(child_id(&id, "zx-group"), window, cx);
        let lit = focused.filter(|_| window.last_input_was_keyboard());
        if state.read(cx).lit != lit {
            state.update(cx, |state, _| state.lit = lit);
            group.set_active(lit, cx);
        }

        let context = Context {
            id: &id,
            group: &group,
            entries: &entries,
            state: &state,
            zx,
            vertical,
            reversed: rtl && !vertical,
            side,
        };
        let children = context.elements(nodes, window, cx);

        let activations: Rc<[Option<Action>]> =
            entries.iter().map(|entry| entry.activate.clone()).collect();
        let keys: Rc<[(FocusHandle, bool)]> = entries
            .iter()
            .map(|entry| (entry.focus.clone(), entry.disabled))
            .collect();
        let container = group
            .container()
            .highlight(Highlight::new().radius(px(cx.zx().radii().control)))
            .on_gap_click(move |index, window, cx| {
                if let Some(activate) = &activations[index] {
                    activate(window, cx);
                }
            })
            .relative()
            .flex()
            .gap(px(2.))
            .map(|this| direction(this, vertical, rtl))
            .children(children);

        let theme = cx.zx();
        let border = color(theme.colors().border);
        let radius = match theme.radius() {
            Radius::Sharp => 1.0,
            Radius::Rounded => theme.radii().control + 5.0,
            Radius::Pill => 9999.0,
        };
        let mut root = div()
            .id(id.clone())
            .debug_selector(|| "zx-toolbar".into())
            .role(Role::Toolbar)
            .aria_orientation(if vertical {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            })
            .when_some(aria_label, |this, label| this.aria_label(label))
            .flex()
            .flex_none()
            .when(variant == ToolbarVariant::Outline, |this| {
                this.p(px(4.))
                    .border_1()
                    .border_color(border)
                    .rounded(px(radius))
            })
            .on_key_down(move |event, window, cx| {
                arrow_keys(&keys, vertical, rtl, loop_focus, event, window, cx)
            })
            .child(container);
        root.style().refine(&style);
        scoped(
            TooltipGroup::new(child_id(&id, "zx-tooltips"))
                .flex()
                .child(root),
        )
        .size(zx)
    }
}

fn direction<E: Styled>(this: E, vertical: bool, rtl: bool) -> E {
    if vertical {
        this.flex_col()
    } else if rtl {
        this.flex_row_reverse().items_center()
    } else {
        this.items_center()
    }
}

/// K2:方向键、`Home` / `End`;K3:只有焦点就在某一项上时才处理。
fn arrow_keys(
    keys: &[(FocusHandle, bool)],
    vertical: bool,
    rtl: bool,
    loop_focus: bool,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    if event.keystroke.modifiers.modified() || window.default_prevented() {
        return;
    }
    let Some(at) = keys.iter().position(|(focus, _)| focus.is_focused(window)) else {
        return;
    };
    let (mut previous, mut next) = if vertical {
        ("up", "down")
    } else {
        ("left", "right")
    };
    if rtl && !vertical {
        std::mem::swap(&mut previous, &mut next);
    }
    let enabled: Vec<usize> = (0..keys.len()).filter(|&i| !keys[i].1).collect();
    let key = event.keystroke.key.as_str();
    let target = if key == next {
        enabled
            .iter()
            .find(|&&i| i > at)
            .or(enabled.first().filter(|_| loop_focus))
    } else if key == previous {
        enabled
            .iter()
            .rev()
            .find(|&&i| i < at)
            .or(enabled.last().filter(|_| loop_focus))
    } else if key == "home" {
        enabled.first()
    } else if key == "end" {
        enabled.last()
    } else {
        return;
    };
    if let Some(&target) = target {
        window.focus(&keys[target].0, cx);
    }
    window.prevent_default();
    cx.stop_propagation();
}

struct Context<'a> {
    id: &'a ElementId,
    group: &'a Group,
    entries: &'a [Entry],
    state: &'a Entity<State>,
    zx: ZxSize,
    vertical: bool,
    reversed: bool,
    side: Side,
}

impl Context<'_> {
    fn elements(&self, nodes: Vec<Node>, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        nodes
            .into_iter()
            .map(|node| match node {
                Node::Item(spec, index) => self.item(*spec, index, cx),
                Node::Group {
                    id,
                    role,
                    label,
                    nodes,
                } => div()
                    .id(child_id(self.id, format!("group-{id}")))
                    .debug_selector(move || format!("zx-toolbar-group-{id}"))
                    .role(role)
                    .when_some(label, |this, label| this.aria_label(label))
                    .flex()
                    .gap(px(2.))
                    .when(self.vertical, |this| this.flex_col())
                    .when(!self.vertical, |this| this.items_center())
                    .when(self.reversed, |this| this.flex_row_reverse())
                    .children(self.elements(nodes, window, cx))
                    .into_any_element(),
                Node::Separator => self.separator(cx),
                Node::Element(element) => element,
            })
            .collect()
    }

    /// A6:横条里是竖线,竖条里是横线,交叉轴居中。
    fn separator(&self, cx: &App) -> AnyElement {
        let length = match self.zx {
            ZxSize::Default => 20.0,
            ZxSize::Compact => 16.0,
        };
        let line = div()
            .debug_selector(|| "zx-toolbar-separator".into())
            .flex_none()
            .bg(color(cx.zx().colors().border));
        let line = if self.vertical {
            line.w(px(length)).h(px(1.)).my(px(4.))
        } else {
            line.w(px(1.)).h(px(length)).mx(px(4.))
        };
        div()
            .flex()
            .justify_center()
            .items_center()
            .child(line)
            .into_any_element()
    }

    fn item(
        &self,
        spec: ItemSpec,
        index: usize,
        cx: &mut App,
    ) -> AnyElement {
        let ItemSpec {
            button: item,
            toggled,
        } = spec;
        let entry = &self.entries[index];
        let value = item.value.clone();
        let lit = self.group.active(cx) == Some(index);
        let foreground = color(cx.zx().colors().foreground);
        let icon_only = item.label.is_some() && item.text.is_none();
        let held = item.active;
        let menu_open = self.state.read(cx).menu.as_ref() == Some(&value);

        let mut button = Button::new(child_id(self.id, format!("item-{value}")))
            .variant(ButtonVariant::Ghost)
            .track_focus(&entry.focus)
            .tab_stop(entry.focus.tab_stop)
            .lit(lit)
            .disabled(item.disabled)
            .loading(item.loading)
            .active(item.active)
            .when(held || menu_open, |button| button.text_color(foreground));
        if let Some((role, on)) = toggled {
            button = button.toggled(role, on);
        }
        if let Some(href) = item.href {
            button = button.href(href);
        }
        if let Some(click) = item.on_click {
            button = button.on_click(move |_, window, cx| click(window, cx));
        }
        if icon_only {
            button = button
                .size(match self.zx {
                    ZxSize::Default => ButtonSize::Icon,
                    ZxSize::Compact => ButtonSize::IconCompact,
                })
                .when_some(item.label.clone(), |button, label| button.label(label))
                .when_some(item.icon, |button, icon| match icon {
                    ButtonIcon::Glyph(name) => button.child(glyph(name)),
                    ButtonIcon::Element(element) => button.child(element),
                });
        } else {
            button = button
                .when_some(item.text, |button, text| button.text(text))
                .when_some(item.label.clone(), |button, label| button.label(label))
                .when_some(item.leading_icon.or(item.icon), |button, icon| {
                    button.leading_icon(icon)
                })
                .when_some(item.trailing_icon, |button, icon| button.trailing_icon(icon))
                .when_some(item.shortcut.clone(), |button, keys| {
                    button.shortcut(KbdKeys::Shortcut(keys))
                });
        }

        let element = match item.menu {
            Some(content) => {
                let state = self.state.clone();
                let value = value.clone();
                DropdownMenu::new(child_id(self.id, format!("menu-{value}")))
                    .trigger_focus(&entry.focus)
                    .on_open_change(move |open, _, cx| {
                        state.update(cx, |state, cx| {
                            state.menu = open.then(|| value.clone());
                            cx.notify();
                        })
                    })
                    .child(DropdownTrigger::new(button).disabled(item.disabled))
                    .child(content)
                    .into_any_element()
            }
            None => button.into_any_element(),
        };
        let element = match item.label {
            Some(label) => Tooltip::new(child_id(self.id, format!("tooltip-{value}")))
                .content(label)
                .when_some(item.shortcut, |tooltip, keys| {
                    tooltip.shortcut(KbdKeys::Shortcut(keys))
                })
                .side(self.side)
                .when(menu_open, |tooltip| tooltip.open(false))
                .child(element)
                .into_any_element(),
            None => element,
        };
        let selector = value;
        let element = div()
            .debug_selector(move || format!("zx-toolbar-item-{selector}"))
            .flex()
            .when(self.vertical, |this| this.flex_col())
            .child(element);
        self.group
            .item(index, element)
            .selected(toggled.is_some_and(|(_, on)| on))
            .disabled(entry.disabled)
            .into_any_element()
    }
}
