//! 一组可聚焦选项共用的键盘焦点环,以及方向键在选项间移动焦点。
//!
//! 焦点环复用 [`highlight`]:只在键盘焦点时出现,首次原地淡入,项间滑动,焦点离开整组后淡出。

use std::cell::Cell;
use std::collections::BTreeMap;

use nsh_core::element::{Owner, request_animation_frame};
use nsh_core::platform::InputModality;
use nsh_core::prelude::*;

use super::group::Group;
use super::highlight::{Highlight, highlight};
use crate::theme::{color, radius};

#[derive(Clone)]
pub struct Roving {
    ring: Highlight,
    nodes: Stored<BTreeMap<usize, ElementRef>>,
    next: Stored<usize>,
    /// 当前有焦点的项,指针按下得到的焦点也算。
    focused: Signal<Option<usize>>,
}

/// 在持有整组选项的组件里调用。
pub fn roving(group: Group) -> Roving {
    let ring = highlight(group).over_selected();
    let focused = signal(None::<usize>);
    effect({
        let ring = ring.clone();
        move || {
            let shown = focused
                .get()
                .filter(|_| input_modality() == Some(InputModality::Keyboard));
            untracked(|| ring.set(shown));
        }
    });
    Roving {
        ring,
        nodes: stored(BTreeMap::new()),
        next: stored(0),
        focused,
    }
}

impl Roving {
    /// 下一项的序号,按创建顺序。
    pub fn claim(&self) -> usize {
        self.next.with(|next| {
            *next += 1;
            *next - 1
        })
    }

    /// 登记一项用来移焦点的节点,在渲染该项的作用域里调用。
    pub fn register(&self, index: usize, node: ElementRef) {
        self.nodes.with(|nodes| nodes.insert(index, node));
        let (nodes, focused) = (self.nodes, self.focused);
        cleanup(move || {
            nodes.try_with(|nodes| nodes.remove(&index));
            if focused.try_get() == Some(Some(index)) {
                focused.set(None);
            }
        });
    }

    /// 自己按序号记焦点、不用 [`Self::register`] 的调用方(行会换位置的表格)在该项销毁时调用。
    pub(crate) fn dropped(&self, index: usize) {
        if self.focused.try_get() == Some(Some(index)) {
            self.focused.set(None);
        }
    }

    pub fn focused(&self) -> Option<usize> {
        self.focused.get()
    }

    pub fn has_focus(&self, index: usize) {
        self.focused.set(Some(index));
    }

    /// 同组里换焦点时先失焦后聚焦,晚一帧清掉,焦点环才能滑过去。
    pub fn lost_focus(&self, index: usize, owner: &Owner) {
        let focused = self.focused;
        owner.run(|| {
            request_animation_frame(move |_| {
                if focused.try_get() == Some(Some(index)) {
                    focused.set(None);
                }
            });
        });
    }

    /// 键盘焦点同时点亮悬停高亮,焦点离开整组时熄灭。
    pub fn light(&self, highlight: Highlight) {
        let focused = self.focused;
        let lit = Cell::new(false);
        effect(move || {
            let index = focused
                .get()
                .filter(|_| input_modality() == Some(InputModality::Keyboard));
            untracked(|| match index {
                Some(index) => {
                    lit.set(true);
                    highlight.set(Some(index));
                }
                None => {
                    if lit.replace(false) {
                        highlight.set(None);
                    }
                }
            });
        });
    }

    pub fn focus(&self, index: usize) {
        if let Some(node) = self.nodes.with(|nodes| nodes.get(&index).copied()) {
            node.focus();
        }
    }

    /// `from` 之后(`delta` 为 1)或之前(-1)的一项,首尾循环。
    pub fn neighbor(&self, from: usize, delta: isize) -> Option<usize> {
        self.nodes.with(|nodes| {
            let keys: Vec<usize> = nodes.keys().copied().collect();
            let at = keys.iter().position(|&key| key == from)?;
            let next = (at as isize + delta).rem_euclid(keys.len() as isize);
            keys.get(next as usize).copied()
        })
    }

    pub fn first(&self) -> Option<usize> {
        self.nodes.with(|nodes| nodes.keys().next().copied())
    }

    pub fn last(&self) -> Option<usize> {
        self.nodes.with(|nodes| nodes.keys().next_back().copied())
    }

    /// 焦点环,放在选项之后才画在它们上面。
    pub fn ring_view(&self) -> View {
        self.ring.follower_view().child(
            view()
                .absolute()
                .inset(px(-2.0))
                .border_1()
                .border_color(color(|p| p.focus_ring))
                .rounded(radius(|r| r.focus)),
        )
    }
}
