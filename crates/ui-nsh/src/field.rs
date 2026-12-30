//! 字段与它的部件。手感记录见 `components/field/craft.md`。
//!
//! 控件与标签、说明、错误的关联都走这里:控件在组件体里调用一次 [`field_control`]。
//! 框架没有 `labelledby`,指向控件的标签文字从渲染结果读出来当它的无障碍名称。

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use nsh_core::TouchEvent;
use nsh_core::element::{Owner, Style, StyleRefinement};
use nsh_core::prelude::*;

use crate::glyphs::{Glyph, glyph_with};
use crate::primitives::color_transition;
use crate::theme::{Size, color, current_size, palette, radius, sizes};
use crate::tokens::{FontWeight as Weight, Palette};
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

/// `responsive` 字段按外层 [`FieldGroup`] 的这个宽度换向。
const RESPONSIVE_WIDTH: f32 = 448.0;
/// 错误、分组里固定的小间距。
const TIGHT: f32 = 4.0;
/// 字段之间、分组直接子元素之间。
const STACK: f32 = 12.0;

type Activate = Rc<dyn Fn()>;

/// id → 点它的标签时做什么。
#[derive(Default, Clone)]
struct Activators(Rc<RefCell<HashMap<SharedString, Activate>>>);

impl PartialEq for Activators {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// id → 指向它的标签文字。
#[derive(Default, Clone, PartialEq)]
struct Labels(HashMap<SharedString, SharedString>);

/// 一个 [`Field`] 给直接部件和控件的信息。
#[derive(Clone, Copy)]
struct FieldContext {
    horizontal: Memo<bool>,
    row: Memo<bool>,
    responsive_row: Memo<bool>,
    invalid: Prop<bool>,
    /// 有 [`FieldContent`]:横向时顶部对齐,方框下移对齐首行。
    content: Signal<bool>,
    /// 第一个控件认领说明与错误。
    claimed: Stored<bool>,
    notes: Signal<BTreeMap<u32, SharedString>>,
    next_note: Stored<u32>,
}

/// `None` 挡住外层字段:分组和选择卡片里的部件不算外层字段的。
#[derive(Clone, Copy)]
struct FieldScope(Option<FieldContext>);

fn current_field() -> Option<FieldContext> {
    use_context::<FieldScope>().and_then(|scope| scope.0)
}

/// 标签包住整个字段时的选择卡片状态,控件写入、卡片读出。
#[derive(Clone, Copy)]
struct Card {
    is_card: Signal<bool>,
    hovered: Signal<bool>,
    checked: Signal<bool>,
    focused: Signal<bool>,
}

#[derive(Clone, Copy)]
struct GroupWidth(Signal<f32>);

#[derive(Clone, Copy)]
struct SetName(Signal<SharedString>);

/// 一个控件与字段的连接,见 [`field_control`]。读取都是响应式的。
#[derive(Clone, Copy)]
pub struct FieldControl {
    id: Memo<SharedString>,
    labels: Signal<Labels>,
    field: Option<FieldContext>,
    card: Option<Card>,
    primary: bool,
}

impl FieldControl {
    /// 指向这个控件的标签文字,没有则为空。
    pub fn label(self) -> SharedString {
        let id = self.id.get();
        if id.is_empty() {
            return SharedString::default();
        }
        self.labels
            .with(|labels| labels.0.get(&id).cloned())
            .unwrap_or_default()
    }

    /// 控件的无障碍名称:自己给的优先,否则用标签文字。
    pub fn name(self, own: SharedString) -> Option<SharedString> {
        Some(if own.is_empty() { self.label() } else { own }).filter(|name| !name.is_empty())
    }

    /// 所在字段的说明与错误,只有字段里第一个控件拿得到。
    pub fn description(self) -> Option<SharedString> {
        let field = self.field.filter(|_| self.primary)?;
        let joined = field.notes.with(|notes| {
            notes
                .values()
                .filter(|note| !note.is_empty())
                .map(|note| &**note)
                .collect::<Vec<_>>()
                .join(" ")
        });
        (!joined.is_empty()).then(|| joined.into())
    }

    /// 所在的选择卡片被指针悬停。
    pub fn hovered(self) -> bool {
        self.card.is_some_and(|card| card.hovered.get())
    }

    /// 横向字段带说明列时,方框类控件下移的距离。
    pub fn inset_top(self) -> f32 {
        match self.field {
            Some(field) if field.row.get() && field.content.get() => 2.0,
            _ => 0.0,
        }
    }

    /// `responsive` 字段排成一行时控件宽度随内容。
    pub(crate) fn auto_width(self) -> bool {
        self.field.is_some_and(|field| field.responsive_row.get())
    }

    /// 选择卡片的选中描边。
    pub fn set_checked(self, checked: bool) {
        if let Some(card) = self.card {
            card.checked.set(checked);
        }
    }

    /// 选择卡片的焦点环。
    pub fn set_focused(self, focused: bool) {
        if let Some(card) = self.card {
            card.focused.set(focused);
        }
    }
}

/// 在控件组件体里调用一次。`id` 为空表示没给;`activate` 是点它的标签时做的事
/// (复选框切换,输入框聚焦),禁用时由控件自己忽略。
pub fn field_control(
    id: impl Fn() -> SharedString + 'static,
    activate: impl Fn() + 'static,
) -> FieldControl {
    let id = computed(id);
    let activators = global::<Activators>().get_untracked().0;
    let activate: Activate = Rc::new(activate);
    effect(move || {
        let key = id.get();
        if key.is_empty() {
            return;
        }
        activators
            .borrow_mut()
            .insert(key.clone(), activate.clone());
        let activators = activators.clone();
        cleanup(move || {
            activators.borrow_mut().remove(&key);
        });
    });
    let field = current_field();
    let primary = field.is_some_and(|field| {
        !field
            .claimed
            .with(|claimed| std::mem::replace(claimed, true))
    });
    if primary && let Some(field) = field {
        cleanup(move || {
            field.claimed.try_with(|claimed| *claimed = false);
        });
    }
    FieldControl {
        id,
        labels: global::<Labels>(),
        field,
        card: use_context::<Card>(),
        primary,
    }
}

/// 把一段说明或错误记到所在字段上,按创建顺序拼接。
fn note(text: impl Fn() -> SharedString + 'static) {
    let Some(field) = current_field() else {
        return;
    };
    let key = field.next_note.with(|next| {
        *next += 1;
        *next
    });
    effect(move || {
        let text = text();
        untracked(|| {
            field.notes.update(|notes| {
                notes.insert(key, text);
            });
        });
    });
    cleanup(move || {
        if field.notes.try_get().is_some() {
            field.notes.update(|notes| {
                notes.remove(&key);
            });
        }
    });
}

/// 字符串子节点包进文字元素,样式从外层继承。
fn words<V: ParentElement>(view: V, children: Prop<Children>) -> V {
    view.children_each(children, |child, _| {
        if child.__is_string() {
            text("").child(child).into_element()
        } else {
            child.into_element()
        }
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum FieldOrientation {
    #[default]
    Vertical,
    Horizontal,
    Responsive,
}

/// The props of [`Field`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldProps {
    /// Label above the control, beside it, or beside it once the FieldGroup is at least 448px wide.
    #[prop(default)]
    pub orientation: Prop<FieldOrientation>,
    /// Turns the label red. Set invalid on the control as well.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Names the field as a group, for a field with several controls.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// Label, control, description and error.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A label, a control, help text and error messages as one form field.
#[component]
pub fn Field(props: FieldProps) -> impl IntoElement {
    let group = use_context::<GroupWidth>();
    let orientation = props.orientation;
    let responsive_row = computed(move || {
        orientation.get() == FieldOrientation::Responsive
            && group.is_some_and(|width| width.0.get() >= RESPONSIVE_WIDTH)
    });
    let horizontal = computed(move || orientation.get() == FieldOrientation::Horizontal);
    let row = computed(move || horizontal.get() || responsive_row.get());
    let content = signal(false);
    let context = FieldContext {
        horizontal,
        row,
        responsive_row,
        invalid: props.invalid,
        content,
        claimed: stored(false),
        notes: signal(BTreeMap::new()),
        next_note: stored(0),
    };
    provide_context(FieldScope(Some(context)));
    if let Some(card) = use_context::<Card>() {
        card.is_card.set(true);
    }
    view()
        .w_full()
        .min_w(px(0.0))
        .gap(move || -> Length {
            px(if row.get() { sizes(None).gap } else { TIGHT }).into()
        })
        .state_inline_style(move || {
            let style = StyleRefinement::default();
            Style::from(match (row.get(), content.get()) {
                (false, _) => style.flex_col(),
                (true, false) => style.flex_row().items_center(),
                (true, true) => style.flex_row().items_start(),
            })
        })
        .role(move || {
            if props.aria_label.get().is_empty() {
                AccessibilityRole::default()
            } else {
                AccessibilityRole::Group
            }
        })
        .optional_label(move || Some(props.aria_label.get()).filter(|label| !label.is_empty()))
        .child(props.children)
}

/// The props of [`FieldSet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldSetProps {
    /// A legend, optional description and the fields.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A group of fields under one legend.
#[component]
pub fn FieldSet(props: FieldSetProps) -> impl IntoElement {
    let name = signal(SharedString::default());
    provide_context(SetName(name));
    provide_context(FieldScope(None));
    view()
        .w_full()
        .min_w(px(0.0))
        .gap(px(STACK))
        .role(move || {
            if name.with(|name| name.is_empty()) {
                AccessibilityRole::default()
            } else {
                AccessibilityRole::Group
            }
        })
        .optional_label(move || Some(name.get()).filter(|name| !name.is_empty()))
        .child(props.children)
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum FieldLegendVariant {
    #[default]
    Legend,
    Label,
}

/// The props of [`FieldLegend`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldLegendProps {
    /// legend titles a section; label looks like a field label.
    #[prop(default)]
    pub variant: Prop<FieldLegendVariant>,
    /// Title of the set.
    #[prop(default)]
    pub children: Prop<SharedString>,
}

/// The title of a [`FieldSet`].
#[component]
pub fn FieldLegend(props: FieldLegendProps) -> impl IntoElement {
    if let Some(SetName(name)) = use_context::<SetName>() {
        effect(move || {
            let title = props.children.get();
            untracked(|| name.set(title));
        });
    }
    let variant = props.variant.get_untracked();
    let (role, weight) = match variant {
        FieldLegendVariant::Legend => (TextRole::Subtitle, Weight::SEMIBOLD),
        FieldLegendVariant::Label => (TextRole::Body, Weight::NORMAL),
    };
    typed(text(props.children), role, weight)
        // 分组的间距是 12px,图例下面只要 4px
        .mb(px(TIGHT - STACK))
        .text_color(match variant {
            FieldLegendVariant::Legend => color(|p| p.foreground),
            FieldLegendVariant::Label => color(|p| p.muted_foreground),
        })
}

/// The props of [`FieldGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldGroupProps {
    /// Fields stacked 12px apart.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A stack of fields; `responsive` fields switch layout by its width.
#[component]
pub fn FieldGroup(props: FieldGroupProps) -> impl IntoElement {
    let width = signal(0.0_f32);
    provide_context(GroupWidth(width));
    provide_context(FieldScope(None));
    view()
        .w_full()
        .min_w(px(0.0))
        .gap(px(STACK))
        .on_layout(move |frame: &Bounds<Points>| width.set(frame.size.width.0))
        .child(props.children)
}

/// The props of [`FieldContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldContentProps {
    /// Label and description beside a control.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The column holding a label and description beside a control.
#[component]
pub fn FieldContent(props: FieldContentProps) -> impl IntoElement {
    if let Some(field) = current_field() {
        field.content.set(true);
    }
    view()
        .flex_1()
        .min_w(px(0.0))
        .gap(px(TIGHT))
        .child(props.children)
}

/// The props of [`FieldLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldLabelProps {
    /// Id of the control the label names.
    #[prop(default)]
    pub html_for: Prop<SharedString>,
    /// Label text. Wrapping a whole Field turns the label into a selectable card.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Names a control; pressing it focuses or toggles that control.
#[component]
pub fn FieldLabel(props: FieldLabelProps) -> impl IntoElement {
    let field = current_field();
    let card = Card {
        is_card: signal(false),
        hovered: signal(false),
        checked: signal(false),
        focused: signal(false),
    };
    provide_context(card);
    provide_context(FieldScope(None));

    let html_for = props.html_for;
    let labels = global::<Labels>();
    let activators = global::<Activators>().get_untracked().0;
    let node = element_ref();
    let owner = Owner::current();
    let registered = stored(SharedString::default());
    let register = move || {
        owner.run(|| {
            spawn(async move {
                let words = node.text_content().await;
                let id = html_for.get_untracked();
                registered.with(|last| {
                    if *last != id || !labels.with_untracked(|l| l.0.contains_key(&id)) {
                        labels.update(|l| {
                            l.0.remove(last);
                        });
                        last.clone_from(&id);
                    }
                });
                let words = SharedString::from(words.trim().to_owned());
                if !id.is_empty()
                    && labels.with_untracked(|l| l.0.get(&id) != Some(&words))
                {
                    labels.update(|l| {
                        l.0.insert(id, words);
                    });
                }
            });
        });
    };
    cleanup(move || {
        if labels.try_get().is_some() {
            let id = html_for.get_untracked();
            labels.update(|l| {
                l.0.remove(&id);
            });
        }
    });

    // 指针带来的焦点不画卡片焦点环
    let by_pointer = signal(false);
    effect(move || {
        if !card.focused.get() {
            untracked(|| by_pointer.set(false));
        }
    });

    let ink = move || -> AdaptiveColor {
        let palette = palette();
        let pick = |p: &Palette| {
            if card.is_card.get() {
                p.foreground
            } else if field.is_some_and(|field| field.invalid.get()) {
                p.destructive
            } else if field.is_some_and(|field| field.horizontal.get()) {
                p.foreground
            } else {
                p.muted_foreground
            }
        };
        rgba(pick(&palette)).into()
    };
    let label = typed(view(), TextRole::Body, Weight::NORMAL)
        .element_ref(&node)
        .on_layout(move |_: &Bounds<Points>| register())
        .max_w_full()
        .text_color(ink)
        .p(move || -> Length {
            px(match (card.is_card.get(), current_size()) {
                (false, _) => 0.0,
                (true, Size::Default) => 12.0,
                (true, Size::Compact) => 10.0,
            })
            .into()
        })
        .border(move || -> AbsoluteLength { px(if card.is_card.get() { 1.0 } else { 0.0 }).into() })
        .border_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if card.checked.get() {
                faded(palette.foreground, 0.4)
            } else {
                palette.border
            })
            .into()
        })
        .rounded(radius(|r| r.container))
        .bg(move || -> AdaptiveColor {
            rgba(if card.is_card.get() && card.hovered.get() {
                palette().hover
            } else {
                0
            })
            .into()
        })
        .outline(px(1.0))
        .outline_offset(px(0.0))
        .outline_color(move || -> AdaptiveColor {
            rgba(
                if card.is_card.get() && card.focused.get() && !by_pointer.get() {
                    palette().focus_ring
                } else {
                    0
                },
            )
            .into()
        })
        .state_inline_style(move || {
            let style = StyleRefinement::default();
            // 纵向时宽度随文字,只有文字本身可点
            Style::from(
                if !card.is_card.get() && !field.is_some_and(|field| field.row.get()) {
                    style.self_start()
                } else {
                    style
                },
            )
        })
        .on_mouse_enter(move |_: &MouseEvent| card.hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| card.hovered.set(false))
        .on_touch(move |_: &TouchEvent| by_pointer.set(true))
        .on_key_down(move |_: &KeyEvent| by_pointer.set(false))
        .on_press(move |_: &PressEvent| {
            let id = html_for.get_untracked();
            let activate = activators.borrow().get(&id).cloned();
            if let Some(activate) = activate {
                activate();
            }
        });
    words(color_transition(label), props.children)
}

/// 颜色的不透明度乘上 `share`,等同 CSS 里和透明混色。
pub(crate) fn faded(color: u32, share: f32) -> u32 {
    let mut bytes = color.to_be_bytes();
    bytes[3] = (f32::from(bytes[3]) * share).round() as u8;
    u32::from_be_bytes(bytes)
}

/// The props of [`FieldTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldTitleProps {
    /// The title.
    #[prop(default)]
    pub children: Prop<SharedString>,
}

/// A title that reads like a label but names no control.
#[component]
pub fn FieldTitle(props: FieldTitleProps) -> impl IntoElement {
    typed(text(props.children), TextRole::Body, Weight::NORMAL).text_color(color(|p| p.foreground))
}

/// The props of [`FieldDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldDescriptionProps {
    /// Help text.
    #[prop(default)]
    pub children: Prop<SharedString>,
}

/// Help text, linked into the control's description.
#[component]
pub fn FieldDescription(props: FieldDescriptionProps) -> impl IntoElement {
    let children = props.children;
    note(move || children.get());
    typed(text(children), TextRole::Caption, Weight::NORMAL)
        .text_color(color(|p| p.muted_foreground))
}

/// One message of a form library or schema validator.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct FieldErrorItem {
    /// The message.
    pub message: Option<SharedString>,
}

/// The props of [`FieldError`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldErrorProps {
    /// The message. Takes precedence over errors.
    #[prop(default)]
    pub children: Prop<SharedString>,
    /// Messages from a validator. Duplicates collapse and several show as a list.
    #[prop(default)]
    pub errors: Prop<Vec<Option<FieldErrorItem>>>,
}

/// `children` 优先,否则取 `errors` 里不重复的消息。
fn messages(own: SharedString, errors: Vec<Option<FieldErrorItem>>) -> Vec<SharedString> {
    if !own.is_empty() {
        return vec![own];
    }
    let mut found: Vec<SharedString> = Vec::new();
    for message in errors.into_iter().flatten().filter_map(|item| item.message) {
        if !message.is_empty() && !found.contains(&message) {
            found.push(message);
        }
    }
    found
}

/// An error message with its icon; renders nothing while there is none.
#[component]
pub fn FieldError(props: FieldErrorProps) -> impl IntoElement {
    let found = computed(move || messages(props.children.get(), props.errors.get()));
    note(move || {
        found.with(|found| {
            found
                .iter()
                .map(|message| &**message)
                .collect::<Vec<_>>()
                .join(" ")
                .into()
        })
    });
    let present = computed(move || found.with(|found| !found.is_empty()));
    // 组件的根不能是 `when`:没有消息时它仍占字段里的一个 gap
    view()
        .style_when(move || !present.get(), |style| style.hidden())
        .flex_row()
        .items_start()
        .gap(move || -> Length { px(sizes(None).gap).into() })
        .text_color(color(|p| p.destructive))
        .child(when(present, move || {
            vec![
                // 下移 1px,在第一行里居中;换行时仍对着第一行
                dynamic(|| {
                    glyph_with(Glyph::CircleAlert, Some(sizes(None).icon - 2.0), Some(2.0))
                        .mt(px(1.0))
                }),
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(dynamic(move || {
                        let found = found.get();
                        view().gap(px(TIGHT)).children(
                            found
                                .into_iter()
                                .map(|message| {
                                    typed(text(message), TextRole::Caption, Weight::NORMAL)
                                })
                                .collect::<Vec<_>>(),
                        )
                    }))
                    .into_element(),
            ]
        }))
}

/// The props of [`FieldSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldSeparatorProps {
    /// Optional text centered on the rule.
    #[prop(default)]
    pub children: Prop<SharedString>,
}

/// A rule between fields, with optional text.
#[component]
pub fn FieldSeparator(props: FieldSeparatorProps) -> impl IntoElement {
    let children = props.children;
    view()
        .relative()
        .w_full()
        .h(px(20.0))
        .flex_row()
        .items_center()
        .justify_center()
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .right(px(0.0))
                .top(px(10.0))
                .h(px(1.0))
                .bg(color(|p| p.border))
                .accessibility_elements_hidden(true),
        )
        .child(when(
            move || !children.get().is_empty(),
            move || {
                view().px(px(8.0)).bg(color(|p| p.background)).child(
                    typed(text(children), TextRole::Caption, Weight::NORMAL)
                        .text_color(color(|p| p.muted_foreground)),
                )
            },
        ))
}
