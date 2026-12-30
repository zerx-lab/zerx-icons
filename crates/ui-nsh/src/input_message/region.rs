//! 输入框里开合的区域(队列、附件、建议),以及带退场条目的列表。

use std::rc::Rc;

use nsh_core::element::{Style, StyleRefinement};
use nsh_core::prelude::*;

use crate::primitives::{LayoutItem, Tier, fade, leave};
use crate::theme::reduced_motion;

/// 高度在 0 和内容高度间走的区域。打开时淡入;`fade_out` 时收起也淡出。
/// 收起播完后整个卸下(不占外层的 flex 间距);首次挂载就开着时不播。
/// `frame` 给外层盒子加样式。
pub(super) fn region<E: IntoElement + 'static>(
    open: impl Fn() -> bool + 'static,
    fade_out: bool,
    frame: impl Fn(View) -> View + 'static,
    content: impl Fn() -> E + 'static,
) -> impl IntoElement {
    let open = computed(open);
    let initial = open.get_untracked();
    let mounted = signal(initial);
    // `None`:首次挂载还没量到,让它自己撑开
    let height = signal(None::<f32>);
    let measured = signal(0.0_f32);
    let outer = element_ref();
    let opacity = Rc::new(animated_value(if initial { 1.0 } else { 0.0 }));
    // 不淡出时靠它计收起的时间
    let closing = Rc::new(animated_value(0.0));
    let resize = move |to: f32| {
        if height.get_untracked() != Some(to) {
            if height.get_untracked().is_some() && !reduced_motion() {
                outer.animate_layout(Tier::Moderate.layout());
            }
            height.set(Some(to));
        }
    };
    effect({
        let (opacity, closing) = (opacity.clone(), closing.clone());
        let shown = std::cell::Cell::new(initial);
        move || {
            let next = open.get();
            untracked(|| {
                if shown.replace(next) == next {
                    return;
                }
                if next {
                    closing.set(1.0);
                    if mounted.get_untracked() {
                        resize(measured.get_untracked());
                    } else {
                        height.set(Some(0.0));
                        opacity.set(0.0);
                        mounted.set(true);
                    }
                    fade(&opacity, 1.0, Tier::Moderate);
                } else {
                    resize(0.0);
                    if fade_out {
                        fade(&opacity, 0.0, Tier::Moderate);
                    }
                    closing.set(1.0);
                    let end = leave(&closing, 0.0, Tier::Moderate);
                    spawn(async move {
                        // 中途重新打开时返回 false,保持挂载
                        if end.await && !open.get_untracked() {
                            mounted.set(false);
                            height.set(None);
                        }
                    });
                }
            });
        }
    });
    let frame = Rc::new(frame);
    let content = Rc::new(content);
    when(mounted, move || {
        let content = content.clone();
        let opacity = opacity.clone();
        frame(view())
            .element_ref(&outer)
            .flex_shrink_0()
            .overflow_hidden()
            .accessibility_elements_hidden(move || !open.get())
            .pointer_events(move || {
                if open.get() {
                    PointerEvents::Auto
                } else {
                    PointerEvents::None
                }
            })
            .state_inline_style(move || match height.get() {
                Some(height) => Style::from(StyleRefinement::default().h(px(height))),
                None => Style::default(),
            })
            .child(
                view()
                    .flex_shrink_0()
                    .bind_opacity(&*opacity)
                    .on_layout(move |bounds: &Bounds<Points>| {
                        let next = bounds.size.height.0;
                        measured.set(next);
                        if open.get_untracked() {
                            resize(next);
                        }
                    })
                    .child(content()),
            )
    })
}

/// 列表里的一项;`leaving` 的项停在原处淡出,播完才删。
#[derive(Clone, PartialEq)]
pub(super) struct Shown<T> {
    pub key: SharedString,
    pub item: T,
    pub leaving: bool,
}

/// `source` 的内容,删掉的项保留到 [`Exiting::exited`]。
pub(super) struct Exiting<T: 'static> {
    pub entries: Signal<Vec<Shown<T>>>,
}

impl<T> Clone for Exiting<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Exiting<T> {}

impl<T: Clone + PartialEq + 'static> Exiting<T> {
    pub(super) fn new(source: impl Fn() -> Vec<(SharedString, T)> + 'static) -> Self {
        let entries = signal(Vec::<Shown<T>>::new());
        effect(move || {
            let next = source();
            untracked(|| {
                let merged = entries.with_untracked(|old| merge(old, next));
                if entries.with_untracked(|old| *old != merged) {
                    entries.set(merged);
                }
            });
        });
        Self { entries }
    }

    /// 喂给 [`crate::primitives::layout`] 的条目。
    pub(super) fn items(self) -> Vec<LayoutItem> {
        self.entries.with(|entries| {
            entries
                .iter()
                .map(|entry| LayoutItem {
                    key: entry.key.clone(),
                    leaving: entry.leaving,
                })
                .collect()
        })
    }

    pub(super) fn get(self, key: &str) -> Option<Shown<T>> {
        self.entries
            .with(|entries| entries.iter().find(|entry| *entry.key == *key).cloned())
    }

    pub(super) fn exited(self, key: &str) {
        self.entries
            .update(|entries| entries.retain(|entry| !(entry.leaving && *entry.key == *key)));
    }
}

/// `next` 之外的旧项标成退场,留在原来的位置。
fn merge<T: Clone>(old: &[Shown<T>], next: Vec<(SharedString, T)>) -> Vec<Shown<T>> {
    let mut merged: Vec<Shown<T>> = next
        .into_iter()
        .map(|(key, item)| Shown {
            key,
            item,
            leaving: false,
        })
        .collect();
    for (at, entry) in old.iter().enumerate() {
        if !merged.iter().any(|kept| kept.key == entry.key) {
            let at = at.min(merged.len());
            merged.insert(
                at,
                Shown {
                    leaving: true,
                    ..entry.clone()
                },
            );
        }
    }
    merged
}
