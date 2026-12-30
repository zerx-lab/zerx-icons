//! `Combobox`:输入即过滤的下拉选择,单选或多选(chip)。手感记录见
//! `components/combobox/craft.md`;弹层、行、高亮与选中背景是 `menu.rs` 的。
//!
//! ```ignore
//! Combobox::new("framework")
//!     .items(["Next.js", "Nuxt"])
//!     .on_value_change(|values, _, _| {})
//!     .child(ComboboxInput::new().aria_label("Framework"))
//!     .child(ComboboxContent::new().empty("No framework found"))
//! ```
//!
//! 文件后半部分是和 `Autocomplete` 共用的部分:焦点留在输入框的建议列表。

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::base::input::{
    Backspace, Enter, Escape, IndentInline, InputAccessibility, InputBase, InputMode, InputState,
    MoveDown, MoveLeft, MoveRight, MoveUp, OutdentInline,
};
use gpui_kit::base::{Align as BaseAlign, Button as BaseButton, LayoutDirection, Placement};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Div, ElementId, Entity, EntityInputHandler as _, FocusHandle,
    Focusable as _, KeyDownEvent, MouseButton, Pixels, Role, ScrollHandle, SharedString,
    StyleRefinement, Window,
    canvas, div, px,
};

use crate::badge::BadgeColor;
use crate::dropdown::{can_create, create_item_label, filter_by_query};
use crate::field::field_control;
use crate::glyphs::{Glyph, glyph};
use crate::input::{TOUCH_FONT, TextHandler, TextSync, keep_unfocused, sync_text, use_text};
use crate::menu::{
    self, CloseReason, Ends, Entry, Initial, Link, ListOptions, MenuEntry, MenuIcon, MenuItem,
    MenuState, Move, OpenChange, PanelSpec, Placing, SIDE_OFFSET, Shield,
};
use crate::primitives::{
    Layout, PresenceSample, SpringValue, TextExt as _, TextRole, Tier, Weight, ease, layout_group,
    layout_item,
};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, resolve_size};

/// 新建行的值:私有区字符开头,不与使用者的值冲突。
const CREATE: &str = "\u{E000}create";

/// 一个候选项。字符串同时作为值和标签。
pub struct ComboboxItem {
    pub(crate) value: SharedString,
    pub(crate) label: SharedString,
    pub(crate) icon: Option<MenuIcon>,
    pub(crate) disabled: bool,
    color: Option<BadgeColor>,
}

impl ComboboxItem {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            color: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<MenuIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 多选 chip 的底色,取 `Badge` 的颜色。
    pub fn color(mut self, color: BadgeColor) -> Self {
        self.color = Some(color);
        self
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

impl From<&str> for ComboboxItem {
    fn from(text: &str) -> Self {
        let text = SharedString::from(text.to_owned());
        Self::new(text.clone(), text)
    }
}

impl From<SharedString> for ComboboxItem {
    fn from(text: SharedString) -> Self {
        Self::new(text.clone(), text)
    }
}

impl From<String> for ComboboxItem {
    fn from(text: String) -> Self {
        SharedString::from(text).into()
    }
}

/// 字段外观。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComboboxVariant {
    #[default]
    Bordered,
    Borderless,
}

/// 字段。多选时输入框前面排 chip。用样式方法设外框宽度。
#[derive(Default)]
pub struct ComboboxInput {
    variant: ComboboxVariant,
    placeholder: Option<SharedString>,
    icon: Option<MenuIcon>,
    error: Option<SharedString>,
    clearable: bool,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl ComboboxInput {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn variant(mut self, variant: ComboboxVariant) -> Self {
        self.variant = variant;
        self
    }

    /// 默认 `Search…`;有 chip 时不显示。
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<MenuIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 红色边框,下方显示这行文字。
    pub fn error(mut self, error: impl Into<Option<SharedString>>) -> Self {
        self.error = error.into();
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// 可访问名称。没有 `FieldLabel` 指向它时要给。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Styled for ComboboxInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 弹层。
#[derive(Default)]
pub struct ComboboxContent {
    empty: Option<SharedString>,
    all_selected: Option<SharedString>,
}

impl ComboboxContent {
    pub fn new() -> Self {
        Self::default()
    }

    /// 没有匹配时的提示。
    pub fn empty(mut self, message: impl Into<SharedString>) -> Self {
        self.empty = Some(message.into());
        self
    }

    /// `hide_selected` 把列表移空时改显示它。
    pub fn all_selected(mut self, message: impl Into<SharedString>) -> Self {
        self.all_selected = Some(message.into());
        self
    }
}

/// [`Combobox`] 的子部件。
pub enum ComboboxSlot {
    Input(Box<ComboboxInput>),
    Content(ComboboxContent),
}

impl From<ComboboxInput> for ComboboxSlot {
    fn from(input: ComboboxInput) -> Self {
        Self::Input(Box::new(input))
    }
}

impl From<ComboboxContent> for ComboboxSlot {
    fn from(content: ComboboxContent) -> Self {
        Self::Content(content)
    }
}

type ValuesHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;
type Filter = Rc<dyn Fn(&ComboboxItem, &str) -> bool>;
type Create = Rc<dyn Fn(&str, &mut Window, &mut App) -> Option<SharedString>>;
type CreateLabel = Rc<dyn Fn(&str) -> SharedString>;

/// 根。值是选中项的 `value` 列表,单选时至多一个。
///
/// `id` 同时是 [`crate::FieldLabel::html_for`] 指向的目标。
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    items: Vec<ComboboxItem>,
    multiple: bool,
    value: Option<Vec<SharedString>>,
    default_value: Vec<SharedString>,
    on_value_change: Option<ValuesHandler>,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChange>,
    filter: Option<Filter>,
    on_create: Option<Create>,
    create_label: Option<CreateLabel>,
    hide_selected: bool,
    disabled: bool,
    size: Option<ZxSize>,
    input: Option<Box<ComboboxInput>>,
    content: ComboboxContent,
    /// 当表格单元格编辑器用时:chip 是否换行。
    cell: Option<bool>,
}

impl Combobox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            multiple: false,
            value: None,
            default_value: Vec::new(),
            on_value_change: None,
            open: None,
            default_open: false,
            on_open_change: None,
            filter: None,
            on_create: None,
            create_label: None,
            hide_selected: false,
            disabled: false,
            size: None,
            input: None,
            content: ComboboxContent::default(),
            cell: None,
        }
    }

    /// 表格单元格里的编辑器:没有外框、底色和下箭头,宽度跟着单元格;
    /// `wrap` 为否时 chip 排一行,超出的部分可以横向滚。
    pub(crate) fn cell(mut self, wrap: bool) -> Self {
        self.cell = Some(wrap);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<ComboboxItem>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    pub fn child(mut self, slot: impl Into<ComboboxSlot>) -> Self {
        match slot.into() {
            ComboboxSlot::Input(input) => self.input = Some(input),
            ComboboxSlot::Content(content) => self.content = content,
        }
        self
    }

    /// 可选多个,字段里显示 chip。
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn value(mut self, value: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.value = Some(value.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_value(
        mut self,
        value: impl IntoIterator<Item = impl Into<SharedString>>,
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

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// 代替默认的标签包含匹配;查询已经 `trim` 过。
    pub fn filter(mut self, filter: impl Fn(&ComboboxItem, &str) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(filter));
        self
    }

    /// 查询不等于任何标签时多一行“新建”;返回新项的值就选中它。
    pub fn on_create(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) -> Option<SharedString> + 'static,
    ) -> Self {
        self.on_create = Some(Rc::new(handler));
        self
    }

    pub fn create_label(mut self, label: impl Fn(&str) -> SharedString + 'static) -> Self {
        self.create_label = Some(Rc::new(label));
        self
    }

    /// 仅多选:已选项从列表里移除。
    pub fn hide_selected(mut self, hide: bool) -> Self {
        self.hide_selected = hide;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 固定字段与行的密度档位;不传时继承祖先的设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

struct State {
    selected: Vec<SharedString>,
    /// 正在改的框内文字;`None` 显示选中项标签。
    draft: Option<SharedString>,
    query: SharedString,
    hovered: bool,
    chips: HashMap<SharedString, FocusHandle>,
    /// 上一帧的 chip,用来找出刚删掉的那些。
    drawn: Vec<SharedString>,
    leaving: Vec<SharedString>,
    layout: Layout,
    chips_height: Rc<Cell<Pixels>>,
    scroll: ScrollHandle,
    height: Option<SpringValue>,
    clear_focus: FocusHandle,
}

/// 字段和行的回调共用的句柄。
#[derive(Clone)]
struct Control {
    menu: Entity<MenuState>,
    state: Entity<State>,
    input: Entity<InputState>,
    selected: Rc<Vec<SharedString>>,
    multiple: bool,
    controlled: bool,
    on_value_change: Option<ValuesHandler>,
}

impl Control {
    fn change(&self, next: Vec<SharedString>, window: &mut Window, cx: &mut App) {
        if *self.selected == next {
            return;
        }
        if !self.controlled {
            self.state.update(cx, |state, cx| {
                state.selected.clone_from(&next);
                cx.notify();
            });
        }
        if let Some(handler) = &self.on_value_change {
            handler(&next, window, cx);
        }
    }

    /// 丢掉正在改的文字与查询。
    fn reset(&self, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.draft = None;
            state.query = SharedString::default();
            cx.notify();
        });
    }

    fn open(&self, initial: Initial, window: &mut Window, cx: &mut App) {
        if self.menu.read(cx).shown {
            return;
        }
        // 打开时列出全部项,直到用户改动文字。
        self.state
            .update(cx, |state, _| state.query = SharedString::default());
        menu::open(&self.menu, initial, false, window, cx);
    }

    fn focus_input(&self, window: &mut Window, cx: &mut App) {
        self.input.update(cx, |input, cx| input.focus(window, cx));
    }

    fn remove(&self, value: &SharedString, window: &mut Window, cx: &mut App) {
        let next = self
            .selected
            .iter()
            .filter(|other| *other != value)
            .cloned()
            .collect();
        self.change(next, window, cx);
    }

    fn clear(&self, window: &mut Window, cx: &mut App) {
        self.change(Vec::new(), window, cx);
        self.reset(cx);
    }

    /// 点选一行:单选换值并关闭;多选切换勾选,只有过滤状态下选才关闭。
    fn pick(&self, value: &SharedString, window: &mut Window, cx: &mut App) {
        let filtered = !self.state.read(cx).query.trim().is_empty();
        if !self.multiple {
            self.change(vec![value.clone()], window, cx);
        } else {
            let mut next = (*self.selected).clone();
            match next.iter().position(|other| other == value) {
                Some(index) => {
                    next.remove(index);
                }
                None => next.push(value.clone()),
            }
            self.change(next, window, cx);
            if !filtered {
                return;
            }
        }
        // 查询留到弹层退场画完,打开时再清。
        self.state.update(cx, |state, _| state.draft = None);
        menu::close(&self.menu, CloseReason::Select, window, cx);
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(self.size, cx);
        let Some(field) = self.input else {
            return div().into_any_element();
        };
        let default_value = self.default_value;
        let default_open = self.default_open;
        let (menu, state, holder) = window.with_id(self.id.clone(), |window| {
            let menu = list_menu(default_open, window, cx);
            let state = window.use_keyed_state("zx-combobox", cx, |_, cx| State {
                selected: default_value,
                draft: None,
                query: SharedString::default(),
                hovered: false,
                chips: HashMap::new(),
                drawn: Vec::new(),
                leaving: Vec::new(),
                layout: Layout::new(),
                chips_height: Rc::default(),
                scroll: ScrollHandle::new(),
                height: None,
                clear_focus: cx.focus_handle(),
            });
            let holder = use_text::<InputMode>("zx-combobox-text", window, cx, |window, cx| {
                InputState::new(window, cx).autocorrect(false)
            });
            (menu, state, holder)
        });
        let input = holder.read(cx).state.clone();
        let focus = input.focus_handle(cx);
        let disabled = self.disabled;
        let multiple = self.multiple;
        let controlled = self.value.is_some();
        let selected = Rc::new(
            self.value
                .unwrap_or_else(|| state.read(cx).selected.clone()),
        );
        let control = Control {
            menu: menu.clone(),
            state: state.clone(),
            input: input.clone(),
            selected: selected.clone(),
            multiple,
            controlled,
            on_value_change: self.on_value_change,
        };
        sync_list_menu(
            &menu,
            ListMenu {
                controlled: self.open,
                disabled,
                trigger: focus.clone(),
                on_open_change: {
                    let state = state.downgrade();
                    let user = self.on_open_change;
                    Rc::new(move |open, window, cx| {
                        // 没选任何项就关闭:框里文字恢复为选中项标签。
                        if !open {
                            let _ = state.update(cx, |state, cx| {
                                state.draft = None;
                                cx.notify();
                            });
                        }
                        if let Some(user) = &user {
                            user(open, window, cx);
                        }
                    })
                },
            },
            cx,
        );
        let sample = menu::reconcile(&menu, window, cx);
        let shown = menu.read(cx).shown;
        if !shown && !sample.mounted {
            state.update(cx, |state, _| state.query = SharedString::default());
        }

        let items = self.items;
        let label_of = |value: &SharedString| {
            items
                .iter()
                .find(|item| &item.value == value)
                .map_or_else(|| value.clone(), |item| item.label.clone())
        };
        let (draft, query) = {
            let state = state.read(cx);
            (state.draft.clone(), state.query.clone())
        };
        let text = draft.unwrap_or_else(|| match selected.first() {
            Some(value) if !multiple => label_of(value),
            _ => SharedString::default(),
        });

        let weak = input.downgrade();
        let link = field_control(
            &self.id,
            &focus,
            false,
            move |window, cx| {
                if !disabled {
                    let _ = weak.update(cx, |input, cx| input.focus(window, cx));
                }
            },
            window,
            cx,
        );
        let name = field.label.clone().or(link.label);
        let chips: Vec<Chip> = if multiple {
            selected
                .iter()
                .map(|value| {
                    let item = items.iter().find(|item| &item.value == value);
                    Chip {
                        value: value.clone(),
                        label: label_of(value),
                        color: item.and_then(|item| item.color),
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        let placeholder = if !chips.is_empty() {
            SharedString::default()
        } else {
            field
                .placeholder
                .clone()
                .unwrap_or_else(|| "Search…".into())
        };
        let on_change: TextHandler = Rc::new({
            let control = control.clone();
            let weak = input.downgrade();
            move |text: &str, window: &mut Window, cx: &mut App| {
                let composing = weak
                    .upgrade()
                    .is_some_and(|input| input.read(cx).is_composing());
                let text = SharedString::from(text.to_owned());
                control.state.update(cx, |state, cx| {
                    state.draft = Some(text.clone());
                    // 输入法组字中只更新显示,不过滤。
                    if !composing {
                        state.query = text.clone();
                    }
                    cx.notify();
                });
                if composing {
                    return;
                }
                if !control.menu.read(cx).shown {
                    menu::open(&control.menu, Initial::First, false, window, cx);
                }
                // 每次输入后高亮回到首行。
                Link::root(&control.menu, cx).rest_cursor(true, cx);
                if !control.multiple && text.is_empty() {
                    control.change(Vec::new(), window, cx);
                }
            }
        });
        sync_field_text(
            &holder,
            &input,
            text.clone(),
            TextSync {
                value: None,
                placeholder: placeholder.clone(),
                disabled,
                read_only: false,
                accessibility: InputAccessibility::new(Some(Role::ComboBox))
                    .with_label(name.clone())
                    .with_placeholder((!placeholder.is_empty()).then_some(placeholder)),
                on_change: Some(on_change),
                on_submit: None,
                on_blur: None,
            },
            window,
            cx,
        );

        let entries = if sample.mounted {
            let content = &self.content;
            let needle = query.trim();
            let mut rows: Vec<&ComboboxItem> = match (&self.filter, needle.is_empty()) {
                (Some(filter), false) => {
                    items.iter().filter(|item| filter(item, needle)).collect()
                }
                _ => filter_by_query(&items, needle, |item| &item.label),
            };
            let hiding = multiple && self.hide_selected;
            if hiding {
                rows.retain(|item| !selected.contains(&item.value));
            }
            let create = self
                .on_create
                .filter(|_| can_create(needle, items.iter().map(|item| &*item.label)));
            let mut entries: Vec<MenuEntry> = rows
                .into_iter()
                .map(|item| {
                    let control = control.clone();
                    let value = item.value.clone();
                    let mut row = MenuItem::new(item.value.clone())
                        .label(item.label.clone())
                        .checked(selected.contains(&item.value))
                        .disabled(item.disabled)
                        .close_on_click(false)
                        .on_select(move |window, cx| control.pick(&value, window, cx));
                    row.icon = item.icon.as_ref().and_then(MenuIcon::copy);
                    row.into()
                })
                .collect();
            if let Some(create) = create {
                let control = control.clone();
                let asked = SharedString::from(needle.to_owned());
                let text = self.create_label.as_ref().map_or_else(
                    || SharedString::from(create_item_label(needle)),
                    |label| label(needle),
                );
                entries.push(
                    MenuItem::new(CREATE)
                        .label(text)
                        .icon(Glyph::Plus)
                        .close_on_click(false)
                        .on_select(move |window, cx| {
                            if let Some(value) = create(&asked, window, cx)
                                && !control.selected.contains(&value)
                            {
                                let next = if control.multiple {
                                    let mut next = (*control.selected).clone();
                                    next.push(value);
                                    next
                                } else {
                                    vec![value]
                                };
                                control.change(next, window, cx);
                            }
                            control.state.update(cx, |state, _| state.draft = None);
                            menu::close(&control.menu, CloseReason::Select, window, cx);
                        })
                        .into(),
                );
            }
            let message = if hiding && needle.is_empty() && !items.is_empty() {
                content.all_selected.clone().or_else(|| content.empty.clone())
            } else {
                content.empty.clone()
            };
            if let Some(message) = message {
                entries.push(MenuEntry(Entry::Empty(message.into_any_element())));
            }
            entries
        } else {
            Vec::new()
        };

        let view = FieldView {
            control: &control,
            field: &field,
            chips,
            empty: selected.is_empty() && text.is_empty(),
            text,
            name,
            description: link.description,
            focus: &focus,
            disabled,
            size,
            sample,
            cell: self.cell,
        };
        view.render(entries, window, cx)
    }
}

struct Chip {
    value: SharedString,
    label: SharedString,
    color: Option<BadgeColor>,
}

/// 这一帧字段要画的内容。
struct FieldView<'a> {
    control: &'a Control,
    field: &'a ComboboxInput,
    chips: Vec<Chip>,
    /// 没有可清的内容。
    empty: bool,
    text: SharedString,
    name: Option<SharedString>,
    description: Option<SharedString>,
    focus: &'a FocusHandle,
    disabled: bool,
    size: ZxSize,
    sample: PresenceSample,
    cell: Option<bool>,
}

impl FieldView<'_> {
    fn render(self, entries: Vec<MenuEntry>, window: &mut Window, cx: &mut App) -> AnyElement {
        let Self {
            control,
            field,
            chips,
            empty,
            text,
            name,
            description,
            focus,
            disabled,
            size,
            sample,
            cell,
        } = self;
        let menu = &control.menu;
        let sizes = size.sizes();
        let touch = window.last_input_was_touch();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let multiple = control.multiple;
        let (pad, gap, button, chip_height) = match size {
            ZxSize::Default => (10., 8., 24., 24.),
            ZxSize::Compact => (8., 4., 20., 20.),
        };
        let min_width = match size {
            ZxSize::Default => 160.,
            ZxSize::Compact => 128.,
        };
        let line_height = match size {
            ZxSize::Default => 24.,
            ZxSize::Compact => 20.,
        };
        let radius = cx.zx().radii().control;
        let round = small_radius(cx);
        let clear_focus = control.state.read(cx).clear_focus.clone();
        let within = focus.is_focused(window)
            || clear_focus.is_focused(window)
            || control
                .state
                .read(cx)
                .chips
                .values()
                .any(|chip| chip.is_focused(window));
        let within = within && !disabled;
        let hovered = control.state.read(cx).hovered && !disabled && !touch;
        let colors = cx.zx().colors();
        let (foreground, muted) = (color(colors.foreground), color(colors.muted_foreground));
        let ring = if field.error.is_some() {
            color(colors.destructive).opacity(0.5)
        } else if cell.is_some()
            || (field.variant == ComboboxVariant::Borderless && !hovered && !within)
        {
            color_alpha(colors.border, 0.)
        } else {
            color(colors.border)
        };
        let fill = if cell.is_some() {
            color_alpha(colors.muted, 0.)
        } else if within {
            color(colors.surface(3))
        } else if hovered {
            color(colors.muted).opacity(0.5)
        } else {
            color_alpha(colors.muted, 0.)
        };
        let id = |name: &'static str| {
            ElementId::NamedInteger(name.into(), control.state.entity_id().as_u64())
        };
        let ring = ease(id("zx-combobox-ring"), ring, Tier::Fast, window, cx);
        let fill = ease(id("zx-combobox-fill"), fill, Tier::Fast, window, cx);
        let ink = ease(
            id("zx-combobox-ink"),
            if within { foreground } else { muted },
            Tier::Fast,
            window,
            cx,
        );
        let stroke = ease(
            id("zx-combobox-stroke"),
            if within { 2.0_f32 } else { 1.5 },
            Tier::Fast,
            window,
            cx,
        );
        let icon = field
            .icon
            .as_ref()
            .and_then(MenuIcon::copy)
            .map(|icon| field_icon(icon, (stroke * 8.).round() / 8., sizes.icon));

        let font = if touch { TOUCH_FONT } else { sizes.body.size };
        // 多选时输入框按已输入的字数占宽,放不下才换行。
        let width = ((text.chars().count() + 1) as f32 * font * 0.6).max(24.);
        let editor = InputBase::new(("zx-combobox-input", control.input.entity_id()))
            .semantic_owner(control.input.entity_id())
            .focused(within)
            .disabled(disabled)
            .min_w_0()
            .flex()
            .items_center()
            .h(px(if multiple { chip_height } else { line_height }))
            .map(|d| {
                if multiple {
                    d.flex_grow(1.).flex_shrink_0().flex_basis(px(width)).max_w_full()
                } else {
                    d.flex_1()
                }
            })
            .zx_text(TextRole::Body, size)
            .zx_weight(Weight::Normal)
            .line_height(px(line_height))
            .when(touch, |d| d.text_size(px(TOUCH_FONT)))
            .text_color(foreground)
            .when(disabled, keep_unfocused)
            .child(control.input.clone());

        let body = if multiple {
            let nowrap = cell == Some(false);
            self::chips(control, chips, editor.into_any_element(), nowrap, disabled, size, window, cx)
        } else {
            editor.into_any_element()
        };

        let clear = field.clearable.then(|| {
            let control = control.clone();
            clear_button(
                control.state.entity_id().as_u64(),
                &clear_focus,
                !empty,
                disabled,
                size,
                move |window, cx| {
                    control.clear(window, cx);
                    control.focus_input(window, cx);
                },
                cx,
            )
        });
        let toggle = {
            let control = control.clone();
            let shown = menu.read(cx).shown;
            div()
                .id(id("zx-combobox-toggle"))
                .debug_selector(|| "zx-combobox-toggle".into())
                .role(Role::Button)
                .aria_label("Open")
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(button))
                .rounded(px(round))
                .text_color(muted)
                .when(!disabled, |d| {
                    d.cursor_pointer()
                        .hover(|s| s.text_color(foreground))
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            window.prevent_default();
                            control.focus_input(window, cx);
                            if shown {
                                menu::close(&control.menu, CloseReason::Escape, window, cx);
                            } else {
                                control.open(Initial::First, window, cx);
                            }
                        })
                })
                .child(glyph(Glyph::ChevronDown).stroke_width(2.).size(px(sizes.icon)))
        };

        let has_chips = multiple && !control.selected.is_empty();
        // 单元格里的多选两侧都收 4px,首个 chip 起点对齐本列文字。
        let cell_chips = multiple && cell.is_some();
        let pad_start = if (has_chips || cell_chips) && field.icon.is_none() {
            pad - 4.
        } else {
            pad
        };
        let pad_end = if cell_chips { pad - 4. } else { pad };
        let hover_state = control.state.downgrade();
        let press = control.clone();
        let bar = div()
            .id(id("zx-combobox-control"))
            .debug_selector(|| "zx-combobox-control".into())
            .relative()
            .flex()
            .when(rtl, |d| d.flex_row_reverse())
            .items_center()
            .gap(px(gap))
            .w_full()
            .min_h(px(sizes.control))
            .map(|d| {
                if rtl {
                    d.pr(px(pad_start)).pl(px(pad_end))
                } else {
                    d.pl(px(pad_start)).pr(px(pad_end))
                }
            })
            .when(multiple, |d| d.py(px((sizes.control - chip_height) / 2.)))
            .rounded(px(radius))
            .bg(fill)
            .text_color(foreground)
            // 1px 的环不占布局。
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(px(radius))
                    .border_1()
                    .border_color(ring),
            )
            .when(!disabled, |d| {
                d.cursor_text()
                    .on_hover(move |over, _, cx| {
                        let _ = hover_state.update(cx, |state, cx| {
                            state.hovered = *over;
                            cx.notify();
                        });
                    })
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        window.prevent_default();
                        press.focus_input(window, cx);
                        press.open(Initial::First, window, cx);
                    })
            })
            .children(icon.map(|icon| div().flex_none().text_color(ink).child(icon)))
            .child(div().flex_1().min_w_0().flex().child(body))
            .children(clear)
            .children(cell.is_none().then_some(toggle))
            .child(anchor(menu, cx));

        let popup = popup(
            menu,
            entries,
            PopupOptions {
                multiple,
                list: ListOptions {
                    virtual_focus: true,
                    listbox: true,
                    auto_highlight: true,
                    ends: Ends::Through,
                    plain_weight: true,
                    fit: true,
                    ..ListOptions::default()
                },
                label: name,
                size,
                shield: Shield::AroundAnchor,
            },
            sample,
            window,
            cx,
        );
        let scope = menu.read(cx).scope.clone();
        let wrapper = keys(control, disabled, rtl, self.cell.is_some())
            .track_focus(&scope)
            .when_some(description, |d, description| {
                d.role(Role::Group).aria_description(description)
            })
            .child(bar)
            .children(popup);
        let destructive = color(cx.zx().colors().destructive);
        let mut root = div()
            .flex()
            .flex_col()
            .map(|d| {
                if cell.is_some() {
                    d.flex_1().min_w_0()
                } else {
                    d.flex_shrink_0().min_w(px(min_width))
                }
            })
            .max_w_full()
            .when(disabled, |d| d.opacity(0.5))
            .child(wrapper)
            .children(field.error.clone().map(|error| {
                div()
                    .mt(px(4.))
                    .pl(px(12.))
                    .zx_text(TextRole::Caption, size)
                    .text_color(destructive)
                    .child(error)
            }));
        gpui_kit::Refineable::refine(root.style(), &field.style);
        root.into_any_element()
    }
}

/// 字段外层:在输入框之前截下方向键、回车、`Escape`、`Tab` 与 chip 相关的按键。
/// 表格单元格里(`cell`)的 `Escape` 只关菜单:值保留,交给外层结束编辑。
fn keys(control: &Control, disabled: bool, rtl: bool, cell: bool) -> gpui_kit::Stateful<Div> {
    let wrapper = div().id((
        "zx-combobox-keys",
        control.state.entity_id().as_u64(),
    ));
    if disabled {
        return wrapper;
    }
    let menu = &control.menu;
    let input = &control.input;
    let wrapper = list_keys(wrapper, menu, input, false, {
        let control = control.clone();
        move |initial, window, cx| control.open(initial, window, cx)
    });
    let composing = input.downgrade();
    let escape = control.clone();
    let tab = menu.clone();
    let tab_back = menu.clone();
    let erase = control.clone();
    let to_chip = control.clone();
    let step_left = move |window: &mut Window, cx: &mut App| {
        // 光标在开头时方向键进最后一个 chip。
        let input = to_chip.input.read(cx);
        if !to_chip.multiple || input.selected_range() != (0..0) {
            return;
        }
        let Some(value) = to_chip.selected.last() else {
            return;
        };
        if let Some(chip) = to_chip.state.read(cx).chips.get(value).cloned() {
            cx.stop_propagation();
            window.focus(&chip, cx);
        }
    };
    wrapper
        .capture_action(move |_: &Escape, window, cx| {
            let Some(input) = composing.upgrade() else {
                return;
            };
            // 组字中的按键全部留给输入法,也不能传到关对话框的监听上。
            if input.read(cx).is_composing() {
                cx.stop_propagation();
                return;
            }
            if escape.menu.read(cx).shown {
                cx.stop_propagation();
                menu::close(&escape.menu, CloseReason::Escape, window, cx);
            } else if !cell
                && (!escape.selected.is_empty() || !input.read(cx).value().is_empty())
            {
                cx.stop_propagation();
                escape.clear(window, cx);
            }
        })
        .capture_action(move |_: &IndentInline, window, cx| {
            if tab.read(cx).shown {
                cx.stop_propagation();
                menu::close(&tab, CloseReason::Tab { back: false }, window, cx);
            }
        })
        .capture_action(move |_: &OutdentInline, window, cx| {
            if tab_back.read(cx).shown {
                cx.stop_propagation();
                menu::close(&tab_back, CloseReason::Tab { back: true }, window, cx);
            }
        })
        .capture_action(move |_: &Backspace, window, cx| {
            let input = erase.input.read(cx);
            if !erase.multiple || input.is_composing() || !input.value().is_empty() {
                return;
            }
            if !input.focus_handle(cx).is_focused(window) {
                return;
            }
            if let Some(last) = erase.selected.last().cloned() {
                cx.stop_propagation();
                erase.remove(&last, window, cx);
            }
        })
        .map(|d| {
            if rtl {
                d.capture_action(move |_: &MoveRight, window, cx| step_left(window, cx))
            } else {
                d.capture_action(move |_: &MoveLeft, window, cx| step_left(window, cx))
            }
        })
}

/// chip、输入框和正在淡出的 chip。chip 换位时滑动,输入框直接跳。
fn chips(
    control: &Control,
    chips: Vec<Chip>,
    editor: AnyElement,
    nowrap: bool,
    disabled: bool,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let order: Vec<SharedString> = chips.iter().map(|chip| chip.value.clone()).collect();
    let (layout, measured, leaving, handles) = control.state.update(cx, |state, cx| {
        for value in &order {
            state
                .chips
                .entry(value.clone())
                .or_insert_with(|| cx.focus_handle());
            state.leaving.retain(|other| other != value);
        }
        for value in &state.drawn {
            if !order.contains(value) && !state.leaving.contains(value) {
                state.leaving.push(value.clone());
            }
        }
        state.drawn.clone_from(&order);
        state
            .chips
            .retain(|value, _| order.contains(value) || state.leaving.contains(value));
        (
            state.layout.clone(),
            state.chips_height.clone(),
            state.leaving.clone(),
            state.chips.clone(),
        )
    });
    let mut children = Vec::with_capacity(order.len() + leaving.len() + 1);
    for (index, chip) in chips.into_iter().enumerate() {
        let key = ElementId::from(chip.value.clone());
        let element = chip_element(control, &chip, index, &handles, disabled, size, window, cx);
        children.push(layout_item(&layout, key, element).into_any_element());
    }
    children.push(editor);
    for value in leaving {
        let chip = Chip {
            label: value.clone(),
            value: value.clone(),
            color: None,
        };
        let element = chip_element(control, &chip, usize::MAX, &handles, true, size, window, cx);
        let state = control.state.downgrade();
        children.push(
            layout_item(&layout, ElementId::from(value.clone()), element)
                .leaving(true)
                .on_left(move |_, cx| {
                    let _ = state.update(cx, |state, cx| {
                        state.leaving.retain(|other| other != &value);
                        cx.notify();
                    });
                })
                .into_any_element(),
        );
    }
    // 不换行时输入框排在最后,正在用它时滚到能看见的地方。
    let scroll = control.state.read(cx).scroll.clone();
    if nowrap && control.input.read(cx).focus_handle(cx).is_focused(window) {
        scroll.scroll_to_item(children.len() - 1);
    }
    let flow = div()
        .id("zx-combobox-chips")
        .relative()
        .flex()
        .map(|flow| {
            if nowrap {
                flow.overflow_x_scroll().track_scroll(&scroll)
            } else {
                flow.flex_wrap()
            }
        })
        .flex_shrink_0()
        .items_center()
        .gap(px(4.))
        .w_full()
        .children(children)
        .child(
            canvas(
                {
                    let measured = measured.clone();
                    move |rect, window, _| {
                        if measured.replace(rect.size.height) != rect.size.height {
                            window.request_animation_frame();
                        }
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        );
    // 换行引起的高度变化用弹簧过渡,和 chip 位移同步。
    let natural = f32::from(measured.get());
    let height = (natural > 0.).then(|| {
        control.state.update(cx, |state, cx| {
            state
                .height
                .get_or_insert_with(|| SpringValue::pixels(natural, Tier::Fast, cx))
                .tick(natural, window, cx)
        })
    });
    div()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .when_some(height, |d, height| d.h(px(height)))
        .child(layout_group(&control.state.read(cx).layout, &order, flow))
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn chip_element(
    control: &Control,
    chip: &Chip,
    index: usize,
    handles: &HashMap<SharedString, FocusHandle>,
    disabled: bool,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> gpui_kit::Stateful<Div> {
    let (height, remove, remove_icon) = match size {
        ZxSize::Default => (24., 20., 12.),
        ZxSize::Compact => (20., 16., 10.),
    };
    let round = small_radius(cx);
    let colors = cx.zx().colors();
    let fill = chip.color.map_or_else(
        || color(colors.hover),
        |tint| tint.tints(colors).0,
    );
    let (foreground, muted, active, ring) = (
        color(colors.foreground),
        color(colors.muted_foreground),
        color(colors.active),
        color(colors.focus_ring),
    );
    let focus = handles.get(&chip.value).cloned();
    let ringed = focus.as_ref().is_some_and(|focus| focus.is_focused(window))
        && window.last_input_was_keyboard();
    let name = chip.value.clone();
    let remove_name = chip.value.clone();
    let button = {
        let (control, value) = (control.clone(), chip.value.clone());
        div()
            .id("zx-combobox-chip-remove")
            .debug_selector(move || format!("zx-chip-remove-{remove_name}"))
            .role(Role::Button)
            .aria_label(format!("Remove {}", chip.label))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(remove))
            .rounded(px(round))
            .text_color(muted)
            .when(!disabled, |d| {
                d.cursor_pointer()
                    .hover(|s| s.text_color(foreground))
                    .active(|s| s.bg(active))
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        cx.stop_propagation();
                        window.prevent_default();
                    })
                    .on_click(move |_, window, cx| {
                        control.remove(&value, window, cx);
                        control.focus_input(window, cx);
                    })
            })
            .child(glyph(Glyph::Close).size(px(remove_icon)))
    };
    let element = div()
        .id(ElementId::from(chip.value.clone()))
        .debug_selector(move || format!("zx-chip-{name}"))
        .role(Role::Group)
        .aria_label(chip.label.clone())
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(2.))
        .max_w_full()
        .h(px(height))
        .pl(px(8.))
        .pr(px(2.))
        .rounded(px(round))
        .bg(fill)
        .cursor_default()
        .zx_text(TextRole::Caption, size)
        .child(div().min_w_0().truncate().child(chip.label.clone()))
        .child(button)
        .when(ringed, |d| {
            d.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(px(round))
                    .border_1()
                    .border_color(ring),
            )
        });
    let Some(focus) = focus.filter(|_| !disabled) else {
        return element;
    };
    let press = focus.clone();
    let keys = control.clone();
    element
        .track_focus(&focus)
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            window.prevent_default();
            window.focus(&press, cx);
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            chip_key(&keys, index, event, window, cx);
        })
}

fn chip_key(
    control: &Control,
    index: usize,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let keystroke = &event.keystroke;
    if keystroke.modifiers.control || keystroke.modifiers.platform {
        return;
    }
    let Some(value) = control.selected.get(index).cloned() else {
        return;
    };
    let chip_at = |at: usize, cx: &App| {
        control
            .selected
            .get(at)
            .and_then(|value| control.state.read(cx).chips.get(value).cloned())
    };
    let rtl = LayoutDirection::global(cx).is_rtl();
    let (back, forward) = if rtl {
        ("right", "left")
    } else {
        ("left", "right")
    };
    match keystroke.key.as_str() {
        key if key == back => {
            if let Some(chip) = index.checked_sub(1).and_then(|at| chip_at(at, cx)) {
                window.focus(&chip, cx);
            }
        }
        key if key == forward => match chip_at(index + 1, cx) {
            Some(chip) => window.focus(&chip, cx),
            None => control.focus_input(window, cx),
        },
        "backspace" | "delete" => {
            // 焦点给同位置的下一个,没有则前一个,再没有给输入框。
            let next = chip_at(index + 1, cx)
                .or_else(|| index.checked_sub(1).and_then(|at| chip_at(at, cx)));
            match next {
                Some(chip) => window.focus(&chip, cx),
                None => control.focus_input(window, cx),
            }
            control.remove(&value, window, cx);
        }
        "down" | "up" => {
            control.focus_input(window, cx);
            let initial = if keystroke.key == "down" {
                Initial::First
            } else {
                Initial::Last
            };
            control.open(initial, window, cx);
        }
        "enter" | "space" => control.focus_input(window, cx),
        "tab" => return,
        _ => {
            let Some(typed) = keystroke.key_char.clone() else {
                return;
            };
            control.focus_input(window, cx);
            // 焦点刚换过来,这次按键的字符要自己写进输入框。
            control.input.update(cx, |input, cx| {
                input.replace_text_in_range(None, &typed, window, cx);
            });
        }
    }
    cx.stop_propagation();
    window.prevent_default();
}

// ------------------------------------------------------------------------------------------------
// 焦点留在输入框的建议列表(`Combobox` 与 `Autocomplete` 共用)

/// 建议列表的弹层状态。在组件自己的 id 作用域里调用。
pub(crate) fn list_menu(
    default_open: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<MenuState> {
    window.use_keyed_state("zx-list-menu", cx, |window, cx| {
        MenuState::new(default_open, window, cx)
    })
}

pub(crate) struct ListMenu {
    pub controlled: Option<bool>,
    pub disabled: bool,
    /// 输入框的焦点。
    pub trigger: FocusHandle,
    pub on_open_change: OpenChange,
}

/// 渲染开头把本帧的属性写进弹层状态,然后调用 `menu::reconcile`。
pub(crate) fn sync_list_menu(menu: &Entity<MenuState>, sync: ListMenu, cx: &mut App) {
    menu.update(cx, |state, _| {
        state.controlled = sync.controlled;
        state.disabled = sync.disabled;
        state.trigger = sync.trigger;
        state.virtual_focus = true;
        state.on_open_change = Some(sync.on_open_change);
    });
}

/// 把框内文字写进输入框;换了文字时光标放到末尾。
pub(crate) fn sync_field_text(
    holder: &Entity<crate::input::TextHolder<InputMode>>,
    input: &Entity<InputState>,
    text: SharedString,
    sync: TextSync,
    window: &mut Window,
    cx: &mut App,
) {
    sync_text(holder, sync, window, cx);
    input.update(cx, |input, cx| {
        // 组字中途换值会打断输入法。
        if !input.is_composing() && *input.text() != text.as_ref() {
            let end = text.len();
            input.set_value(text, window, cx);
            input.set_selected_range(end..end, cx);
        }
    });
}

/// 把父元素的范围记成弹层锚点。
pub(crate) fn anchor(menu: &Entity<MenuState>, cx: &App) -> impl IntoElement + use<> {
    let bounds = menu.read(cx).trigger_bounds.clone();
    canvas(
        move |rect: Bounds<Pixels>, window: &mut Window, _: &mut App| {
            if bounds.replace(rect) != rect {
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// 输入框上的方向键和回车。组字中的按键全部留给输入法。
///
/// `submit_unpicked`:没有高亮行时回车关掉弹层并交给表单,否则什么也不做。
pub(crate) fn list_keys(
    wrapper: gpui_kit::Stateful<Div>,
    menu: &Entity<MenuState>,
    input: &Entity<InputState>,
    submit_unpicked: bool,
    open: impl Fn(Initial, &mut Window, &mut App) + 'static,
) -> gpui_kit::Stateful<Div> {
    let open = Rc::new(open);
    let arrow = |movement: Move, initial: Initial| {
        let menu = menu.clone();
        let input = input.downgrade();
        let open = open.clone();
        move |window: &mut Window, cx: &mut App| {
            let Some(input) = input.upgrade() else {
                return;
            };
            let input = input.read(cx);
            if input.is_composing() || !input.focus_handle(cx).is_focused(window) {
                return;
            }
            cx.stop_propagation();
            if menu.read(cx).shown {
                Link::root(&menu, cx).step(movement, window, cx);
            } else {
                open(initial, window, cx);
            }
        }
    };
    let down = arrow(Move::Next, Initial::First);
    let up = arrow(Move::Previous, Initial::Last);
    let menu = menu.clone();
    let input = input.downgrade();
    wrapper
        .capture_action(move |_: &MoveDown, window, cx| down(window, cx))
        .capture_action(move |_: &MoveUp, window, cx| up(window, cx))
        .capture_action(move |_: &Enter, window, cx| {
            let Some(input) = input.upgrade() else {
                return;
            };
            let input = input.read(cx);
            // 关着时回车交给表单。
            if input.is_composing()
                || !menu.read(cx).shown
                || !input.focus_handle(cx).is_focused(window)
            {
                return;
            }
            let link = Link::root(&menu, cx);
            if submit_unpicked && link.highlighted(cx).is_none() {
                menu::close(&menu, CloseReason::Select, window, cx);
                return;
            }
            cx.stop_propagation();
            window.prevent_default();
            link.activate_highlighted(window, cx);
        })
}

pub(crate) struct PopupOptions {
    pub multiple: bool,
    pub list: ListOptions,
    pub label: Option<SharedString>,
    pub size: ZxSize,
    pub shield: Shield,
}

/// 以整个字段为锚点的弹层,最小宽等于字段宽。
pub(crate) fn popup(
    menu: &Entity<MenuState>,
    entries: Vec<MenuEntry>,
    options: PopupOptions,
    sample: PresenceSample,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    if !sample.mounted {
        return Vec::new();
    }
    let anchor = menu.read(cx).trigger_bounds.get();
    menu::popup(
        menu,
        anchor,
        PanelSpec {
            entries,
            multiple: options.multiple,
            list: options.list,
        },
        Placing {
            side: Placement::Bottom,
            align: BaseAlign::Start,
            side_offset: px(SIDE_OFFSET),
            collision_padding: px(0.),
            width: Some(anchor.size.width),
            label: options.label,
            size: options.size,
            max_height: Some(px(300.)),
            shield: options.shield,
        },
        sample,
        window,
        cx,
    )
}

/// 字段里小按钮和 chip 的圆角:pill 全圆,rounded 6,sharp 1。
pub(crate) fn small_radius(cx: &App) -> f32 {
    ((cx.zx().radii().item - 8.) * 999. + 6.).clamp(1., 9999.)
}

/// 字段的前置图标。
pub(crate) fn field_icon(icon: MenuIcon, stroke: f32, size: f32) -> AnyElement {
    match icon {
        MenuIcon::Art(art) => crate::icons::ZerxIcon::new(art)
            .stroke_width(stroke)
            .size(px(size))
            .into_any_element(),
        MenuIcon::Glyph(name) => glyph(name)
            .stroke_width(stroke)
            .size(px(size))
            .into_any_element(),
        MenuIcon::Element(element) => element,
    }
}

/// 清除按钮。没有可清的内容时不可见但仍占位。
pub(crate) fn clear_button(
    key: u64,
    focus: &FocusHandle,
    visible: bool,
    disabled: bool,
    size: ZxSize,
    clear: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let side = match size {
        ZxSize::Default => 24.,
        ZxSize::Compact => 20.,
    };
    if !visible {
        return div().flex_none().size(px(side)).into_any_element();
    }
    let colors = cx.zx().colors();
    let (foreground, muted, hover, active, ring) = (
        color(colors.foreground),
        color(colors.muted_foreground),
        color(colors.hover),
        color(colors.active),
        color(colors.focus_ring),
    );
    BaseButton::new(("zx-field-clear", key))
        .track_focus(focus)
        .disabled(disabled)
        .accessibility_label("Clear")
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(side))
        .rounded(px(small_radius(cx)))
        .text_color(muted)
        .debug_selector(|| "zx-field-clear".into())
        .when(!disabled, |button| {
            button
                .cursor_pointer()
                .hover(|s| s.bg(hover).text_color(foreground))
                .active(|s| s.bg(active))
                .focus_visible(|s| s.border_1().border_color(ring))
                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                    cx.stop_propagation();
                    window.prevent_default();
                })
                .on_click(move |_, window, cx| clear(window, cx))
        })
        .child(glyph(Glyph::Close).size(px(size.sizes().icon)))
        .into_any_element()
}
