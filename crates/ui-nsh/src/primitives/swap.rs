//! 两份内容叠在同一个格子里交叉淡化,容器取两者中较大的尺寸,切换时不跳动。

use nsh_core::prelude::*;

use super::motion::{Tier, fade};

/// `second` 为 `true` 时显示后一份。
pub fn swap(
    second: impl Fn() -> bool + 'static,
    first: impl IntoElement,
    other: impl IntoElement,
) -> impl IntoElement {
    let shown = computed(second);
    let initial = shown.get_untracked();
    let first_opacity = animated_value(if initial { 0.0 } else { 1.0 });
    let other_opacity = animated_value(if initial { 1.0 } else { 0.0 });
    let layer = |visible_when: bool| {
        view()
            .col_start(1)
            .row_start(1)
            .items_center()
            .justify_center()
            .pointer_events(move || {
                if shown.get() == visible_when {
                    PointerEvents::Auto
                } else {
                    PointerEvents::None
                }
            })
    };
    let layers = view()
        .grid()
        .child(layer(false).bind_opacity(&first_opacity).child(first))
        .child(layer(true).bind_opacity(&other_opacity).child(other));
    effect(move || {
        let second = shown.get();
        fade(&first_opacity, if second { 0.0 } else { 1.0 }, Tier::Fast);
        fade(&other_opacity, if second { 1.0 } else { 0.0 }, Tier::Fast);
    });
    layers
}
