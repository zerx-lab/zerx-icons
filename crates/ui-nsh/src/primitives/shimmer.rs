//! 文字扫光:底色文字上叠一份亮色文字,移动的渐变遮罩只露出一条亮带。
//! 减少动态效果时是静止的次要色文字。

use nsh_core::element::{Animation, Timing};
use nsh_core::prelude::*;

use super::motion::timed;
use crate::theme::{color, reduced_motion};
use crate::tokens;

/// 亮带半宽占文字宽度的 45%。
const BAND: f32 = 0.45;

/// 给 `content` 画出的文字加扫光。会调用两次,两份要一样宽。
pub fn shimmer<V: Styled + IntoElement + 'static>(
    content: impl Fn() -> V + 'static,
) -> impl IntoElement {
    let width = signal(0.0_f32);
    let base = content().text_color(move || -> AdaptiveColor {
        if reduced_motion() {
            color(|p| p.muted_foreground)()
        } else {
            color(|p| p.shimmer_base)()
        }
    });
    let sweeping = computed(move || !reduced_motion() && width.get() > 0.0);
    view()
        .relative()
        .on_layout(move |bounds: &Bounds<Points>| {
            let next = bounds.size.width.0;
            if width.get_untracked() != next {
                width.set(next);
            }
        })
        .child(base)
        .child(when(
            move || sweeping.get(),
            move || {
                let offset = animated_value(0.0);
                let counter = animated_value(0.0);
                effect(move || {
                    let width = width.get();
                    let (ms, easing) = timed(tokens::Timing::LOOP_SHIMMER);
                    let timing = Timing::new(ms, easing);
                    offset.stop();
                    counter.stop();
                    offset.set(width);
                    counter.set(-width);
                    Animation::parallel([
                        Animation::timing(&offset, -width, timing),
                        Animation::timing(&counter, width, timing),
                    ])
                    .looped(None)
                    .start();
                });
                view()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .mask_linear(
                        deg(90.0),
                        vec![
                            ColorStop::from((transparent_black(), relative(0.5 - BAND))),
                            ColorStop::from((black(), relative(0.5))),
                            ColorStop::from((transparent_black(), relative(0.5 + BAND))),
                        ],
                    )
                    .bind_translate_x(&offset)
                    .child(
                        view()
                            .bind_translate_x(&counter)
                            .child(content().text_color(color(|p| p.shimmer_highlight))),
                    )
            },
        ))
}
