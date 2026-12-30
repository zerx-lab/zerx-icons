//! `CommandMenu`:常在面板里的命令列表,可放进 `CommandMenuDialog`。手感记录见
//! `components/command-menu/craft.md`;行、高亮、滚动与高度动画是 `menu.rs` 的嵌入列表。
//!
//! ```ignore
//! CommandMenu::new("actions")
//!     .items([CommandMenuItem::new("new-file", "New file").group("Project")])
//!     .on_select(|value, _, _| {})
//!     .child(CommandMenuInput::new())
//!     .child(CommandMenuList::new().empty("No matching action"))
//!     .child(CommandMenuFooter::new())
//! ```

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::input::{
    Enter, Escape, InputAccessibility, InputBase, InputMode, InputState, MoveDown, MoveEnd,
    MoveHome, MoveLeft, MoveRight, MoveUp,
};
use gpui_kit::base::{LayoutDirection, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ElementId, FocusHandle, Focusable as _, MouseButton, Role,
    SharedString, StyleRefinement, Window, div, px,
};

use crate::combobox::{field_icon, sync_field_text};
use crate::dialog::{
    Dialog, DialogContent, DialogDescription, DialogPosition, DialogSize, DialogTitle, provide,
};
use crate::glyphs::Glyph;
use crate::input::{TOUCH_FONT, TextHandler, TextSync, use_text};
use crate::kbd::{KbdGroup, KbdKeys, KeyboardShortcut};
use crate::menu::{
    self, Bare, Entry, Frame, Initial, Link, ListOptions, MenuEntry, MenuIcon, MenuItem, Move,
    OpenChange, PanelKind, PanelSpec, PanelState,
};
use crate::primitives::{TextExt as _, TextRole, Tier, Weight, ease};
use crate::tabs::{Tabs, TabsItem, TabsList};
use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size, scoped, surface_level};

const PLACEHOLDER: &str = "Type a command or search…";

type Action = Rc<dyn Fn(&mut Window, &mut App)>;

/// 一条命令。
pub struct CommandMenuItem {
    value: SharedString,
    label: SharedString,
    action: Option<SharedString>,
    description: Option<SharedString>,
    icon: Option<MenuIcon>,
    shortcut: Option<KbdKeys>,
    keywords: Vec<SharedString>,
    group: Option<SharedString>,
    disabled: bool,
    destructive: bool,
    on_select: Option<Action>,
}

impl CommandMenuItem {
    /// `value` 在整个列表里唯一。
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            action: None,
            description: None,
            icon: None,
            shortcut: None,
            keywords: Vec::new(),
            group: None,
            disabled: false,
            destructive: false,
            on_select: None,
        }
    }

    /// 页脚上显示的动作名,默认用标签。
    pub fn action(mut self, action: impl Into<SharedString>) -> Self {
        self.action = Some(action.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<MenuIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 行尾键帽,只显示不绑定。
    pub fn shortcut(mut self, keys: impl Into<KbdKeys>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    /// 过滤时一起匹配的词。
    pub fn keywords(mut self, words: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords = words.into_iter().map(Into::into).collect();
        self
    }

    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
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

    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn description_text(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// 查询按空白切词,每个词都要出现在标签、说明或关键词里。
    fn matches(&self, words: &[String]) -> bool {
        let mut text = self.label.to_lowercase();
        for part in self.description.iter().chain(&self.keywords) {
            text.push(' ');
            text.push_str(&part.to_lowercase());
        }
        words.iter().all(|word| text.contains(word))
    }
}

/// 输入行。
#[derive(Default)]
pub struct CommandMenuInput {
    placeholder: Option<SharedString>,
    icon: Option<MenuIcon>,
    no_icon: bool,
}

impl CommandMenuInput {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// 默认放大镜。
    pub fn icon(mut self, icon: impl Into<MenuIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn no_icon(mut self) -> Self {
        self.no_icon = true;
        self
    }
}

/// 一个页签。
pub struct CommandMenuTab {
    value: SharedString,
    label: SharedString,
    icon: Option<AnyElement>,
}

impl CommandMenuTab {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }
}

/// 页签行。输入框里 `←`/`→` 切换;页签只改值,行由使用者据此派生。
#[derive(Default)]
pub struct CommandMenuTabs {
    tabs: Vec<CommandMenuTab>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    on_value_change: Option<TextHandler>,
    end: Vec<AnyElement>,
}

impl CommandMenuTabs {
    pub fn new(tabs: impl IntoIterator<Item = CommandMenuTab>) -> Self {
        Self {
            tabs: tabs.into_iter().collect(),
            ..Self::default()
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// 页签行末尾的内容(筛选控件),只占自身宽度。
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.end.push(child.into_any_element());
        self
    }
}

/// 独立筛选条;里面的控件一律紧凑档。
#[derive(Default)]
pub struct CommandMenuFilters {
    children: Vec<AnyElement>,
}

impl CommandMenuFilters {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

type RenderItem = Rc<dyn Fn(&CommandMenuItem, &mut App) -> AnyElement>;

/// 行列表。
#[derive(Default)]
pub struct CommandMenuList {
    empty: Option<SharedString>,
    render_item: Option<RenderItem>,
}

impl CommandMenuList {
    pub fn new() -> Self {
        Self::default()
    }

    /// 没有匹配时的提示。
    pub fn empty(mut self, message: impl Into<SharedString>) -> Self {
        self.empty = Some(message.into());
        self
    }

    /// 代替行里的标签与说明;图标和键帽照常。
    pub fn render_item<E: IntoElement>(
        mut self,
        render: impl Fn(&CommandMenuItem, &mut App) -> E + 'static,
    ) -> Self {
        self.render_item = Some(Rc::new(move |item, cx| render(item, cx).into_any_element()));
        self
    }
}

/// 页脚。默认是按键提示加当前高亮行的动作名。
#[derive(Default)]
pub struct CommandMenuFooter {
    hints: Option<Vec<(SharedString, KbdKeys)>>,
    children: Vec<AnyElement>,
}

impl CommandMenuFooter {
    pub fn new() -> Self {
        Self::default()
    }

    /// 替换内置提示和动作名。
    pub fn hints(
        mut self,
        hints: impl IntoIterator<Item = (impl Into<SharedString>, impl Into<KbdKeys>)>,
    ) -> Self {
        self.hints = Some(
            hints
                .into_iter()
                .map(|(label, keys)| (label.into(), keys.into()))
                .collect(),
        );
        self
    }

    /// 整个替换页脚内容。
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

/// [`CommandMenu`] 的子部件,自上而下固定为输入行、页签或筛选条、列表、页脚。
pub enum CommandMenuSlot {
    Input(CommandMenuInput),
    Tabs(CommandMenuTabs),
    Filters(CommandMenuFilters),
    List(CommandMenuList),
    Footer(CommandMenuFooter),
}

macro_rules! slot {
    ($($slot:ident($part:ty)),*) => {$(
        impl From<$part> for CommandMenuSlot {
            fn from(part: $part) -> Self {
                Self::$slot(part)
            }
        }
    )*};
}
slot!(
    Input(CommandMenuInput),
    Tabs(CommandMenuTabs),
    Filters(CommandMenuFilters),
    List(CommandMenuList),
    Footer(CommandMenuFooter)
);

type Filter = Rc<dyn Fn(&CommandMenuItem, &str) -> bool>;

/// 根。表面、阴影、圆角和最大高由外层给。
#[derive(IntoElement)]
pub struct CommandMenu {
    id: ElementId,
    items: Vec<CommandMenuItem>,
    on_select: Option<TextHandler>,
    filter: Option<Filter>,
    query: Option<SharedString>,
    default_query: SharedString,
    on_query_change: Option<TextHandler>,
    suggestions: Vec<SharedString>,
    suggestions_label: SharedString,
    close_on_select: bool,
    size: Option<ZxSize>,
    style: StyleRefinement,
    input: CommandMenuInput,
    tabs: Option<CommandMenuTabs>,
    filters: Option<CommandMenuFilters>,
    list: CommandMenuList,
    footer: Option<CommandMenuFooter>,
}

impl CommandMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            on_select: None,
            filter: None,
            query: None,
            default_query: SharedString::default(),
            on_query_change: None,
            suggestions: Vec::new(),
            suggestions_label: "Suggestions".into(),
            close_on_select: true,
            size: None,
            style: StyleRefinement::default(),
            input: CommandMenuInput::default(),
            tabs: None,
            filters: None,
            list: CommandMenuList::default(),
            footer: None,
        }
    }

    pub fn items(mut self, items: impl IntoIterator<Item = CommandMenuItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn child(mut self, slot: impl Into<CommandMenuSlot>) -> Self {
        match slot.into() {
            CommandMenuSlot::Input(input) => self.input = input,
            CommandMenuSlot::Tabs(tabs) => self.tabs = Some(tabs),
            CommandMenuSlot::Filters(filters) => self.filters = Some(filters),
            CommandMenuSlot::List(list) => self.list = list,
            CommandMenuSlot::Footer(footer) => self.footer = Some(footer),
        }
        self
    }

    /// 执行任意一行后调用(在行自己的 `on_select` 之后),参数是行的 `value`。
    pub fn on_select(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// 代替默认过滤;查询已经 `trim` 过。
    pub fn filter(mut self, filter: impl Fn(&CommandMenuItem, &str) -> bool + 'static) -> Self {
        self.filter = Some(Rc::new(filter));
        self
    }

    pub fn query(mut self, query: impl Into<SharedString>) -> Self {
        self.query = Some(query.into());
        self
    }

    pub fn default_query(mut self, query: impl Into<SharedString>) -> Self {
        self.default_query = query.into();
        self
    }

    pub fn on_query_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_query_change = Some(Rc::new(handler));
        self
    }

    /// 查询为空时按给定顺序提到最前的行。
    pub fn suggestions(
        mut self,
        values: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.suggestions = values.into_iter().map(Into::into).collect();
        self
    }

    pub fn suggestions_label(mut self, label: impl Into<SharedString>) -> Self {
        self.suggestions_label = label.into();
        self
    }

    /// 在对话框里执行一行后是否关闭,默认关闭。
    pub fn close_on_select(mut self, close: bool) -> Self {
        self.close_on_select = close;
        self
    }

    /// 固定密度档位;不传时继承祖先的设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for CommandMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct State {
    query: SharedString,
    /// 输入法组字中显示的文字。
    draft: Option<SharedString>,
    tab: Option<SharedString>,
    /// 在对话框里:已经把焦点给过输入框。
    focused: bool,
}

/// 分组:标题与 `items` 的下标。
type Sections = Vec<(Option<SharedString>, Vec<usize>)>;

fn sections(
    items: &[CommandMenuItem],
    query: &str,
    filter: Option<&Filter>,
    suggestions: &[SharedString],
    suggestions_label: &SharedString,
) -> Sections {
    let needle = query.trim();
    let words: Vec<String> = needle.split_whitespace().map(str::to_lowercase).collect();
    let mut sections: Sections = Vec::new();
    let mut suggested = vec![false; items.len()];
    if needle.is_empty() {
        let top: Vec<usize> = suggestions
            .iter()
            .filter_map(|value| items.iter().position(|item| &item.value == value))
            .collect();
        if !top.is_empty() {
            for &index in &top {
                suggested[index] = true;
            }
            sections.push((Some(suggestions_label.clone()), top));
        }
    }
    let first_group = sections.len();
    for (index, item) in items.iter().enumerate() {
        let matches = needle.is_empty()
            || match filter {
                Some(filter) => filter(item, needle),
                None => item.matches(&words),
            };
        if !matches || suggested[index] {
            continue;
        }
        match sections[first_group..]
            .iter_mut()
            .find(|(heading, _)| *heading == item.group)
        {
            Some((_, rows)) => rows.push(index),
            None => sections.push((item.group.clone(), vec![index])),
        }
    }
    sections
}

impl RenderOnce for CommandMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(self.size, cx);
        let close = DIALOG.with_borrow(|stack| stack.last().cloned());
        let default_query = self.default_query;
        let default_tab = self
            .tabs
            .as_ref()
            .and_then(|tabs| {
                tabs.default_value
                    .clone()
                    .or_else(|| tabs.tabs.first().map(|tab| tab.value.clone()))
            });
        let (state, panel, holder) = window.with_id(self.id.clone(), |window| {
            let state = window.use_keyed_state("zx-command", cx, |_, _| State {
                query: default_query,
                draft: None,
                tab: default_tab,
                focused: false,
            });
            let panel = window.use_keyed_state("zx-command-panel", cx, |_, cx| {
                PanelState::embedded(Initial::First, cx)
            });
            let holder = use_text::<InputMode>("zx-command-text", window, cx, |window, cx| {
                InputState::new(window, cx).autocorrect(false)
            });
            (state, panel, holder)
        });
        let input = holder.read(cx).state.clone();
        let focus = input.focus_handle(cx);
        if close.is_some() && !state.read(cx).focused {
            state.update(cx, |state, _| state.focused = true);
            let input = input.downgrade();
            window.defer(cx, move |window, cx| {
                let _ = input.update(cx, |input, cx| input.focus(window, cx));
            });
        }
        let link = Link {
            menu: None,
            panel,
            parent: None,
            kind: PanelKind::Inline,
        };
        let controlled = self.query.is_some();
        let query = self.query.unwrap_or_else(|| state.read(cx).query.clone());
        let text = state
            .read(cx)
            .draft
            .clone()
            .unwrap_or_else(|| query.clone());

        let on_change: TextHandler = Rc::new({
            let state = state.downgrade();
            let weak = input.downgrade();
            let user = self.on_query_change.clone();
            move |text: &str, window: &mut Window, cx: &mut App| {
                let composing = weak
                    .upgrade()
                    .is_some_and(|input| input.read(cx).is_composing());
                let text = SharedString::from(text.to_owned());
                let _ = state.update(cx, |state, cx| {
                    if composing {
                        state.draft = Some(text.clone());
                    } else {
                        state.draft = None;
                        if !controlled {
                            state.query = text.clone();
                        }
                    }
                    cx.notify();
                });
                if !composing && let Some(user) = &user {
                    user(&text, window, cx);
                }
            }
        });
        let placeholder = self
            .input
            .placeholder
            .clone()
            .unwrap_or_else(|| PLACEHOLDER.into());
        sync_field_text(
            &holder,
            &input,
            text.clone(),
            TextSync {
                value: None,
                placeholder: placeholder.clone(),
                disabled: false,
                read_only: false,
                accessibility: InputAccessibility::new(Some(Role::ComboBox))
                    .with_label(Some(placeholder.clone()))
                    .with_placeholder(Some(placeholder)),
                on_change: Some(on_change),
                on_submit: None,
                on_blur: None,
            },
            window,
            cx,
        );

        // ── 列表 ──
        let items = self.items;
        let sections = sections(
            &items,
            &query,
            self.filter.as_ref(),
            &self.suggestions,
            &self.suggestions_label,
        );
        // 页脚要高亮行的动作名,行数据随后交给列表。
        let actions: Vec<(SharedString, SharedString)> = if self.footer.is_some() {
            items
                .iter()
                .map(|item| {
                    let action = item.action.as_ref().unwrap_or(&item.label);
                    (item.value.clone(), action.clone())
                })
                .collect()
        } else {
            Vec::new()
        };
        let sizes = size.sizes();
        let heading_height = match size {
            ZxSize::Default => 28.,
            ZxSize::Compact => 24.,
        };
        let close_on_select = self.close_on_select;
        let mut items: Vec<Option<CommandMenuItem>> = items.into_iter().map(Some).collect();
        let mut entries: Vec<MenuEntry> = Vec::with_capacity(sections.len() + 1);
        for (heading, rows) in sections {
            let mut section = Vec::with_capacity(rows.len() + 1);
            if let Some(heading) = &heading {
                section.push(MenuEntry(Entry::Label(
                    // 列表给标题上下各留 6,这里补到标题行高。
                    div()
                        .flex()
                        .items_center()
                        .h(px(heading_height - 12.))
                        .debug_selector({
                            let heading = heading.clone();
                            move || format!("zx-command-heading-{heading}")
                        })
                        .child(heading.clone())
                        .into_any_element(),
                )));
            }
            for index in rows {
                let Some(item) = items[index].take() else {
                    continue;
                };
                let content = self
                    .list
                    .render_item
                    .as_ref()
                    .map(|render| render(&item, cx));
                let mut row = MenuItem::new(item.value.clone())
                    .label(item.label)
                    .disabled(item.disabled)
                    .destructive(item.destructive)
                    .close_on_click(false)
                    .on_select({
                        let value = item.value;
                        let row = item.on_select;
                        let root = self.on_select.clone();
                        let close = close.clone();
                        move |window, cx| {
                            if let Some(row) = &row {
                                row(window, cx);
                            }
                            if let Some(root) = &root {
                                root(&value, window, cx);
                            }
                            if close_on_select && let Some(close) = &close {
                                close(false, window, cx);
                            }
                        }
                    });
                if let Some(keys) = item.shortcut {
                    row = row.shortcut(keys);
                }
                row.icon = item.icon;
                row.description = item.description;
                row.content = content;
                section.push(row.into());
            }
            entries.push(MenuEntry(Entry::Section {
                label: heading,
                entries: section,
            }));
        }
        if let Some(message) = self.list.empty {
            entries.push(MenuEntry(Entry::Empty(message.into_any_element())));
        }
        let list = menu::panel(
            link.clone(),
            PanelSpec {
                entries,
                multiple: false,
                list: ListOptions {
                    virtual_focus: true,
                    listbox: true,
                    auto_highlight: true,
                    plain_weight: true,
                    center: true,
                    sticky: true,
                    ..ListOptions::default()
                },
            },
            Frame {
                size,
                width: px(0.),
                max_height: None,
                substrate: surface_level(),
                label: Some("Commands".into()),
                bare: Some(Bare {
                    footer: self.footer.is_some(),
                }),
            },
            window,
            cx,
        );

        // ── 输入行与其余部分 ──
        let compact = size == ZxSize::Compact;
        let (row_height, row_pad, row_gap, line_height) = if compact {
            (40., 12., 8., 20.)
        } else {
            (48., 16., 10., 24.)
        };
        let (bar_pad, bar_end) = if compact { (8., 6.) } else { (10., 8.) };
        let focused = focus.is_focused(window);
        let touch = window.last_input_was_touch();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let colors = cx.zx().colors();
        let (foreground, muted) = (color(colors.foreground), color(colors.muted_foreground));
        let id = |name: &'static str| {
            ElementId::NamedInteger(name.into(), state.entity_id().as_u64())
        };
        let ink = ease(
            id("zx-command-ink"),
            if focused { foreground } else { muted },
            Tier::Fast,
            window,
            cx,
        );
        let stroke = ease(
            id("zx-command-stroke"),
            if focused { 2.0_f32 } else { 1.5 },
            Tier::Fast,
            window,
            cx,
        );
        let icon = (!self.input.no_icon).then(|| {
            let icon = self.input.icon.unwrap_or(MenuIcon::Glyph(Glyph::Search));
            div()
                .flex_none()
                .text_color(ink)
                .child(field_icon(icon, (stroke * 8.).round() / 8., sizes.icon))
        });
        let font = if touch { TOUCH_FONT } else { sizes.subtitle.size };
        let editor = InputBase::new(("zx-command-input", input.entity_id()))
            .semantic_owner(input.entity_id())
            .focused(focused)
            .flex()
            .flex_1()
            .items_center()
            .min_w_0()
            .h(px(line_height))
            .zx_text(TextRole::Subtitle, size)
            .zx_weight(Weight::Normal)
            .line_height(px(line_height))
            .text_size(px(font))
            .text_color(foreground)
            .child(input.clone());
        let click = input.downgrade();
        let input_row = div()
            .id(id("zx-command-input-row"))
            .debug_selector(|| "zx-command-input-row".into())
            .test_support()
            .flex()
            .flex_none()
            .when(rtl, |d| d.flex_row_reverse())
            .items_center()
            .gap(px(row_gap))
            .h(px(row_height))
            .px(px(row_pad))
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.prevent_default();
                let _ = click.update(cx, |input, cx| input.focus(window, cx));
            })
            .children(icon)
            .child(editor);

        let mut tab_keys = None;
        let mut filters = self.filters.map(|filters| {
            div()
                .flex()
                .flex_wrap()
                .flex_none()
                .items_center()
                .gap(px(4.))
                .px(px(bar_pad))
                .pb(px(bar_end))
                .children(filters.children)
        });
        let tab_row = self.tabs.map(|tabs| {
            let controlled = tabs.value.is_some();
            let current = tabs
                .value
                .or_else(|| state.read(cx).tab.clone())
                .unwrap_or_default();
            let select: Rc<dyn Fn(SharedString, &mut Window, &mut App)> = Rc::new({
                let state = state.downgrade();
                let user = tabs.on_value_change;
                move |value: SharedString, window: &mut Window, cx: &mut App| {
                    if !controlled {
                        let _ = state.update(cx, |state, cx| {
                            state.tab = Some(value.clone());
                            cx.notify();
                        });
                    }
                    if let Some(user) = &user {
                        user(&value, window, cx);
                    }
                }
            });
            let values: Vec<SharedString> = tabs.tabs.iter().map(|t| t.value.clone()).collect();
            tab_keys = Some((values, current.clone(), select.clone()));
            let tab_items = tabs.tabs.into_iter().map(|tab| {
                let item = TabsItem::new(tab.value).label(tab.label);
                match tab.icon {
                    Some(icon) => item.icon(icon),
                    None => item,
                }
            });
            let end = filters.take().map(|filters| filters.px(px(0.)).pb(px(0.)));
            div()
                .flex()
                .flex_none()
                .when(rtl, |d| d.flex_row_reverse())
                .items_center()
                .justify_between()
                .gap(px(if compact { 4. } else { 8. }))
                .px(px(bar_pad))
                .pb(px(bar_end))
                // 点页签不让输入框失焦。
                .capture_any_mouse_down(|_, window, _| window.prevent_default())
                .child(
                    scoped(
                        Tabs::new(id("zx-command-tabs"))
                            .value(current)
                            .size(ZxSize::Compact)
                            .on_value_change(move |value, window, cx| select(value, window, cx))
                            .child(
                                TabsList::new()
                                    .aria_label("Command categories")
                                    .children(tab_items),
                            ),
                    )
                    .size(ZxSize::Compact),
                )
                .children(end)
                .children(
                    (!tabs.end.is_empty()).then(|| {
                        scoped(div().flex().flex_none().gap(px(4.)).children(tabs.end))
                            .size(ZxSize::Compact)
                    }),
                )
        });
        let filters = filters.map(|filters| scoped(filters).size(ZxSize::Compact));

        // ── 页脚 ──
        let in_dialog = close.is_some();
        let has_tabs = tab_keys.is_some();
        let footer = self.footer.map(|footer| {
            let (height, pad, gap) = if compact {
                (32., 12., 12.)
            } else {
                (40., 16., 16.)
            };
            let mut bar = div()
                .debug_selector(|| "zx-command-footer".into())
                .flex()
                .flex_none()
                .when(rtl, |d| d.flex_row_reverse())
                .items_center()
                .gap(px(gap))
                .h(px(height))
                .px(px(pad))
                .overflow_hidden()
                .whitespace_nowrap()
                .zx_text(TextRole::Caption, size)
                .text_color(muted);
            if !footer.children.is_empty() {
                return bar.children(footer.children);
            }
            let hint = |index: usize, label: SharedString, keys: KbdKeys| {
                div()
                    .id(("zx-command-hint", index))
                    .debug_selector({
                        let label = label.clone();
                        move || format!("zx-command-hint-{label}")
                    })
                    .flex()
                    .flex_none()
                    .when(rtl, |d| d.flex_row_reverse())
                    .items_center()
                    .gap(px(6.))
                    .child(label)
                    .child(KbdGroup::new(keys))
            };
            let custom = footer.hints.is_some();
            let hints = footer.hints.unwrap_or_else(|| {
                let mut hints: Vec<(SharedString, KbdKeys)> =
                    vec![("Select".into(), ["↑", "↓"].into())];
                if has_tabs {
                    hints.push(("Tabs".into(), ["←", "→"].into()));
                }
                if in_dialog {
                    hints.push(("Close".into(), ["Esc"].into()));
                }
                hints
            });
            bar = bar.children(
                hints
                    .into_iter()
                    .enumerate()
                    .map(|(index, (label, keys))| hint(index, label, keys)),
            );
            let active = (!custom)
                .then(|| link.highlighted(cx))
                .flatten()
                .and_then(|value| actions.into_iter().find(|(v, _)| *v == value));
            bar.children(active.map(|(_, action)| {
                div()
                    .debug_selector({
                        let action = action.clone();
                        move || format!("zx-command-action-{action}")
                    })
                    .flex()
                    .min_w_0()
                    .when(rtl, |d| d.flex_row_reverse().mr_auto())
                    .when(!rtl, |d| d.ml_auto())
                    .items_center()
                    .gap(px(6.))
                    .text_color(foreground)
                    .child(div().min_w_0().truncate().child(action))
                    .child(KbdGroup::new("enter"))
            }))
        });

        // ── 按键 ──
        let key = |f: Rc<dyn Fn(&mut Window, &mut App) -> bool>| {
            let input = input.downgrade();
            move |window: &mut Window, cx: &mut App| {
                let Some(input) = input.upgrade() else {
                    return;
                };
                let input = input.read(cx);
                // 组字中的按键全部留给输入法。
                if input.is_composing() || !input.focus_handle(cx).is_focused(window) {
                    return;
                }
                if f(window, cx) {
                    cx.stop_propagation();
                    window.prevent_default();
                }
            }
        };
        let step = |movement: Move, only_empty: bool| -> Rc<dyn Fn(&mut Window, &mut App) -> bool> {
            let link = link.clone();
            let input = input.downgrade();
            Rc::new(move |window, cx| {
                if only_empty
                    && input
                        .upgrade()
                        .is_some_and(|input| !input.read(cx).value().is_empty())
                {
                    return false;
                }
                link.step(movement, window, cx);
                true
            })
        };
        let down = key(step(Move::Next, false));
        let up = key(step(Move::Previous, false));
        let home = key(step(Move::First, true));
        let end = key(step(Move::Last, true));
        let enter = key(Rc::new({
            let link = link.clone();
            move |window, cx| {
                link.activate_highlighted(window, cx);
                true
            }
        }));
        let escape = key(Rc::new({
            let input = input.downgrade();
            let state = state.downgrade();
            let user = self.on_query_change;
            let close = close.clone();
            move |window, cx| {
                if let Some(close) = &close {
                    close(false, window, cx);
                    return true;
                }
                let empty = input
                    .upgrade()
                    .is_none_or(|input| input.read(cx).value().is_empty());
                if empty {
                    return false;
                }
                let _ = state.update(cx, |state, cx| {
                    state.draft = None;
                    if !controlled {
                        state.query = SharedString::default();
                    }
                    cx.notify();
                });
                if let Some(user) = &user {
                    user("", window, cx);
                }
                true
            }
        }));
        let composing = input.downgrade();
        let mut root = div()
            .id(id("zx-command-menu"))
            .debug_selector(|| "zx-command-menu".into())
            .flex()
            .flex_col()
            .w_full()
            .min_h_0()
            .flex_shrink(1.)
            .capture_action(move |_: &MoveDown, window, cx| down(window, cx))
            .capture_action(move |_: &MoveUp, window, cx| up(window, cx))
            .capture_action(move |_: &MoveHome, window, cx| home(window, cx))
            .capture_action(move |_: &MoveEnd, window, cx| end(window, cx))
            .capture_action(move |_: &Enter, window, cx| enter(window, cx))
            .capture_action(move |_: &Escape, window, cx| {
                // 组字中的 `Escape` 也不能传到关对话框的监听上。
                if composing
                    .upgrade()
                    .is_some_and(|input| input.read(cx).is_composing())
                {
                    cx.stop_propagation();
                    return;
                }
                escape(window, cx)
            });
        if let Some((values, current, select)) = tab_keys {
            // 方向随页签的视觉顺序。
            let turn = |step: isize| {
                let values = values.clone();
                let current = current.clone();
                let select = select.clone();
                key(Rc::new(move |window, cx| {
                    let count = values.len() as isize;
                    if count == 0 {
                        return false;
                    }
                    let at = values.iter().position(|v| *v == current).unwrap_or(0) as isize;
                    let next = values[(at + step).rem_euclid(count) as usize].clone();
                    select(next, window, cx);
                    true
                }))
            };
            let left = turn(if rtl { 1 } else { -1 });
            let right = turn(if rtl { -1 } else { 1 });
            root = root
                .capture_action(move |_: &MoveLeft, window, cx| left(window, cx))
                .capture_action(move |_: &MoveRight, window, cx| right(window, cx));
        }
        gpui_kit::Refineable::refine(root.style(), &self.style);
        root.child(input_row)
            .children(tab_row)
            .children(filters)
            .child(div().flex().flex_col().min_h_0().flex_shrink(1.).child(list))
            .children(footer)
    }
}

// ------------------------------------------------------------------------------------------------
// 对话框

thread_local! {
    /// 正在渲染的对话框的关闭函数。
    static DIALOG: RefCell<Vec<OpenChange>> = const { RefCell::new(Vec::new()) };
}

/// 把 [`CommandMenu`] 放进对话框,可绑全局快捷键开合。
#[derive(IntoElement)]
pub struct CommandMenuDialog {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChange>,
    shortcut: Option<SharedString>,
    scope: Option<FocusHandle>,
    title: SharedString,
    description: SharedString,
    modal: bool,
    menu: Option<CommandMenu>,
}

impl CommandMenuDialog {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: false,
            on_open_change: None,
            shortcut: Some("mod+k".into()),
            scope: None,
            title: "Command menu".into(),
            description: "Search for a command to run.".into(),
            modal: true,
            menu: None,
        }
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

    /// 全局开合快捷键,默认 `mod+k`;`None` 不绑定。
    pub fn shortcut(mut self, shortcut: impl Into<Option<SharedString>>) -> Self {
        self.shortcut = shortcut.into();
        self
    }

    /// 快捷键只在焦点位于这个句柄的元素内时响应。
    pub fn shortcut_scope(mut self, scope: &FocusHandle) -> Self {
        self.scope = Some(scope.clone());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    pub fn child(mut self, menu: CommandMenu) -> Self {
        self.menu = Some(menu);
        self
    }
}

impl RenderOnce for CommandMenuDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_open = self.default_open;
        let state = window.with_id(self.id.clone(), |window| {
            window.use_keyed_state("zx-command-dialog", cx, |_, _| default_open)
        });
        let controlled = self.open.is_some();
        let open = self.open.unwrap_or(*state.read(cx));
        let change: OpenChange = Rc::new({
            let state = state.downgrade();
            let user = self.on_open_change;
            move |next: bool, window: &mut Window, cx: &mut App| {
                if !controlled {
                    let _ = state.update(cx, |open, cx| {
                        *open = next;
                        cx.notify();
                    });
                }
                if let Some(user) = &user {
                    user(next, window, cx);
                }
            }
        });
        if let Some(shortcut) = self.shortcut {
            let change = change.clone();
            let mut listener = KeyboardShortcut::new(
                ElementId::NamedInteger("zx-command-shortcut".into(), state.entity_id().as_u64()),
                shortcut,
            );
            if let Some(scope) = &self.scope
                && !open
            {
                listener = listener.scope(scope);
            }
            listener.listen(move |_, window, cx| change(!open, window, cx), window, cx);
        }

        let viewport = window.viewport_size().height;
        // 顶边固定,过滤时输入框纹丝不动,只有下沿收缩。
        let top = (viewport * 0.12).max(viewport * 0.5 - px(220.));
        let close = change.clone();
        let dialog = Dialog::new(self.id)
            .open(open)
            .modal(self.modal)
            .on_open_change(move |next, window, cx| close(next, window, cx))
            .child(
                DialogContent::new()
                    .size(DialogSize::Lg)
                    .position(DialogPosition::Top)
                    .top(top)
                    .show_close_button(false)
                    .p_0()
                    .max_h(px(440.).min(viewport * 0.76))
                    .overflow_hidden()
                    .child(DialogTitle::new(self.title).visually_hidden(true))
                    .child(DialogDescription::new(self.description).visually_hidden(true))
                    .children(self.menu),
            );
        provide(&DIALOG, change, dialog)
    }
}
