//! 展开到量出的高度。只有自身开合时播放,内容高度变化直接跟上。
//! 收起后焦点和读屏都到不了:[`collapse`] 卸载内容,[`collapse_kept`] 隐藏内容。

use std::rc::Rc;

use nsh_core::prelude::*;

use super::motion::{Tier, fade};
use crate::theme::reduced_motion;

pub fn collapse<E: IntoElement + 'static>(
    open: impl Fn() -> bool + 'static,
    content: impl Fn() -> E + 'static,
) -> impl IntoElement {
    folding(Tier::Moderate, false, open, content)
}

/// 同 [`collapse`],高度按 `tier` 档;内容一直挂载(内部状态保留),收起播完后隐藏。
pub fn collapse_kept<E: IntoElement + 'static>(
    tier: Tier,
    open: impl Fn() -> bool + 'static,
    content: impl Fn() -> E + 'static,
) -> impl IntoElement {
    folding(tier, true, open, content)
}

fn folding<E: IntoElement + 'static>(
    tier: Tier,
    keep: bool,
    open: impl Fn() -> bool + 'static,
    content: impl Fn() -> E + 'static,
) -> impl IntoElement {
    let outer = element_ref();
    let height = signal(None::<f32>);
    let open = computed(open);
    let initial = open.get_untracked();
    let mounted = signal(initial || keep);
    let hidden = signal(keep && !initial);
    let shown = signal(initial);
    let opacity = Rc::new(animated_value(if initial { 1.0 } else { 0.0 }));
    effect({
        let opacity = opacity.clone();
        move || {
            let next = open.get();
            untracked(|| {
                if next == shown.get_untracked() {
                    return;
                }
                if next {
                    // 先取消隐藏,才量得到高度
                    hidden.set(false);
                }
                if !reduced_motion() {
                    outer.animate_layout(tier.layout());
                }
                shown.set(next);
                if next {
                    mounted.set(true);
                    opacity.set(1.0);
                } else {
                    let end = fade(&opacity, 0.0, Tier::Fast);
                    spawn(async move {
                        // 淡出中途又打开时返回 false,保持原样
                        if end.await {
                            if keep {
                                hidden.set(true);
                            } else {
                                mounted.set(false);
                            }
                        }
                    });
                }
            });
        }
    });
    view()
        .element_ref(&outer)
        .overflow_hidden()
        .accessibility_elements_hidden(move || !open.get())
        .pointer_events(move || {
            if open.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        })
        .h(move || -> Length {
            if !shown.get() {
                px(0.0).into()
            } else {
                match height.get() {
                    Some(height) => px(height).into(),
                    None => auto().into(),
                }
            }
        })
        .child(when(mounted, move || {
            view()
                .flex_shrink_0()
                .style_when(move || hidden.get(), |style| style.hidden())
                .bind_opacity(&*opacity)
                .on_layout(move |bounds: &Bounds<Points>| {
                    // 隐藏时量到的是 0,留着上次的高度
                    if !keep || bounds.size.height.0 > 0.0 {
                        height.set(Some(bounds.size.height.0));
                    }
                })
                .child(content())
        }))
}
