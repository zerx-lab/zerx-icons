//! selection 组(checkbox、checkbox-group、radio-group、switch、slider、tabs)共用的部件:
//! 子元素 id、两层字重的文字、整组一个的焦点环、指针手势区和文字量宽。

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::{
    AnyElement, App, BorderStyle, Bounds, Div, Element, ElementId, Entity, FontFeatures,
    GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, IntoElement, LayoutId,
    MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    Pixels, Point, SharedString, Styled, TextRun, TouchDragEvent, TouchPhase, Window, canvas, div,
    font, outline, point, px, size,
};

use crate::primitives::{Reveal, SANS, SpringValue, Tier, Weight};
use crate::theme::{ActiveZx as _, color};

/// `id` 名下的子部件 id。
pub(crate) fn child_id(id: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Arc::new(id.clone()), name.into())
}

/// Inter 的大写字母高度与字号之比。
const CAP_HEIGHT: f32 = 0.727;

/// 参照里文字做了 `text-box: trim-both cap alphabetic`,内边距从大写字母顶与基线量起。
/// 这里换算成套在整行行盒上的内边距,单行与多行的行高才和参照一致。
pub(crate) fn trimmed_padding(pad: f32, font_size: f32, line_height: f32) -> f32 {
    (pad - (line_height - CAP_HEIGHT * font_size) / 2.0).max(0.0)
}

/// 等宽数字。
pub(crate) fn tabular_nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

/// 一行文字的排版宽度(等宽数字)。
pub(crate) fn text_width(
    text: &SharedString,
    font_size: f32,
    weight: Weight,
    window: &Window,
) -> f32 {
    let mut face = font(SANS);
    face.weight = weight.font_weight();
    face.features = tabular_nums();
    let run = TextRun {
        len: text.len(),
        font: face,
        ..TextRun::default()
    };
    f32::from(
        window
            .text_system()
            .shape_line(text.clone(), px(font_size), &[run], None)
            .width,
    )
}

/// 选中变粗但不改变宽度:不可见的 semibold 撑住尺寸,可见文字叠在上面。
pub(crate) fn weighted_text(text: SharedString, selected: bool) -> Div {
    let weight = if selected {
        Weight::Semibold
    } else {
        Weight::Normal
    };
    div()
        .relative()
        .min_w_0()
        .child(
            div()
                .font_weight(Weight::Semibold.font_weight())
                .invisible()
                .child(text.clone()),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .right_0()
                .font_weight(weight.font_weight())
                .child(text),
        )
}

/// 量出父元素(须 `relative`)的位置,写进 `bounds`。
pub(crate) fn measure(bounds: Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement {
    canvas(move |rect, _, _| bounds.set(rect), |_, _, _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

struct Ring {
    key: usize,
    axes: [SpringValue; 4],
    reveal: Reveal,
}

/// 整组共用的键盘焦点环:比目标四周各外扩 2,换项时用 `fast` 滑过去,离开后原地淡出。
/// 放在组容器(须 `relative`)的最后;`target` 是聚焦项的序号与它本帧量到的位置。
pub(crate) fn focus_ring_layer(
    id: ElementId,
    target: Option<(usize, Rc<Cell<Bounds<Pixels>>>)>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let state = window.use_keyed_state(id, cx, |_, _| None::<Ring>);
    let theme = cx.zx();
    let ring_color = color(theme.colors().focus_ring);
    let radius = px(theme.radii().focus);
    canvas(
        |_, _, _| {},
        move |container, _, window, cx| {
            let next = target.as_ref().map(|(key, bounds)| {
                let item = bounds.get();
                (
                    *key,
                    [
                        f32::from(item.left() - container.left()) - 2.0,
                        f32::from(item.top() - container.top()) - 2.0,
                        f32::from(item.size.width) + 4.0,
                        f32::from(item.size.height) + 4.0,
                    ],
                )
            });
            let drawn = state.update(cx, |ring, cx| {
                if ring.is_none() {
                    let (key, rect) = next?;
                    *ring = Some(Ring {
                        key,
                        axes: rect.map(|v| SpringValue::pixels(v, Tier::Fast, cx)),
                        reveal: Reveal::new(false, Tier::Fast, cx),
                    });
                }
                let ring = ring.as_mut()?;
                if let Some((key, rect)) = next {
                    let fresh = ring.reveal.is_hidden();
                    for (axis, to) in ring.axes.iter_mut().zip(rect) {
                        if fresh {
                            axis.snap(to);
                        } else if ring.key == key {
                            // 同一项挪了位置只能是布局变化。
                            axis.shift(to - axis.target());
                        } else {
                            axis.set_target(to, cx);
                        }
                    }
                    ring.key = key;
                }
                let opacity = ring
                    .reveal
                    .tick(next.is_some(), window, cx)
                    .clamp(0.0, 1.0);
                let values = ring.axes.each_mut().map(|axis| {
                    let to = axis.target();
                    axis.tick(to, window, cx)
                });
                Some((values, opacity))
            });
            if let Some(([x, y, width, height], opacity)) = drawn
                && opacity > 0.0
            {
                let bounds = Bounds::new(
                    container.origin + point(px(x), px(y)),
                    size(px(width), px(height)),
                );
                window.paint_quad(
                    outline(bounds, ring_color.opacity(opacity), BorderStyle::Solid)
                        .corner_radii(radius),
                );
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// [`pointer_area`] 报告的手势阶段。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PointerPhase {
    Down,
    /// 按住移动,可能已经移出区域。
    Move,
    Up,
    /// 被系统收回:窗口失去焦点、触摸取消,或松手发生在收不到事件的地方。
    Cancel,
    /// 鼠标没按住时在区域内移动。
    Hover,
    Leave,
}

#[derive(Clone, Copy)]
pub(crate) struct Pointer {
    pub phase: PointerPhase,
    pub position: Point<Pixels>,
    /// 子元素的外框(不含外扩)。
    pub bounds: Bounds<Pixels>,
}

impl Pointer {
    /// 从子元素左沿量起的横坐标。
    pub fn x(&self) -> f32 {
        f32::from(self.position.x - self.bounds.left())
    }
}

#[derive(Default)]
struct PointerState {
    /// 按住中的指针;`true` 表示触摸。
    held: Option<bool>,
    hovering: bool,
    /// 按下时窗口是否在前台:只有之后失去前台才算取消。
    pressed_active: bool,
}

type PointerHandler = Rc<dyn Fn(Pointer, &mut Window, &mut App)>;

/// 手势区:按下后跟随指针直到松开或取消,触摸拖动不再滚动页面。自身不产生布局节点。
pub(crate) fn pointer_area(
    id: ElementId,
    child: impl IntoElement,
    handler: impl Fn(Pointer, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> PointerArea {
    PointerArea {
        state: window.use_keyed_state(id, cx, |_, _| PointerState::default()),
        child: child.into_any_element(),
        outset: px(0.),
        disabled: false,
        handler: Rc::new(handler),
    }
}

pub(crate) struct PointerArea {
    state: Entity<PointerState>,
    child: AnyElement,
    outset: Pixels,
    disabled: bool,
    handler: PointerHandler,
}

impl PointerArea {
    /// 左右各多接收这么宽。
    pub fn outset(mut self, outset: Pixels) -> Self {
        self.outset = outset;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Element for PointerArea {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        let area = Bounds::new(
            bounds.origin - point(self.outset, px(0.)),
            size(bounds.size.width + self.outset * 2., bounds.size.height),
        );
        let hitbox = window.insert_hitbox(area, HitboxBehavior::Normal);
        self.child.prepaint(window, cx);
        // 窗口失去焦点或组件被禁用时,按住中的手势取消。
        let state = self.state.read(cx);
        let blurred = state.pressed_active && !window.is_window_active();
        if state.held.is_some() && (self.disabled || blurred) {
            self.state.update(cx, |state, _| state.held = None);
            let handler = self.handler.clone();
            let position = window.mouse_position();
            window.defer(cx, move |window, cx| {
                handler(
                    Pointer {
                        phase: PointerPhase::Cancel,
                        position,
                        bounds,
                    },
                    window,
                    cx,
                )
            });
        }
        hitbox
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.disabled {
            listen(&self.state, hitbox, bounds, &self.handler, window);
        }
        self.child.paint(window, cx);
    }
}

fn listen(
    state: &Entity<PointerState>,
    hitbox: &Hitbox,
    bounds: Bounds<Pixels>,
    handler: &PointerHandler,
    window: &mut Window,
) {
    let send = {
        let handler = handler.clone();
        move |phase, position, window: &mut Window, cx: &mut App| {
            handler(
                Pointer {
                    phase,
                    position,
                    bounds,
                },
                window,
                cx,
            )
        }
    };

    window.on_mouse_event({
        let (state, hitbox, send) = (state.clone(), hitbox.clone(), send.clone());
        move |event: &MouseDownEvent, phase, window, cx| {
            if phase.bubble() && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                let active = window.is_window_active();
                state.update(cx, |state, _| {
                    state.held = Some(false);
                    state.pressed_active = active;
                });
                send(PointerPhase::Down, event.position, window, cx);
            }
        }
    });
    window.on_mouse_event({
        let (state, hitbox, send) = (state.clone(), hitbox.clone(), send.clone());
        move |event: &MouseMoveEvent, phase, window, cx| {
            if !phase.bubble() {
                return;
            }
            let held = state.read(cx).held;
            if held == Some(false) {
                if event.pressed_button == Some(MouseButton::Left) {
                    send(PointerPhase::Move, event.position, window, cx);
                } else {
                    state.update(cx, |state, _| state.held = None);
                    send(PointerPhase::Cancel, event.position, window, cx);
                }
                return;
            }
            if held.is_some() || window.last_input_was_touch() {
                return;
            }
            let inside = hitbox.is_hovered(window);
            if inside {
                state.update(cx, |state, _| state.hovering = true);
                send(PointerPhase::Hover, event.position, window, cx);
            } else if state.read(cx).hovering {
                state.update(cx, |state, _| state.hovering = false);
                send(PointerPhase::Leave, event.position, window, cx);
            }
        }
    });
    window.on_mouse_event({
        let (state, send) = (state.clone(), send.clone());
        move |event: &MouseExitEvent, phase, window, cx| {
            if phase.bubble() && state.read(cx).hovering {
                state.update(cx, |state, _| state.hovering = false);
                send(PointerPhase::Leave, event.position, window, cx);
            }
        }
    });
    window.on_mouse_event({
        let (state, send) = (state.clone(), send.clone());
        move |event: &MouseUpEvent, phase, window, cx| {
            if phase.bubble()
                && event.button == MouseButton::Left
                && state.read(cx).held == Some(false)
            {
                state.update(cx, |state, _| state.held = None);
                send(PointerPhase::Up, event.position, window, cx);
            }
        }
    });
    window.on_mouse_event({
        let (state, hitbox) = (state.clone(), hitbox.clone());
        move |event: &TouchDragEvent, phase, window, cx| {
            if !phase.bubble() {
                return;
            }
            if event.phase == TouchPhase::Started {
                if !window.default_prevented() && hitbox.is_hovered(window) {
                    window.prevent_default();
                    let active = window.is_window_active();
                    state.update(cx, |state, _| {
                        state.held = Some(true);
                        state.pressed_active = active;
                    });
                    send(PointerPhase::Down, event.start_position, window, cx);
                }
                return;
            }
            if state.read(cx).held != Some(true) {
                return;
            }
            let kind = match event.phase {
                TouchPhase::Started => return,
                TouchPhase::Moved => PointerPhase::Move,
                TouchPhase::Ended => PointerPhase::Up,
                TouchPhase::Cancelled => PointerPhase::Cancel,
            };
            if kind != PointerPhase::Move {
                state.update(cx, |state, _| state.held = None);
            }
            send(kind, event.position, window, cx);
        }
    });
}
