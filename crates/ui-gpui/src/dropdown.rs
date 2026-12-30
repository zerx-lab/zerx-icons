//! `Dropdown`(常驻面板)与 `DropdownMenu`(弹出菜单)。手感记录见 `components/dropdown/craft.md`,
//! 行为都在 `menu.rs`。
//!
//! ```ignore
//! DropdownMenu::new("options")
//!     .child(DropdownTrigger::new(Button::new("open").text("Options")))
//!     .child(DropdownContent::new().child(MenuItem::new("edit").label("Edit")))
//! ```

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::Placement;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, px,
};

pub use gpui_kit::base::Align;

use crate::button::Button;
use crate::menu::{
    self, Entry, Frame, Link, ListOptions, MenuEntry, MenuIcon, MenuItem, MenuState, OpenChange,
    PanelKind, PanelSpec, PanelState, Placing, SIDE_OFFSET, SUB_ALIGN_OFFSET, SUB_WIDTH,
    SearchField, Shield, SubMenu, TriggerOptions, WIDTH,
};
use crate::primitives::Side;
use crate::theme::{ZxSize, resolve_size, surface_level};

/// 不区分大小写的包含匹配,保持原顺序。
pub fn filter_by_query<'a, T>(
    items: &'a [T],
    query: &str,
    text_of: impl Fn(&T) -> &str,
) -> Vec<&'a T> {
    let needle = query.trim().to_lowercase();
    items
        .iter()
        .filter(|item| needle.is_empty() || text_of(item).to_lowercase().contains(&needle))
        .collect()
}

/// 查询非空且与任何标签都不完全相同时,可以由它新建一项(排在所有匹配之后)。
pub fn can_create(query: &str, labels: impl IntoIterator<Item = impl AsRef<str>>) -> bool {
    let needle = query.trim().to_lowercase();
    !needle.is_empty()
        && !labels
            .into_iter()
            .any(|label| label.as_ref().to_lowercase() == needle)
}

/// 新建行的文字:`Create “查询”`。
pub fn create_item_label(query: &str) -> String {
    format!("Create “{}”", query.trim())
}

macro_rules! entry_children {
    ($name:ident) => {
        impl $name {
            pub fn child(mut self, entry: impl Into<MenuEntry>) -> Self {
                self.entries.push(entry.into());
                self
            }

            pub fn children(
                mut self,
                entries: impl IntoIterator<Item = impl Into<MenuEntry>>,
            ) -> Self {
                self.entries.extend(entries.into_iter().map(Into::into));
                self
            }

            /// 可选行变为复选行:菜单保持打开,相邻的选中行共用一块背景。
            pub fn multiple(mut self, multiple: bool) -> Self {
                self.multiple = multiple;
                self
            }
        }
    };
}

/// 常驻在页面里的面板。
#[derive(IntoElement)]
pub struct Dropdown {
    id: ElementId,
    label: Option<SharedString>,
    size: Option<ZxSize>,
    multiple: bool,
    entries: Vec<MenuEntry>,
}

entry_children!(Dropdown);

impl Dropdown {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            size: None,
            multiple: false,
            entries: Vec::new(),
        }
    }

    /// 面板的可访问名称。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 固定行与字段的密度档位;不传时继承祖先的设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Dropdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(self.size, cx);
        let panel = window.use_keyed_state(self.id, cx, PanelState::inline);
        let link = Link {
            menu: None,
            panel,
            parent: None,
            kind: PanelKind::Inline,
        };
        menu::panel(
            link,
            PanelSpec {
                entries: self.entries,
                multiple: self.multiple,
                list: ListOptions::default(),
            },
            Frame {
                size,
                width: px(WIDTH),
                max_height: None,
                substrate: surface_level(),
                label: self.label,
                bare: None,
            },
            window,
            cx,
        )
    }
}

enum TriggerElement {
    Button(Box<Button>),
    Element(AnyElement),
}

/// 打开菜单的可按元素。
pub struct DropdownTrigger {
    element: TriggerElement,
    disabled: bool,
    options: TriggerOptions,
}

impl DropdownTrigger {
    /// 通常的用法:按钮拿到 trigger 的焦点和展开状态。
    pub fn new(button: Button) -> Self {
        Self::with(TriggerElement::Button(Box::new(button)))
    }

    /// 任意元素,外面套一层可聚焦、角色为按钮的容器。
    pub fn element(element: impl IntoElement) -> Self {
        Self::with(TriggerElement::Element(element.into_any_element()))
    }

    fn with(element: TriggerElement) -> Self {
        Self {
            element,
            disabled: false,
            options: TriggerOptions {
                open_on_hover: false,
                delay: Duration::from_millis(100),
                close_delay: Duration::ZERO,
            },
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 指针停在 trigger 上时也打开(预览,不移动焦点)。
    pub fn open_on_hover(mut self, open_on_hover: bool) -> Self {
        self.options.open_on_hover = open_on_hover;
        self
    }

    /// 悬停打开前的静止时间。
    pub fn delay(mut self, delay: Duration) -> Self {
        self.options.delay = delay;
        self
    }

    /// 悬停打开的菜单在指针离开后延迟关闭的时间。
    pub fn close_delay(mut self, delay: Duration) -> Self {
        self.options.close_delay = delay;
        self
    }
}

/// 弹层面板。
pub struct DropdownContent {
    pub(crate) label: Option<SharedString>,
    pub(crate) multiple: bool,
    side: Side,
    align: Align,
    pub(crate) side_offset: Pixels,
    pub(crate) align_offset: Pixels,
    pub(crate) collision_padding: Pixels,
    pub(crate) width: Option<Pixels>,
    pub(crate) entries: Vec<MenuEntry>,
}

entry_children!(DropdownContent);

impl Default for DropdownContent {
    fn default() -> Self {
        Self {
            label: None,
            multiple: false,
            side: Side::Bottom,
            align: Align::Start,
            side_offset: px(SIDE_OFFSET),
            align_offset: px(0.),
            collision_padding: px(0.),
            width: None,
            entries: Vec::new(),
        }
    }
}

impl DropdownContent {
    pub fn new() -> Self {
        Self::default()
    }

    /// 面板的可访问名称,通常与 trigger 的文字相同。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 优先出现在锚点的哪一侧,放不下时翻转。默认下方。
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// 与锚点的间距,默认 6。
    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.side_offset = offset;
        self
    }

    /// 与窗口边缘保持的最小距离,默认 0。
    pub fn collision_padding(mut self, padding: Pixels) -> Self {
        self.collision_padding = padding;
        self
    }

    /// 沿对齐方向平移,默认 0:上下两侧时是水平方向,左右两侧时是竖直方向。
    pub fn align_offset(mut self, offset: Pixels) -> Self {
        self.align_offset = offset;
        self
    }

    /// 面板宽度,默认取 288 与 trigger 宽度中较大者。
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }
}

/// [`DropdownMenu`] 的子部件。
pub enum DropdownPart {
    Trigger(DropdownTrigger),
    Content(DropdownContent),
}

impl From<DropdownTrigger> for DropdownPart {
    fn from(trigger: DropdownTrigger) -> Self {
        Self::Trigger(trigger)
    }
}

impl From<DropdownContent> for DropdownPart {
    fn from(content: DropdownContent) -> Self {
        Self::Content(content)
    }
}

/// 弹出菜单的根,持有开合状态。
#[derive(IntoElement)]
pub struct DropdownMenu {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChange>,
    disabled: bool,
    size: Option<ZxSize>,
    trigger: Option<DropdownTrigger>,
    content: Option<DropdownContent>,
    focus: Option<FocusHandle>,
    fill_trigger: bool,
}

impl DropdownMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: false,
            on_open_change: None,
            disabled: false,
            size: None,
            trigger: None,
            content: None,
            focus: None,
            fill_trigger: false,
        }
    }

    /// [`DropdownTrigger::element`] 撑满所在列(侧栏菜单行);默认按内容收窄。
    pub(crate) fn fill_trigger(mut self) -> Self {
        self.fill_trigger = true;
        self
    }

    /// 让 trigger 用调用方的焦点句柄:游走焦点的组(toolbar、侧栏菜单)要能把焦点移到它上面。
    pub(crate) fn trigger_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    pub fn child(mut self, part: impl Into<DropdownPart>) -> Self {
        match part.into() {
            DropdownPart::Trigger(trigger) => self.trigger = Some(trigger),
            DropdownPart::Content(content) => self.content = Some(content),
        }
        self
    }

    /// 受控的打开状态。
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// 非受控时的初始打开状态。
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_open_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// trigger 无法打开菜单。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 固定行与字段的密度档位;不传时继承祖先的设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(trigger) = self.trigger else {
            return div().into_any_element();
        };
        let size = resolve_size(self.size, cx);
        let default_open = self.default_open;
        let menu = window.use_keyed_state(self.id, cx, |window, cx| {
            MenuState::new(default_open, window, cx)
        });
        let disabled = self.disabled || trigger.disabled;
        menu.update(cx, |state, _| {
            state.controlled = self.open;
            state.on_open_change = self.on_open_change;
            state.disabled = disabled;
            if let Some(focus) = self.focus {
                state.trigger = focus;
            }
        });
        let sample = menu::reconcile(&menu, window, cx);
        let fill = self.fill_trigger;
        let (focus, shown) = {
            let state = menu.read(cx);
            (state.trigger.clone(), state.shown)
        };
        let element = match trigger.element {
            TriggerElement::Button(button) => {
                let mut button = button.track_focus(&focus).expanded(shown);
                if disabled {
                    button = button.disabled(true);
                }
                button.into_any_element()
            }
            TriggerElement::Element(element) => {
                let wrapper = div()
                    .id(("zx-dropdown-element", menu.entity_id()))
                    .role(Role::Button)
                    .aria_expanded(shown)
                    .flex()
                    .when(fill, |wrapper| wrapper.flex_1().min_w_0())
                    .child(element);
                if disabled {
                    wrapper.into_any_element()
                } else {
                    wrapper.track_focus(&focus).into_any_element()
                }
            }
        };
        let mut root = menu::trigger_area(&menu, element, trigger.options, cx)
            .when(fill, |root| root.flex_col());
        if sample.mounted
            && let Some(content) = self.content
        {
            let mut anchor = menu.read(cx).trigger_bounds.get();
            match content.side {
                Side::Top | Side::Bottom => anchor.origin.x += content.align_offset,
                Side::Left | Side::Right => anchor.origin.y += content.align_offset,
            }
            let side = match content.side {
                Side::Top => Placement::Top,
                Side::Bottom => Placement::Bottom,
                Side::Left => Placement::Left,
                Side::Right => Placement::Right,
            };
            root = root.children(menu::popup(
                &menu,
                anchor,
                PanelSpec {
                    entries: content.entries,
                    multiple: content.multiple,
                    list: ListOptions::default(),
                },
                Placing {
                    side,
                    align: content.align,
                    side_offset: content.side_offset,
                    collision_padding: content.collision_padding,
                    width: content.width,
                    label: content.label,
                    size,
                    max_height: None,
                    shield: Shield::Full,
                },
                sample,
                window,
                cx,
            ));
        }
        root.into_any_element()
    }
}

/// 子菜单的触发行。
pub struct DropdownSubTrigger {
    item: MenuItem,
}

impl DropdownSubTrigger {
    /// `value` 在面板内唯一。
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            item: MenuItem::new(value),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.item = self.item.label(label);
        self
    }

    pub fn icon(mut self, icon: impl Into<MenuIcon>) -> Self {
        self.item = self.item.icon(icon);
        self
    }

    /// 子菜单无法打开。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.item = self.item.disabled(disabled);
        self
    }
}

/// 子菜单面板。
pub struct DropdownSubContent {
    multiple: bool,
    side_offset: Pixels,
    align_offset: Pixels,
    width: Pixels,
    entries: Vec<MenuEntry>,
}

entry_children!(DropdownSubContent);

impl Default for DropdownSubContent {
    fn default() -> Self {
        Self {
            multiple: false,
            side_offset: px(SIDE_OFFSET),
            align_offset: px(SUB_ALIGN_OFFSET),
            width: px(SUB_WIDTH),
            entries: Vec::new(),
        }
    }
}

impl DropdownSubContent {
    pub fn new() -> Self {
        Self::default()
    }

    /// 相对触发行的偏移,默认 6(两个面板相隔 2)。
    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.side_offset = offset;
        self
    }

    /// 交叉轴偏移,默认 -4:首行与触发行齐平。
    pub fn align_offset(mut self, offset: Pixels) -> Self {
        self.align_offset = offset;
        self
    }

    /// 面板宽度,默认 224。
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
}

/// [`DropdownSub`] 的子部件。
pub enum DropdownSubPart {
    Trigger(Box<DropdownSubTrigger>),
    Content(DropdownSubContent),
}

impl From<DropdownSubTrigger> for DropdownSubPart {
    fn from(trigger: DropdownSubTrigger) -> Self {
        Self::Trigger(Box::new(trigger))
    }
}

impl From<DropdownSubContent> for DropdownSubPart {
    fn from(content: DropdownSubContent) -> Self {
        Self::Content(content)
    }
}

/// 子菜单:一个 [`DropdownSubTrigger`] 和一个 [`DropdownSubContent`]。
#[derive(Default)]
pub struct DropdownSub {
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChange>,
    trigger: Option<Box<DropdownSubTrigger>>,
    content: Option<DropdownSubContent>,
}

impl DropdownSub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, part: impl Into<DropdownSubPart>) -> Self {
        match part.into() {
            DropdownSubPart::Trigger(trigger) => self.trigger = Some(trigger),
            DropdownSubPart::Content(content) => self.content = Some(content),
        }
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_open_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl From<DropdownSub> for MenuEntry {
    fn from(sub: DropdownSub) -> Self {
        let trigger = sub.trigger.expect("DropdownSub 缺少 DropdownSubTrigger");
        let content = sub.content.unwrap_or_default();
        Self(Entry::Sub(Box::new(SubMenu {
            trigger: trigger.item,
            content: PanelSpec {
                entries: content.entries,
                multiple: content.multiple,
                list: ListOptions::default(),
            },
            side_offset: content.side_offset,
            align_offset: content.align_offset,
            width: content.width,
            open: sub.open,
            default_open: sub.default_open,
            on_open_change: sub.on_open_change,
        })))
    }
}

/// 粘在弹层顶部的搜索框。过滤由使用者做:按 `on_value_change` 只渲染命中的行。
pub struct DropdownSearch {
    field: SearchField,
}

impl Default for DropdownSearch {
    fn default() -> Self {
        Self {
            field: SearchField {
                value: None,
                default_value: SharedString::default(),
                on_value_change: None,
                placeholder: "Search…".into(),
                auto_focus: true,
                clear_on_close: true,
            },
        }
    }
}

impl DropdownSearch {
    pub fn new() -> Self {
        Self::default()
    }

    /// 受控的查询文字。
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.field.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.field.default_value = value.into();
        self
    }

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.field.on_value_change = Some(Rc::new(handler));
        self
    }

    /// 默认 `Search…`。
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.field.placeholder = placeholder.into();
        self
    }

    /// 打开菜单时聚焦输入框,默认开。
    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.field.auto_focus = auto_focus;
        self
    }

    /// 关闭菜单时清空查询,默认开。
    pub fn clear_on_close(mut self, clear: bool) -> Self {
        self.field.clear_on_close = clear;
        self
    }
}

impl From<DropdownSearch> for MenuEntry {
    fn from(search: DropdownSearch) -> Self {
        Self(Entry::Search(search.field))
    }
}

/// 无匹配时显示的提示;面板保持原高度。只在面板里没有任何行时出现。
pub struct DropdownEmpty {
    message: AnyElement,
}

impl DropdownEmpty {
    pub fn new(message: impl IntoElement) -> Self {
        Self {
            message: message.into_any_element(),
        }
    }
}

impl From<DropdownEmpty> for MenuEntry {
    fn from(empty: DropdownEmpty) -> Self {
        Self(Entry::Empty(empty.message))
    }
}

/// 后续各行的分组标题。
pub struct DropdownLabel {
    content: AnyElement,
}

impl DropdownLabel {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            content: content.into_any_element(),
        }
    }
}

impl From<DropdownLabel> for MenuEntry {
    fn from(label: DropdownLabel) -> Self {
        Self(Entry::Label(label.content))
    }
}

/// 分隔线。
#[derive(Default)]
pub struct DropdownSeparator;

impl DropdownSeparator {
    pub fn new() -> Self {
        Self
    }
}

impl From<DropdownSeparator> for MenuEntry {
    fn from(_: DropdownSeparator) -> Self {
        Self(Entry::Separator)
    }
}
