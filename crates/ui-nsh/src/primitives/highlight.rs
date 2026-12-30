//! 整组共用的悬停高亮,指针和键盘用同一个。
//!
//! 按下事件只派发给最内层能按的元素(nsh-core `core/measure.rs` 的 `press_target`),
//! 所以容器的 `on_press` 只会收到点在缝隙或不可按元素上的点击;鼠标事件的
//! `position` 按每个监听元素各自的坐标给出(web 端 `nsh.js` 的 `mouseMoved`)。

use std::cell::Cell;
use std::rc::Rc;

use nsh_core::prelude::*;

use super::group::{Follower, Group, Rect};
use super::motion::Tier;
use crate::theme::{color, radius};

/// 项间缝隙不超过这个值时高亮保持。
const GAP: f32 = 4.0;

#[derive(Clone)]
pub struct Highlight {
    group: Group,
    active: Signal<Option<usize>>,
    keyboard: Signal<bool>,
    /// 指针能否点亮已选中的项。
    over_selected: Signal<bool>,
    /// 高亮不横穿选中项。
    no_crossing: Signal<bool>,
    follower: Rc<Follower>,
    pointer: Stored<Pointer>,
}

#[derive(Default)]
struct Pointer {
    /// 指针在容器里的位置。
    at: Option<(f32, f32)>,
    /// 上一次见到的滚动偏移。
    offset: (f32, f32),
}

pub fn highlight(group: Group) -> Highlight {
    let active = signal(None::<usize>);
    let keyboard = signal(false);
    let over_selected = signal(false);
    let no_crossing = signal(false);
    let follower = Follower::new();
    let previous = Cell::new(None::<usize>);
    effect({
        let (group, follower) = (group.clone(), follower.clone());
        move || {
            let index = active.get().filter(|&index| {
                !group.disabled(index)
                    && (keyboard.get() || over_selected.get() || !group.selected(index))
            });
            let target = index.and_then(|index| group.rect(index).map(|rect| (index, rect)));
            untracked(|| match target {
                Some((index, rect)) => {
                    // 同一项的位置变化来自布局,直接到位;换项才滑
                    let from = previous.replace(Some(index)).filter(|&from| from != index);
                    let crossed = no_crossing.get_untracked()
                        && from.is_some_and(|from| {
                            (from.min(index) + 1..from.max(index)).any(|i| group.selected(i))
                        });
                    if crossed {
                        follower.jump(rect);
                    } else {
                        follower.go(rect, from.map(|_| Tier::Fast));
                    }
                }
                None => {
                    previous.set(None);
                    follower.hide();
                }
            });
        }
    });
    Highlight {
        group,
        active,
        keyboard,
        over_selected,
        no_crossing,
        follower,
        pointer: stored(Pointer::default()),
    }
}

impl Highlight {
    /// 当前亮着的项。
    pub fn active(&self) -> Option<usize> {
        self.active.get()
    }

    /// 亮着的项是键盘移过去的(指针碰过就不是了)。
    pub(crate) fn by_keyboard(&self) -> bool {
        self.keyboard.get()
    }

    /// 键盘移动高亮;已选中的项也能被键盘点亮。
    pub fn set(&self, index: Option<usize>) {
        self.keyboard.set(true);
        self.active.set(index);
    }

    /// 键盘焦点离开 `index`:高亮还是键盘点亮的这一项、指针也不在组里时熄灭。
    /// 焦点移到组里另一项时,调用方延后一帧调用,高亮已经换过去,这里什么也不做。
    pub(crate) fn unfocus(&self, index: usize) {
        if self.keyboard.get_untracked()
            && self.active.get_untracked() == Some(index)
            && self.pointer.with(|pointer| pointer.at.is_none())
        {
            self.active.set(None);
        }
    }

    /// 收起底色;下一次点亮在原处淡入,不从上一项滑过来。
    pub(crate) fn lift(&self) {
        self.follower.hide();
    }

    /// 指针也能点亮已选中的项(菜单:在选中背景上再叠一层悬停色)。默认不亮。
    pub fn over_selected(self) -> Self {
        self.over_selected.set(true);
        self
    }

    /// 两项之间隔着选中项时不滑过它,在目标处重新淡入(标签页)。
    pub fn no_crossing(self) -> Self {
        self.no_crossing.set(true);
        self
    }

    /// 跟着高亮项走的那一块,颜色和圆角由调用方加。
    pub(crate) fn follower_view(&self) -> View {
        self.follower.view()
    }

    pub fn layer(&self) -> impl IntoElement + use<> {
        self.follower
            .view()
            .bg(color(|p| p.hover))
            .rounded(radius(|r| r.item))
    }

    /// 挂到选项的直接容器上,代替 `group.attach`。`on_gap_press` 在点中项间缝隙时
    /// 带着亮着的项调用。
    pub fn attach<V: Interactive>(
        &self,
        view: V,
        on_gap_press: impl Fn(usize) + 'static,
    ) -> V {
        let (moving, leaving, pressing) = (self.clone(), self.clone(), self.clone());
        self.group
            .attach(view)
            .on_mouse_move(move |event: &MouseEvent| {
                if event.pointer_type == PointerType::Touch {
                    return;
                }
                let (x, y) = (event.position.x.0, event.position.y.0);
                moving.pointer.with(|pointer| pointer.at = Some((x, y)));
                let hit = moving.hit(x, y);
                moving.keyboard.set(false);
                moving.active.set(hit);
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                leaving.pointer.with(|pointer| pointer.at = None);
                if !leaving.keyboard.get_untracked() {
                    leaving.active.set(None);
                }
            })
            .on_press(move |event: &PressEvent| {
                let (x, y) = (event.position.x.0, event.position.y.0);
                let on_item = pressing
                    .group
                    .rects
                    .with_untracked(|rects| rects.values().any(|rect| rect.contains(x, y)));
                if let Some(index) = pressing.active.get_untracked().filter(|_| !on_item) {
                    on_gap_press(index);
                }
            })
    }

    /// 对应 spec 的 `followScroll`,默认不开:内容在停着的指针下滚动时重新命中。
    /// 挂到包着容器的滚动视图上(容器是它的内容);会占用它的 `on_scroll`。
    /// 平台在滚动时不会补发鼠标移动(web 端只在 `pointermove` 里派发)。
    pub fn follow_scroll<S: Scrollable>(&self, scroll: S) -> S {
        let this = self.clone();
        scroll.on_scroll(move |event: &ScrollEvent| this.scrolled(event))
    }

    /// [`Self::follow_scroll`] 的处理函数,给自己也要听 `on_scroll` 的调用方。
    pub(crate) fn scrolled(&self, event: &ScrollEvent) {
        let offset = (event.offset.x.0, event.offset.y.0);
        let at = self.pointer.with(|pointer| {
            let last = std::mem::replace(&mut pointer.offset, offset);
            if let Some((x, y)) = &mut pointer.at {
                *x += offset.0 - last.0;
                *y += offset.1 - last.1;
            }
            pointer.at
        });
        if let Some((x, y)) = at
            && !self.keyboard.get_untracked()
        {
            self.active.set(self.hit(x, y));
        }
    }

    fn hit(&self, x: f32, y: f32) -> Option<usize> {
        let current = self.active.get_untracked();
        let found: Option<usize> = self.group.rects.with_untracked(|rects| {
            if let Some((&index, _)) = rects.iter().find(|(_, rect)| rect.contains(x, y)) {
                return Some(index);
            }
            // 缝隙:离亮着的项和另一项都不超过 GAP
            let near = |rect: &Rect| rect.distance(x, y) <= GAP;
            current.filter(|active| {
                rects.get(active).is_some_and(near)
                    && rects.iter().any(|(i, rect)| i != active && near(rect))
            })
        });
        found.filter(|&index| {
            !self.group.disabled(index)
                && (self.over_selected.get_untracked() || !self.group.selected(index))
        })
    }
}
