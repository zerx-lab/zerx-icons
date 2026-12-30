//! 一组选项的位置登记,`Highlight`、`Indicator`、`Merge` 共用。
//!
//! 一个元素只能挂一个 ref 和一个 `on_layout`,所以同一组选项只建一个 `Group`,
//! 容器和选项上不要再另挂这两样。容器不要加边框,否则位置会差一个边框宽。

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::TransformKind;
use nsh_core::element::AnimationEnd;
use nsh_core::prelude::*;

use super::motion::{Tier, fade, travel};
use crate::theme::reduced_motion;

/// 相对容器左上角的矩形。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub(crate) fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }

    pub(crate) fn distance(&self, x: f32, y: f32) -> f32 {
        let dx = (self.x - x).max(x - self.x - self.width).max(0.0);
        let dy = (self.y - y).max(y - self.y - self.height).max(0.0);
        dx.hypot(dy)
    }

    pub(crate) fn union(self, other: Rect) -> Rect {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        Rect {
            x,
            y,
            width: (self.x + self.width).max(other.x + other.width) - x,
            height: (self.y + self.height).max(other.y + other.height) - y,
        }
    }
}

type Flag = Rc<dyn Fn() -> bool>;

#[derive(Clone)]
struct Entry {
    node: ElementRef,
    disabled: Flag,
    selected: Flag,
}

#[derive(Clone)]
pub struct Group {
    container: ElementRef,
    entries: Stored<BTreeMap<usize, Entry>>,
    pub(crate) rects: Signal<BTreeMap<usize, Rect>>,
    owner: Rc<Owner>,
}

/// 在持有整组选项的组件里调用。
pub fn group() -> Group {
    Group {
        container: element_ref(),
        entries: stored(BTreeMap::new()),
        rects: signal(BTreeMap::new()),
        owner: Rc::new(Owner::current()),
    }
}

impl Group {
    /// 登记一个选项。`index` 是它在组里的顺序(键盘移动和合并判断相邻都按它),
    /// 在渲染该选项的作用域里调用,作用域销毁时自动注销。
    pub fn item(
        &self,
        index: usize,
        disabled: impl Fn() -> bool + 'static,
        selected: impl Fn() -> bool + 'static,
    ) -> Item {
        let node = element_ref();
        let entry = Entry {
            node,
            disabled: Rc::new(disabled),
            selected: Rc::new(selected),
        };
        self.entries.with(|entries| entries.insert(index, entry.clone()));
        let (entries, rects) = (self.entries, self.rects);
        let at = Rc::new(Cell::new(index));
        let kept = entry;
        let held = at.clone();
        cleanup(move || {
            let index = held.get();
            // 这个序号可能已经登记给了别的项(重建的列表先建新项再销毁旧项)
            let own = entries.try_with(|entries| {
                let own = entries.get(&index).is_some_and(|entry| entry.node == node);
                if own {
                    entries.remove(&index);
                }
                own
            });
            if own != Some(false) && rects.try_get().is_some() {
                rects.update(|rects| {
                    rects.remove(&index);
                });
            }
        });
        Item {
            group: self.clone(),
            node,
            entry: kept,
            at,
        }
    }

    /// 挂到选项的直接容器上。
    pub fn attach<V: Interactive>(&self, view: V) -> V {
        let group = self.clone();
        view.element_ref(&self.container)
            .on_layout(move |_: &Bounds<Points>| group.measure())
    }

    pub fn rect(&self, index: usize) -> Option<Rect> {
        self.rects.with(|rects| rects.get(&index).copied())
    }

    pub(crate) fn disabled(&self, index: usize) -> bool {
        self.flag(index, |entry| entry.disabled.clone())
    }

    pub(crate) fn selected(&self, index: usize) -> bool {
        self.flag(index, |entry| entry.selected.clone())
    }

    // 先取出闭包再调用:闭包里可能回头读这个 group
    fn flag(&self, index: usize, pick: fn(&Entry) -> Flag) -> bool {
        self.entries
            .with(|entries| entries.get(&index).map(pick))
            .is_some_and(|flag| flag())
    }

    /// 重新量一遍。选项相对容器挪了位置,而选项和容器自己的尺寸都没变时调用。
    pub(crate) fn measure(&self) {
        let (container, entries, rects) = (self.container, self.entries, self.rects);
        self.owner.run(|| {
            spawn(async move {
                let Some(origin) = container.measure().await else {
                    return;
                };
                let nodes: Vec<(usize, ElementRef)> = entries.with(|entries| {
                    entries.iter().map(|(i, entry)| (*i, entry.node)).collect()
                });
                let mut next = BTreeMap::new();
                for (index, node) in nodes {
                    if let Some(at) = node.measure().await {
                        next.insert(
                            index,
                            Rect {
                                x: at.page.x.0 - origin.page.x.0,
                                y: at.page.y.0 - origin.page.y.0,
                                width: at.frame.size.width.0,
                                height: at.frame.size.height.0,
                            },
                        );
                    }
                }
                rects.set(next);
            });
        });
    }
}

pub struct Item {
    group: Group,
    node: ElementRef,
    entry: Entry,
    at: Rc<Cell<usize>>,
}

impl Item {
    /// 节点保留着、顺序变了时改登记的序号;位置由调用方随后让组重量。
    pub(crate) fn move_to(&self, index: usize) {
        let from = self.at.replace(index);
        if from == index {
            return;
        }
        let node = self.node;
        self.group.entries.with(|entries| {
            if entries.get(&from).is_some_and(|entry| entry.node == node) {
                entries.remove(&from);
            }
            entries.insert(index, self.entry.clone());
        });
    }

    /// [`Self::attach`] 挂上的引用,用来移焦点和测量。
    pub(crate) fn node(&self) -> ElementRef {
        self.node
    }

    /// 挂到选项自己的根元素上。
    pub fn attach<V: Interactive>(&self, view: V) -> V {
        let group = self.group.clone();
        view.element_ref(&self.node)
            .on_layout(move |_: &Bounds<Points>| group.measure())
    }
}

/// 一块跟着矩形走的绝对定位背景。
pub(crate) struct Follower {
    node: ElementRef,
    size: Signal<(f32, f32)>,
    x: AnimatedValue,
    y: AnimatedValue,
    opacity: AnimatedValue,
    shown: Cell<bool>,
}

impl Follower {
    pub(crate) fn new() -> Rc<Self> {
        Rc::new(Self {
            node: element_ref(),
            size: signal((0.0, 0.0)),
            x: animated_value(0.0),
            y: animated_value(0.0),
            opacity: animated_value(0.0),
            shown: Cell::new(false),
        })
    }

    /// 移到 `rect` 并淡入。`slide` 为 `None` 或还没显示时原地到位。
    /// 滑动时返回纵向弹簧的结束通知。
    pub(crate) fn go(&self, rect: Rect, slide: Option<Tier>) -> Option<AnimationEnd> {
        let slide = slide.filter(|_| self.shown.get() && !reduced_motion());
        let end = match slide {
            Some(tier) => {
                travel(&self.x, rect.x, tier);
                Some(self.y.spring(rect.y, tier.spring()))
            }
            None => {
                self.x.set(rect.x);
                self.y.set(rect.y);
                None
            }
        };
        // 尺寸没法绑动画值,用只作用于本元素的 layout animation,它从画出的尺寸接着走。
        // 只在目标尺寸变了时发:否则同一次提交里兄弟节点的变化也会被带上动画。
        let size = (rect.width, rect.height);
        if size != self.size.get_untracked() {
            if let Some(tier) = slide {
                self.node.animate_layout(tier.layout());
            }
            self.size.set(size);
        }
        if !self.shown.replace(true) {
            fade(&self.opacity, 1.0, Tier::Fast);
        }
        end
    }

    pub(crate) fn hide(&self) -> Option<AnimationEnd> {
        self.shown
            .replace(false)
            .then(|| fade(&self.opacity, 0.0, Tier::Fast))
    }

    /// 不滑过去:在目标处重新淡入。
    pub(crate) fn jump(&self, rect: Rect) {
        self.opacity.set(0.0);
        self.shown.set(false);
        self.go(rect, None);
    }

    /// 要放在选项之前,才会画在它们下面。颜色和圆角由调用方加。
    pub(crate) fn view(&self) -> View {
        let size = self.size;
        view()
            .element_ref(&self.node)
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .w(move || -> Length { px(size.get().0).into() })
            .h(move || -> Length { px(size.get().1).into() })
            .pointer_events(PointerEvents::None)
            .bind_opacity(&self.opacity)
            .bind_transform(TransformKind::TranslateX, &self.x)
            .bind_transform(TransformKind::TranslateY, &self.y)
    }
}
