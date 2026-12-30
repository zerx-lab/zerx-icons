//! `DatePicker` 与 `ColorPickerPopover` 共用的非模态弹层:定位、进退场、透明遮挡层、
//! Esc 与焦点归还。对应 `packages/ui-core/src/components/popover.ts`。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::{Align, POPUP_PRIORITY, Placement, Positioner, layer_priority};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Bounds, Context, ElementId, Entity, FocusHandle, MouseDownEvent,
    Pixels, Point, Role, SharedString, Subscription, Window, canvas, deferred, div, point, px,
};

use crate::primitives::{Shift, Side, Tier, presence};
use crate::theme::{ActiveZx as _, popup_surface};

/// 弹层与锚点的间距,以及与窗口边缘的最小距离。
const OFFSET: f32 = 6.0;
const MARGIN: f32 = 8.0;

pub(crate) type Dismiss = Rc<dyn Fn(&mut Window, &mut App)>;

struct State {
    anchor: Rc<Cell<Bounds<Pixels>>>,
    trigger: FocusHandle,
    panel: FocusHandle,
    open: bool,
    dismiss: Dismiss,
    _focus_out: Subscription,
}

/// 一次渲染里的弹层句柄。
pub(crate) struct Popover {
    entity: u64,
    /// 定位参照,也是遮挡层上挖开的洞;用 [`measure`] 写入。
    pub anchor: Rc<Cell<Bounds<Pixels>>>,
    /// 打开弹层的控件;关闭时焦点回到它。
    pub trigger: FocusHandle,
    pub panel: FocusHandle,
    pub open: bool,
    /// 这一帧刚打开。
    pub opening: bool,
    dismiss: Dismiss,
}

/// 渲染时调用。`dismiss` 在点击外部、Esc 或焦点离开时调用,由它把 `open` 置回 `false`。
/// `trigger` 不传时弹层自建一个,组件把它挂在打开弹层的控件上。
pub(crate) fn use_popover(
    id: impl Into<ElementId>,
    open: bool,
    trigger: Option<FocusHandle>,
    dismiss: Dismiss,
    window: &mut Window,
    cx: &mut App,
) -> Popover {
    let state: Entity<State> = window.use_keyed_state(id, cx, |window, cx: &mut Context<State>| {
        let panel = cx.focus_handle();
        let trigger = trigger.unwrap_or_else(|| cx.focus_handle().tab_stop(true));
        let weak = cx.entity().downgrade();
        let focus_out = window.on_focus_out(&panel, cx, move |_, window, cx| {
            // 窗口失焦也会清空焦点路径,那不算离开。
            if !window.is_window_active() {
                return;
            }
            let Some(state) = weak.upgrade() else { return };
            let state = state.read(cx);
            if state.open && !state.trigger.contains_focused(window, cx) {
                (state.dismiss.clone())(window, cx);
            }
        });
        State {
            anchor: Rc::default(),
            trigger,
            panel,
            open: false,
            dismiss: dismiss.clone(),
            _focus_out: focus_out,
        }
    });
    let entity = state.entity_id().as_u64();
    let (popover, closing) = state.update(cx, |state, _| {
        let opening = open && !state.open;
        let closing = !open && state.open;
        state.open = open;
        state.dismiss = dismiss.clone();
        (
            Popover {
                entity,
                anchor: state.anchor.clone(),
                trigger: state.trigger.clone(),
                panel: state.panel.clone(),
                open,
                opening,
                dismiss,
            },
            closing,
        )
    });
    // 焦点还在弹层里时才归还;点到别处关闭的不抢焦点。
    if closing && popover.panel.contains_focused(window, cx) {
        window.focus(&popover.trigger, cx);
    }
    popover
}

/// 量出元素的位置写进 `bounds`。
pub(crate) fn measure(bounds: Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement {
    canvas(
        move |rect, window, _| {
            if bounds.replace(rect) != rect {
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// 弹层面板的参数。
pub(crate) struct PanelOptions {
    pub label: SharedString,
    /// 遮挡层挖空的区域,`None` 用锚点。
    pub hole: Option<Bounds<Pixels>>,
}

impl Popover {
    /// 透明遮挡层与面板;放进组件的元素树里即可。`content` 收到面板可用的最大高度。
    ///
    /// 面板默认在锚点下方,下面放不下翻到上方;两边都放不下时限高到较大的一侧并滚动,
    /// 免得被推回窗口内时盖住锚点。
    pub fn layer(
        &self,
        options: PanelOptions,
        content: impl FnOnce(Pixels, &mut Window, &mut App) -> AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let sample = presence(
            ElementId::NamedInteger("zx-popover-presence".into(), self.entity),
            self.open,
            Tier::Fast,
            window,
            cx,
        );
        if !sample.mounted {
            return Vec::new();
        }
        let anchor = self.anchor.get();
        if anchor == Bounds::default() {
            window.request_animation_frame();
            return Vec::new();
        }
        let viewport = window.viewport_size();
        let gap = px(OFFSET + MARGIN);
        let room = (viewport.height - anchor.bottom() - gap).max(anchor.top() - gap);
        let radius = cx.zx().radii().container.min(12.0);
        let content = content(room, window, cx);
        let dismiss = self.dismiss.clone();
        let panel = div()
            .id(("zx-popover", self.entity))
            .debug_selector(|| "zx-popover".into())
            .track_focus(&self.panel)
            .role(Role::Dialog)
            .aria_label(options.label)
            .rounded(px(radius))
            .max_h(room)
            .overflow_y_scroll()
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" && !window.default_prevented() {
                    cx.stop_propagation();
                    window.prevent_default();
                    dismiss(window, cx);
                }
            })
            .child(content);
        let panel = sample.wrap(popup_surface(panel, cx), Side::Top, Shift::Text, cx);
        let mut positioner = Positioner::side(anchor)
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(px(OFFSET))
            .margin(px(MARGIN))
            .child(panel);
        let mut elements = Vec::with_capacity(2);
        if self.open {
            positioner = positioner.occlude();
            let hole = options.hole.unwrap_or(anchor);
            let entity = self.entity;
            let dismiss = self.dismiss.clone();
            // 滚轮仍然传给底下本来会滚的容器。
            let block = move |index: usize, area: Bounds<Pixels>| {
                let dismiss = dismiss.clone();
                div()
                    .id(ElementId::NamedInteger(
                        "zx-popover-shield".into(),
                        entity << 2 | index as u64,
                    ))
                    .absolute()
                    .left(area.left())
                    .top(area.top())
                    .w(area.size.width.max(px(0.)))
                    .h(area.size.height.max(px(0.)))
                    .block_mouse_except_scroll()
                    .on_any_mouse_down(move |_: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        window.prevent_default();
                        dismiss(window, cx);
                    })
            };
            let areas = [
                Bounds::from_corners(Point::default(), point(viewport.width, hole.top())),
                Bounds::from_corners(
                    point(px(0.), hole.bottom()),
                    point(viewport.width, viewport.height),
                ),
                Bounds::from_corners(point(px(0.), hole.top()), point(hole.left(), hole.bottom())),
                Bounds::from_corners(
                    point(hole.right(), hole.top()),
                    point(viewport.width, hole.bottom()),
                ),
            ];
            let shield = div()
                .w(viewport.width)
                .h(viewport.height)
                .relative()
                .children(
                    areas
                        .into_iter()
                        .enumerate()
                        .map(|(index, area)| block(index, area)),
                );
            elements.push(
                deferred(
                    Positioner::corner(Anchor::TopLeft, Point::default())
                        .margin(px(0.))
                        .child(shield),
                )
                .with_priority(layer_priority(POPUP_PRIORITY))
                .into_any_element(),
            );
        }
        elements.push(
            deferred(positioner)
                .with_priority(layer_priority(POPUP_PRIORITY))
                .into_any_element(),
        );
        elements
    }
}
