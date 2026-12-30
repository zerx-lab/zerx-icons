//! 进退场:进场从触发方向滑入并淡入,退场中可以重新打开,退场完才卸载。

use std::rc::Rc;

use nsh_core::TransformKind;
use nsh_core::prelude::*;

use super::motion::{Tier, fade, leave, travel};
use crate::theme::reduced_motion;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PresenceMotion {
    pub tier: Tier,
    /// 进场起点相对最终位置的偏移,只取 0、±4、±8、±16。
    pub x: f32,
    pub y: f32,
}

/// 多层一起进退场的大面积表面(对话框的遮罩与面板)。
pub struct Layers {
    /// 打开时立即为真,退场播完才变假。
    pub mounted: Signal<bool>,
    /// 0 到 1,各层共用。
    pub opacity: Rc<AnimatedValue>,
    /// 从 `from` 放大到 1,只给面板。减少动态效果时恒为 1。
    pub scale: Rc<AnimatedValue>,
}

/// 同 [`presence`],但位移换成缩放,画面由调用方分层绑定。退场全程用不回弹的缓出曲线。
pub fn presence_layers(open: impl Fn() -> bool + 'static, tier: Tier, from: f32) -> Layers {
    let opacity = Rc::new(animated_value(0.0));
    let scale = Rc::new(animated_value(from));
    let mounted = signal(false);
    effect({
        let (opacity, scale) = (opacity.clone(), scale.clone());
        move || {
            let open = open();
            untracked(|| {
                if open {
                    if !mounted.get_untracked() {
                        opacity.set(0.0);
                        scale.set(if reduced_motion() { 1.0 } else { from });
                        mounted.set(true);
                    }
                    fade(&opacity, 1.0, tier);
                    travel(&scale, 1.0, tier);
                } else if mounted.get_untracked() {
                    if !reduced_motion() {
                        leave(&scale, from, tier);
                    }
                    let end = fade(&opacity, 0.0, tier);
                    spawn(async move {
                        // 中途重新打开时返回 false,保持挂载
                        if end.await {
                            mounted.set(false);
                        }
                    });
                }
            });
        }
    });
    Layers {
        mounted,
        opacity,
        scale,
    }
}

/// 弹层进场的位移与纵向缩放起点(dropdown 的 craft.md「弹层定位」)。
const POPUP_TRAVEL: f32 = 4.0;
const POPUP_SCALE: f32 = 0.96;

/// 菜单类弹层的进退场。调用方在 `mounted` 为真时渲染浮层,并用 [`PopupPresence::wrap`]
/// 包住内容。
#[derive(Clone)]
pub struct PopupPresence {
    /// 打开时立即为真,退场播完才变假。
    pub mounted: Signal<bool>,
    side: Signal<Placement>,
    closing: Signal<bool>,
    opacity: Rc<AnimatedValue>,
    y: Rc<AnimatedValue>,
    scale: Rc<AnimatedValue>,
}

/// `side` 是弹层实际落在锚点的哪一侧:下方从 -4、上方从 +4 滑入,左右不位移,纵向都从
/// 0.96 放大,transform 原点在贴着锚点的那条边。打开当帧它可能被布局结果改一次(放不下
/// 时翻转),起点随之改过来。减少动态效果时只淡入淡出。
pub fn presence_popup(
    open: impl Fn() -> bool + 'static,
    side: impl Fn() -> Placement + 'static,
    tier: Tier,
) -> PopupPresence {
    let popup = PopupPresence {
        mounted: signal(false),
        side: signal(Placement::Bottom),
        closing: signal(false),
        opacity: Rc::new(animated_value(0.0)),
        y: Rc::new(animated_value(0.0)),
        scale: Rc::new(animated_value(1.0)),
    };
    effect({
        let popup = popup.clone();
        move || {
            let (open, side) = (open(), side());
            untracked(|| {
                let offset = match side {
                    Placement::Bottom => -POPUP_TRAVEL,
                    Placement::Top => POPUP_TRAVEL,
                    _ => 0.0,
                };
                let still = reduced_motion();
                if open {
                    let fresh = !popup.mounted.get_untracked();
                    let flipped = popup.side.get_untracked() != side;
                    popup.side.set(side);
                    if fresh {
                        popup.opacity.set(0.0);
                        popup.scale.set(if still { 1.0 } else { POPUP_SCALE });
                    }
                    if fresh || flipped {
                        popup.y.set(if still { 0.0 } else { offset });
                    }
                    popup.closing.set(false);
                    popup.mounted.set(true);
                    fade(&popup.opacity, 1.0, tier);
                    travel(&popup.y, 0.0, tier);
                    travel(&popup.scale, 1.0, tier);
                } else if popup.mounted.get_untracked() {
                    popup.closing.set(true);
                    if !still {
                        leave(&popup.y, offset, tier);
                        leave(&popup.scale, POPUP_SCALE, tier);
                    }
                    let end = fade(&popup.opacity, 0.0, tier);
                    let mounted = popup.mounted;
                    spawn(async move {
                        // 中途重新打开时返回 false,保持挂载
                        if end.await {
                            mounted.set(false);
                        }
                    });
                }
            });
        }
    });
    popup
}

impl PopupPresence {
    /// 绑着进退场画面的盒子,放进浮层里。退场中不接收指针。
    pub fn wrap(&self) -> View {
        let (side, closing) = (self.side, self.closing);
        view()
            .app_class(move || {
                Some(SharedString::from(match side.get() {
                    Placement::Bottom => "origin-top",
                    Placement::Top => "origin-bottom",
                    Placement::Right => "origin-left",
                    Placement::Left => "origin-right",
                }))
            })
            .pointer_events(move || {
                if closing.get() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .bind_opacity(&*self.opacity)
            .bind_transform(TransformKind::TranslateY, &*self.y)
            .bind_transform(TransformKind::ScaleY, &*self.scale)
    }
}

pub fn presence<E: IntoElement + 'static>(
    open: impl Fn() -> bool + 'static,
    motion: PresenceMotion,
    content: impl Fn() -> E + 'static,
) -> impl IntoElement {
    presence_into(signal(false), open, motion, || false, content)
}

/// 同 [`presence`],挂载状态由调用方持有(据此开关外层浮层,或让它立即消失)。
/// 挂载那一刻 `at_once` 为真时直接到位,不播进场。
pub fn presence_into<E: IntoElement + 'static>(
    mounted: Signal<bool>,
    open: impl Fn() -> bool + 'static,
    motion: PresenceMotion,
    at_once: impl Fn() -> bool + 'static,
    content: impl Fn() -> E + 'static,
) -> impl IntoElement {
    let opacity = Rc::new(animated_value(0.0));
    let x = Rc::new(animated_value(motion.x));
    let y = Rc::new(animated_value(motion.y));
    let closing = signal(false);
    effect({
        let (opacity, x, y) = (opacity.clone(), x.clone(), y.clone());
        move || {
            let open = open();
            untracked(|| {
                if open {
                    if !mounted.get_untracked() {
                        let there = at_once();
                        let still = there || reduced_motion();
                        opacity.set(if there { 1.0 } else { 0.0 });
                        x.set(if still { 0.0 } else { motion.x });
                        y.set(if still { 0.0 } else { motion.y });
                        mounted.set(true);
                    }
                    closing.set(false);
                    fade(&opacity, 1.0, motion.tier);
                    travel(&x, 0.0, motion.tier);
                    travel(&y, 0.0, motion.tier);
                } else if mounted.get_untracked() {
                    closing.set(true);
                    travel(&x, motion.x, motion.tier);
                    travel(&y, motion.y, motion.tier);
                    let end = fade(&opacity, 0.0, motion.tier);
                    spawn(async move {
                        // 中途重新打开时返回 false,保持挂载
                        if end.await {
                            mounted.set(false);
                        }
                    });
                }
            });
        }
    });
    when(mounted, move || {
        view()
            .pointer_events(move || {
                if closing.get() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .bind_opacity(&*opacity)
            .bind_transform(TransformKind::TranslateX, &*x)
            .bind_transform(TransformKind::TranslateY, &*y)
            .child(content())
    })
}
