//! `Layout`:条目增删、重排时其余项滑到新位置。行为见 `docs/component-design.md`。
//!
//! 位移用绑定到 translate 的 `AnimatedValue` 做 FLIP,没用 `animate_layout`:
//! 后者连尺寸一起动、不保证接续速度,也分不出位移是不是重排引起的。

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use nsh_core::element::{AnimatedValue, Renderer, Style, StyleRefinement, watch_measure};
use nsh_core::prelude::*;
use nsh_core::{PointerEvents, TouchEvent, TouchPhase};

use super::drag::{Grabbed, SpringSpeed, spring_of};
use super::motion::{Tier, fade};
use crate::theme::reduced_motion;

/// 一个条目。`key` 保持稳定;`leaving` 让它立即让出位置并在原处淡出。
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct LayoutItem {
    pub key: SharedString,
    #[prop(default)]
    pub leaving: bool,
}

impl LayoutItem {
    pub fn new(key: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            leaving: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum LayoutChange {
    /// `leaving` 的条目淡出完毕,可以从数据里删掉了。
    #[args(key)]
    Exit(SharedString),
}

#[derive(Clone, PartialEq, Props)]
pub struct LayoutProps {
    pub items: Prop<Vec<LayoutItem>>,
    #[prop(default)]
    pub spring: Prop<SpringSpeed>,
    /// 按 key 画条目。
    pub render: Prop<Option<Renderer<SharedString>>>,
}

/// 拖动排序:`index` 处的项偏移了 `offset`,返回它应在的位置。
///
/// `extents` 是各项按当前顺序的 `(起点, 长度)`;`delta` 是指针这一步的移动,
/// 只沿这个方向判断:前缘越过相邻项中线才换位,避免来回跳。
pub fn reorder_index(extents: &[(f32, f32)], index: usize, offset: f32, delta: f32) -> usize {
    let Some(&(start, length)) = extents.get(index) else {
        return index;
    };
    let middle = |(start, length): (f32, f32)| start + length / 2.0;
    let mut at = index;
    if delta > 0.0 {
        let edge = start + length + offset;
        while extents.get(at + 1).is_some_and(|&next| edge > middle(next)) {
            at += 1;
        }
    } else if delta < 0.0 {
        let edge = start + offset;
        while at > 0 && edge < middle(extents[at - 1]) {
            at -= 1;
        }
    }
    at
}

#[derive(Default)]
struct Shared {
    /// 条目的集合或顺序变了、还没提交完的次数;大于 0 时的位移才播动画。
    /// 用计数:上一次提交的收尾可能晚于下一次变化,不能把后者的标记清掉。
    changing: Cell<u32>,
    /// 条目绑定的执行次数,第一次创建的行不淡入。
    runs: Cell<u32>,
    items: RefCell<Vec<LayoutItem>>,
    /// 各行在容器里的布局位置。
    frames: RefCell<HashMap<SharedString, Bounds<Points>>>,
    #[cfg(test)]
    values: RefCell<HashMap<SharedString, [AnimatedValue; 3]>>,
}

/// `Layout` 的 ref 方法。
pub struct LayoutApi {
    shared: Rc<Shared>,
}

#[methods]
impl LayoutApi {
    /// 拖动排序用:`key` 偏移 `offset`、指针移动 `delta` 时,它在未离场条目中应处的位置。
    /// 有条目还没布局好时返回 `None`。见 [`reorder_index`]。
    pub fn reorder_index(
        &self,
        key: String,
        offset: f32,
        delta: f32,
        horizontal: bool,
    ) -> Option<u32> {
        let frames = self.shared.frames.borrow();
        let items = self.shared.items.borrow();
        let mut index = None;
        let mut extents = Vec::with_capacity(items.len());
        for item in items.iter().filter(|item| !item.leaving) {
            let frame = frames.get(&item.key)?;
            if *item.key == *key {
                index = Some(extents.len());
            }
            extents.push(if horizontal {
                (frame.origin.x.0, frame.size.width.0)
            } else {
                (frame.origin.y.0, frame.size.height.0)
            });
        }
        u32::try_from(reorder_index(&extents, index?, offset, delta)).ok()
    }
}

#[cfg(test)]
impl LayoutApi {
    /// `[translate_x, translate_y, opacity]`
    fn values(&self, key: &str) -> Option<[AnimatedValue; 3]> {
        self.shared.values.borrow().get(key).copied()
    }
}

/// 一行的位移:画出的偏移是 `value + offset`,目标恒为 0。
/// 布局变化记进 `offset`,正在跑的弹簧因此能带着速度接着走。
struct Slide {
    x: AnimatedValue,
    y: AnimatedValue,
    offset: Cell<(f32, f32)>,
}

impl Slide {
    fn shift(&self, x: f32, y: f32) {
        let (ox, oy) = self.offset.get();
        self.offset.set((ox + x, oy + y));
        self.x.set_offset(ox + x);
        self.y.set_offset(oy + y);
    }

    fn settle(&self, speed: SpringSpeed) {
        let (ox, oy) = self.offset.get();
        let spring = spring_of(speed.token(), None);
        self.x.spring(-ox, spring);
        self.y.spring(-oy, spring);
    }

    fn stop(&self) {
        self.x.stop();
        self.y.stop();
    }
}

fn row(
    shared: Rc<Shared>,
    props: &LayoutProps,
    cx: Scope<LayoutChange>,
    item: ReadSignal<LayoutItem>,
) -> impl IntoElement + use<> {
    let key = item.with_untracked(|item| item.key.clone());
    let speed = props.spring;
    let content = props
        .render
        .get_untracked()
        .map(|render| render.render(key.clone(), key.clone()));

    let node = element_ref();
    let slide = Rc::new(Slide {
        x: animated_value(0.0),
        y: animated_value(0.0),
        offset: Cell::default(),
    });
    let enters = shared.runs.get() > 1 && !item.with_untracked(|item| item.leaving);
    let opacity = animated_value(if enters { 0.0 } else { 1.0 });
    if enters {
        fade(&opacity, 1.0, Tier::Fast);
    }
    #[cfg(test)]
    shared
        .values
        .borrow_mut()
        .insert(key.clone(), [slide.x, slide.y, opacity]);

    let leaving = computed(move || item.with(|item| item.leaving));
    // 离场时钉住的布局位置
    let frozen = signal(None::<Bounds<Points>>);
    let last = Rc::new(Cell::new(None::<Bounds<Points>>));

    // 被拖的行:按下的手指正是 `Drag` 抓着的那根
    let grabbed = global::<Grabbed>();
    let touching = signal(None::<u32>);
    let held = computed(move || {
        let touch = touching.get();
        touch.is_some() && grabbed.get().touch == touch
    });
    let grabbed_at = signal(0_u64);

    watch_measure(move || node.node(), {
        let (shared, slide, last, key) = (shared.clone(), slide.clone(), last.clone(), key.clone());
        move |m, _| {
            let now = m.frame;
            shared.frames.borrow_mut().insert(key.clone(), now);
            let Some(previous) = last.replace(Some(now)) else {
                return;
            };
            if previous.origin == now.origin {
                return;
            }
            let (x, y) = (
                previous.origin.x.0 - now.origin.x.0,
                previous.origin.y.0 - now.origin.y.0,
            );
            if frozen.get_untracked().is_some() {
                slide.shift(x, y);
            } else if shared.changing.get() > 0 && !held.get_untracked() && !reduced_motion() {
                slide.shift(x, y);
                slide.settle(speed.get_untracked());
            }
        }
    });

    effect({
        let (slide, last, key) = (slide.clone(), last.clone(), key.clone());
        move || {
            if leaving.get() {
                // 停在画出的位置淡出
                slide.stop();
                frozen.set(Some(last.get().unwrap_or_default()));
                let fade = fade(&opacity, 0.0, Tier::Fast);
                let key = key.clone();
                spawn(async move {
                    if fade.await && leaving.get_untracked() {
                        cx.emit(LayoutChange::Exit(key));
                    }
                });
            } else if frozen.get_untracked().is_some() {
                frozen.set(None);
                fade(&opacity, 1.0, Tier::Fast);
            }
        }
    });

    effect({
        let slide = slide.clone();
        let was = Cell::new(false);
        move || {
            let held = held.get();
            if held {
                slide.stop();
                grabbed_at.set(grabbed.get_untracked().seq);
            } else if was.get() {
                // 抓住时停下的位移,松手后走完
                slide.settle(speed.get_untracked());
            }
            was.set(held);
        }
    });

    cleanup(move || {
        shared.frames.borrow_mut().remove(&key);
        #[cfg(test)]
        shared.values.borrow_mut().remove(&key);
    });

    view()
        .element_ref(&node)
        .bind_translate_x(&slide.x)
        .bind_translate_y(&slide.y)
        .bind_opacity(&opacity)
        // 最近拖过的行画在上面
        .z_index(move || i32::from(grabbed_at.get() != 0 && grabbed_at.get() == grabbed.get().seq))
        .pointer_events(move || {
            if leaving.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .accessibility_elements_hidden(move || leaving.get())
        .state_inline_style(move || {
            frozen.get().map_or_else(Style::default, |f| {
                Style::from(
                    StyleRefinement::default()
                        .absolute()
                        .left(f.origin.x)
                        .top(f.origin.y)
                        .w(f.size.width)
                        .h(f.size.height),
                )
            })
        })
        .on_touch(move |e: &TouchEvent| {
            let Some(point) = e.points.iter().find(|p| p.changed) else {
                return;
            };
            match e.phase {
                TouchPhase::Start => touching.set(Some(point.id)),
                TouchPhase::End | TouchPhase::Cancel => {
                    if touching.get_untracked() == Some(point.id) {
                        touching.set(None);
                    }
                }
                TouchPhase::Move => {}
            }
        })
        .children(content)
}

/// 条目的容器。排列方向、间距等样式加在它上面。
#[component(methods = LayoutApi)]
pub fn Layout(props: LayoutProps, cx: Scope<LayoutChange>) -> impl IntoElement {
    let shared = Rc::new(Shared::default());
    let root = element_ref();
    let owner = Owner::current();
    cx.methods(LayoutApi {
        shared: shared.clone(),
    });
    let rows = shared.clone();
    let items = props.items;
    view().element_ref(&root).child(each(
        move || {
            let next = items.get();
            shared.runs.set(shared.runs.get().saturating_add(1));
            if *shared.items.borrow() != next {
                shared.items.borrow_mut().clone_from(&next);
                shared.changing.set(shared.changing.get() + 1);
                let shared = shared.clone();
                // 提交完成后减掉:之后的位移(缩放、滚动、内容变高)直接到位
                owner.run(|| {
                    spawn(async move {
                        root.measure().await;
                        shared.changing.set(shared.changing.get() - 1);
                    })
                });
            }
            next
        },
        |item: &LayoutItem| item.key.clone(),
        move |item, _| row(rows.clone(), &props, cx, item),
    ))
}

#[cfg(test)]
mod tests;
