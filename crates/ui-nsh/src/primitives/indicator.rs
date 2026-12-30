//! 整组共用的选中指示器,在选项之间滑动。

use std::cell::Cell;
use std::rc::Rc;

use nsh_core::prelude::*;

use super::group::{Follower, Group, Rect};
use super::motion::Tier;
use crate::theme::{color, radius};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IndicatorShape {
    /// 铺满选项的背景。
    Fill,
    /// 贴着选项底边的线。
    Underline { thickness: f32 },
}

#[derive(Clone)]
pub struct Indicator {
    follower: Rc<Follower>,
    shape: IndicatorShape,
    /// 同一项的尺寸变化也滑过去。
    follow_resizes: Signal<bool>,
}

pub fn indicator(
    group: Group,
    selected: impl Fn() -> Option<usize> + 'static,
    shape: IndicatorShape,
) -> Indicator {
    let follower = Follower::new();
    let previous = Cell::new(None::<usize>);
    let follow_resizes = signal(false);
    effect({
        let follower = follower.clone();
        move || {
            let target =
                selected().and_then(|index| group.rect(index).map(|rect| (index, rect)));
            untracked(|| match target {
                Some((index, rect)) => {
                    let slide = previous
                        .replace(Some(index))
                        .filter(|&from| from != index || follow_resizes.get_untracked())
                        .map(|_| Tier::Moderate);
                    let rect = match shape {
                        IndicatorShape::Fill => rect,
                        IndicatorShape::Underline { thickness } => Rect {
                            y: rect.y + rect.height - thickness,
                            height: thickness,
                            ..rect
                        },
                    };
                    follower.go(rect, slide);
                }
                None => {
                    previous.set(None);
                    follower.hide();
                }
            });
        }
    });
    Indicator {
        follower,
        shape,
        follow_resizes,
    }
}

impl Indicator {
    /// 选中项自己变宽、移位也带动画(选中时展开文字的标签页),而不是直接到位。
    pub fn follow_resizes(&self, follow: bool) {
        self.follow_resizes.set(follow);
    }

    /// 跟着选中项走的那一块,颜色和圆角由调用方加。
    pub(crate) fn follower_view(&self) -> View {
        self.follower.view()
    }

    pub fn layer(&self) -> impl IntoElement + use<> {
        let view = self.follower.view();
        match self.shape {
            IndicatorShape::Fill => view
                .bg(color(|p| p.selected))
                .rounded(radius(|r| r.item)),
            IndicatorShape::Underline { .. } => view.bg(color(|p| p.foreground)),
        }
    }
}
