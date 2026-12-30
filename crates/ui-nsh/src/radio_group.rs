//! 单选组。手感记录见 `components/radio-group/craft.md`。
//!
//! 行组与 `CheckboxGroup` 共用;焦点环要跟着行走,`nsh_base` 的 radio 不报告焦点,所以行是自己的视图:
//! 整组一个 Tab 停靠点,方向键移动并选中。

use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::element::layout_rtl;
use nsh_core::prelude::*;
use nsh_core::{Checked, TransformKind};

use crate::checkbox_group::{Rows, rows};
use crate::field::faded;
use crate::primitives::{IndicatorShape, Tier, color_transition, fade, indicator};
use crate::theme::{
    Size, color, current_size, palette, radius, reduced_motion, scope_size,
};

#[cfg(test)]
mod tests;

/// 圆圈与圆点的直径。
fn diameters(size: Size) -> (f32, f32) {
    match size {
        Size::Default => (16.0, 8.0),
        Size::Compact => (14.0, 7.0),
    }
}

#[derive(Clone)]
struct RadioContext {
    rows: Rows,
    selected: Memo<SharedString>,
    values: Stored<BTreeMap<usize, Prop<SharedString>>>,
    /// 行增减时变化;`values` 不是响应式的,读它的计算要订阅这个。
    revision: Signal<usize>,
    pick: Rc<dyn Fn(SharedString)>,
}

/// The props of [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupProps {
    /// Controlled value. Pair it with onValueChange.
    pub value: Prop<Option<SharedString>>,
    /// Initial value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Size of every row. Without it, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
    /// Accessible name of the group.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// RadioItem rows.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioGroupEvent {
    /// Another row was chosen.
    #[args(value)]
    ValueChange(SharedString),
}

/// A column of exclusive rows with one selected background gliding between them.
#[component]
pub fn RadioGroup(props: RadioGroupProps, cx: Scope<RadioGroupEvent>) -> impl IntoElement {
    let _ = scope_size(move || props.size.get());
    let own = signal(props.default_value.get_untracked());
    let selected = computed(move || props.value.get().unwrap_or_else(|| own.get()));
    let rows = rows();
    let values = stored(BTreeMap::<usize, Prop<SharedString>>::new());
    let pick = move |value: SharedString| {
        if selected.get_untracked() == value {
            return;
        }
        if props.value.get_untracked().is_none() {
            own.set(value.clone());
        }
        cx.emit(RadioGroupEvent::ValueChange(value));
    };
    let revision = signal(0_usize);
    provide_context(RadioContext {
        rows: rows.clone(),
        selected,
        values,
        revision,
        pick: Rc::new(pick),
    });
    let pill = indicator(
        rows.items.clone(),
        move || {
            let value = selected.get();
            values.with(|all| {
                all.iter()
                    .find(|(_, other)| other.get() == value)
                    .map(|(&index, _)| index)
            })
        },
        IndicatorShape::Fill,
    );
    rows.container(
        AccessibilityRole::Radiogroup,
        props.aria_label,
        pill.follower_view()
            .bg(color(|p| p.active))
            .rounded(radius(|r| r.item)),
        props.children,
    )
}

/// The props of [`RadioItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioItemProps {
    /// Value the group takes when this row is chosen.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Row text and accessible name.
    #[prop(default)]
    pub label: Prop<SharedString>,
}

/// 圆点:选中时从 0.3 放大淡入,离开时缩回;挂载时不播。
fn dot(selected: Memo<bool>) -> View {
    let initial = selected.get_untracked();
    let opacity = animated_value(if initial { 1.0 } else { 0.0 });
    let scale = animated_value(if initial || reduced_motion() {
        1.0
    } else {
        0.3
    });
    effect(move || {
        let on = selected.get();
        untracked(|| {
            fade(&opacity, if on { 1.0 } else { 0.0 }, Tier::Fast);
            if reduced_motion() {
                scale.set(1.0);
            } else {
                fade(&scale, if on { 1.0 } else { 0.3 }, Tier::Fast);
            }
        });
    });
    view()
        .w(move || -> Length { px(diameters(current_size()).1).into() })
        .h(move || -> Length { px(diameters(current_size()).1).into() })
        .rounded_full()
        .bg(color(|p| p.foreground))
        .bind_opacity(&opacity)
        .bind_transform(TransformKind::Scale, &scale)
}

/// One row of a [`RadioGroup`].
#[component]
pub fn RadioItem(props: RadioItemProps) -> impl IntoElement {
    let RadioContext {
        rows,
        selected: value,
        values,
        revision,
        pick,
    } = use_context::<RadioContext>().expect("RadioItem 要放在 RadioGroup 里");
    let selected = computed(move || value.get() == props.value.get());
    let index = rows.roving.claim();
    values.with(|all| all.insert(index, props.value));
    revision.update(|n| *n += 1);
    cleanup(move || {
        values.try_with(|all| all.remove(&index));
        if revision.try_get().is_some() {
            revision.update(|n| *n += 1);
        }
    });
    // 一个 Tab 停靠点:选中的行,没有匹配时是第一行
    let tab_stop = computed(move || {
        let current = value.get();
        revision.get();
        selected.get()
            || values.with(|all| {
                all.keys().next() == Some(&index)
                    && !all.values().any(|other| other.get() == current)
            })
    });
    let activate: Rc<dyn Fn()> = Rc::new({
        let pick = pick.clone();
        move || pick(props.value.get_untracked())
    });
    let roving = rows.roving.clone();
    rows.row(index, selected, props.label, activate, |lit| {
        color_transition(view())
            .w(move || -> Length { px(diameters(current_size()).0).into() })
            .h(move || -> Length { px(diameters(current_size()).0).into() })
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .rounded_full()
            .border(px(1.5))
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
            .child(dot(selected))
    })
    .role(AccessibilityRole::Radio)
    .accessibility_state(move || AccessibilityState {
        checked: Some(if selected.get() {
            Checked::True
        } else {
            Checked::False
        }),
        ..AccessibilityState::default()
    })
    .focusable(move || tab_stop.get())
    .on_key_down(move |event: &KeyEvent| {
        let (back, forward) = if layout_rtl() {
            ("ArrowRight", "ArrowLeft")
        } else {
            ("ArrowLeft", "ArrowRight")
        };
        let target = match &*event.key {
            "ArrowDown" => roving.neighbor(index, 1),
            "ArrowUp" => roving.neighbor(index, -1),
            key if key == forward => roving.neighbor(index, 1),
            key if key == back => roving.neighbor(index, -1),
            "Home" => roving.first(),
            "End" => roving.last(),
            _ => None,
        };
        let Some(target) = target else {
            return;
        };
        roving.focus(target);
        if let Some(next) = values.with(|all| all.get(&target).copied()) {
            pick(next.get_untracked());
        }
    })
}
