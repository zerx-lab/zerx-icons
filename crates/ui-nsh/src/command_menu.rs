//! 命令菜单。手感记录见 `components/command-menu/craft.md`。
//!
//! 焦点一直在输入框,列表是 `menu.rs` 的常驻「虚拟焦点」面板:行、高亮、居中滚动和首尾
//! 相接都在那里。对话框用本库的 `Dialog`。
//!
//! ```ignore
//! command_menu()
//!     .items(vec![CommandMenuItemData::new("new", "New file").group("Project")])
//!     .on_select(|item: &CommandMenuItemData| {})
//!     .child(command_menu_input())
//!     .child(command_menu_list().child(command_menu_empty().child("No matching action")))
//!     .child(command_menu_footer())
//! ```

#[cfg(test)]
mod tests;

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use nsh_core::element::{
    JsHost, JsIn, JsOwned, PropError, Renderer, TsTypes, input, layout_rtl,
    request_animation_frame,
};
use nsh_core::keymap::When;
use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_core::{LiveRegion, NodeId};

use crate::carousel_dots::JsFn;
use crate::dialog::{CommandShell, DialogSize, dialog, dialog_content, dialog_description};
use crate::glyphs::{Glyph, STROKE_WIDTH, glyph, path_glyph, stroke_scope};
use crate::kbd::{
    KbdTone, Keys, ShortcutOptions, group_caps, keycaps, shortcut_mac, use_keyboard_shortcut,
};
use crate::menu::{Panel, RowConfig, Step, embedded, row};
use crate::primitives::{Tier, color_transition, fade};
use crate::select::FitContent;
use crate::tabs::{tabs, tabs_item, tabs_list};
use crate::theme::{
    Size, color, current_size, palette, reduced_motion, scope_size,
};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

/// 默认占位文字。
const PLACEHOLDER: &str = "Type a command or search…";
/// 分隔线在这段滚动距离内加深或淡出。
const DIVIDER_RANGE: f32 = 48.0;
/// 触屏上输入框的字号。
const TOUCH_FONT: f32 = 16.0;

fn rgb(value: u32) -> AdaptiveColor {
    rgba(value).into()
}

/// 颜色的不透明度乘上 `share`。
fn faded(value: u32, share: f32) -> u32 {
    let mut bytes = value.to_be_bytes();
    bytes[3] = (f32::from(bytes[3]) * share.clamp(0.0, 1.0)).round() as u8;
    u32::from_be_bytes(bytes)
}

/// 按当前尺寸档取值。
fn by_size(default: f32, compact: f32) -> impl Fn() -> Length + Copy + 'static {
    move || {
        px(match current_size() {
            Size::Default => default,
            Size::Compact => compact,
        })
        .into()
    }
}

// ---- 数据 ----

/// 一个动作。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandMenuItemData {
    pub value: SharedString,
    pub label: SharedString,
    /// 页脚显示的动作名,空则用 `label`。
    pub action: SharedString,
    pub description: SharedString,
    /// 24 网格的图标路径。
    pub icon: SharedString,
    /// 只显示,不绑定。
    pub shortcut: SharedString,
    pub keywords: Vec<SharedString>,
    /// 空串是不分组。
    pub group: SharedString,
    pub disabled: bool,
    pub destructive: bool,
    pub on_select: JsFn<(), ()>,
}

impl CommandMenuItemData {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        CommandMenuItemData {
            value: value.into(),
            label: label.into(),
            ..Self::default()
        }
    }

    pub fn action(mut self, action: impl Into<SharedString>) -> Self {
        self.action = action.into();
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = description.into();
        self
    }

    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.icon = path.into();
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = shortcut.into();
        self
    }

    pub fn keywords(mut self, words: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords = words.into_iter().map(Into::into).collect();
        self
    }

    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = group.into();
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

    /// 选中这一行时先于根的 `on_select` 执行。
    pub fn on_select(mut self, run: impl Fn() + 'static) -> Self {
        self.on_select = JsFn::new(move |()| run());
        self
    }
}

/// [`CommandMenuItemData`] 在 TS 里的对象形态。
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[prop(rename = "CommandMenuItemData")]
pub struct CommandMenuItemFields {
    /// Stable, unique id.
    pub value: SharedString,
    /// Row text.
    pub label: SharedString,
    /// Verb phrase for the footer; defaults to the label.
    pub action: Option<SharedString>,
    /// Muted text after the label.
    pub description: Option<SharedString>,
    /// Icon path on a 24 grid.
    pub icon: Option<SharedString>,
    /// Key caps at the row's end, such as mod+n. Display only.
    pub shortcut: Option<SharedString>,
    /// Extra words the filter matches.
    pub keywords: Option<Vec<SharedString>>,
    /// Heading the row is listed under.
    pub group: Option<SharedString>,
    /// Greyed out and skipped by arrows and pointer.
    pub disabled: Option<bool>,
    /// Draws the row in the destructive color.
    pub destructive: Option<bool>,
    /// Run when this row is picked.
    pub on_select: Option<JsFn<(), ()>>,
}

impl JsValue for CommandMenuItemData {
    fn ts_type(types: &mut TsTypes) -> String {
        CommandMenuItemFields::ts_type(types)
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let fields = CommandMenuItemFields::from_js(value)?;
        Ok(CommandMenuItemData {
            value: fields.value,
            label: fields.label,
            action: fields.action.unwrap_or_default(),
            description: fields.description.unwrap_or_default(),
            icon: fields.icon.unwrap_or_default(),
            shortcut: fields.shortcut.unwrap_or_default(),
            keywords: fields.keywords.unwrap_or_default(),
            group: fields.group.unwrap_or_default(),
            disabled: fields.disabled.unwrap_or_default(),
            destructive: fields.destructive.unwrap_or_default(),
            on_select: fields.on_select.unwrap_or_default(),
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let text = |value: &SharedString| (!value.is_empty()).then(|| value.clone());
        CommandMenuItemFields {
            value: self.value.clone(),
            label: self.label.clone(),
            action: text(&self.action),
            description: text(&self.description),
            icon: text(&self.icon),
            shortcut: text(&self.shortcut),
            keywords: (!self.keywords.is_empty()).then(|| self.keywords.clone()),
            group: text(&self.group),
            disabled: Some(self.disabled),
            destructive: Some(self.destructive),
            on_select: None,
        }
        .to_js(host)
    }
}

/// 默认过滤:查询按空白切词,每个词都要出现在标签、说明或关键词里。
fn matches(item: &CommandMenuItemData, query: &str) -> bool {
    let mut haystack = format!("{} {}", item.label, item.description);
    for word in &item.keywords {
        haystack.push(' ');
        haystack.push_str(word);
    }
    let haystack = haystack.to_lowercase();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|word| haystack.contains(word))
}

/// 列表里的一段:标题(空串是没有标题)和行的 `value`。
#[derive(Debug, Clone, Default, PartialEq)]
struct Section {
    heading: SharedString,
    values: Vec<SharedString>,
}

/// 过滤并分段:分组按首次出现排序,不重新排行;查询为空时建议项提到最前。
/// `keep` 是自定义过滤留下的 `value`。
fn sections(
    items: &[CommandMenuItemData],
    query: &str,
    keep: Option<&HashSet<SharedString>>,
    suggestions: &[SharedString],
    suggestions_label: &SharedString,
) -> Vec<Section> {
    let query = query.trim();
    let mut out: Vec<Section> = Vec::new();
    let mut picked: Vec<&SharedString> = Vec::new();
    if query.is_empty() {
        picked = suggestions
            .iter()
            .filter(|&value| items.iter().any(|item| item.value == *value))
            .collect();
        if !picked.is_empty() {
            out.push(Section {
                heading: suggestions_label.clone(),
                values: picked.iter().map(|&value| value.clone()).collect(),
            });
        }
    }
    let first = out.len();
    for item in items {
        let kept = query.is_empty()
            || keep.map_or_else(|| matches(item, query), |keep| keep.contains(&item.value));
        if !kept || picked.contains(&&item.value) {
            continue;
        }
        match out[first..]
            .iter_mut()
            .find(|section| section.heading == item.group)
        {
            Some(section) => section.values.push(item.value.clone()),
            None => out.push(Section {
                heading: item.group.clone(),
                values: vec![item.value.clone()],
            }),
        }
    }
    out
}

/// 自定义过滤(TSX 函数异步返回):一次查询的回答到齐后才换上,之前沿用上一次的。
fn asked_filter(
    filter: Prop<JsFn<(CommandMenuItemData, String), bool>>,
    items: Memo<Vec<CommandMenuItemData>>,
    query: Memo<SharedString>,
) -> Signal<Option<HashSet<SharedString>>> {
    let kept = signal(None::<HashSet<SharedString>>);
    // 回答晚到时,已经换了查询的那一批作废
    let round = stored(0_u64);
    effect(move || {
        let filter = filter.get();
        let needle = query.get().trim().to_owned();
        let items = items.get();
        let current = round.with(|round| {
            *round += 1;
            *round
        });
        if filter == JsFn::default() || needle.is_empty() || items.is_empty() {
            return;
        }
        untracked(|| {
            let found = Rc::new(RefCell::new(HashSet::new()));
            let left = Rc::new(Cell::new(items.len()));
            for item in items {
                let (found, left) = (found.clone(), left.clone());
                let value = item.value.clone();
                filter.request((item, needle.clone()), move |keep| {
                    if keep {
                        found.borrow_mut().insert(value);
                    }
                    left.set(left.get() - 1);
                    if left.get() == 0 && round.try_with(|round| *round) == Some(current) {
                        kept.try_set(Some(found.take()));
                    }
                });
            }
        });
    });
    kept
}

// ---- 上下文 ----

#[derive(Clone)]
struct CommandContext {
    panel: Panel,
    items: Memo<Vec<CommandMenuItemData>>,
    sections: Memo<Vec<Section>>,
    query: Memo<SharedString>,
    set_query: Rc<dyn Fn(SharedString)>,
    /// 选中了 `value` 这一行:调根的 `onSelect`,对话框里按需关闭。
    pick: Rc<dyn Fn(&str)>,
    in_dialog: bool,
    /// 输入框,点页签后把焦点还给它。
    field: Stored<Option<ElementRef>>,
    /// 页签行切到相邻页签的函数。
    switch: Stored<Option<Rc<dyn Fn(bool)>>>,
    has_tabs: Signal<bool>,
    has_footer: Signal<bool>,
    /// 高亮行的 `value`,页脚的动作名用。
    active: Signal<SharedString>,
}

fn command_context() -> CommandContext {
    use_context::<CommandContext>().expect("CommandMenu 的部件要放在 <CommandMenu> 里")
}

impl CommandContext {
    fn item(&self, value: &SharedString) -> Memo<CommandMenuItemData> {
        let (items, value) = (self.items, value.clone());
        computed(move || {
            items.with(|items| {
                items
                    .iter()
                    .find(|item| item.value == value)
                    .cloned()
                    .unwrap_or_default()
            })
        })
    }
}

/// 在 `CommandMenuDialog` 里时是它的关闭函数。
#[derive(Clone)]
struct CommandDialog(Rc<dyn Fn()>);

// ---- 根 ----

/// The props of [`CommandMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandMenuProps {
    /// The actions.
    #[prop(default)]
    pub items: Prop<Vec<CommandMenuItemData>>,
    /// Replaces the default match: every word of the query found in label, description or
    /// keywords.
    #[prop(default)]
    pub filter: Prop<JsFn<(CommandMenuItemData, String), bool>>,
    /// Controlled field text.
    pub query: Prop<Option<SharedString>>,
    /// Initial text when uncontrolled.
    #[prop(default)]
    pub default_query: Prop<SharedString>,
    /// Values listed first while nothing is typed.
    #[prop(default)]
    pub suggestions: Prop<Vec<SharedString>>,
    /// Heading of the suggested rows.
    #[prop(default = SharedString::from("Suggestions"))]
    pub suggestions_label: Prop<SharedString>,
    /// Inside a dialog, close after a pick.
    #[prop(default = true)]
    pub close_on_select: Prop<bool>,
    /// Pins rows and fields to one density step.
    pub size: Prop<Option<Size>>,
    /// Input, tabs or filters, list and footer.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`CommandMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandMenuEvent {
    /// A row was picked; called after the row's own onSelect.
    #[args(item)]
    Select(CommandMenuItemData),
    /// The field text changes.
    QueryChange(SharedString),
}

/// One field over every action: type, arrow, press Enter. Inline or in a dialog.
#[component]
pub fn CommandMenu(props: CommandMenuProps, cx: Scope<CommandMenuEvent>) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    let dialog = use_context::<CommandDialog>();
    let own = signal(props.default_query.get_untracked());
    let query = computed(move || props.query.get().unwrap_or_else(|| own.get()));
    let items = computed(move || props.items.get());
    let kept = asked_filter(props.filter, items, query);
    let sections = computed(move || {
        let custom = props.filter.get() != JsFn::default();
        let suggestions = props.suggestions.get();
        let label = props.suggestions_label.get();
        let query = query.get();
        // 自定义过滤还没给过回答时先列全部
        let keep = custom.then(|| {
            kept.get()
                .unwrap_or_else(|| items.with(|items| items.iter().map(|i| i.value.clone()).collect()))
        });
        items.with(|items| sections(items, &query, keep.as_ref(), &suggestions, &label))
    });
    let panel = Panel::command();
    // 行换了位置而尺寸都没变(改排序)时重新量
    {
        let group = panel.group().clone();
        effect(move || {
            sections.with(|_| {});
            let group = group.clone();
            request_animation_frame(move |_| group.measure());
        });
    }
    let set_query: Rc<dyn Fn(SharedString)> = Rc::new(move |next: SharedString| {
        if query.get_untracked() == next {
            return;
        }
        if props.query.get_untracked().is_none() {
            own.set(next.clone());
        }
        cx.emit(CommandMenuEvent::QueryChange(next));
    });
    let close = dialog.as_ref().map(|dialog| dialog.0.clone());
    let pick: Rc<dyn Fn(&str)> = Rc::new(move |value: &str| {
        if let Some(item) =
            items.with_untracked(|items| items.iter().find(|item| item.value == value).cloned())
        {
            cx.emit(CommandMenuEvent::Select(item));
        }
        if let Some(close) = &close
            && props.close_on_select.get_untracked()
        {
            close();
        }
    });
    provide_context(CommandContext {
        panel,
        items,
        sections,
        query,
        set_query,
        pick,
        in_dialog: dialog.is_some(),
        field: stored(None),
        switch: stored(None),
        has_tabs: signal(false),
        has_footer: signal(false),
        active: signal(SharedString::default()),
    });
    view()
        .flex_col()
        .w_full()
        .flex_shrink_1()
        .min_h(px(0.0))
        .overflow_hidden()
        .test_id("zx-command-menu")
        .child(props.children)
}

// ---- 输入行 ----

/// 输入框聚焦且 `live` 成立时,`stroke` 交给 `run`。
fn field_key(
    focused: Signal<bool>,
    stroke: &'static str,
    live: impl Fn() -> bool + 'static,
    run: impl Fn() + 'static,
) {
    let live = computed(move || focused.get() && live());
    let run = Rc::new(run);
    effect(move || {
        if !live.get() {
            return;
        }
        let run = run.clone();
        on_key_with(
            stroke,
            KeyOptions {
                when: When::Always,
                repeat: matches!(stroke, "up" | "down"),
                for_focus: true,
                ..Default::default()
            },
            move |_| run(),
        );
    });
}

/// The props of [`CommandMenuInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandMenuInputProps {
    /// Placeholder text.
    #[prop(default = SharedString::from(PLACEHOLDER))]
    pub placeholder: Prop<SharedString>,
    /// Leading icon instead of the search glyph.
    pub icon: Prop<Option<Slot>>,
    /// Draws no leading icon.
    #[prop(default)]
    pub hide_icon: Prop<bool>,
}

/// The field. Focus stays in it while the arrows move the highlight.
#[component]
pub fn CommandMenuInput(props: CommandMenuInputProps) -> impl IntoElement {
    let ctx = command_context();
    let input_ref = element_ref();
    ctx.field.replace(Some(input_ref));
    let focused = signal(false);
    let (query, panel) = (ctx.query, ctx.panel.clone());

    for (stroke, step) in [("up", Step::Previous), ("down", Step::Next)] {
        let panel = panel.clone();
        field_key(focused, stroke, || true, move || panel.step(step));
    }
    // 查询非空时 Home / End 移光标
    for (stroke, step) in [("home", Step::First), ("end", Step::Last)] {
        let panel = panel.clone();
        field_key(
            focused,
            stroke,
            move || query.with(|query| query.is_empty()),
            move || panel.step(step),
        );
    }
    {
        let panel = panel.clone();
        field_key(focused, "enter", || true, move || panel.activate_lit());
    }
    // 对话框里的 Escape 归对话框
    if !ctx.in_dialog {
        let set = ctx.set_query.clone();
        field_key(
            focused,
            "escape",
            move || query.with(|query| !query.is_empty()),
            move || set(SharedString::default()),
        );
    }
    for (stroke, right) in [("left", false), ("right", true)] {
        let (tabs, switch) = (ctx.has_tabs, ctx.switch);
        field_key(
            focused,
            stroke,
            move || tabs.get(),
            move || {
                if let Some(switch) = switch.with(|switch| switch.clone()) {
                    switch(right != layout_rtl());
                }
            },
        );
    }

    let stroke = stroke_scope();
    effect(move || {
        fade(
            &stroke,
            if focused.get() { 2.0 } else { STROKE_WIDTH },
            Tier::Fast,
        );
    });
    let touch = matches!(os(), Os::Ios | Os::Android);
    let set = ctx.set_query.clone();
    let lit = panel.clone();
    let editor = input()
        .element_ref(&input_ref)
        .flex_1()
        .min_w(px(0.0))
        .h(by_size(24.0, 20.0))
        .value(move || query.get().to_string())
        .placeholder(move || props.placeholder.get().to_string())
        .auto_correct(false)
        .auto_capitalize(AutoCapitalize::None)
        .text_color(color(|p| p.foreground))
        .placeholder_color(move || Hsla::from(rgba(palette().muted_foreground)))
        .caret_color(move || Hsla::from(rgba(palette().foreground)))
        .label(move || props.placeholder.get())
        .role(AccessibilityRole::Combobox)
        .accessibility_state(|| AccessibilityState {
            expanded: Some(true),
            ..AccessibilityState::default()
        })
        .accessibility_active_descendant(move || lit.lit_node())
        .test_id("zx-command-input")
        .on_change(move |text: &str| set(SharedString::from(text.to_owned())))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false));
    let mut editor = typed(editor, TextRole::Subtitle, Weight::NORMAL);
    if touch {
        editor = editor.text_size(px(TOUCH_FONT));
    }

    view()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .h(by_size(48.0, 40.0))
        .px(by_size(16.0, 12.0))
        .gap(by_size(10.0, 8.0))
        .cursor(Cursor::Text)
        .focusable(false)
        .on_press(move |_: &PressEvent| input_ref.focus())
        .child(when(
            move || !props.hide_icon.get(),
            move || {
                color_transition(view())
                    .flex_shrink_0()
                    .accessibility_elements_hidden(true)
                    .text_color(move || {
                        rgb(if focused.get() {
                            palette().foreground
                        } else {
                            palette().muted_foreground
                        })
                    })
                    .child(when(
                        move || props.icon.get().is_none(),
                        || glyph(Glyph::Search),
                    ))
                    .child(props.icon.place(|slot| slot))
            },
        ))
        .child(editor)
}

// ---- 页签与筛选条 ----

/// One tab of a [`CommandMenuTabs`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct CommandMenuTab {
    /// Value the tabs take when this one is chosen.
    pub value: SharedString,
    /// Tab text.
    pub label: SharedString,
    /// Icon path on a 24 grid.
    pub icon: Option<SharedString>,
}

/// 页签行里的筛选条靠尾端、只占自身宽度。
#[derive(Clone, Copy)]
struct TabsRow(bool);

/// The props of [`CommandMenuTabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandMenuTabsProps {
    /// The tabs. Left and Right in the field switch them.
    #[prop(default)]
    pub tabs: Prop<Vec<CommandMenuTab>>,
    /// Controlled active tab.
    pub value: Prop<Option<SharedString>>,
    /// Initial tab when uncontrolled; the first one otherwise.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Controls placed at the end of the tab row, usually CommandMenuFilters.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`CommandMenuTabs`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandMenuTabsEvent {
    /// The tab changes; derive your items from it.
    ValueChange(SharedString),
}

/// A tab row under the field.
#[component]
pub fn CommandMenuTabs(
    props: CommandMenuTabsProps,
    cx: Scope<CommandMenuTabsEvent>,
) -> impl IntoElement {
    let ctx = command_context();
    let outer = current_size();
    let _size = scope_size(|| Some(Size::Compact));
    provide_context(TabsRow(true));
    let own = signal(props.default_value.get_untracked());
    let value = computed(move || {
        props.value.get().unwrap_or_else(|| {
            let own = own.get();
            if own.is_empty() {
                props
                    .tabs
                    .get()
                    .first()
                    .map(|tab| tab.value.clone())
                    .unwrap_or_default()
            } else {
                own
            }
        })
    });
    let change: Rc<dyn Fn(SharedString)> = Rc::new(move |next: SharedString| {
        if value.get_untracked() == next {
            return;
        }
        if props.value.get_untracked().is_none() {
            own.set(next.clone());
        }
        cx.emit(CommandMenuTabsEvent::ValueChange(next));
    });
    let step = change.clone();
    ctx.switch.replace(Some(Rc::new(move |forward| {
        let all = props.tabs.get_untracked();
        let count = all.len();
        if count == 0 {
            return;
        }
        let current = value.get_untracked();
        let at = all.iter().position(|tab| tab.value == current).unwrap_or(0);
        let next = (at + if forward { 1 } else { count - 1 }) % count;
        step(all[next].value.clone());
    })));
    let (has_tabs, switch, field) = (ctx.has_tabs, ctx.switch, ctx.field);
    has_tabs.set(true);
    cleanup(move || {
        switch.try_with(|switch| switch.take());
        if has_tabs.try_get().is_some() {
            has_tabs.set(false);
        }
    });

    let list = tabs_list()
        .aria_label("Command categories")
        .child(each(
            move || props.tabs.get(),
            |tab: &CommandMenuTab| tab.value.clone(),
            |tab, _| {
                let tab = tab.get_untracked();
                let item = tabs_item().value(tab.value).label(tab.label);
                match tab.icon {
                    Some(path) => {
                        let path = stored(path);
                        item.icon(path_glyph(move || path.with(|path| path.clone())))
                    }
                    None => item,
                }
            },
        ));
    view()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .gap(px(if outer == Size::Compact { 4.0 } else { 8.0 }))
        .px(px(if outer == Size::Compact { 8.0 } else { 10.0 }))
        .pb(px(if outer == Size::Compact { 6.0 } else { 8.0 }))
        .child(
            view()
                .flex_row()
                .min_w(px(0.0))
                .flex_shrink_1()
                // 按页签不让输入框失焦
                .on_mouse_up(move |_: &MouseEvent| {
                    if let Some(input) = field.get() {
                        request_animation_frame(move |_| input.focus());
                    }
                })
                .child(
                    tabs()
                        .value(move || Some(value.get()))
                        .on_value_change(move |next: &SharedString| change(next.clone()))
                        .child(list),
                ),
        )
        .child(props.children)
}

/// The props of [`CommandMenuFilters`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandMenuFiltersProps {
    /// Compact controls such as borderless Selects or ghost Buttons.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A row of compact controls, under the field or at the end of the tab row.
#[component]
pub fn CommandMenuFilters(props: CommandMenuFiltersProps) -> impl IntoElement {
    let inline = use_context::<TabsRow>().is_some_and(|row| row.0);
    let outer = current_size();
    let _size = scope_size(|| Some(Size::Compact));
    provide_context(FitContent);
    let row = view()
        .flex_row()
        .flex_wrap()
        .flex_shrink_0()
        .items_center()
        .gap(px(4.0))
        .child(props.children);
    if inline {
        row.ml(auto())
    } else {
        row.px(px(if outer == Size::Compact { 8.0 } else { 10.0 }))
            .pb(px(if outer == Size::Compact { 6.0 } else { 8.0 }))
    }
}

// ---- 列表 ----

/// The props of [`CommandMenuList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandMenuListProps {
    /// Optional custom row per match. Without it each row shows the item's icon and label.
    pub render_item: Prop<Option<Renderer<CommandMenuItemData>>>,
    /// CommandMenuEmpty.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The matching rows, grouped under their headings.
#[component]
pub fn CommandMenuList(props: CommandMenuListProps) -> impl IntoElement {
    let ctx = command_context();
    let panel = ctx.panel.clone();
    provide_context(panel.clone());
    let sections = ctx.sections;
    let empty = computed(move || sections.with(Vec::is_empty));

    let frame = element_ref();
    // 列表内容、可见区域的高度和滚动偏移
    let natural = signal(None::<f32>);
    let shown = signal(0.0_f32);
    let offset = signal(0.0_f32);
    // 最后一次有结果时列表的可见高度
    let kept = stored(0.0_f32);
    let keep = move || {
        if !empty.get_untracked()
            && let Some(height) = natural.get_untracked()
        {
            let visible = shown.get_untracked();
            kept.replace(if visible > 0.0 {
                height.min(visible)
            } else {
                height
            });
        }
    };

    let group_ctx = ctx.clone();
    let render = props.render_item;
    let groups = each(
        move || sections.get(),
        |section: &Section| section.heading.clone(),
        move |section, _| section_view(group_ctx.clone(), section, render),
    );
    let content = view()
        .flex_col()
        .gap(px(4.0))
        .child(groups)
        .child(props.children)
        .into_element();
    let list = view()
        .flex_col()
        .flex_shrink_0()
        .min_h(move || -> Length { px(if empty.get() { kept.get() } else { 0.0 }).into() })
        .style_with(move |style| {
            if empty.get() {
                style.justify_center()
            } else {
                style.p(px(4.0))
            }
        })
        .role(AccessibilityRole::Listbox)
        .label(SharedString::from("Commands"))
        .test_id("zx-command-list")
        // 面板高度弹到内容的实测高度;首次量到直接到位
        .on_layout(move |bounds: &Bounds<Points>| {
            let height = bounds.size.height.0;
            let before = natural.get_untracked();
            if before == Some(height) {
                return;
            }
            if before.is_some() && !reduced_motion() {
                frame.animate_layout(Tier::Moderate.layout());
            }
            natural.set(Some(height));
            keep();
        });
    let viewport = embedded(&panel, list, content)
        .on_layout(move |bounds: &Bounds<Points>| {
            shown.set(bounds.size.height.0);
            keep();
        })
        .on_scroll(move |event: &ScrollEvent| offset.set(event.offset.y.0));

    let footer = ctx.has_footer;
    let top = move || (offset.get() / DIVIDER_RANGE).min(1.0);
    let bottom = move || {
        let below = natural.get().unwrap_or_default() - shown.get() - offset.get();
        (below / DIVIDER_RANGE).clamp(0.0, 1.0)
    };
    let line = || {
        view()
            .absolute()
            .left(px(0.0))
            .right(px(0.0))
            .h(px(1.0))
            .pointer_events(PointerEvents::None)
    };
    view()
        .element_ref(&frame)
        .relative()
        .flex_col()
        .flex_shrink_1()
        .min_h(px(0.0))
        .overflow_hidden()
        .focusable(false)
        .h(move || -> Length {
            match natural.get() {
                Some(height) => px(height).into(),
                None => auto().into(),
            }
        })
        .test_id("zx-command-frame")
        .child(viewport)
        .child(
            line()
                .top(px(0.0))
                .bg(move || rgb(faded(palette().border, 0.6 + 0.4 * top()))),
        )
        // 只有下面接着页脚时才画下沿线,否则和面板边重叠
        .child(when(footer, move || {
            line()
                .bottom(px(0.0))
                .bg(move || rgb(palette().border))
                .opacity(bottom)
        }))
}

fn section_view(
    ctx: CommandContext,
    section: ReadSignal<Section>,
    render: Prop<Option<Renderer<CommandMenuItemData>>>,
) -> impl IntoElement {
    let heading = computed(move || section.with(|section| section.heading.clone()));
    let values = computed(move || section.with(|section| section.values.clone()));
    view()
        .flex_col()
        .gap(px(2.0))
        .role(AccessibilityRole::Group)
        .label(move || heading.get())
        .child(when(
            move || !heading.with(|heading| heading.is_empty()),
            move || {
                typed(view(), TextRole::Caption, Weight::NORMAL)
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .h(by_size(28.0, 24.0))
                    .px(by_size(8.0, 6.0))
                    .text_color(color(|p| p.muted_foreground))
                    .child(text(move || heading.get()))
            },
        ))
        .child(each(
            move || values.get(),
            |value: &SharedString| value.clone(),
            move |value, _| {
                let value = value.get_untracked();
                let item = ctx.item(&value);
                let ctx = ctx.clone();
                dynamic(move || match render.get() {
                    Some(render) => render.render(value.clone(), item.get()).into_element(),
                    None => data_row(&ctx, &value, item).into_element(),
                })
            },
        ))
}

/// 没有 `renderItem` 时的一行。
fn data_row(
    ctx: &CommandContext,
    value: &SharedString,
    item: Memo<CommandMenuItemData>,
) -> View {
    let label = computed(move || item.with(|item| item.label.clone()));
    let description = computed(move || item.with(|item| item.description.clone()));
    let picked = (ctx.pick.clone(), value.clone());
    command_row(
        ctx,
        value.clone(),
        RowParts {
            label: Prop::from(label),
            icon: Prop::from(None),
            glyph: Prop::from(computed(move || item.with(|item| item.icon.clone()))),
            shortcut: Prop::from(computed(move || {
                Keys::Text(item.with(|item| item.shortcut.clone()))
            })),
            disabled: Prop::from(computed(move || item.with(|item| item.disabled))),
            destructive: Prop::from(computed(move || item.with(|item| item.destructive))),
            body: words(Prop::from(label), Prop::from(description)),
            on_select: Rc::new(move || {
                item.with_untracked(|item| item.on_select.post(()));
                (picked.0)(&picked.1);
            }),
        },
    )
}

/// 标签与说明:按基线对齐,各自省略,说明先让。
fn words(label: Prop<SharedString>, description: Prop<SharedString>) -> AnyElement {
    view()
        .flex_row()
        .flex_1()
        .items_baseline()
        .gap(px(8.0))
        .min_w(px(0.0))
        .child(
            text(move || label.get())
                .flex_shrink_1()
                .min_w(px(0.0))
                .truncate(),
        )
        .child(when(
            move || !description.get().is_empty(),
            move || {
                text(move || description.get())
                    .flex_shrink(1000.0)
                    .min_w(px(0.0))
                    .truncate()
                    .text_color(color(|p| p.muted_foreground))
            },
        ))
        .into_element()
}

struct RowParts {
    label: Prop<SharedString>,
    icon: Prop<Option<Slot>>,
    glyph: Prop<SharedString>,
    shortcut: Prop<Keys>,
    disabled: Prop<bool>,
    destructive: Prop<bool>,
    body: AnyElement,
    on_select: Rc<dyn Fn()>,
}

/// 菜单引擎的一行,高亮时把自己的 `value` 报给页脚。
fn command_row(ctx: &CommandContext, value: SharedString, parts: RowParts) -> View {
    let active = ctx.active;
    let left = value.clone();
    cleanup(move || {
        if active.try_get().is_some_and(|active| active == left) {
            active.set(SharedString::default());
        }
    });
    row(RowConfig {
        label: parts.label,
        icon: parts.icon,
        glyph: parts.glyph,
        leading: Prop::from(None),
        disabled: parts.disabled,
        destructive: parts.destructive,
        checked: Prop::from(None),
        shortcut: parts.shortcut,
        close_on_click: Prop::from(None),
        sub: None,
        on_select: parts.on_select,
        body: Some(parts.body),
        trailing: Some(Box::new(move |lit: Memo<bool>| {
            effect(move || {
                let lit = lit.get();
                untracked(|| {
                    if lit {
                        active.set(value.clone());
                    } else if active.get_untracked() == value {
                        active.set(SharedString::default());
                    }
                });
            });
            view().hidden().into_element()
        })),
    })
}

/// The props of [`CommandMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandMenuItemProps {
    /// Stable, unique id.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Row text.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Muted text after the label.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// Icon before the label.
    pub icon: Prop<Option<Slot>>,
    /// Key caps at the row's end, such as mod+n. Display only.
    #[prop(default)]
    pub shortcut: Prop<SharedString>,
    /// Greyed out and skipped by arrows and pointer.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Draws the row in the destructive color.
    #[prop(default)]
    pub destructive: Prop<bool>,
    /// Replaces the label area; icon and key caps stay.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`CommandMenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandMenuItemEvent {
    /// The row was picked. Without a listener the item data's onSelect runs.
    Select,
}

/// One row, for `renderItem`.
#[component]
pub fn CommandMenuItem(
    props: CommandMenuItemProps,
    cx: Scope<CommandMenuItemEvent>,
) -> impl IntoElement {
    let ctx = command_context();
    provide_context(ctx.panel.clone());
    let value = props.value.get_untracked();
    let item = ctx.item(&value);
    let body = if props.children.get_untracked().is_empty() {
        words(props.label, props.description)
    } else {
        view()
            .flex_row()
            .flex_1()
            .items_baseline()
            .gap(px(8.0))
            .min_w(px(0.0))
            .child(props.children)
            .into_element()
    };
    let picked = (ctx.pick.clone(), value.clone());
    command_row(
        &ctx,
        value,
        RowParts {
            label: props.label,
            icon: props.icon,
            glyph: Prop::default(),
            shortcut: Prop::from(computed(move || Keys::Text(props.shortcut.get()))),
            disabled: props.disabled,
            destructive: props.destructive,
            body,
            on_select: Rc::new(move || {
                if cx.has_listeners() {
                    cx.emit(CommandMenuItemEvent::Select);
                } else {
                    item.with_untracked(|item| item.on_select.post(()));
                }
                (picked.0)(&picked.1);
            }),
        },
    )
}

// ---- 无结果与页脚 ----

/// The props of [`CommandMenuEmpty`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandMenuEmptyProps {
    /// Shown when nothing matches.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The message shown when nothing matches; the panel keeps its height.
#[component]
pub fn CommandMenuEmpty(props: CommandMenuEmptyProps) -> impl IntoElement {
    let sections = command_context().sections;
    let empty = computed(move || sections.with(Vec::is_empty));
    let children = props.children;
    view()
        .flex_row()
        .justify_center()
        // 有结果时不占行距
        .style_when(move || !empty.get(), |style| style.absolute())
        .role(AccessibilityRole::Status)
        .accessibility_live_region(|| LiveRegion::Polite)
        .child(when(empty, move || {
            typed(crate::menu::texts(children), TextRole::Body, Weight::NORMAL)
                .py(px(24.0))
                .px(px(12.0))
                .text_color(color(|p| p.muted_foreground))
        }))
}

/// One key hint of the footer.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct CommandMenuHint {
    /// What the keys do.
    pub label: SharedString,
    /// Combo such as mod+k, or a list of keys.
    pub keys: Keys,
}

/// The props of [`CommandMenuFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandMenuFooterProps {
    /// Replaces the built-in key hints.
    pub hints: Prop<Option<Vec<CommandMenuHint>>>,
    /// Replaces the whole footer content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// 一组提示:文字加键帽。
fn hint(label: impl IntoElement, keys: Keys) -> View {
    let mac = shortcut_mac();
    view()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(label)
        .child(
            view()
                .flex_shrink_0()
                .child(keycaps(move || group_caps(&keys, mac()), || KbdTone::Default)),
        )
}

/// Key hints along the bottom, and the highlighted row's action name.
#[component]
pub fn CommandMenuFooter(props: CommandMenuFooterProps) -> impl IntoElement {
    let ctx = command_context();
    let has_footer = ctx.has_footer;
    has_footer.set(true);
    cleanup(move || {
        if has_footer.try_get().is_some() {
            has_footer.set(false);
        }
    });
    let footer = typed(view(), TextRole::Caption, Weight::NORMAL)
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .h(by_size(40.0, 32.0))
        .px(by_size(16.0, 12.0))
        .gap(by_size(16.0, 12.0))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_color(color(|p| p.muted_foreground))
        .test_id("zx-command-footer");
    if !props.children.get_untracked().is_empty() {
        return footer.child(props.children);
    }
    let (has_tabs, in_dialog) = (ctx.has_tabs, ctx.in_dialog);
    let hints = dynamic(move || {
        let hints = props.hints.get().unwrap_or_else(|| {
            let mut hints = vec![CommandMenuHint {
                label: "Select".into(),
                keys: ["↑", "↓"].into(),
            }];
            if has_tabs.get() {
                hints.push(CommandMenuHint {
                    label: "Tabs".into(),
                    keys: ["←", "→"].into(),
                });
            }
            if in_dialog {
                hints.push(CommandMenuHint {
                    label: "Close".into(),
                    keys: ["Esc"].into(),
                });
            }
            hints
        });
        hints
            .into_iter()
            .map(|each| hint(text(each.label), each.keys).flex_shrink_0())
            .collect::<Vec<_>>()
    });
    let (items, active) = (ctx.items, ctx.active);
    let action = computed(move || {
        if props.hints.get().is_some() {
            return SharedString::default();
        }
        let value = active.get();
        items.with(|items| {
            items
                .iter()
                .find(|item| item.value == value)
                .map(|item| {
                    if item.action.is_empty() {
                        item.label.clone()
                    } else {
                        item.action.clone()
                    }
                })
                .unwrap_or_default()
        })
    });
    footer.child(hints).child(when(
        move || !action.with(|action| action.is_empty()),
        move || {
            // 放在最右:宽度变化不推动其他提示
            hint(
                text(move || action.get()).min_w(px(0.0)).truncate(),
                "enter".into(),
            )
            .ml(auto())
            .min_w(px(0.0))
            .flex_shrink_1()
            .justify_end()
            .text_color(color(|p| p.foreground))
            .test_id("zx-command-action")
        },
    ))
}

/// The props of [`CommandMenuShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandMenuShortcutProps {
    /// Combo such as mod+k, or a list of keys, drawn as key caps per platform.
    #[prop(default)]
    pub keys: Prop<Keys>,
}

/// The key caps of a shortcut. Display only.
#[component]
pub fn CommandMenuShortcut(props: CommandMenuShortcutProps) -> impl IntoElement {
    let mac = shortcut_mac();
    view().flex_shrink_0().child(keycaps(
        move || group_caps(&props.keys.get(), mac()),
        || KbdTone::Default,
    ))
}

// ---- 对话框 ----

/// 绑了快捷键的对话框,按挂载顺序。
struct Binding {
    /// 组件节点号,按建立顺序递增。组件体的执行顺序不保证,挂载先后按它排。
    host: NodeId,
    shortcut: Prop<Option<SharedString>>,
    open: Memo<bool>,
    toggle: Rc<dyn Fn()>,
}

thread_local! {
    static BINDINGS: RefCell<Vec<Binding>> = const { RefCell::new(Vec::new()) };
}

/// 多个对话框绑了同一组合时只有一个响应:已打开的优先(这次按键关闭它),
/// 否则取最后挂载的。
fn answer_shortcut(host: NodeId) {
    let toggle = BINDINGS.with_borrow(|all| {
        let combo = |binding: &Binding| {
            binding
                .shortcut
                .get_untracked()
                .map(|shortcut| shortcut.trim().to_lowercase())
        };
        let mine = all
            .iter()
            .find(|binding| binding.host == host)
            .and_then(combo)?;
        let mut same = all.iter().filter(|b| combo(b).as_ref() == Some(&mine));
        let open = same.clone().find(|b| b.open.get_untracked());
        open.or_else(|| same.next_back())
            .map(|binding| binding.toggle.clone())
    });
    if let Some(toggle) = toggle {
        toggle();
    }
}

fn bind_shortcut(binding: Binding) {
    let (host, shortcut) = (binding.host, binding.shortcut);
    BINDINGS.with_borrow_mut(|all| {
        let at = all.partition_point(|other| other.host < host);
        all.insert(at, binding);
    });
    cleanup(move || BINDINGS.with_borrow_mut(|all| all.retain(|binding| binding.host != host)));
    use_keyboard_shortcut(
        move || shortcut.get(),
        move || answer_shortcut(host),
        ShortcutOptions::default(),
    );
}

/// The props of [`CommandMenuDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandMenuDialogProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Key combo that toggles the dialog from anywhere; null binds nothing.
    #[prop(default = Some(SharedString::from("mod+k")))]
    pub shortcut: Prop<Option<SharedString>>,
    /// Screen reader title.
    #[prop(default = SharedString::from("Command menu"))]
    pub title: Prop<SharedString>,
    /// Screen reader description.
    #[prop(default = SharedString::from("Search for a command to run."))]
    pub description: Prop<SharedString>,
    /// Trap focus and block the page while open.
    #[prop(default = true)]
    pub modal: Prop<bool>,
    /// A CommandMenu, made on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The events of a [`CommandMenuDialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandMenuDialogEvent {
    /// The dialog asks to open or close.
    OpenChange(bool),
}

/// A command menu in a dialog, toggled by a shortcut.
#[component]
pub fn CommandMenuDialog(
    props: CommandMenuDialogProps,
    cx: Scope<CommandMenuDialogEvent>,
) -> impl IntoElement {
    let own = signal(props.default_open.get_untracked());
    let open = computed(move || props.open.get().unwrap_or_else(|| own.get()));
    let request: Rc<dyn Fn(bool)> = Rc::new(move |next| {
        if open.get_untracked() == next {
            return;
        }
        if props.open.get_untracked().is_none() {
            own.set(next);
        }
        cx.emit(CommandMenuDialogEvent::OpenChange(next));
    });
    let toggle = request.clone();
    bind_shortcut(Binding {
        host: cx.__host(),
        shortcut: props.shortcut,
        open,
        toggle: Rc::new(move || toggle(!open.get_untracked())),
    });
    let close = request.clone();
    provide_context(CommandDialog(Rc::new(move || close(false))));
    provide_context(CommandShell(true));
    // 只占绑定,不占版面
    view().absolute().child(
        dialog()
            .open(move || Some(open.get()))
            .modal(props.modal)
            .on_open_change(move |next: &bool| request(*next))
            .child(
                dialog_content()
                    .size(DialogSize::Lg)
                    .show_close_button(false)
                    .label(move || Some(props.title.get()))
                    // 说明只给读屏
                    .child(
                        view()
                            .absolute()
                            .size(px(1.0))
                            .overflow_hidden()
                            // 窄盒里逐字换行的话读屏会逐字念
                            .whitespace_nowrap()
                            .opacity(0.0)
                            .child(dialog_description().child(text(props.description))),
                    )
                    .child(props.children),
            ),
    )
}
