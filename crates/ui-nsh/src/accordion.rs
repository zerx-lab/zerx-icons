//! Accordion。手感记录见 `components/accordion/craft.md`。
//!
//! 触发行是自己的视图:`nsh_base::accordion` 的触发器拿不到元素引用和焦点事件,
//! 方向键移焦点与整组共用的高亮做不了;角色与展开状态沿用它的写法。

use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::TransformKind;
use nsh_core::element::{JsHost, JsIn, JsOwned, JsValue, Owner, PropError, TsTypes, layout_rtl};
use nsh_core::platform::InputModality;
use nsh_core::prelude::*;

use crate::field::faded;
use crate::glyphs::{Glyph, STROKE_WIDTH, glyph, stroke_scope};
use crate::primitives::{
    Group, Highlight, Roving, Tier, collapse_kept, color_transition, fade, group, highlight, leave,
    roving, travel,
};
use crate::theme::{Size, color, current_size, is_dark, palette, radius, scope_size};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

/// 容器宽度与行间距。
const WIDTH: f32 = 288.0;
const ROW_GAP: f32 = 2.0;
/// 内容区上内边距。
const CONTENT_TOP: f32 = 4.0;
/// 展开项中性底的不透明度:浅色、深色。
const TINT: (f32, f32) = (0.2, 0.12);
/// 悬停与展开时图标的线宽。
const LIT_STROKE: f32 = 2.0;
/// 禁用项的不透明度。
const DIM: f32 = 0.5;

/// 行的左右、上下内边距,图标间距,内容区下内边距。
fn spacing() -> (f32, f32, f32, f32) {
    match current_size() {
        Size::Default => (12.0, 8.0, 8.0, 12.0),
        Size::Compact => (10.0, 4.0, 4.0, 10.0),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AccordionType {
    #[default]
    Single,
    Multiple,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AccordionHighlight {
    #[default]
    Item,
    Trigger,
}

/// 展开项:single 是一个字符串(空串表示没有),multiple 是数组。
#[derive(Debug, Clone, PartialEq)]
pub enum AccordionValue {
    One(SharedString),
    Many(Vec<SharedString>),
}

impl AccordionValue {
    pub fn values(&self) -> &[SharedString] {
        match self {
            AccordionValue::One(value) if value.is_empty() => &[],
            AccordionValue::One(value) => std::slice::from_ref(value),
            AccordionValue::Many(values) => values,
        }
    }
}

impl Default for AccordionValue {
    fn default() -> Self {
        AccordionValue::Many(Vec::new())
    }
}

impl From<&str> for AccordionValue {
    fn from(value: &str) -> Self {
        AccordionValue::One(value.to_string().into())
    }
}

impl From<Vec<&str>> for AccordionValue {
    fn from(values: Vec<&str>) -> Self {
        AccordionValue::Many(values.into_iter().map(|value| value.to_string().into()).collect())
    }
}

impl JsValue for AccordionValue {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string | string[]".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.as_string() {
            Some(one) => Ok(AccordionValue::One(one.into())),
            None => Vec::<SharedString>::from_js(value).map(AccordionValue::Many),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            AccordionValue::One(value) => value.to_js(host),
            AccordionValue::Many(values) => values.to_js(host),
        }
    }
}

/// 点 `value` 那一行后的展开项;`None` 表示不变。
fn toggled(
    open: &[SharedString],
    value: &SharedString,
    kind: AccordionType,
    collapsible: bool,
) -> Option<Vec<SharedString>> {
    let opened = open.contains(value);
    match kind {
        AccordionType::Multiple if opened => {
            Some(open.iter().filter(|other| *other != value).cloned().collect())
        }
        AccordionType::Multiple => {
            Some(open.iter().cloned().chain([value.clone()]).collect())
        }
        AccordionType::Single if !opened => Some(vec![value.clone()]),
        AccordionType::Single => collapsible.then(Vec::new),
    }
}

type Values = Stored<BTreeMap<usize, Prop<SharedString>>>;

#[derive(Clone)]
struct RootContext {
    open: Memo<Vec<SharedString>>,
    toggle: Rc<dyn Fn(SharedString)>,
    /// 分组时由组决定着色方式。
    highlight: Option<Prop<AccordionHighlight>>,
    items: Group,
    roving: Roving,
    /// 分组时整组共用的悬停高亮。
    hover: Option<Highlight>,
    values: Values,
}

#[derive(Clone, Copy)]
struct ItemContext {
    index: usize,
    open: Memo<bool>,
    disabled: Prop<bool>,
    highlight: Prop<AccordionHighlight>,
}

/// 两种容器共用的部分。
struct Root {
    highlight: Option<Prop<AccordionHighlight>>,
    kind: Prop<AccordionType>,
    collapsible: Prop<bool>,
    value: Prop<Option<AccordionValue>>,
    default_value: Prop<AccordionValue>,
    size: Prop<Option<Size>>,
    children: Prop<Children>,
}

fn root(props: Root, emit: impl Fn(AccordionValue) + 'static) -> View {
    let Root {
        highlight: group_highlight,
        kind,
        collapsible,
        value,
        default_value,
        size,
        children,
    } = props;
    let _ = scope_size(move || size.get());
    let own = signal(default_value.get_untracked().values().to_vec());
    let open = computed(move || match value.get() {
        Some(value) => value.values().to_vec(),
        None => own.get(),
    });
    let toggle = move |item: SharedString| {
        let kind = kind.get_untracked();
        let next = open.with_untracked(|open| {
            toggled(open, &item, kind, collapsible.get_untracked())
        });
        let Some(next) = next else { return };
        if value.get_untracked().is_none() {
            own.set(next.clone());
        }
        emit(match kind {
            AccordionType::Single => {
                AccordionValue::One(next.into_iter().next().unwrap_or_default())
            }
            AccordionType::Multiple => AccordionValue::Many(next),
        });
    };
    let toggle: Rc<dyn Fn(SharedString)> = Rc::new(toggle);
    let items = group();
    let hover = group_highlight.map(|_| highlight(items.clone()));
    let roving = roving(items.clone());
    if let Some(hover) = &hover {
        roving.light(hover.clone());
    }
    let values: Values = stored(BTreeMap::new());
    provide_context(RootContext {
        open,
        toggle: toggle.clone(),
        highlight: group_highlight,
        items: items.clone(),
        roving: roving.clone(),
        hover: hover.clone(),
        values,
    });

    let list = view()
        .flex_col()
        .gap(px(ROW_GAP))
        .w(px(WIDTH))
        .max_w(relative(1.0))
        .role(AccessibilityRole::Group);
    match hover {
        Some(hover) => hover
            // 点在行缝里等于点亮着的行
            .attach(list, move |index| {
                if let Some(value) = values.with(|all| all.get(&index).copied()) {
                    toggle(value.get_untracked());
                }
            })
            .focusable(false)
            .child(hover.layer())
            .child(children)
            .child(roving.ring_view()),
        None => items.attach(list).child(children),
    }
}

/// The props of [`Accordion`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionProps {
    /// Whether one item or any number can be open.
    #[prop(default)]
    pub r#type: Prop<AccordionType>,
    /// In single mode, lets the open item be closed.
    #[prop(default = true)]
    pub collapsible: Prop<bool>,
    /// Controlled open item or items. Pair it with onValueChange.
    pub value: Prop<Option<AccordionValue>>,
    /// Items open at first when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<AccordionValue>,
    /// Pins the rows to one size step. Follows the surrounding setting when omitted.
    pub size: Prop<Option<Size>>,
    /// AccordionItem parts. Each row hovers on its own.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of an [`Accordion`] or an [`AccordionGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccordionEvent {
    /// The open value changed: a string in single mode, an array in multiple.
    #[args(value)]
    ValueChange(AccordionValue),
}

/// Rows that expand to show their content; each row hovers on its own.
#[component]
pub fn Accordion(props: AccordionProps, cx: Scope<AccordionEvent>) -> impl IntoElement {
    root(
        Root {
            highlight: None,
            kind: props.r#type,
            collapsible: props.collapsible,
            value: props.value,
            default_value: props.default_value,
            size: props.size,
            children: props.children,
        },
        move |next| cx.emit(AccordionEvent::ValueChange(next)),
    )
}

/// The props of [`AccordionGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionGroupProps {
    /// Whether one item or any number can be open.
    #[prop(default)]
    pub r#type: Prop<AccordionType>,
    /// In single mode, lets the open item be closed.
    #[prop(default = true)]
    pub collapsible: Prop<bool>,
    /// Controlled open item or items. Pair it with onValueChange.
    pub value: Prop<Option<AccordionValue>>,
    /// Items open at first when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<AccordionValue>,
    /// What an open item tints: the row and its panel, or only the row while hovered.
    #[prop(default)]
    pub highlight: Prop<AccordionHighlight>,
    /// Pins the rows to one size step. Follows the surrounding setting when omitted.
    pub size: Prop<Option<Size>>,
    /// AccordionItem parts sharing one highlight.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Rows sharing one hover highlight and one focus ring.
#[component]
pub fn AccordionGroup(props: AccordionGroupProps, cx: Scope<AccordionEvent>) -> impl IntoElement {
    root(
        Root {
            highlight: Some(props.highlight),
            kind: props.r#type,
            collapsible: props.collapsible,
            value: props.value,
            default_value: props.default_value,
            size: props.size,
            children: props.children,
        },
        move |next| cx.emit(AccordionEvent::ValueChange(next)),
    )
}

/// The props of [`AccordionItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionItemProps {
    /// Identifies the item.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Cannot be opened or closed, and is skipped by hover and the keyboard.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Same as on the group; only used outside a group.
    #[prop(default)]
    pub highlight: Prop<AccordionHighlight>,
    /// One trigger and one content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// One row of an accordion and its panel.
#[component]
pub fn AccordionItem(props: AccordionItemProps) -> impl IntoElement {
    let root = use_context::<RootContext>()
        .expect("AccordionItem 要放在 <Accordion> 或 <AccordionGroup> 里");
    let index = root.roving.claim();
    let values = root.values;
    values.with(|all| all.insert(index, props.value));
    cleanup(move || {
        values.try_with(|all| all.remove(&index));
    });
    let list = root.open;
    let open = computed(move || {
        let value = props.value.get();
        list.with(|open| open.contains(&value))
    });
    let highlight = root.highlight.unwrap_or(props.highlight);
    provide_context(ItemContext {
        index,
        open,
        disabled: props.disabled,
        highlight,
    });

    let tinted = computed(move || open.get() && highlight.get() == AccordionHighlight::Item);
    let tint = animated_value(if tinted.get_untracked() { 1.0 } else { 0.0 });
    effect(move || {
        let to = if tinted.get() { 1.0 } else { 0.0 };
        untracked(|| {
            leave(&tint, to, Tier::Moderate);
        });
    });
    let items = root.items;
    view()
        .relative()
        .flex_col()
        .opacity(move || if props.disabled.get() { DIM } else { 1.0 })
        // 上面的面板开合后这一行挪了位置,行自己和容器的尺寸可能都没变
        .on_layout(move |_: &Bounds<Points>| items.measure())
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .rounded(radius(|r| r.item))
                .bg(tint_color)
                .bind_opacity(&tint),
        )
        .child(props.children)
}

fn tint_color() -> AdaptiveColor {
    let share = if is_dark() { TINT.1 } else { TINT.0 };
    rgba(faded(palette().neutral, share)).into()
}

/// The props of [`AccordionTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionTriggerProps {
    /// Row label.
    #[prop(default)]
    pub children: Prop<Children>,
}

fn weight(open: Memo<bool>) -> SharedString {
    let weight = if open.get() {
        Weight::SEMIBOLD
    } else {
        Weight::NORMAL
    };
    SharedString::from(format!("\"wght\" {}, \"opsz\" {}", weight.wght, weight.opsz))
}

/// The row that opens and closes its item.
#[component]
pub fn AccordionTrigger(props: AccordionTriggerProps) -> impl IntoElement {
    let root = use_context::<RootContext>()
        .expect("AccordionTrigger 要放在 <Accordion> 或 <AccordionGroup> 里");
    let ItemContext {
        index,
        open,
        disabled,
        highlight,
    } = use_context::<ItemContext>().expect("AccordionTrigger 要放在 <AccordionItem> 里");
    let RootContext {
        toggle,
        items,
        roving,
        hover,
        values,
        ..
    } = root;
    let grouped = hover.is_some();
    let entry = items.item(index, move || disabled.get(), || false);
    let node = entry.node();
    roving.register(index, node);

    let hovered = signal(false);
    let lit = computed(move || {
        !disabled.get()
            && match &hover {
                Some(hover) => hover.active() == Some(index),
                None => hovered.get(),
            }
    });
    let bright = computed(move || open.get() || lit.get());
    let focus = roving.clone();
    let ringed = computed(move || {
        !grouped
            && focus.focused() == Some(index)
            && input_modality() == Some(InputModality::Keyboard)
    });

    let stroke = stroke_scope();
    effect(move || {
        let width = if bright.get() { LIT_STROKE } else { STROKE_WIDTH };
        fade(&stroke, width, Tier::Fast);
    });
    let rtl = layout_rtl();
    let turned = move || {
        if !open.get() {
            0.0
        } else if rtl {
            -90.0
        } else {
            90.0
        }
    };
    let angle = animated_value(untracked(turned));
    effect(move || {
        let to = turned();
        untracked(|| travel(&angle, to, Tier::Fast));
    });

    // 独立使用时本行自己的悬停底;`highlight="trigger"` 的展开项另有一层中性底
    let wash = animated_value(0.0);
    let tint = animated_value(0.0);
    effect(move || {
        let lit = lit.get();
        let tinted = lit && open.get() && highlight.get() == AccordionHighlight::Trigger;
        untracked(|| {
            fade(&wash, if lit { 1.0 } else { 0.0 }, Tier::Fast);
            fade(&tint, if tinted { 1.0 } else { 0.0 }, Tier::Fast);
        });
    });
    let layer = || {
        view()
            .absolute()
            .inset(px(0.0))
            .pointer_events(PointerEvents::None)
            .rounded(radius(|r| r.item))
    };

    // 方向键在触发行间移动并循环,跳过禁用项
    let (keys, focusing, blurring) = (roving.clone(), roving.clone(), roving);
    let step = {
        let items = items.clone();
        move |from: Option<usize>, delta: isize| {
            let mut at = match from {
                Some(from) => keys.neighbor(from, delta),
                None if delta > 0 => keys.first(),
                None => keys.last(),
            };
            while let Some(found) = at {
                if !items.disabled(found) {
                    keys.focus(found);
                    return;
                }
                if Some(found) == from {
                    return;
                }
                at = keys.neighbor(found, delta);
            }
        }
    };
    let owner = Owner::current();
    let activate = move || {
        if let Some(value) = values.with(|all| all.get(&index).copied()) {
            toggle(value.get_untracked());
        }
    };

    let label = view()
        .flex_row()
        .flex_1()
        .min_w(px(0.0))
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                typed(text(""), TextRole::Body, Weight::NORMAL)
                    .font_variation_settings(move || weight(open))
                    .child(child)
                    .into_element()
            } else {
                child.into_element()
            }
        });

    let mut row = typed(color_transition(view()), TextRole::Body, Weight::NORMAL)
        .font_variation_settings(move || weight(open))
        .relative()
        .flex_row()
        .items_center()
        .gap(move || -> Length { px(spacing().2).into() })
        .px(move || -> Length { px(spacing().0).into() })
        .py(move || -> Length { px(spacing().1).into() })
        .rounded(radius(|r| r.item))
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(open.get()),
            disabled: disabled.get(),
            ..AccessibilityState::default()
        })
        .disabled(move || disabled.get())
        .focusable(move || !disabled.get())
        .text_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if bright.get() {
                palette.foreground
            } else {
                palette.muted_foreground
            })
            .into()
        })
        .on_press(move |_: &PressEvent| activate())
        .on_press_down(move |_: &PressEvent| node.focus())
        .on_focus(move |_: &()| focusing.has_focus(index))
        .on_blur(move |_: &()| blurring.lost_focus(index, &owner))
        .on_key_down(move |event: &KeyEvent| {
            let modifiers = event.modifiers;
            if modifiers.alt || modifiers.ctrl || modifiers.cmd || modifiers.shift {
                return;
            }
            match &*event.key {
                "ArrowDown" => step(Some(index), 1),
                "ArrowUp" => step(Some(index), -1),
                "Home" => step(None, 1),
                "End" => step(None, -1),
                _ => {}
            }
        });
    if !grouped {
        row = row
            .on_mouse_enter(move |event: &MouseEvent| {
                if event.pointer_type != PointerType::Touch {
                    hovered.set(true);
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .child(layer().bg(color(|p| p.hover)).bind_opacity(&wash));
    }
    let row = row
        .child(layer().bg(tint_color).bind_opacity(&tint))
        .child(label)
        .child(
            view()
                .flex_shrink_0()
                .accessibility_elements_hidden(true)
                .bind_transform(TransformKind::Rotate, &angle)
                .child(glyph(if rtl {
                    Glyph::ChevronLeft
                } else {
                    Glyph::ChevronRight
                })),
        )
        .child(when(ringed, move || {
            view()
                .absolute()
                .inset(px(0.0))
                .border_1()
                .border_color(color(|p| p.focus_ring))
                .rounded(radius(|r| r.focus))
                .pointer_events(PointerEvents::None)
        }));
    view()
        .role(AccessibilityRole::Header)
        .accessibility_level(3)
        .child(entry.attach(row))
}

/// The props of [`AccordionContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionContentProps {
    /// Content revealed when the item is open.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The panel of an item, hidden while closed.
#[component]
pub fn AccordionContent(props: AccordionContentProps) -> impl IntoElement {
    let open = use_context::<ItemContext>()
        .expect("AccordionContent 要放在 <AccordionItem> 里")
        .open;
    let children = props.children;
    collapse_kept(Tier::Fast, move || open.get(), move || {
        typed(view(), TextRole::Body, Weight::NORMAL)
            .flex_col()
            .pt(px(CONTENT_TOP))
            .px(move || -> Length { px(spacing().0).into() })
            .pb(move || -> Length { px(spacing().3).into() })
            .text_color(color(|p| p.muted_foreground))
            .role(AccessibilityRole::Region)
            .children_each(children, |child, _| {
                if child.__is_string() {
                    text("").child(child).into_element()
                } else {
                    child.into_element()
                }
            })
    })
}
