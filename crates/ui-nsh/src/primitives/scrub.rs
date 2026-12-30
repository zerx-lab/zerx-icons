//! 按住横向拖动的原始指针跟踪(开关滑块、滑块轨道)。元素本身不移动,位置由调用方换算。
//! 停靠动画由调用方决定;拖动自身移动的元素用 `drag`。

use std::cell::Cell;
use std::rc::Rc;

use nsh_core::keymap::Modifiers;
use nsh_core::prelude::*;
use nsh_core::{PanActivation, PointerType, TouchEvent, TouchPhase};

/// 一次按住过程里的一步。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scrub {
    pub phase: ScrubPhase,
    /// 相对按下点的横向位移。
    pub dx: f32,
    /// 指针在监听元素里的横坐标。子元素要设为不接收指针,否则是相对子元素的。
    pub x: f32,
    /// 松手前的横向速度,点/秒。
    pub velocity: f32,
    /// 按下时按住的修饰键(触屏没有)。
    pub modifiers: Modifiers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrubPhase {
    Down,
    Move,
    Up,
    /// 系统取走了手势。
    Cancel,
}

#[derive(Clone, Copy)]
struct Held {
    id: u32,
    start: f32,
    last: (f32, f64),
    velocity: f32,
}

/// `slop` 为 `None` 时按下即独占指针;否则横向移动超过它才独占(之前仍算点击)。
pub fn scrub<V: Interactive>(
    view: V,
    slop: Option<f32>,
    disabled: impl Fn() -> bool + 'static,
    handler: impl Fn(Scrub) + 'static,
) -> V {
    let held = Rc::new(Cell::new(None::<Held>));
    let disabled = Rc::new(disabled);
    let claim = {
        let (held, disabled) = (held.clone(), disabled.clone());
        match slop {
            None => TouchClaim::on_start(),
            Some(_) => TouchClaim::on_move(),
        }
        .ask(move |request: &ClaimRequest| {
            let wanted = !disabled()
                && slop.is_none_or(|slop| {
                    held.get().is_some_and(|held| {
                        (request.event.page.x.0 - held.start).abs() >= slop
                    })
                });
            if wanted {
                request.claim();
            }
        })
    };
    let view = match slop {
        Some(slop) => view.pan_activation(PanActivation::horizontal(px(slop), px(slop * 4.0))),
        None => view,
    };
    view.claim_touches(claim)
        .keep_touches(true)
        .on_touch(move |event: &TouchEvent| {
            let Some(point) = event.points.iter().find(|point| point.changed) else {
                return;
            };
            let at = point.page.x.0;
            if event.phase == TouchPhase::Start {
                // 只认主键、触摸和笔
                if disabled() || (point.pointer_type == PointerType::Mouse && point.pressure == 0.0)
                {
                    return;
                }
                held.set(Some(Held {
                    id: point.id,
                    start: at,
                    last: (at, event.timestamp),
                    velocity: 0.0,
                }));
            }
            let Some(mut press) = held.get().filter(|press| press.id == point.id) else {
                return;
            };
            let (from, when) = press.last;
            let elapsed = ((event.timestamp - when) / 1000.0) as f32;
            if elapsed > 0.0 {
                // 停住超过 40ms 再松手不带速度
                press.velocity = if at == from && elapsed > 0.04 {
                    0.0
                } else {
                    (at - from) / elapsed
                };
                press.last = (at, event.timestamp);
            }
            let phase = match event.phase {
                TouchPhase::Start => ScrubPhase::Down,
                TouchPhase::Move => ScrubPhase::Move,
                TouchPhase::End => ScrubPhase::Up,
                TouchPhase::Cancel => ScrubPhase::Cancel,
            };
            held.set(match phase {
                ScrubPhase::Up | ScrubPhase::Cancel => None,
                _ => Some(press),
            });
            handler(Scrub {
                phase,
                dx: at - press.start,
                x: point.location.x.0,
                velocity: press.velocity,
                modifiers: event.modifiers,
            });
        })
}
