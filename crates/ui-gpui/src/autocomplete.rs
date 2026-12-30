//! `Autocomplete`:值就是输入的文字,建议只负责填进去。手感记录见
//! `components/autocomplete/craft.md`;字段的按键与弹层和 `combobox.rs` 共用。
//!
//! ```ignore
//! Autocomplete::new("city")
//!     .items(["Amsterdam", "Berlin"])
//!     .on_value_change(|value, _, _| {})
//!     .child(AutocompleteInput::new().aria_label("City"))
//!     .child(AutocompleteContent::new().empty("No city found"))
//! ```

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::input::{
    Escape, IndentInline, InputAccessibility, InputBase, InputMode, InputState, MoveLeft, MoveRight,
};
use gpui_kit::base::{LayoutDirection, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ElementId, Entity, Focusable as _, FocusHandle, HighlightStyle, MouseButton,
    Pixels, Role, SharedString, StyleRefinement, StyledText, Task, Window, canvas, div, px,
};

use crate::combobox::{
    ComboboxItem, ListMenu, PopupOptions, anchor, clear_button, field_icon, list_keys, list_menu,
    popup, sync_field_text, sync_list_menu,
};
use crate::field::field_control;
use crate::glyphs::{Glyph, Spinner, glyph};
use crate::input::{
    TOUCH_FONT, TextHandler, TextSync, field_colors, keep_unfocused, set_hovered, use_text,
};
use crate::kbd::Kbd;
use crate::menu::{
    self, CloseReason, Ends, Entry, Initial, Link, ListOptions, MenuEntry, MenuIcon, MenuItem,
    MenuState, OpenChange, Shield,
};
use crate::primitives::{TextExt as _, TextRole, Tier, Weight, ease};
use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size};

/// 加载多久后才显示转圈,快的响应不闪。交互时限,不是动效时长。
const SPINNER_DELAY: Duration = Duration::from_millis(150);
/// 高亮行行尾的回车图标。
const ENTER_GLYPH: Glyph = Glyph::Custom(&["M9 10l-5 5 5 5", "M20 4v7a4 4 0 0 1-4 4H4"]);
const ARROW_DOWN: Glyph = Glyph::Custom(&["M12 5v14", "M6 13l6 6 6-6"]);

/// 一条建议。字符串同时作为值和标签。
pub type AutocompleteItem = ComboboxItem;

/// 查询在文字里命中的第一段(不区分大小写),按字节。
fn match_range(text: &str, query: &str) -> Option<Range<usize>> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return None;
    }
    text.char_indices().find_map(|(start, _)| {
        let rest = &text[start..];
        if !rest.to_lowercase().starts_with(&needle) {
            return None;
        }
        let mut lower = 0;
        let end = rest.char_indices().find_map(|(at, c)| {
            lower += c.to_lowercase().map(char::len_utf8).sum::<usize>();
            (lower >= needle.len()).then_some(start + at + c.len_utf8())
        })?;
        Some(start..end)
    })
}

/// 标签里命中查询的部分加粗,自定义行内容时用。
pub fn autocomplete_match(text: impl Into<SharedString>, query: &str, cx: &App) -> StyledText {
    let text = text.into();
    let highlight = match_range(&text, query).map(|range| {
        let style = HighlightStyle {
            color: Some(color(cx.zx().colors().foreground)),
            font_weight: Some(Weight::Semibold.font_weight()),
            ..HighlightStyle::default()
        };
        (range, style)
    });
    StyledText::new(text).with_highlights(highlight)
}

/// 行内补全能补成的整个标签:指定行(键盘高亮),否则首行。
fn completion_of<'a>(
    text: &str,
    rows: &'a [Suggestion],
    highlighted: Option<&str>,
) -> Option<&'a SharedString> {
    if text.is_empty() {
        return None;
    }
    let target = match highlighted {
        Some(value) => rows.iter().find(|row| row.value == value)?,
        None => rows.first()?,
    };
    (!target.disabled
        && target.label.chars().count() > text.chars().count()
        && target.label.to_lowercase().starts_with(&text.to_lowercase()))
    .then_some(&target.label)
}

/// 字段。用样式方法设外框宽度。
#[derive(Default)]
pub struct AutocompleteInput {
    placeholder: Option<SharedString>,
    icon: Option<MenuIcon>,
    error: bool,
    clearable: bool,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl AutocompleteInput {
    pub fn new() -> Self {
        Self::default()
    }

    /// 默认 `Search…`。
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<MenuIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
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

impl Styled for AutocompleteInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

type RenderItem = Rc<dyn Fn(&AutocompleteItem, &str, &mut App) -> AnyElement>;

/// 弹层。
#[derive(Default)]
pub struct AutocompleteContent {
    empty: Option<SharedString>,
    loading_label: Option<SharedString>,
    more: bool,
    render_item: Option<RenderItem>,
}

impl AutocompleteContent {
    pub fn new() -> Self {
        Self::default()
    }

    /// 查询非空、无匹配且不在加载时的提示。
    pub fn empty(mut self, message: impl Into<SharedString>) -> Self {
        self.empty = Some(message.into());
        self
    }

    /// 状态行:`limit` 截掉了行时显示 `N more`。
    pub fn status(mut self) -> Self {
        self.more = true;
        self
    }

    /// 状态行:加载中改显示这行字,前面带小转圈。
    pub fn loading_label(mut self, label: impl Into<SharedString>) -> Self {
        self.loading_label = Some(label.into());
        self.more = true;
        self
    }

    /// 代替行文字;参数是条目与当前文字。
    pub fn render_item<E: IntoElement>(
        mut self,
        render: impl Fn(&AutocompleteItem, &str, &mut App) -> E + 'static,
    ) -> Self {
        self.render_item = Some(Rc::new(move |item, query, cx| {
            render(item, query, cx).into_any_element()
        }));
        self
    }
}

/// [`Autocomplete`] 的子部件。
pub enum AutocompleteSlot {
    Input(Box<AutocompleteInput>),
    Content(AutocompleteContent),
}

impl From<AutocompleteInput> for AutocompleteSlot {
    fn from(input: AutocompleteInput) -> Self {
        Self::Input(Box::new(input))
    }
}

impl From<AutocompleteContent> for AutocompleteSlot {
    fn from(content: AutocompleteContent) -> Self {
        Self::Content(content)
    }
}

type Filter = Rc<dyn Fn(&AutocompleteItem, &str) -> bool>;

enum Filtering {
    Default,
    Custom(Filter),
    None,
}

/// 根。`id` 同时是 [`crate::FieldLabel::html_for`] 指向的目标。
#[derive(IntoElement)]
pub struct Autocomplete {
    id: ElementId,
    items: Vec<AutocompleteItem>,
    value: Option<SharedString>,
    default_value: SharedString,
    on_value_change: Option<TextHandler>,
    filter: Filtering,
    limit: Option<usize>,
    inline_complete: bool,
    loading: bool,
    disabled: bool,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChange>,
    size: Option<ZxSize>,
    input: Option<Box<AutocompleteInput>>,
    content: AutocompleteContent,
}

impl Autocomplete {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            value: None,
            default_value: SharedString::default(),
            on_value_change: None,
            filter: Filtering::Default,
            limit: None,
            inline_complete: true,
            loading: false,
            disabled: false,
            open: None,
            default_open: false,
            on_open_change: None,
            size: None,
            input: None,
            content: AutocompleteContent::default(),
        }
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<AutocompleteItem>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    pub fn child(mut self, slot: impl Into<AutocompleteSlot>) -> Self {
        match slot.into() {
            AutocompleteSlot::Input(input) => self.input = Some(input),
            AutocompleteSlot::Content(content) => self.content = content,
        }
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// 代替默认的过滤与排序;查询已经 `trim` 过。
    pub fn filter(mut self, filter: impl Fn(&AutocompleteItem, &str) -> bool + 'static) -> Self {
        self.filter = Filtering::Custom(Rc::new(filter));
        self
    }

    /// 原样显示 `items`(异步搜索自己过滤)。
    pub fn unfiltered(mut self) -> Self {
        self.filter = Filtering::None;
        self
    }

    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// 行内补全,默认开。
    pub fn inline_complete(mut self, inline_complete: bool) -> Self {
        self.inline_complete = inline_complete;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    /// 固定字段与行的密度档位;不传时继承祖先的设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

/// 过滤排序后的一行。
#[derive(Clone)]
struct Suggestion {
    /// 在 `items` 里的下标。
    index: usize,
    value: SharedString,
    label: SharedString,
    disabled: bool,
}

struct State {
    value: SharedString,
    /// 输入法组字中显示的文字。
    draft: Option<SharedString>,
    open: bool,
    /// 上一帧弹层在不在。
    shown: bool,
    /// 上一次不在加载时是不是空结果。
    empty: bool,
    /// 高亮是方向键移过去的,不是指针。
    keyboard: bool,
    spinner: bool,
    spinner_task: Option<Task<()>>,
    typed_width: Rc<Cell<Pixels>>,
    area_width: Rc<Cell<Pixels>>,
    clear_focus: FocusHandle,
}

/// 回调共用的句柄。
#[derive(Clone)]
struct Control {
    menu: Entity<MenuState>,
    state: Entity<State>,
    input: Entity<InputState>,
    value: SharedString,
    controlled: bool,
    open_controlled: Option<bool>,
    on_value_change: Option<TextHandler>,
    on_open_change: Option<OpenChange>,
}

impl Control {
    fn change(&self, next: SharedString, window: &mut Window, cx: &mut App) {
        let changed = self.value != next;
        self.state.update(cx, |state, cx| {
            state.draft = None;
            if !self.controlled {
                state.value = next.clone();
            }
            cx.notify();
        });
        if changed && let Some(handler) = &self.on_value_change {
            handler(&next, window, cx);
        }
    }

    fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        let current = self.open_controlled.unwrap_or(self.state.read(cx).open);
        if current == open {
            return;
        }
        self.state.update(cx, |state, cx| {
            state.open = open;
            cx.notify();
        });
        if let Some(handler) = &self.on_open_change {
            handler(open, window, cx);
        }
    }

    fn open(&self, initial: Initial, window: &mut Window, cx: &mut App) {
        if self.menu.read(cx).shown {
            return;
        }
        self.menu.update(cx, |menu, cx| {
            menu.open_at(initial);
            cx.notify();
        });
        self.set_open(true, window, cx);
    }

    /// 采纳一条建议:填入标签,关闭,光标到末尾。
    fn pick(&self, label: SharedString, window: &mut Window, cx: &mut App) {
        self.change(label, window, cx);
        self.set_open(false, window, cx);
        self.input.update(cx, |input, cx| input.focus(window, cx));
    }
}

impl RenderOnce for Autocomplete {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(self.size, cx);
        let Some(field) = self.input else {
            return div().into_any_element();
        };
        let default_value = self.default_value;
        let default_open = self.default_open;
        let (menu, state, holder) = window.with_id(self.id.clone(), |window| {
            let menu = list_menu(false, window, cx);
            let state = window.use_keyed_state("zx-autocomplete", cx, |_, cx| State {
                value: default_value,
                draft: None,
                open: default_open,
                shown: false,
                empty: false,
                keyboard: false,
                spinner: false,
                spinner_task: None,
                typed_width: Rc::default(),
                area_width: Rc::default(),
                clear_focus: cx.focus_handle(),
            });
            let holder =
                use_text::<InputMode>("zx-autocomplete-text", window, cx, |window, cx| {
                    InputState::new(window, cx).autocorrect(false)
                });
            (menu, state, holder)
        });
        let input = holder.read(cx).state.clone();
        let focus = input.focus_handle(cx);
        let disabled = self.disabled;
        let loading = self.loading;
        let items = self.items;
        let value = self
            .value
            .clone()
            .unwrap_or_else(|| state.read(cx).value.clone());
        let open = self.open.unwrap_or(state.read(cx).open) && !disabled;

        // 默认过滤:以查询开头的排最前,首行总是行内补全正在补的那一项。
        let needle = value.trim();
        let suggestion = |index: usize| Suggestion {
            index,
            value: items[index].value.clone(),
            label: items[index].label.clone(),
            disabled: items[index].disabled,
        };
        let mut rows: Vec<Suggestion> = match &self.filter {
            Filtering::None => (0..items.len()).map(suggestion).collect(),
            _ if needle.is_empty() => (0..items.len()).map(suggestion).collect(),
            Filtering::Custom(filter) => (0..items.len())
                .filter(|&index| filter(&items[index], needle))
                .map(suggestion)
                .collect(),
            Filtering::Default => {
                let needle = needle.to_lowercase();
                let mut starts = Vec::new();
                let mut contains = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    match item.label.to_lowercase().find(&needle) {
                        Some(0) => starts.push(suggestion(index)),
                        Some(_) => contains.push(suggestion(index)),
                        None => {}
                    }
                }
                starts.extend(contains);
                starts
            }
        };
        let hidden = self.limit.map_or(0, |limit| rows.len().saturating_sub(limit));
        rows.truncate(rows.len() - hidden);

        // 弹层在不在要看上一次的结果:加载中不打开空框,已经打开的保持不动。
        let none = rows.is_empty() && !needle.is_empty();
        let empty = none && (!loading || state.read(cx).empty);
        let shown = open && (!rows.is_empty() || empty || (loading && state.read(cx).shown));
        state.update(cx, |state, _| {
            state.shown = shown;
            if !loading {
                state.empty = none;
            }
        });

        let control = Control {
            menu: menu.clone(),
            state: state.clone(),
            input: input.clone(),
            value: value.clone(),
            controlled: self.value.is_some(),
            open_controlled: self.open,
            on_value_change: self.on_value_change,
            on_open_change: self.on_open_change,
        };
        sync_list_menu(
            &menu,
            ListMenu {
                controlled: Some(shown),
                disabled,
                trigger: focus.clone(),
                on_open_change: {
                    let control = control.clone();
                    Rc::new(move |open, window, cx| {
                        if !open {
                            control.set_open(false, window, cx);
                        }
                    })
                },
            },
            cx,
        );
        // 没按方向键之前没有任何行高亮。
        menu.update(cx, |menu, _| menu.rest = Initial::Nothing);
        let sample = menu::reconcile(&menu, window, cx);

        if !loading {
            state.update(cx, |state, _| {
                state.spinner = false;
                state.spinner_task = None;
            });
        } else if !state.read(cx).spinner && state.read(cx).spinner_task.is_none() {
            let weak = state.downgrade();
            let task = menu::after(SPINNER_DELAY, window, cx, move |_, cx| {
                let _ = weak.update(cx, |state, cx| {
                    state.spinner = true;
                    cx.notify();
                });
            });
            state.update(cx, |state, _| state.spinner_task = Some(task));
        }

        let text = state
            .read(cx)
            .draft
            .clone()
            .unwrap_or_else(|| value.clone());
        let focused = focus.is_focused(window) && !disabled;
        let highlighted = shown.then(|| Link::root(&menu, cx).highlighted(cx)).flatten();
        let keyboard = state.read(cx).keyboard && window.last_input_was_keyboard();
        let completion = (self.inline_complete && shown && state.read(cx).draft.is_none())
            .then(|| {
                completion_of(
                    &text,
                    &rows,
                    highlighted.as_deref().filter(|_| keyboard),
                )
            })
            .flatten()
            .cloned();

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
        let placeholder = field
            .placeholder
            .clone()
            .unwrap_or_else(|| "Search…".into());
        let on_change: TextHandler = Rc::new({
            let control = control.clone();
            let weak = input.downgrade();
            move |text: &str, window: &mut Window, cx: &mut App| {
                let composing = weak
                    .upgrade()
                    .is_some_and(|input| input.read(cx).is_composing());
                let text = SharedString::from(text.to_owned());
                control.state.update(cx, |state, _| state.keyboard = false);
                // 输入法组字中只更新显示,不过滤。
                if composing {
                    control.state.update(cx, |state, cx| {
                        state.draft = Some(text);
                        cx.notify();
                    });
                    return;
                }
                control.change(text, window, cx);
                control.open(Initial::Nothing, window, cx);
                Link::root(&control.menu, cx).rest_cursor(false, cx);
            }
        });
        let on_blur: TextHandler = Rc::new({
            let control = control.clone();
            move |_: &str, window: &mut Window, cx: &mut App| control.set_open(false, window, cx)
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
                    .with_placeholder(Some(placeholder)),
                on_change: Some(on_change),
                on_submit: None,
                on_blur: Some(on_blur),
            },
            window,
            cx,
        );

        let content = self.content;
        let entries = if sample.mounted {
            let mut entries: Vec<MenuEntry> = rows
                .iter()
                .map(|row| {
                    let item = &items[row.index];
                    let control = control.clone();
                    let label = row.label.clone();
                    let mut entry = MenuItem::new(row.value.clone())
                        .label(row.label.clone())
                        .disabled(row.disabled)
                        .close_on_click(false)
                        .on_select(move |window, cx| control.pick(label.clone(), window, cx));
                    entry.icon = item.icon.as_ref().and_then(MenuIcon::copy);
                    entry.hint = Some(ENTER_GLYPH);
                    entry.content = Some(match &content.render_item {
                        Some(render) => render(item, &value, cx),
                        None => div()
                            .min_w_0()
                            .truncate()
                            .child(autocomplete_match(row.label.clone(), &value, cx))
                            .into_any_element(),
                    });
                    entry.into()
                })
                .collect();
            if empty && let Some(message) = content.empty.clone() {
                entries.push(MenuEntry(Entry::Empty(message.into_any_element())));
            }
            let status = if loading && content.loading_label.is_some() {
                content.loading_label.clone().map(|label| (true, label))
            } else {
                (content.more && hidden > 0).then(|| (false, format!("{hidden} more").into()))
            };
            if let Some((spinning, label)) = status {
                entries.push(MenuEntry(Entry::Footer(status_line(spinning, label, size, cx))));
            }
            entries
        } else {
            Vec::new()
        };

        let popup = popup(
            &menu,
            entries,
            PopupOptions {
                multiple: false,
                list: ListOptions {
                    virtual_focus: true,
                    listbox: true,
                    ends: Ends::Through,
                    plain_weight: true,
                    fit: true,
                    ..ListOptions::default()
                },
                label: name,
                size,
                // 受控地常开但没聚焦的弹层不挡页面。
                shield: if focused {
                    Shield::AroundAnchor
                } else {
                    Shield::None
                },
            },
            sample,
            window,
            cx,
        );

        // ── 字段 ──
        let sizes = size.sizes();
        let touch = window.last_input_was_touch();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let clear_focus = state.read(cx).clear_focus.clone();
        let within = focused || (clear_focus.is_focused(window) && !disabled);
        let hovered = holder.read(cx).hovered && !disabled && !touch;
        let (border, fill) = window.with_id(("zx-autocomplete-colors", state.entity_id()), |window| {
            field_colors(hovered, within, field.error, window, cx)
        });
        let colors = cx.zx().colors();
        let (foreground, muted) = (color(colors.foreground), color(colors.muted_foreground));
        let radius = cx.zx().radii().control;
        let line_height = match size {
            ZxSize::Default => 24.,
            ZxSize::Compact => 20.,
        };
        let (hint_side, hint_icon) = match size {
            ZxSize::Default => (16., 13.),
            ZxSize::Compact => (14., 12.),
        };
        let id = |name: &'static str| ElementId::NamedInteger(name.into(), state.entity_id().as_u64());
        let ink = ease(
            id("zx-autocomplete-ink"),
            if within { foreground } else { muted },
            Tier::Fast,
            window,
            cx,
        );
        let stroke = ease(
            id("zx-autocomplete-stroke"),
            if within { 2.0_f32 } else { 1.5 },
            Tier::Fast,
            window,
            cx,
        );
        let spinning = state.read(cx).spinner;
        let spin = ease(
            id("zx-autocomplete-spin"),
            if spinning { 1.0_f32 } else { 0.0 },
            Tier::Fast,
            window,
            cx,
        );
        let hint = ease(
            id("zx-autocomplete-hint"),
            if shown && highlighted.is_none() { 1.0_f32 } else { 0.0 },
            Tier::Fast,
            window,
            cx,
        );
        let spinner = || {
            div()
                .debug_selector(|| "zx-autocomplete-spinner".into())
                .size(px(sizes.icon))
                .text_color(muted)
                .child(Spinner)
        };
        let has_icon = field.icon.is_some();
        let leading = field
            .icon
            .as_ref()
            .and_then(MenuIcon::copy)
            .map(|icon| {
                div()
                    .relative()
                    .flex_none()
                    .size(px(sizes.icon))
                    .child(
                        div()
                            .opacity(1. - spin)
                            .text_color(ink)
                            .child(field_icon(icon, (stroke * 8.).round() / 8., sizes.icon)),
                    )
                    .when(spinning, |d| {
                        d.child(div().absolute().top_0().left_0().opacity(spin).child(spinner()))
                    })
            });

        let font = if touch { TOUCH_FONT } else { sizes.body.size };
        let (typed_width, area_width) = {
            let state = state.read(cx);
            (state.typed_width.clone(), state.area_width.clone())
        };
        // 文字超出框宽(输入框已横向滚动)时整个隐藏补全。
        let fits = typed_width.get() < area_width.get();
        let ghost = completion.clone().map(|completion| {
            let rest: String = completion.chars().skip(text.chars().count()).collect();
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .when(rtl, |d| d.flex_row_reverse())
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .opacity(if fits { 1. } else { 0. })
                .child(
                    div()
                        .flex_none()
                        .relative()
                        .opacity(0.)
                        .child(text.clone())
                        .child(measure(typed_width)),
                )
                .child(
                    div()
                        .flex_none()
                        .debug_selector({
                            let fits = fits;
                            move || {
                                if fits {
                                    "zx-autocomplete-ghost".into()
                                } else {
                                    "zx-autocomplete-ghost-hidden".into()
                                }
                            }
                        })
                        .text_color(muted)
                        .child(rest),
                )
                .child(
                    div()
                        .flex_none()
                        .relative()
                        .top(px(-1.))
                        .ml(px(6.))
                        .child(Kbd::new("Tab").aria_hidden(true)),
                )
        });

        let editor = InputBase::new(("zx-autocomplete-input", input.entity_id()))
            .semantic_owner(input.entity_id())
            .focused(within)
            .disabled(disabled)
            .relative()
            .flex()
            .flex_1()
            .items_center()
            .min_w_0()
            .h(px(line_height))
            .zx_text(TextRole::Body, size)
            .zx_weight(Weight::Normal)
            .line_height(px(line_height))
            .when(touch, |d| d.text_size(px(font)))
            .text_color(foreground)
            .when(disabled, keep_unfocused)
            .child(input.clone())
            .child(measure(area_width))
            .children(ghost);

        let clear = field.clearable.then(|| {
            let control = control.clone();
            clear_button(
                state.entity_id().as_u64(),
                &clear_focus,
                !text.is_empty(),
                disabled,
                size,
                move |window, cx| {
                    control.change(SharedString::default(), window, cx);
                    control
                        .input
                        .update(cx, |input, cx| input.focus(window, cx));
                },
                cx,
            )
        });

        let press = control.clone();
        let hover_holder = holder.clone();
        let bar = div()
            .id(id("zx-autocomplete-control"))
            .debug_selector(|| "zx-autocomplete-control".into())
            .test_support()
            .relative()
            .flex()
            .when(rtl, |d| d.flex_row_reverse())
            .items_center()
            .gap(px(sizes.gap))
            .w_full()
            .h(px(sizes.control))
            // 边框占 1px,内边距从外沿算。
            .px(px(sizes.pad_control - 1.))
            .border_1()
            .border_color(border)
            .bg(fill)
            .rounded(px(radius))
            .when(!disabled, |d| {
                d.cursor_text()
                    .on_hover(move |over, _, cx| set_hovered(&hover_holder, *over, cx))
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        window.prevent_default();
                        press.input.update(cx, |input, cx| input.focus(window, cx));
                        press.open(Initial::Nothing, window, cx);
                    })
            })
            .children(leading)
            .child(editor)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(hint_side))
                    .text_color(muted)
                    .opacity(hint)
                    .child(glyph(ARROW_DOWN).size(px(hint_icon))),
            )
            // 没有前置图标时转圈在字段末尾,显示时才占位。
            .when(!has_icon && spinning, |d| d.child(spinner()))
            .children(clear)
            .child(anchor(&menu, cx));

        let mut wrapper = div().id(id("zx-autocomplete-keys"));
        if !disabled {
            wrapper = list_keys(wrapper, &menu, &input, true, {
                let control = control.clone();
                move |initial, window, cx| control.open(initial, window, cx)
            });
            wrapper = accept_keys(wrapper, &control, completion, rtl);
        }
        let scope = menu.read(cx).scope.clone();
        let wrapper = wrapper
            .track_focus(&scope)
            .when_some(link.description, |d, description| {
                d.role(Role::Group).aria_description(description)
            })
            .child(bar)
            .children(popup);

        let mut root = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .min_w(px(match size {
                ZxSize::Default => 160.,
                ZxSize::Compact => 128.,
            }))
            .max_w_full()
            .when(disabled, |d| d.opacity(0.5))
            .child(wrapper);
        gpui_kit::Refineable::refine(root.style(), &field.style);
        root.into_any_element()
    }
}

/// 量出父元素的宽度;变了就再画一帧。
fn measure(width: Rc<Cell<Pixels>>) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            if width.replace(bounds.size.width) != bounds.size.width {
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

/// `Escape` 两段式,`Tab` 与末尾的 `→`(RTL `←`)采纳行内补全,方向键记下高亮来自键盘。
fn accept_keys(
    wrapper: gpui_kit::Stateful<gpui_kit::Div>,
    control: &Control,
    completion: Option<SharedString>,
    rtl: bool,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let escape = control.clone();
    let tab = control.clone();
    let tab_completion = completion.clone();
    let arrow = control.clone();
    let keys = control.state.downgrade();
    let forward = move |window: &mut Window, cx: &mut App| {
        let Some(completion) = completion.clone() else {
            return;
        };
        let input = arrow.input.read(cx);
        let end = input.value().len();
        if input.is_composing() || input.selected_range() != (end..end) {
            return;
        }
        cx.stop_propagation();
        arrow.pick(completion, window, cx);
    };
    wrapper
        .capture_key_down(move |event, _, cx| {
            if matches!(event.keystroke.key.as_str(), "up" | "down") {
                let _ = keys.update(cx, |state, _| state.keyboard = true);
            }
        })
        .capture_action(move |_: &Escape, window, cx| {
            let input = escape.input.read(cx);
            // 组字中的按键全部留给输入法,也不能传到关对话框的监听上。
            if input.is_composing() {
                cx.stop_propagation();
                return;
            }
            let empty = input.value().is_empty();
            if escape.menu.read(cx).shown {
                cx.stop_propagation();
                menu::close(&escape.menu, CloseReason::Escape, window, cx);
            } else if !empty {
                cx.stop_propagation();
                escape.change(SharedString::default(), window, cx);
            }
        })
        .capture_action(move |_: &IndentInline, window, cx| {
            if let Some(completion) = tab_completion.clone()
                && !tab.input.read(cx).is_composing()
            {
                cx.stop_propagation();
                tab.pick(completion, window, cx);
            }
        })
        .map(|d| {
            if rtl {
                d.capture_action(move |_: &MoveLeft, window, cx| forward(window, cx))
            } else {
                d.capture_action(move |_: &MoveRight, window, cx| forward(window, cx))
            }
        })
}

fn status_line(spinning: bool, label: SharedString, size: ZxSize, cx: &App) -> AnyElement {
    let (side, bottom) = match size {
        ZxSize::Default => (10., 6.),
        ZxSize::Compact => (8., 4.),
    };
    div()
        .id("zx-autocomplete-status")
        .debug_selector(|| "zx-autocomplete-status".into())
        .role(Role::Status)
        .aria_label(label.clone())
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .px(px(side))
        .pb(px(bottom))
        .zx_text(TextRole::Caption, size)
        .text_color(color(cx.zx().colors().muted_foreground))
        .when(spinning, |d| {
            d.child(div().size(px(12.)).overflow_hidden().child(Spinner))
        })
        .child(label)
        .into_any_element()
}
