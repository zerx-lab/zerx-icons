//! Combobox:可过滤的单选 / 多选字段,手感记录见 `components/combobox/craft.md`。
//!
//! 弹层、行、高亮和选中背景用菜单引擎 [`crate::menu`] 的「虚拟焦点」面板:焦点一直留在
//! 输入框,按键由输入框转给面板。[`ListItemData`] 和键盘转发同时给 autocomplete 用。
//! NSH 没有原生表单,`name` / `required` 只为接口一致,不参与提交。

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use nsh_core::element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes, input};
use nsh_core::keymap::When;
use nsh_core::prelude::*;
use nsh_core::TransformKind;

use crate::carousel_dots::JsFn;
use crate::field::faded;
use crate::glyphs::{Glyph, glyph_sized, glyph_with, stroke_scope};
use crate::input::DIMMED;
use crate::menu::{
    Close, Kind, Menu, Placing, RowConfig, Step, Target, empty_height, popup, row, texts,
};
use crate::primitives::{Tier, color_transition, fade};
use crate::theme::{
    RadiusStyle, Size, color, config, current_size, palette, radius, reduced_motion, scope_size,
};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

const PLUS: &str = "M12 5v14M5 12h14";

/// 列表项:字符串同时作为值和标签,对象可以带图标路径、颜色和禁用。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListItemData {
    pub value: SharedString,
    pub label: SharedString,
    /// 24 网格的图标路径,空则没有。
    pub icon: SharedString,
    /// 已选 chip 的底色名(同 Badge 的颜色)。
    pub color: Option<SharedString>,
    pub disabled: bool,
}

pub type ComboboxItemData = ListItemData;

impl From<&str> for ListItemData {
    fn from(text: &str) -> Self {
        let text = SharedString::from(text.to_owned());
        ListItemData {
            value: text.clone(),
            label: text,
            ..Default::default()
        }
    }
}

/// [`ListItemData`] 在 TS 里的对象形态。
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[prop(rename = "ListItemData")]
pub struct ListItemFields {
    /// Stable, unique value.
    pub value: SharedString,
    /// Text shown in the row; the value when left out.
    pub label: Option<SharedString>,
    /// Icon path on a 24 grid.
    pub icon: Option<SharedString>,
    /// Chip color name, as Badge's.
    pub color: Option<SharedString>,
    /// Cannot be picked.
    pub disabled: Option<bool>,
}

impl JsValue for ListItemData {
    fn ts_type(types: &mut TsTypes) -> String {
        format!("string | {}", ListItemFields::ts_type(types))
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(text) = value.as_string() {
            return Ok(ListItemData::from(&*text));
        }
        let fields = ListItemFields::from_js(value)?;
        Ok(ListItemData {
            label: fields.label.unwrap_or_else(|| fields.value.clone()),
            value: fields.value,
            icon: fields.icon.unwrap_or_default(),
            color: fields.color,
            disabled: fields.disabled.unwrap_or_default(),
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        ListItemFields::from(self).to_js(host)
    }
}

impl From<&ListItemData> for ListItemFields {
    fn from(item: &ListItemData) -> Self {
        ListItemFields {
            value: item.value.clone(),
            label: Some(item.label.clone()),
            icon: (!item.icon.is_empty()).then(|| item.icon.clone()),
            color: item.color.clone(),
            disabled: Some(item.disabled),
        }
    }
}

/// 选中值:单选是一个字符串(空串表示没选),多选是数组。
#[derive(Debug, Clone, PartialEq)]
pub enum ComboboxValue {
    One(SharedString),
    Many(Vec<SharedString>),
}

impl ComboboxValue {
    pub fn to_vec(&self) -> Vec<SharedString> {
        match self {
            ComboboxValue::One(value) if value.is_empty() => Vec::new(),
            ComboboxValue::One(value) => vec![value.clone()],
            ComboboxValue::Many(values) => values.clone(),
        }
    }
}

impl Default for ComboboxValue {
    fn default() -> Self {
        ComboboxValue::One(SharedString::default())
    }
}

impl From<&str> for ComboboxValue {
    fn from(value: &str) -> Self {
        ComboboxValue::One(value.to_owned().into())
    }
}

impl From<SharedString> for ComboboxValue {
    fn from(value: SharedString) -> Self {
        ComboboxValue::One(value)
    }
}

impl From<Vec<SharedString>> for ComboboxValue {
    fn from(values: Vec<SharedString>) -> Self {
        ComboboxValue::Many(values)
    }
}

impl JsValue for ComboboxValue {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string | string[]".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.as_string() {
            Some(one) => Ok(ComboboxValue::One(one.into())),
            None => Vec::<SharedString>::from_js(value).map(ComboboxValue::Many),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            ComboboxValue::One(value) => value.to_js(host),
            ComboboxValue::Many(values) => values.to_js(host),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ComboboxVariant {
    #[default]
    Bordered,
    Borderless,
}

/// 输入框持有焦点且 `when` 成立时,`stroke` 交给 `run`,不再有别的动作。
pub(crate) fn input_key(
    focused: Signal<bool>,
    stroke: &'static str,
    when: impl Fn() -> bool + 'static,
    run: impl Fn() + 'static,
) {
    let live = computed(move || focused.get() && when());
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

/// 方向键:开着时移动高亮,关着时打开并高亮首 / 末行。
pub(crate) fn arrow_keys(menu: &Menu, focused: Signal<bool>, moved: impl Fn() + Clone + 'static) {
    for (stroke, step, target) in [
        ("down", Step::Next, Target::First),
        ("up", Step::Previous, Target::Last),
    ] {
        let (menu, moved) = (menu.clone(), moved.clone());
        input_key(focused, stroke, || true, move || {
            if !menu.is_open_untracked() {
                menu.show(target, false);
            } else if let Some(panel) = menu.panel() {
                panel.step(step);
            }
            moved();
        });
    }
}

/// 弹层里的行与空状态读的过滤结果。
#[derive(Debug, Clone, Default, PartialEq)]
struct Rows {
    items: Vec<ListItemData>,
    /// 末尾「新建」行的查询。
    create: Option<SharedString>,
}

#[derive(Clone)]
struct ComboState {
    menu: Menu,
    items: Prop<Vec<ListItemData>>,
    multiple: Prop<bool>,
    selected: Memo<Vec<SharedString>>,
    set_selected: Rc<dyn Fn(Vec<SharedString>)>,
    /// 正在改的框内文字;`None` 显示选中项标签。
    draft: Signal<Option<SharedString>>,
    query: Signal<SharedString>,
    rows: Memo<Rows>,
    /// 多选且 `hideSelected` 把没过滤的列表移空了。
    all_selected: Memo<bool>,
    on_create: Prop<JsFn<String, Option<ListItemData>>>,
    create_label: Prop<JsFn<String, String>>,
    disabled: Prop<bool>,
    input: ElementRef,
    focused: Signal<bool>,
    /// 正聚焦着的 chip:这时输入框失焦不关弹层,方向键和删除归它。
    at_chip: Signal<Option<SharedString>>,
    /// 方向键停着的 chip:只有它可聚焦,chip 平时不在 Tab 顺序里。
    roving: Signal<Option<SharedString>>,
    /// 从 chip 回到输入框后要做的事:焦点事件排队送达,等输入框拿到焦点再开弹层,
    /// 否则会被离开 chip 的收起检查关掉。
    on_return: Stored<Option<Back>>,
    chips: Stored<HashMap<SharedString, ElementRef>>,
    control: ElementRef,
    /// 控件的布局宽,弹层的最小宽([`anchor_min`])。
    width: Signal<f32>,
}

impl ComboState {
    fn item(&self, value: &str) -> Option<ListItemData> {
        self.items
            .with(|items| items.iter().find(|item| &*item.value == value).cloned())
    }

    fn label_of(&self, value: &SharedString) -> SharedString {
        self.item(value).map_or_else(|| value.clone(), |item| item.label)
    }

    /// 框里显示的文字。
    fn text(&self) -> SharedString {
        if let Some(draft) = self.draft.get() {
            return draft;
        }
        if self.multiple.get() {
            return SharedString::default();
        }
        self.selected
            .get()
            .first()
            .map(|value| self.label_of(value))
            .unwrap_or_default()
    }

    /// 框内文字改了:开着弹层并回到首行,单选删空时一并清除。
    fn edit(&self, text: SharedString) {
        self.draft.set(Some(text.clone()));
        self.query.set(text.clone());
        if self.menu.is_open_untracked() {
            self.menu.aim(Target::First);
        } else {
            self.menu.show(Target::First, false);
        }
        if !self.multiple.get_untracked() && text.is_empty() {
            self.select(Vec::new());
        }
    }

    fn reset(&self) {
        self.draft.set(None);
        self.query.set(SharedString::default());
    }

    /// chip 换位、字段换行高度跟着过渡;输入框从不做动画。
    fn glide(&self) {
        if reduced_motion() {
            return;
        }
        self.chips.with(|chips| {
            for chip in chips.values() {
                chip.animate_layout(Tier::Fast.layout());
            }
        });
        self.control.animate_layout(Tier::Fast.layout());
    }

    fn select(&self, next: Vec<SharedString>) {
        if next != self.selected.get_untracked() {
            if self.multiple.get_untracked() {
                self.glide();
            }
            (self.set_selected)(next);
        }
    }

    fn remove(&self, value: &SharedString) {
        let mut next = self.selected.get_untracked();
        next.retain(|other| other != value);
        self.select(next);
    }

    fn pick(&self, value: SharedString) {
        if !self.multiple.get_untracked() {
            self.select(vec![value]);
            self.menu.close(Close::Quiet);
            self.reset();
            return;
        }
        let filtered = !self.query.get_untracked().trim().is_empty();
        let mut next = self.selected.get_untracked();
        match next.iter().position(|other| *other == value) {
            Some(at) => {
                next.remove(at);
            }
            None => next.push(value),
        }
        self.select(next);
        if filtered {
            self.menu.close(Close::Quiet);
            self.reset();
        }
    }

    fn create(&self, query: SharedString) {
        let state = self.clone();
        self.on_create
            .get_untracked()
            .request(query.to_string(), move |item| {
                let Some(item) = item else { return };
                let mut next = state.selected.get_untracked();
                if !next.contains(&item.value) {
                    if !state.multiple.get_untracked() {
                        next.clear();
                    }
                    next.push(item.value);
                    state.select(next);
                }
            });
        self.menu.close(Close::Quiet);
        self.reset();
    }
}

fn combo_state() -> ComboState {
    use_context::<ComboState>().expect("Combobox 的部件要放在 <Combobox> 里")
}

/// The props of [`Combobox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxProps {
    /// Options. A string is both value and label.
    #[prop(default)]
    pub items: Prop<Vec<ListItemData>>,
    /// Several values, shown as chips in ComboboxChips.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Controlled selection. A string, or an array when multiple.
    pub value: Prop<Option<ComboboxValue>>,
    /// Initial selection when uncontrolled.
    pub default_value: Prop<Option<ComboboxValue>>,
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Replaces the built-in case-insensitive substring match.
    #[prop(default)]
    pub filter: Prop<JsFn<(ListItemFields, String), bool>>,
    /// Offers a "Create" row for a query no item is named; return the new item to select it.
    #[prop(default)]
    pub on_create: Prop<JsFn<String, Option<ListItemData>>>,
    /// Text of the create row.
    #[prop(default)]
    pub create_label: Prop<JsFn<String, String>>,
    /// Removes chosen items from the list (multiple only).
    #[prop(default)]
    pub hide_selected: Prop<bool>,
    /// Disables the field.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Field name, for parity with the Web version.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// For parity with the Web version.
    #[prop(default)]
    pub required: Prop<bool>,
    /// Pins rows and fields to one density step; otherwise inherited from the ancestor setting.
    pub size: Prop<Option<Size>>,
    /// A ComboboxInput or ComboboxChips, and a ComboboxContent.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`Combobox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComboboxEvent {
    /// The selection changes.
    ValueChange(ComboboxValue),
    /// The popup opens or closes.
    OpenChange(bool),
}

/// 自定义过滤问到的结果:哪个查询、留下哪些值。
pub(crate) type Asked = Signal<Option<(SharedString, HashSet<SharedString>)>>;

/// 自定义过滤(TSX 函数)异步返回:每次查询或数据变化后问一遍,结果按查询对上才用。
pub(crate) fn asked_filter(
    filter: Prop<JsFn<(ListItemFields, String), bool>>,
    items: Prop<Vec<ListItemData>>,
    query: impl Fn() -> SharedString + 'static,
) -> Asked {
    let kept = signal(None::<(SharedString, HashSet<SharedString>)>);
    effect(move || {
        let filter = filter.get();
        let needle = SharedString::from(query().trim().to_owned());
        let items = items.get();
        if filter == JsFn::default() || needle.is_empty() {
            return;
        }
        untracked(|| {
            let found = Rc::new(std::cell::RefCell::new(HashSet::new()));
            kept.set(Some((needle.clone(), HashSet::new())));
            for item in items {
                let (found, needle, value) = (found.clone(), needle.clone(), item.value.clone());
                filter.request((ListItemFields::from(&item), needle.to_string()), move |keep| {
                    if keep {
                        found.borrow_mut().insert(value);
                        kept.try_set(Some((needle, found.borrow().clone())));
                    }
                });
            }
        });
    });
    kept
}

/// 只留下问到要留的行;这个查询还没问到时一行不留。
pub(crate) fn keep_asked(rows: &mut Vec<ListItemData>, needle: &str, asked: Asked) {
    asked.with(|kept| match kept {
        Some((of, found)) if &**of == needle => rows.retain(|item| found.contains(&item.value)),
        _ => rows.clear(),
    });
}

/// 退场时列表保持关闭那一刻的样子。
pub(crate) fn held_while_closed<T: Clone + PartialEq + 'static>(
    menu: &Menu,
    live: Memo<T>,
) -> Memo<T> {
    let held = signal(live.get_untracked());
    let menu = menu.clone();
    effect(move || {
        let next = live.get();
        if menu.is_open() {
            held.set(next);
        }
    });
    computed(move || held.get())
}

/// 弹层的最小宽取控件已经量到的宽,开弹层时就定下来。弹层自己异步量锚点,首帧之后才变宽,
/// NSH 的 web 端不会跟着更新滚动区的渐隐蒙版,行会被裁到首帧的宽度。
pub(crate) fn anchor_min(width: Signal<f32>) -> Prop<Option<f32>> {
    Prop::from(computed(move || Some(width.get()).filter(|width| *width > 0.0)))
}

/// 没有行时的提示,高度保持最后一次有结果时的高度;`visible` 为假时什么也不画。
pub(crate) fn empty_state(
    menu: Menu,
    visible: Memo<bool>,
    content: impl Fn() -> Vec<AnyElement> + Clone + 'static,
) -> View {
    view().flex_col().child(dynamic(move || {
        // 一份子节点换到新弹层时实例不重建,面板要每次现取
        let panel = menu.panel().filter(|_| visible.get())?;
        provide_context(panel);
        let height = untracked(empty_height);
        let content = content.clone();
        Some(
            typed(
                view()
                    .items_center()
                    .justify_center()
                    .min_h(move || -> Length { px(height()).into() })
                    .py(px(24.0))
                    .px(px(12.0))
                    .children(untracked(content)),
                TextRole::Body,
                Weight::NORMAL,
            )
            .text_color(color(|p| p.muted_foreground))
            .role(AccessibilityRole::Status),
        )
    }))
}

/// A filterable field that picks one value, or several as chips.
#[component]
pub fn Combobox(props: ComboboxProps, cx: Scope<ComboboxEvent>) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    let menu = Menu::root(
        Kind::Combo,
        props.open,
        props.default_open.get_untracked(),
        props.disabled,
        move |open| cx.emit(ComboboxEvent::OpenChange(open)),
    );
    menu.set_auto_first(true);
    provide_context(menu.clone());

    let multiple = props.multiple;
    let own = signal(
        props
            .default_value
            .get_untracked()
            .map(|value| value.to_vec())
            .unwrap_or_default(),
    );
    let source = props.value;
    let selected = computed(move || {
        source
            .get()
            .map_or_else(|| own.get(), |value| value.to_vec())
    });
    let set_selected: Rc<dyn Fn(Vec<SharedString>)> = Rc::new(move |next: Vec<SharedString>| {
        if source.get_untracked().is_none() {
            own.set(next.clone());
        }
        let value = if multiple.get_untracked() {
            ComboboxValue::Many(next)
        } else {
            ComboboxValue::One(next.into_iter().next().unwrap_or_default())
        };
        cx.emit(ComboboxEvent::ValueChange(value));
    });

    let draft = signal(None::<SharedString>);
    let query = signal(SharedString::default());
    let (items, filter, hide, on_create) = (
        props.items,
        props.filter,
        props.hide_selected,
        props.on_create,
    );
    let asked = asked_filter(filter, items, move || query.get());
    let live_rows = computed(move || {
        let needle = SharedString::from(query.get().trim().to_owned());
        let mut rows = items.get();
        let lower = needle.to_lowercase();
        let creatable = on_create.get() != JsFn::default()
            && !needle.is_empty()
            && !rows.iter().any(|item| item.label.to_lowercase() == lower);
        if !needle.is_empty() {
            if filter.get() == JsFn::default() {
                rows.retain(|item| item.label.to_lowercase().contains(&lower));
            } else {
                keep_asked(&mut rows, &needle, asked);
            }
        }
        if multiple.get() && hide.get() {
            selected.with(|selected| rows.retain(|item| !selected.contains(&item.value)));
        }
        Rows {
            items: rows,
            create: creatable.then_some(needle),
        }
    });
    let rows = held_while_closed(&menu, live_rows);
    let all_selected = computed(move || {
        multiple.get()
            && hide.get()
            && query.with(|query| query.trim().is_empty())
            && rows.with(|rows| rows.items.is_empty())
            && items.with(|items| !items.is_empty())
    });

    let state = ComboState {
        menu: menu.clone(),
        items,
        multiple,
        selected,
        set_selected,
        draft,
        query,
        rows,
        all_selected,
        on_create,
        create_label: props.create_label,
        disabled: props.disabled,
        input: element_ref(),
        focused: signal(false),
        at_chip: signal(None),
        roving: signal(None),
        on_return: stored(None),
        chips: stored(HashMap::new()),
        control: element_ref(),
        width: signal(0.0),
    };
    // 关上了:框里恢复为选中项,查询清空
    let closed = state.clone();
    let shown = menu.clone();
    effect(move || {
        if !shown.is_open() {
            untracked(|| closed.reset());
        }
    });
    provide_context(state);
    view().flex_col().child(props.children)
}

/// The props of [`ComboboxInput`] and [`ComboboxChips`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxInputProps {
    /// Field style.
    #[prop(default)]
    pub variant: Prop<ComboboxVariant>,
    /// Icon at the start of the field.
    pub icon: Prop<Option<Slot>>,
    /// Placeholder text.
    #[prop(default = "Search…".into())]
    pub placeholder: Prop<SharedString>,
    /// Error message under the field; also tints the outline.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Shows a button that clears the selection and the text.
    #[prop(default)]
    pub clearable: Prop<bool>,
    /// Accessible name of the input.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// Disables the field.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Pins this field to one density step.
    pub size: Prop<Option<Size>>,
}

/// The single-selection field.
#[component]
pub fn ComboboxInput(props: ComboboxInputProps) -> impl IntoElement {
    field(props, false)
}

/// The multiple-selection field with its chips.
#[component]
pub fn ComboboxChips(props: ComboboxInputProps) -> impl IntoElement {
    field(props, true)
}

/// rounded 6、pill 全圆、sharp 1。
fn round() -> Length {
    px(match config().radius {
        RadiusStyle::Sharp => 1.0,
        RadiusStyle::Rounded => 6.0,
        RadiusStyle::Pill => 9999.0,
    })
    .into()
}

/// 清除、下箭头、chip ✕ 这类小按钮:悬停只换颜色与底,按下换 `active` 底。
pub(crate) fn small_button(
    side: impl Fn() -> f32 + Copy + 'static,
    wash: bool,
    hovered: Signal<bool>,
) -> View {
    view()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .w(move || -> Length { px(side()).into() })
        .h(move || -> Length { px(side()).into() })
        .rounded(round)
        .focusable(false)
        .cursor(Cursor::Pointer)
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .bg(move || -> AdaptiveColor {
            rgba(if wash && hovered.get() {
                palette().hover
            } else {
                0
            })
            .into()
        })
        .active(|style| style.bg(color(|p| p.active)))
        .text_color(move || -> AdaptiveColor {
            rgba(if hovered.get() {
                palette().foreground
            } else {
                palette().muted_foreground
            })
            .into()
        })
}

/// 表格单元格里的组合框(放进 context):没有边框和底色,没有下拉箭头;`Esc` 只收弹层,
/// 弹层收着时交还给单元格;单行时 chip 不换行。
#[derive(Clone)]
pub(crate) struct InCell {
    /// chip 换行(`lines: wrap`)。
    pub wrap: bool,
    /// 焦点进出整个控件(输入框或 chip)。
    pub focus: Rc<dyn Fn(bool)>,
    /// 输入框节点,单元格内边距上的按下要聚焦它。
    pub input: Rc<std::cell::Cell<Option<ElementRef>>>,
}

fn field(props: ComboboxInputProps, chips: bool) -> impl IntoElement {
    let state = combo_state();
    let cell = use_context::<InCell>();
    let in_cell = cell.is_some();
    let size = scope_size(move || props.size.get());
    let menu = state.menu.clone();
    let (focused, input_ref, control) = (state.focused, state.input, state.control);
    menu.set_anchor(control);
    if let Some(cell) = &cell {
        cell.input.set(Some(input_ref));
    }
    let off = {
        let root = state.disabled;
        computed(move || root.get() || props.disabled.get())
    };
    let invalid = computed(move || !props.error.get().is_empty());
    let text_of = {
        let state = state.clone();
        computed(move || state.text())
    };
    let has_chips = {
        let selected = state.selected;
        computed(move || chips && selected.with(|selected| !selected.is_empty()))
    };
    let compact = move || size() == Size::Compact;

    arrow_keys(&menu, focused, || {});
    {
        let (menu, pick) = (menu.clone(), menu.clone());
        input_key(
            focused,
            "enter",
            move || menu.is_open(),
            move || {
                if let Some(panel) = pick.panel() {
                    panel.activate_lit();
                }
            },
        );
    }
    {
        let (live, state) = (state.clone(), state.clone());
        input_key(
            focused,
            "escape",
            move || {
                live.menu.is_open()
                    || !in_cell
                        && (!live.text().is_empty()
                            || live.selected.with(|selected| !selected.is_empty()))
            },
            move || {
                if state.menu.is_open_untracked() {
                    state.menu.close(Close::Return);
                } else {
                    state.select(Vec::new());
                    state.reset();
                }
            },
        );
    }

    let typed_state = state.clone();
    let returned = state.clone();
    let pressed = state.clone();
    let blurred = state.clone();
    let editor = input()
        .element_ref(&input_ref)
        .h(move || -> Length { px(if compact() { 20.0 } else { 24.0 }).into() })
        .min_w(px(0.0))
        .value(move || text_of.get().to_string())
        .placeholder(move || {
            if has_chips.get() {
                String::new()
            } else {
                props.placeholder.get().to_string()
            }
        })
        .auto_correct(false)
        .auto_capitalize(AutoCapitalize::None)
        // 禁用时各平台的原生输入框仍可编辑,靠只读挡住
        .readonly(move || off.get())
        .disabled(move || off.get())
        .text_color(color(|p| p.foreground))
        .placeholder_color(move || Hsla::from(rgba(palette().muted_foreground)))
        .label(move || props.aria_label.get())
        .role(AccessibilityRole::Combobox)
        .accessibility_state({
            let menu = menu.clone();
            move || AccessibilityState {
                expanded: Some(menu.is_open()),
                ..Default::default()
            }
        })
        .accessibility_active_descendant({
            let menu = menu.clone();
            move || {
                menu.is_open()
                    .then(|| menu.panel().and_then(|panel| panel.lit_node()))
                    .flatten()
            }
        })
        .test_id("zx-combobox-input")
        .on_change(move |text: &str| {
            // 受控值回写不算输入
            if *text != *typed_state.text() {
                typed_state.edit(text.to_owned().into());
            }
        })
        .on_press(move |_: &PressEvent| {
            if !pressed.menu.is_open_untracked() {
                pressed.menu.show(Target::First, false);
            }
        })
        .on_focus(move || {
            focused.set(true);
            match returned.on_return.replace(None) {
                Some(Back::Open) => returned.menu.show(Target::First, false),
                Some(Back::Type(text)) => returned.edit(text.into()),
                None => {}
            }
        })
        .on_blur(move || {
            focused.set(false);
            close_when_left(&blurred);
        });
    let editor = typed(editor, TextRole::Body, Weight::NORMAL);

    let body: AnyElement = if chips {
        let selected = state.selected;
        let chip_state = state.clone();
        chip_keys(&state);
        // 空框里退格删末个 chip,光标在开头按左进末个 chip
        {
            let (live, state) = (state.clone(), state.clone());
            input_key(
                focused,
                "backspace",
                move || live.text().is_empty() && !live.selected.with(Vec::is_empty),
                move || {
                    if let Some(last) = state.selected.get_untracked().last() {
                        state.remove(last);
                    }
                },
            );
        }
        {
            let (live, state) = (state.clone(), state.clone());
            input_key(
                focused,
                "left",
                move || live.text().is_empty() && !live.selected.with(Vec::is_empty),
                move || focus_chip(&state, state.selected.with_untracked(Vec::len).checked_sub(1)),
            );
        }
        let initial = stored(selected.get_untracked());
        let glide = state.clone();
        let nowrap = cell.as_ref().is_some_and(|cell| !cell.wrap);
        view()
            .flex_1()
            .min_w(px(0.0))
            .flex_row()
            .style_when(move || !nowrap, |s| s.flex_wrap())
            .style_when(move || nowrap, |s| s.overflow_hidden())
            .gap(px(4.0))
            .on_layout(move |_: &Bounds<Points>| glide.menu.remeasure())
            .child(each(
                move || selected.get(),
                |value| value.clone(),
                move |value, _| {
                    let value = value.get_untracked();
                    let entering = !initial.with(|initial| initial.contains(&value));
                    chip(&chip_state, value, entering, off)
                },
            ))
            .child(editor.basis(px(0.0)).flex_grow(1.0).flex_shrink(1.0).min_w(move || -> Length {
                // 按已输入的字数占宽,放不下才换行
                px((text_of.with(|text| text.chars().count()) as f32 + 1.0).max(3.0) * 8.0).into()
            }))
            .into_element()
    } else {
        editor.flex_1().into_element()
    };

    let clear_state = state.clone();
    let clearable = {
        let selected = state.selected;
        computed(move || {
            selected.with(|selected| !selected.is_empty()) || !text_of.with(|text| text.is_empty())
        })
    };
    let clear_hovered = signal(false);
    let clear = when(
        move || props.clearable.get(),
        move || {
            let state = clear_state.clone();
            small_button(move || if compact() { 20.0 } else { 24.0 }, true, clear_hovered)
                .opacity(move || if clearable.get() { 1.0_f32 } else { 0.0 })
                .pointer_events(move || {
                    if clearable.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .hit_slop(EdgeInsets::all(px(2.0)))
                .role(AccessibilityRole::Button)
                .label(SharedString::from("Clear"))
                // 清除按钮是一个 Tab 停靠点,没内容可清时不是
                .focusable(move || clearable.get())
                .on_press(move |_: &PressEvent| {
                    state.select(Vec::new());
                    state.reset();
                    state.input.focus();
                })
                .child(glyph_with(Glyph::Close, None, Some(1.5)))
        },
    );

    let toggle_hovered = signal(false);
    let toggle_state = menu.clone();
    let toggle = small_button(move || if compact() { 20.0 } else { 24.0 }, false, toggle_hovered)
        .role(AccessibilityRole::Button)
        .label(SharedString::from("Open"))
        .on_press(move |_: &PressEvent| {
            if toggle_state.is_open_untracked() {
                toggle_state.close(Close::Quiet);
            } else {
                toggle_state.show(Target::First, false);
            }
            input_ref.focus();
        })
        .child(glyph_with(Glyph::ChevronDown, None, Some(2.0)));

    // 焦点在控件里(输入框或某个 chip),对应 `:focus-within`
    let within = {
        let at_chip = state.at_chip;
        computed(move || focused.get() || at_chip.with(Option::is_some))
    };
    let stroke = stroke_scope();
    effect(move || {
        fade(&stroke, if within.get() { 2.0 } else { 1.5 }, Tier::Fast);
    });
    if let Some(cell) = &cell {
        let focus = cell.focus.clone();
        effect(move || {
            let within = within.get();
            untracked(|| focus(within));
        });
    }
    // 单元格里左右内边距相等:文字与本列对齐,chip 再往外让 4px
    let cell_pad = move || {
        let pad = if compact() { 8.0 } else { 10.0 };
        if chips { pad - 4.0 } else { pad }
    };

    let hovered = signal(false);
    let box_menu = menu.clone();
    let width = state.width;
    let borderless = move || props.variant.get() == ComboboxVariant::Borderless;
    let ring = move || -> AdaptiveColor {
        let palette = palette();
        rgba(if invalid.get() {
            faded(palette.destructive, 0.5)
        } else if in_cell || borderless() && !within.get() && !hovered.get() {
            0
        } else {
            palette.border
        })
        .into()
    };
    let box_view = view()
        .element_ref(&control)
        .flex_row()
        .items_center()
        .focusable(false)
        .gap(move || -> Length { px(if compact() { 4.0 } else { 8.0 }).into() })
        .min_h(move || -> Length { px(if compact() { 28.0 } else { 36.0 }).into() })
        .py(move || -> Length {
            // 边框算进高度:chip 与上下边各留一样的距离
            px(if chips {
                if compact() { 3.0 } else { 5.0 }
            } else {
                0.0
            })
            .into()
        })
        .pr(move || -> Length {
            // 边框占 1px
            px(if in_cell {
                cell_pad() - 1.0
            } else if compact() {
                7.0
            } else {
                9.0
            })
            .into()
        })
        .pl(move || -> Length {
            if in_cell {
                return px(cell_pad() - 1.0).into();
            }
            let pad = if compact() { 7.0 } else { 9.0 };
            // 首个 chip 到三边距离相等
            px(if has_chips.get() && props.icon.get().is_none() {
                pad - 4.0
            } else {
                pad
            })
            .into()
        })
        .rounded(radius(|r| r.control))
        .border_1()
        .border_color(ring)
        .cursor(Cursor::Text)
        .bg(move || -> AdaptiveColor {
            let palette = palette();
            if in_cell {
                rgba(0).into()
            } else if within.get() {
                rgba(palette.surface(3)).into()
            } else if hovered.get() {
                rgba(faded(palette.muted, 0.5)).into()
            } else {
                rgba(0).into()
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_layout(move |bounds: &Bounds<Points>| {
            width.set(bounds.size.width.0);
            box_menu.remeasure();
        })
        .on_press({
            let menu = menu.clone();
            move |_: &PressEvent| {
                input_ref.focus();
                if !menu.is_open_untracked() {
                    menu.show(Target::First, false);
                }
            }
        })
        .child(when(
            move || props.icon.get().is_some(),
            move || {
                view()
                    .flex_shrink_0()
                    .accessibility_elements_hidden(true)
                    .text_color(move || -> AdaptiveColor {
                        rgba(if within.get() {
                            palette().foreground
                        } else {
                            palette().muted_foreground
                        })
                        .into()
                    })
                    .child(props.icon.place(|slot| slot))
            },
        ))
        .child(body)
        .child(clear)
        .child((!in_cell).then_some(toggle));

    view()
        .flex_col()
        .min_w(move || -> Length {
            px(if in_cell {
                0.0
            } else if compact() {
                128.0
            } else {
                160.0
            })
            .into()
        })
        .max_w_full()
        .opacity(move || if off.get() { DIMMED } else { 1.0 })
        .pointer_events(move || {
            if off.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .child(color_transition(typed(box_view, TextRole::Body, Weight::NORMAL)))
        .child(when(
            move || invalid.get(),
            move || {
                typed(
                    text(move || props.error.get()),
                    TextRole::Caption,
                    Weight::NORMAL,
                )
                .mt(px(4.0))
                .pl(px(12.0))
                .text_color(color(|p| p.destructive))
                .role(AccessibilityRole::Alert)
            },
        ))
}

/// 焦点可能正要落到输入框或某个 chip 上,下一拍都不在才关弹层。
fn close_when_left(state: &ComboState) {
    let state = state.clone();
    spawn(async move {
        if state.focused.try_get() == Some(false) && state.at_chip.try_get() == Some(None) {
            state.menu.close(Close::Quiet);
        }
    });
}

/// 焦点给第 `at` 个 chip,`None` 给输入框。
fn focus_chip(state: &ComboState, at: Option<usize>) {
    let chip = at.and_then(|at| {
        let value = state.selected.with_untracked(|s| s.get(at).cloned())?;
        let node = state.chips.with(|chips| chips.get(&value).copied())?;
        Some((value, node))
    });
    match chip {
        Some((value, node)) => {
            state.at_chip.set(Some(value.clone()));
            state.roving.set(Some(value));
            // 等它变成可聚焦再聚焦
            spawn(async move { node.focus() });
        }
        None => state.input.focus(),
    }
}

/// [`ComboState::on_return`]
enum Back {
    Open,
    Type(String),
}

/// chip 持有焦点时的按键(B18)。
fn chip_keys(state: &ComboState) {
    let at_chip = state.at_chip;
    let live = computed(move || at_chip.with(Option::is_some));
    let state = state.clone();
    effect(move || {
        if !live.get() {
            return;
        }
        for stroke in [
            "left",
            "right",
            "backspace",
            "delete",
            "enter",
            "space",
            "up",
            "down",
        ] {
            let state = state.clone();
            on_key_with(
                stroke,
                KeyOptions {
                    when: When::Always,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| chip_key(&state, stroke),
            );
        }
        // 打字回输入框接着打
        let state = state.clone();
        on_key_char(KeyOptions::default(), move |typed| {
            let mut text = state.text().to_string();
            text.push_str(typed);
            state.on_return.replace(Some(Back::Type(text)));
            state.input.focus();
        });
    });
}

fn chip_key(state: &ComboState, stroke: &str) {
    let selected = state.selected.get_untracked();
    let Some(value) = state.at_chip.get_untracked() else {
        return;
    };
    let Some(at) = selected.iter().position(|other| *other == value) else {
        return;
    };
    let (back, forward) = if nsh_core::element::layout_rtl() {
        ("right", "left")
    } else {
        ("left", "right")
    };
    match stroke {
        _ if stroke == back => focus_chip(state, Some(at.saturating_sub(1))),
        _ if stroke == forward => focus_chip(state, (at + 1 < selected.len()).then_some(at + 1)),
        "backspace" | "delete" => {
            state.remove(&value);
            // 同位置的下一个,没有则前一个,再没有给输入框
            let state = state.clone();
            let left = selected.len() - 1;
            spawn(async move {
                focus_chip(&state, left.checked_sub(1).map(|last| at.min(last)));
            });
        }
        "up" | "down" => {
            state.on_return.replace(Some(Back::Open));
            state.input.focus();
        }
        _ => state.input.focus(),
    }
}

fn chip(state: &ComboState, value: SharedString, entering: bool, off: Memo<bool>) -> View {
    let node = element_ref();
    state.chips.with(|chips| chips.insert(value.clone(), node));
    let (chips, gone) = (state.chips, value.clone());
    cleanup(move || {
        chips.try_with(|chips| chips.remove(&gone));
    });
    let label = {
        let (state, value) = (state.clone(), value.clone());
        computed(move || state.label_of(&value))
    };
    let tint = {
        let (state, value) = (state.clone(), value.clone());
        computed(move || state.item(&value).and_then(|item| item.color))
    };
    let opacity = Rc::new(animated_value(if entering { 0.0 } else { 1.0 }));
    let scale = Rc::new(animated_value(if entering && !reduced_motion() {
        0.9
    } else {
        1.0
    }));
    if entering {
        fade(&opacity, 1.0, Tier::Fast);
        fade(&scale, 1.0, Tier::Fast);
    }
    let compact = move || current_size() == Size::Compact;
    let hovered = signal(false);
    let (at_chip, roving) = (state.at_chip, state.roving);
    let (removing, blurred, pressed) = (state.clone(), state.clone(), state.clone());
    let stop = {
        let value = value.clone();
        computed(move || roving.with(|roving| roving.as_ref() == Some(&value)))
    };
    let (focus_value, blur_value, press_value, remove_value) =
        (value.clone(), value.clone(), value.clone(), value);
    view()
        .element_ref(&node)
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .max_w_full()
        .h(move || -> Length { px(if compact() { 20.0 } else { 24.0 }).into() })
        .pl(px(8.0))
        .pr(px(2.0))
        .rounded(round)
        .focusable(move || stop.get())
        .focus_visible(|style| {
            style
                .outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
        })
        .bg(move || -> AdaptiveColor {
            let palette = palette();
            rgba(
                tint.get()
                    .and_then(|name| badge_tint(&name, &palette))
                    .unwrap_or(palette.hover),
            )
            .into()
        })
        .bind_opacity(&*opacity)
        .bind_transform(TransformKind::Scale, &*scale)
        .label(move || label.get())
        .on_focus(move || at_chip.set(Some(focus_value.clone())))
        .on_blur(move || {
            // 换到另一个 chip 时 `at_chip` 已经指向新的那个
            if at_chip.with_untracked(|at| at.as_ref() == Some(&blur_value)) {
                at_chip.set(None);
            }
            if stop.get_untracked() {
                roving.set(None);
            }
            close_when_left(&blurred);
        })
        // 按在 chip 上只聚焦它,不打开弹层
        .on_press(move |_: &PressEvent| {
            let at = pressed
                .selected
                .with_untracked(|selected| selected.iter().position(|v| *v == press_value));
            focus_chip(&pressed, at);
        })
        .child(
            typed(
                text(move || label.get()),
                TextRole::Caption,
                Weight::NORMAL,
            )
            .flex_shrink(1.0)
            .min_w(px(0.0))
            .truncate(),
        )
        .child(
            small_button(
                move || if compact() { 16.0 } else { 20.0 },
                false,
                hovered,
            )
            .hit_slop(EdgeInsets::all(px(2.0)))
            .role(AccessibilityRole::Button)
            .label(move || SharedString::from(format!("Remove {}", label.get())))
            .pointer_events(move || {
                if off.get() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .on_press(move |_: &PressEvent| {
                removing.remove(&remove_value);
                removing.input.focus();
            })
            .child(glyph_sized(
                Glyph::Close,
                move || if compact() { 10.0 } else { 12.0 },
                1.5,
            )),
        )
}

/// 与静止时的 Badge 同一套底色。
fn badge_tint(name: &str, palette: &crate::tokens::Palette) -> Option<u32> {
    use crate::badge::BadgeColor as C;
    let color = match name {
        "accent" => C::Accent,
        "gray" => C::Gray,
        "red" => C::Red,
        "orange" => C::Orange,
        "amber" => C::Amber,
        "yellow" => C::Yellow,
        "lime" => C::Lime,
        "green" => C::Green,
        "emerald" => C::Emerald,
        "teal" => C::Teal,
        "cyan" => C::Cyan,
        "blue" => C::Blue,
        "indigo" => C::Indigo,
        "violet" => C::Violet,
        "purple" => C::Purple,
        "fuchsia" => C::Fuchsia,
        "pink" => C::Pink,
        "rose" => C::Rose,
        _ => return None,
    };
    Some(color.pick(palette).0)
}

/// The props of [`ComboboxContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxContentProps {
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
    /// A ComboboxList and a ComboboxEmpty.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The popup of a combobox.
#[component]
pub fn ComboboxContent(props: ComboboxContentProps) -> impl IntoElement {
    let state = combo_state();
    popup(
        state.menu.clone(),
        state.multiple,
        Placing {
            side: props.side,
            align: props.align,
            offset: props.side_offset,
            margin: props.collision_padding,
            width: anchor_min(state.width),
            ..Placing::default()
        },
        props.children,
    )
}

/// The props of [`ComboboxList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxListProps {
    /// Optional custom row per match. Without it each row shows the item's icon and label.
    pub render_item: Prop<Option<Renderer<ListItemFields>>>,
}

/// One row per match.
#[component]
pub fn ComboboxList(props: ComboboxListProps) -> impl IntoElement {
    let state = combo_state();
    let rows = state.rows;
    view().flex_col().gap(px(2.0)).child(dynamic(move || {
        // 一份子节点换到新弹层时实例不重建,所以行跟着面板建、跟着面板拆
        let Some(panel) = state.menu.panel() else {
            return Vec::new();
        };
        provide_context(panel);
        let Rows { items, create } = rows.get();
        let render = props.render_item.get();
        untracked(|| {
            let mut out: Vec<AnyElement> = items
                .into_iter()
                .map(|item| match &render {
                    Some(render) => render
                        .render(item.value.clone(), ListItemFields::from(&item))
                        .into_element(),
                    None => item_row(&state, item.value, None, None, Prop::from(false))
                        .into_element(),
                })
                .collect();
            if let Some(query) = create {
                out.push(create_row(&state, query).into_element());
            }
            out
        })
    }))
}

fn item_row(
    state: &ComboState,
    value: SharedString,
    icon: Option<Prop<Option<Slot>>>,
    body: Option<AnyElement>,
    disabled: Prop<bool>,
) -> View {
    let item = {
        let (state, value) = (state.clone(), value.clone());
        computed(move || state.item(&value))
    };
    let selected = state.selected;
    let label = {
        let value = value.clone();
        computed(move || item.get().map_or_else(|| value.clone(), |item| item.label))
    };
    let picked = state.clone();
    let chosen = value.clone();
    row(RowConfig {
        label: Prop::from(label),
        icon: icon.unwrap_or_else(|| Prop::from(None)),
        glyph: Prop::from(computed(move || item.get().map(|i| i.icon).unwrap_or_default())),
        leading: Prop::from(None),
        disabled: Prop::from(computed(move || {
            disabled.get() || item.get().is_some_and(|item| item.disabled)
        })),
        destructive: Prop::from(false),
        checked: Prop::from(computed(move || {
            Some(selected.with(|selected| selected.contains(&value)))
        })),
        shortcut: Prop::default(),
        close_on_click: Prop::from(Some(false)),
        sub: None,
        on_select: Rc::new(move || picked.pick(chosen.clone())),
        body,
        trailing: None,
    })
}

fn create_row(state: &ComboState, query: SharedString) -> View {
    let label = signal(SharedString::from(format!("Create “{query}”")));
    state
        .create_label
        .get_untracked()
        .request(query.to_string(), move |text| {
            label.try_set(text.into());
        });
    let state = state.clone();
    row(RowConfig {
        label: Prop::from(label),
        icon: Prop::from(None),
        glyph: Prop::from(SharedString::from(PLUS)),
        leading: Prop::from(None),
        disabled: Prop::from(false),
        destructive: Prop::from(false),
        checked: Prop::from(None),
        shortcut: Prop::default(),
        close_on_click: Prop::from(Some(false)),
        sub: None,
        on_select: Rc::new(move || state.create(query.clone())),
        body: None,
        trailing: None,
    })
}

/// The props of [`ComboboxItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxItemProps {
    /// Value of the matched item.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Icon before the content.
    pub icon: Prop<Option<Slot>>,
    /// Cannot be picked.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Row content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// One row, for `renderItem`.
#[component]
pub fn ComboboxItem(props: ComboboxItemProps) -> impl IntoElement {
    let state = combo_state();
    let custom = !props.children.get_untracked().is_empty();
    item_row(
        &state,
        props.value.get_untracked(),
        Some(props.icon),
        custom.then(|| texts(props.children).into_element()),
        props.disabled,
    )
}

/// The props of [`ComboboxEmpty`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxEmptyProps {
    /// Shown instead when `hideSelected` empties the list.
    pub all_selected: Prop<Option<SharedString>>,
    /// Shown when nothing matches.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The message of an empty list.
#[component]
pub fn ComboboxEmpty(props: ComboboxEmptyProps) -> impl IntoElement {
    let state = combo_state();
    let (rows, all) = (state.rows, state.all_selected);
    let empty = computed(move || rows.with(|rows| rows.items.is_empty() && rows.create.is_none()));
    let children = props.children;
    let all_selected = props.all_selected;
    let replaced = computed(move || all.get() && all_selected.get().is_some());
    empty_state(state.menu.clone(), empty, move || {
        vec![
            when(move || !replaced.get(), move || texts(children)).into_element(),
            when(
                move || replaced.get(),
                move || text(move || all_selected.get().unwrap_or_default()),
            )
            .into_element(),
        ]
    })
}
