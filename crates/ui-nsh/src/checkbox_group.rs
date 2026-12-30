//! 复选组。手感记录见 `components/checkbox-group/craft.md`。
//!
//! 整行可点的行组([`Rows`])`RadioGroup` 也用:悬停高亮、焦点环、方向键移焦点、两层文字。

use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::Checked;
use nsh_core::element::Owner;
use nsh_core::prelude::*;

use crate::checkbox::{check_box, check_mark};
use crate::field::faded;
use crate::primitives::{
    Group, Highlight, Roving, color_transition, group, highlight, merge, roving,
};
use crate::theme::{Size, current_size, palette, radii, radius, scope_size, sizes};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

/// 组的宽度与行间距。
const WIDTH: f32 = 288.0;
const ROW_GAP: f32 = 2.0;

type Activators = Stored<BTreeMap<usize, Rc<dyn Fn()>>>;

/// 一组整行可点的选项。
#[derive(Clone)]
pub(crate) struct Rows {
    pub(crate) items: Group,
    pub(crate) roving: Roving,
    highlight: Highlight,
    activators: Activators,
}

/// 在持有整组的组件里调用。
pub(crate) fn rows() -> Rows {
    let items = group();
    let highlight = highlight(items.clone()).over_selected();
    let roving = roving(items.clone());
    roving.light(highlight.clone());
    Rows {
        items,
        roving,
        highlight,
        activators: stored(BTreeMap::new()),
    }
}

impl Rows {
    /// 组容器。`selection` 是铺在最下面的选中底色。
    pub(crate) fn container(
        &self,
        role: AccessibilityRole,
        label: Prop<SharedString>,
        selection: impl IntoElement,
        children: Prop<Children>,
    ) -> View {
        let activators = self.activators;
        let list = view()
            .flex_col()
            .gap(px(ROW_GAP))
            .w(px(WIDTH))
            .max_w(relative(1.0))
            .role(role)
            .optional_label(move || Some(label.get()).filter(|label| !label.is_empty()));
        self.highlight
            .attach(list, move |index| {
                if let Some(activate) = activators.with(|all| all.get(&index).cloned()) {
                    activate();
                }
            })
            .focusable(false)
            .child(selection)
            .child(self.highlight.layer())
            .child(children)
            .child(self.roving.ring_view())
    }

    /// 一行。`mark` 是行首的方框或圆圈,参数是这一行是否亮着。角色、状态与按键由调用方加。
    pub(crate) fn row<M: IntoElement>(
        &self,
        index: usize,
        selected: Memo<bool>,
        label: Prop<SharedString>,
        activate: Rc<dyn Fn()>,
        mark: impl FnOnce(Memo<bool>) -> M,
    ) -> View {
        let item = self.items.item(index, || false, move || selected.get());
        let node = item.node();
        self.roving.register(index, node);
        let activators = self.activators;
        activators.with(|all| all.insert(index, activate.clone()));
        cleanup(move || {
            activators.try_with(|all| all.remove(&index));
        });
        let lit = {
            let highlight = self.highlight.clone();
            computed(move || highlight.active() == Some(index))
        };
        let (focusing, blurring) = (self.roving.clone(), self.roving.clone());
        let owner = Owner::current();
        let row = color_transition(view())
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .gap(move || -> Length { px(sizes(None).gap).into() })
            .min_h(move || -> Length { px(sizes(None).control).into() })
            // 文字按整行高排版,内边距收到让单行正好是控件高度
            .py(move || -> Length {
                px(match current_size() {
                    Size::Default => 8.0,
                    Size::Compact => 5.0,
                })
                .into()
            })
            .px(move || -> Length { px(sizes(None).pad_control).into() })
            .rounded(radius(|r| r.item))
            .cursor_pointer()
            .label(label)
            .text_color(move || -> AdaptiveColor {
                let palette = palette();
                rgba(if selected.get() || lit.get() {
                    palette.foreground
                } else {
                    palette.muted_foreground
                })
                .into()
            })
            .on_press(move |_: &PressEvent| activate())
            // 指针按下也把焦点放到行上,方向键才接得上
            .on_press_down(move |_: &PressEvent| node.focus())
            .on_focus(move |_: &()| focusing.has_focus(index))
            .on_blur(move |_: &()| blurring.lost_focus(index, &owner))
            .child(mark(lit))
            .child(weighted_label(label, move || selected.get()));
        item.attach(row)
    }

    /// 合并的选中底色,`selected` 给出选中行的序号。
    fn merged<F: Fn() -> Vec<usize> + 'static>(&self, selected: F) -> impl IntoElement + use<F> {
        merge(self.items.clone(), selected)
            .styled(|p| p.active, || radii().merged)
            .layer()
    }
}

/// 两层文字叠在一格:看不见的 semibold 那层占宽,改字重不重排。
pub(crate) fn weighted_label(
    label: Prop<SharedString>,
    selected: impl Fn() -> bool + 'static,
) -> View {
    weighted_label_max(label, selected, None)
}

/// [`weighted_label`];给了 `max` 时文字最宽到它,超出省略。
pub(crate) fn weighted_label_max(
    label: Prop<SharedString>,
    selected: impl Fn() -> bool + 'static,
    max: Option<f32>,
) -> View {
    view()
        .grid()
        .min_w(px(0.0))
        .child(clipped(
            typed(text(label), TextRole::Body, Weight::SEMIBOLD)
                .col_start(1)
                .row_start(1)
                .invisible()
                .accessibility_elements_hidden(true),
            max,
        ))
        .child(clipped(
            typed(text(label), TextRole::Body, Weight::NORMAL)
                .col_start(1)
                .row_start(1)
                .font_variation_settings(move || {
                    let weight = if selected() {
                        Weight::SEMIBOLD
                    } else {
                        Weight::NORMAL
                    };
                    SharedString::from(format!(
                        "\"wght\" {}, \"opsz\" {}",
                        weight.wght, weight.opsz
                    ))
                }),
            max,
        ))
}

fn clipped<S: Styled>(text: S, max: Option<f32>) -> S {
    match max {
        Some(max) => text.truncate().max_w(px(max)),
        None => text,
    }
}

#[derive(Clone)]
struct CheckboxContext {
    rows: Rows,
    selected: Memo<Vec<SharedString>>,
    values: Stored<BTreeMap<usize, Prop<SharedString>>>,
    toggle: Rc<dyn Fn(SharedString)>,
}

/// The props of [`CheckboxGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxGroupProps {
    /// Controlled selection. Pair it with onValueChange.
    pub value: Prop<Option<Vec<SharedString>>>,
    /// Initial selection when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<Vec<SharedString>>,
    /// Size of every row. Without it, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
    /// Accessible name of the group.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// CheckboxItem rows.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`CheckboxGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxGroupEvent {
    /// The selection changed; values are in row order.
    #[args(value)]
    ValueChange(Vec<SharedString>),
}

/// A column of checkable rows whose selected backgrounds join when adjacent.
#[component]
pub fn CheckboxGroup(props: CheckboxGroupProps, cx: Scope<CheckboxGroupEvent>) -> impl IntoElement {
    let _ = scope_size(move || props.size.get());
    let own = signal(props.default_value.get_untracked());
    let selected = computed(move || props.value.get().unwrap_or_else(|| own.get()));
    let rows = rows();
    let values = stored(BTreeMap::<usize, Prop<SharedString>>::new());
    let toggle = move |value: SharedString| {
        let mut picked = selected.get_untracked();
        match picked.iter().position(|other| *other == value) {
            Some(at) => {
                picked.remove(at);
            }
            None => picked.push(value),
        }
        // 按行顺序排列,不属于任何行的值放在最后
        let order: Vec<SharedString> =
            values.with(|all| all.values().map(|value| value.get_untracked()).collect());
        picked.sort_by_key(|value| {
            order
                .iter()
                .position(|other| other == value)
                .unwrap_or(usize::MAX)
        });
        if props.value.get_untracked().is_none() {
            own.set(picked.clone());
        }
        cx.emit(CheckboxGroupEvent::ValueChange(picked));
    };
    provide_context(CheckboxContext {
        rows: rows.clone(),
        selected,
        values,
        toggle: Rc::new(toggle),
    });
    let selection = rows.merged(move || {
        let picked = selected.get();
        values.with(|all| {
            all.iter()
                .filter(|(_, value)| picked.contains(&value.get()))
                .map(|(&index, _)| index)
                .collect()
        })
    });
    rows.container(
        AccessibilityRole::Group,
        props.aria_label,
        selection,
        props.children,
    )
}

/// The props of [`CheckboxItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxItemProps {
    /// Stable, unique value of the row.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Row text and accessible name.
    #[prop(default)]
    pub label: Prop<SharedString>,
}

/// One row of a [`CheckboxGroup`].
#[component]
pub fn CheckboxItem(props: CheckboxItemProps) -> impl IntoElement {
    let context = use_context::<CheckboxContext>().expect("CheckboxItem 要放在 CheckboxGroup 里");
    let CheckboxContext {
        rows,
        selected: picked,
        values,
        toggle,
    } = context;
    let selected = computed(move || picked.with(|picked| picked.contains(&props.value.get())));
    let index = rows.roving.claim();
    values.with(|all| all.insert(index, props.value));
    cleanup(move || {
        values.try_with(|all| all.remove(&index));
    });
    let activate: Rc<dyn Fn()> = Rc::new(move || toggle(props.value.get_untracked()));
    let roving = rows.roving.clone();
    rows.row(index, selected, props.label, activate, |lit| {
        check_box(view(), current_size)
            .border_color(move || -> AdaptiveColor {
                let palette = palette();
                rgba(if selected.get() {
                    0
                } else if lit.get() {
                    faded(palette.foreground, 0.4)
                } else {
                    palette.border
                })
                .into()
            })
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .child(check_mark(move || selected.get(), || false, current_size))
    })
    .role(AccessibilityRole::Checkbox)
    .accessibility_state(move || AccessibilityState {
        checked: Some(if selected.get() {
            Checked::True
        } else {
            Checked::False
        }),
        ..AccessibilityState::default()
    })
    .on_key_down(move |event: &KeyEvent| {
        let target = match &*event.key {
            "ArrowDown" => roving.neighbor(index, 1),
            "ArrowUp" => roving.neighbor(index, -1),
            "Home" => roving.first(),
            "End" => roving.last(),
            _ => None,
        };
        if let Some(target) = target {
            roving.focus(target);
        }
    })
}
