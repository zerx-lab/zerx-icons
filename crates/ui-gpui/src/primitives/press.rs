//! `Press`:可按控件的按压反馈。按下时表面每边向内缩 1px(`fast` 时长),松开后用 `press-release` 回弹;
//! 两段都能从当前值打断。移出后表面复位(此时松开不触发点击),Enter / Space 按住时反馈相同。
//!
//! 只管反馈。点击、焦点与语义仍由里面的控件(`gpui_kit::base::Button` 等)处理。

use gpui_kit::{
    AnyElement, App, Bounds, DispatchPhase, Div, Element, ElementId, Entity, FocusHandle,
    GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, IntoElement, KeyDownEvent,
    KeyUpEvent, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Styled as _, Window, div, px,
};

use super::motion::timed;
use crate::tokens::{Spring, Timing};

/// 按下时表面每边内缩的距离。
const INSET: f32 = 1.0;

/// 当前帧的按压状态。
#[derive(Clone, Copy, Debug)]
pub struct Pressed {
    pub pressed: bool,
    /// 表面当前应内缩的距离(0 到 1px);减少动态效果时直接到位。
    pub inset: Pixels,
}

impl Pressed {
    /// 铺在控件底下的表面层:背景、边框、圆角设在它上面,控件本身 `relative()`,内容不跟着缩。
    pub fn surface(self) -> Div {
        div()
            .absolute()
            .top(self.inset)
            .bottom(self.inset)
            .left(self.inset)
            .right(self.inset)
    }
}

/// `id` 在同一层级里唯一。`build` 按当前按压状态构建控件;本元素不产生额外的布局节点。
pub fn press<E: IntoElement + 'static>(
    id: impl Into<ElementId>,
    build: impl FnOnce(Pressed) -> E + 'static,
) -> Press {
    Press {
        id: id.into(),
        disabled: false,
        space: true,
        build: Some(Box::new(move |pressed: Pressed| build(pressed).into_any_element())),
        child: None,
    }
}

pub struct Press {
    id: ElementId,
    disabled: bool,
    space: bool,
    build: Option<Box<dyn FnOnce(Pressed) -> AnyElement>>,
    child: Option<AnyElement>,
}

impl Press {
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Space 是否也算按下。链接不响应空格,传 `false`。
    pub fn space(mut self, space: bool) -> Self {
        self.space = space;
        self
    }
}

#[doc(hidden)]
pub struct PressState {
    pointer: bool,
    inside: bool,
    key: bool,
    /// 按键按下时的焦点:焦点移走后收不到 `keyup`,要靠它撤掉按下态。
    key_focus: Option<FocusHandle>,
}

impl PressState {
    fn pressed(&self) -> bool {
        self.key || (self.pointer && self.inside)
    }
}

impl Element for Press {
    type RequestLayoutState = Entity<PressState>;
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
    ) -> (LayoutId, Entity<PressState>) {
        let state = window.use_keyed_state("zx-press", cx, |_, _| PressState {
            pointer: false,
            inside: false,
            key: false,
            key_focus: None,
        });
        if state.read(cx).key && state.read(cx).key_focus != window.focused(cx) {
            state.update(cx, |state, _| state.key = false);
        }
        let pressed = !self.disabled && state.read(cx).pressed();
        let target = if pressed { 1.0 } else { 0.0 };
        let progress = if cx.reduce_motion() {
            target
        } else {
            // 按得快、回得慢,曲线相同。
            let release = Timing::PRESS_RELEASE;
            let timing = Timing {
                duration: if pressed {
                    Spring::FAST.duration
                } else {
                    release.duration
                },
                curve: release.curve,
            };
            timed("zx-press-inset", target, timing, window, cx)
        };
        let build = self.build.take().expect("Press is laid out once");
        let child = self.child.insert(build(Pressed {
            pressed,
            inset: px(INSET * progress),
        }));
        (child.request_layout(window, cx), state)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Entity<PressState>,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        if let Some(child) = &mut self.child {
            child.prepaint(window, cx);
        }
        hitbox
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        state: &mut Entity<PressState>,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        // 监听要在子元素绘制之前挂:之后当前派发节点是子元素的。
        if !self.disabled {
            listen(state, hitbox, self.space, window);
        }
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

fn change(state: &Entity<PressState>, cx: &mut App, f: impl FnOnce(&mut PressState)) {
    state.update(cx, |state, cx| {
        let before = state.pressed();
        f(state);
        if state.pressed() != before {
            cx.notify();
        }
    });
}

/// 用捕获阶段:里面的控件拦掉冒泡时反馈照常。
fn listen(state: &Entity<PressState>, hitbox: &Hitbox, space: bool, window: &mut Window) {
    window.on_mouse_event({
        let (state, hitbox) = (state.clone(), hitbox.clone());
        move |event: &MouseDownEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture
                && event.button == MouseButton::Left
                && hitbox.is_hovered(window)
            {
                change(&state, cx, |state| {
                    state.pointer = true;
                    state.inside = true;
                });
            }
        }
    });
    window.on_mouse_event({
        let (state, hitbox) = (state.clone(), hitbox.clone());
        move |_: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && state.read(cx).pointer {
                let inside = hitbox.is_hovered(window);
                change(&state, cx, |state| state.inside = inside);
            }
        }
    });
    window.on_mouse_event({
        let state = state.clone();
        move |event: &MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                change(&state, cx, |state| state.pointer = false);
            }
        }
    });
    window.on_key_event({
        let state = state.clone();
        move |event: &KeyDownEvent, phase, window, cx| {
            let key = event.keystroke.key.as_str();
            if phase == DispatchPhase::Capture
                && (key == "enter" || (space && key == "space"))
                && !event.keystroke.modifiers.modified()
            {
                let focus = window.focused(cx);
                change(&state, cx, |state| {
                    state.key = true;
                    state.key_focus = focus;
                });
            }
        }
    });
    window.on_key_event({
        let state = state.clone();
        move |event: &KeyUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Capture
                && matches!(event.keystroke.key.as_str(), "enter" | "space")
            {
                change(&state, cx, |state| state.key = false);
            }
        }
    });
}
