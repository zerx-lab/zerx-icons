//! `Switch`:带文字的开关行,滑块可点可拖,悬停和按压时拉伸。手感记录见 `components/switch/craft.md`;
//! 轨道的焦点、Space 与语义来自 `gpui_kit::base::Switch`,指针手势在整行上。

use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::Switch as BaseSwitch;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ClickEvent, ElementId, Entity, FocusHandle, Hsla, InteractiveElement as _, IntoElement,
    KeyDownEvent, KeyUpEvent, KeyboardButton, ParentElement as _, Refineable as _, RenderOnce,
    Rgba, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div, px,
    rgba,
};
use web_time::Instant;

use crate::primitives::{SpringValue, TextExt as _, TextRole, Tier, ease};
use crate::selection::{Pointer, PointerPhase, child_id, pointer_area};
use crate::theme::{ActiveZx as _, Radius, ZxSize, box_shadows, color, resolve_size};
use crate::tokens::Shadow;

/// 滑块四周留白。
const INSET: f32 = 2.0;
/// 悬停时加宽。
const HOVER_GROW: f32 = 2.0;
/// 移动不到它仍算点击。
const DRAG_THRESHOLD: f32 = 2.0;
/// 用松手前这段时间内的位置估算速度;停住超过 `PAUSE` 再松手算 0。
const SAMPLE_WINDOW: Duration = Duration::from_millis(100);
const PAUSE: Duration = Duration::from_millis(40);
const MAX_SPEED: f32 = 8000.0;

const THUMB_SHADOW: [Shadow; 2] = [
    Shadow {
        inset: false,
        x: 0.0,
        y: 1.0,
        blur: 3.0,
        spread: 0.0,
        color: 0x0000_001A,
    },
    Shadow {
        inset: false,
        x: 0.0,
        y: 1.0,
        blur: 2.0,
        spread: -1.0,
        color: 0x0000_001A,
    },
];

type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Toggle = Rc<dyn Fn(&mut Window, &mut App)>;

/// 开关。
///
/// ```ignore
/// Switch::new("sync").label("Sync in background")
/// ```
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    label: Option<SharedString>,
    aria_label: Option<SharedString>,
    checked: Option<bool>,
    default_checked: bool,
    disabled: bool,
    size: Option<ZxSize>,
    style: StyleRefinement,
    focus: Option<FocusHandle>,
    on_checked_change: Option<ChangeHandler>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            aria_label: None,
            checked: None,
            default_checked: false,
            disabled: false,
            size: None,
            style: StyleRefinement::default(),
            focus: None,
            on_checked_change: None,
        }
    }

    /// 开关旁的文字,同时是可访问名称。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 只给读屏的名称,用于文字写在别处的开关。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// 受控状态:只回调,不自己翻转;父级不更新则滑块弹回原位。
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// 非受控时的初始状态。
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// 点击、Space、Enter,或拖过中点松手时调用。
    pub fn on_checked_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_checked_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Switch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 按住中的指针。
struct Press {
    /// 按下点的横坐标与那一刻滑块画出的位置。
    start: f32,
    base: f32,
    /// 拖动中滑块的位置。
    drag: Option<f32>,
    samples: VecDeque<(Instant, f32)>,
}

struct State {
    checked: bool,
    hovered: bool,
    key_held: bool,
    press: Option<Press>,
    /// 滑块的 x、y、宽、高。首帧直接放好。
    thumb: Option<[SpringValue; 4]>,
    focus: FocusHandle,
}

/// 轨道与滑块的尺寸。
#[derive(Clone, Copy)]
struct Metrics {
    width: f32,
    height: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Rest,
    Hover,
    Press,
}

impl Metrics {
    fn of(size: ZxSize) -> Self {
        match size {
            ZxSize::Default => Self {
                width: 34.0,
                height: 20.0,
            },
            ZxSize::Compact => Self {
                width: 28.0,
                height: 16.0,
            },
        }
    }

    /// 滑块相对轨道左上角的矩形;开启时多出来的宽度向左长。`at_end` 表示靠右。
    fn thumb(self, shape: Shape, at_end: bool) -> [f32; 4] {
        let rest = self.height - INSET * 2.0;
        let squash = if shape == Shape::Press {
            (rest / 4.0).round()
        } else {
            0.0
        };
        let width = rest
            + if shape == Shape::Hover {
                HOVER_GROW
            } else {
                squash
            };
        let x = if at_end {
            self.width - INSET - width
        } else {
            INSET
        };
        [x, INSET + squash / 2.0, width, rest - squash]
    }

    /// 拖动中滑块左缘能到的最右处。
    fn limit(self) -> f32 {
        self.width - INSET - self.thumb(Shape::Press, false)[2]
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            aria_label,
            checked,
            default_checked,
            disabled,
            size,
            style,
            focus,
            on_checked_change,
        } = self;
        let state = window.use_keyed_state(child_id(&id, "zx-switch"), cx, |_, cx| State {
            checked: default_checked,
            hovered: false,
            key_held: false,
            press: None,
            thumb: None,
            focus: cx.focus_handle(),
        });
        let controlled = checked;
        let checked = controlled.unwrap_or_else(|| state.read(cx).checked);
        let focus = focus.unwrap_or_else(|| state.read(cx).focus.clone());
        let focused = focus.is_focused(window);
        // 焦点移走后收不到 keyup。
        state.update(cx, |state, _| {
            if disabled {
                state.hovered = false;
                state.press = None;
            }
            state.key_held &= focused && !disabled;
        });

        let toggle: Toggle = Rc::new({
            let state = state.clone();
            move |window, cx| {
                let next = !controlled.unwrap_or_else(|| state.read(cx).checked);
                if controlled.is_none() {
                    state.update(cx, |state, cx| {
                        state.checked = next;
                        cx.notify();
                    });
                }
                if let Some(handler) = &on_checked_change {
                    handler(next, window, cx);
                }
            }
        });

        let zx = resolve_size(size, cx);
        let sizes = zx.sizes();
        let metrics = Metrics::of(zx);
        let rtl = gpui_kit::base::LayoutDirection::global(cx).is_rtl();

        let thumb = state.update(cx, |state, cx| {
            let shape = if state.press.is_some() || state.key_held {
                Shape::Press
            } else if state.hovered {
                Shape::Hover
            } else {
                Shape::Rest
            };
            let target = metrics.thumb(shape, checked != rtl);
            let drag = state.press.as_ref().and_then(|press| press.drag);
            let springs = state
                .thumb
                .get_or_insert_with(|| target.map(|v| SpringValue::pixels(v, Tier::Moderate, cx)));
            let mut rect = [0.0; 4];
            for (axis, (spring, to)) in springs.iter_mut().zip(target).enumerate() {
                rect[axis] = match drag {
                    // 拖动中横向位置归指针。
                    Some(x) if axis == 0 => {
                        spring.snap(x);
                        x
                    }
                    _ => spring.tick(to, window, cx),
                };
            }
            rect
        });

        let theme = cx.zx();
        let palette = theme.colors();
        let sharp = theme.radius() == Radius::Sharp;
        let radius = |height: f32| if sharp { px(0.) } else { px(height / 2.0) };
        let hovered = state.read(cx).hovered && !disabled;
        let track = match (checked, hovered) {
            (false, false) => color(palette.neutral),
            (false, true) => mix(palette.neutral, palette.overlay | 0xFF, 0.1),
            (true, false) => color(palette.accent),
            (true, true) => mix(palette.accent, 0x0000_00FF, 0.08),
        };
        let background = color(palette.background);
        let ring = color(palette.focus_ring);
        let ink = color(if checked {
            palette.foreground
        } else {
            palette.muted_foreground
        });
        let track = ease(child_id(&id, "zx-track"), track, Tier::Fast, window, cx);
        let ink = ease(child_id(&id, "zx-ink"), ink, Tier::Fast, window, cx);
        let ring_visible = focused && window.last_input_was_keyboard();
        let [x, y, width, height] = thumb;

        let switch = BaseSwitch::new(child_id(&id, "zx-track-control"))
            .checked(checked)
            .disabled(disabled)
            .track_focus(&focus)
            .when_some(aria_label.or_else(|| label.clone()), |this, label| {
                this.accessibility_label(label)
            })
            .relative()
            .flex_shrink_0()
            .w(px(metrics.width))
            .h(px(metrics.height))
            .when(!disabled, |this| {
                this.on_key_down({
                    let (state, toggle) = (state.clone(), toggle.clone());
                    move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.modifiers.modified() || event.is_held {
                            return;
                        }
                        match event.keystroke.key.as_str() {
                            "space" => state.update(cx, |state, cx| {
                                state.key_held = true;
                                cx.notify();
                            }),
                            // Enter 按下即切换;随后松开产生的点击在下面丢掉。
                            "enter" => {
                                window.prevent_default();
                                cx.stop_propagation();
                                toggle(window, cx);
                            }
                            _ => {}
                        }
                    }
                })
                .on_key_up({
                    let state = state.clone();
                    move |event: &KeyUpEvent, _, cx| {
                        if event.keystroke.key == "space" {
                            state.update(cx, |state, cx| {
                                state.key_held = false;
                                cx.notify();
                            });
                        }
                    }
                })
                .on_click({
                    let toggle = toggle.clone();
                    move |event, window, cx| {
                        // 指针点击由整行的手势处理,这里只认 Space 松开。
                        if matches!(
                            event,
                            ClickEvent::Keyboard(click) if click.button == KeyboardButton::Space
                        ) {
                            toggle(window, cx);
                        }
                    }
                })
            })
            .child(
                div()
                    .debug_selector(|| "zx-switch-track".into())
                    .absolute()
                    .inset(px(0.))
                    .rounded(radius(metrics.height))
                    .bg(track),
            )
            .child(
                div()
                    .debug_selector(|| "zx-switch-thumb".into())
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(width))
                    .h(px(height))
                    .rounded(radius(height))
                    .bg(rgba(0xFFFF_FFFF))
                    .shadow(box_shadows(&THUMB_SHADOW)),
            )
            .when(ring_visible, |this| {
                // 2px 背景色间隔,外面 1px 焦点色。
                this.child(
                    div()
                        .absolute()
                        .inset(px(-2.))
                        .border_2()
                        .border_color(background)
                        .rounded(radius(metrics.height + 4.0)),
                )
                .child(
                    div()
                        .debug_selector(|| "zx-switch-focus".into())
                        .absolute()
                        .inset(px(-3.))
                        .border_1()
                        .border_color(ring)
                        .rounded(radius(metrics.height + 6.0)),
                )
            });

        let mut row = div()
            .debug_selector(|| "zx-switch".into())
            .flex()
            .items_center()
            .gap(px(sizes.gap))
            .max_w_full()
            .px(px(sizes.pad_control))
            .py(px(match zx {
                ZxSize::Default => 8.0,
                ZxSize::Compact => 4.0,
            }))
            .when(disabled, |row| row.opacity(0.5))
            .when(!disabled, |row| row.cursor_pointer())
            .child(switch)
            .when_some(label, |row, label| {
                row.child(
                    div()
                        .min_w_0()
                        .zx_text(TextRole::Body, zx)
                        .text_color(ink)
                        .child(label),
                )
            });
        row.style().refine(&style);

        let gesture = move |pointer: Pointer, window: &mut Window, cx: &mut App| {
            gesture(&state, pointer, metrics, checked, rtl, &toggle, window, cx)
        };
        pointer_area(child_id(&id, "zx-gesture"), row, gesture, window, cx).disabled(disabled)
    }
}

#[allow(clippy::too_many_arguments)]
fn gesture(
    state: &Entity<State>,
    pointer: Pointer,
    metrics: Metrics,
    checked: bool,
    rtl: bool,
    toggle: &Toggle,
    window: &mut Window,
    cx: &mut App,
) {
    let now = cx.background_executor().now();
    let at = f32::from(pointer.position.x);
    // 松手后要切换时返回真。
    let flip = state.update(cx, |state, cx| {
        match pointer.phase {
            PointerPhase::Down => {
                let base = state
                    .thumb
                    .map_or(INSET, |[x, ..]| x.value());
                state.press = Some(Press {
                    start: at,
                    base,
                    drag: None,
                    samples: VecDeque::new(),
                });
            }
            PointerPhase::Move => {
                let Some(press) = &mut state.press else {
                    return false;
                };
                let delta = at - press.start;
                if press.drag.is_none() && delta.abs() < DRAG_THRESHOLD {
                    return false;
                }
                let x = (press.base + delta).clamp(INSET, metrics.limit());
                press.drag = Some(x);
                press.samples.push_back((now, x));
                while press
                    .samples
                    .front()
                    .is_some_and(|(at, _)| now.saturating_duration_since(*at) > SAMPLE_WINDOW)
                {
                    press.samples.pop_front();
                }
            }
            PointerPhase::Up => {
                let Some(press) = state.press.take() else {
                    return false;
                };
                cx.notify();
                let Some(x) = press.drag else {
                    return pointer.bounds.contains(&pointer.position);
                };
                // 过了行程中点为开,与从哪边拖起无关;RTL 下开在左端。
                let middle = (INSET + metrics.limit()) / 2.0;
                let next = if rtl { x < middle } else { x > middle };
                let velocity = velocity(&press.samples, now);
                if let Some([spring, ..]) = &mut state.thumb {
                    spring.set_velocity(velocity, cx);
                }
                return next != checked;
            }
            PointerPhase::Cancel => state.press = None,
            PointerPhase::Hover => {
                if state.hovered {
                    return false;
                }
                state.hovered = true;
            }
            PointerPhase::Leave => state.hovered = false,
        }
        cx.notify();
        false
    });
    if flip {
        toggle(window, cx);
    }
}

fn velocity(samples: &VecDeque<(Instant, f32)>, now: Instant) -> f32 {
    match (samples.front(), samples.back()) {
        (Some(&(first_at, first)), Some(&(last_at, last)))
            if last_at > first_at && now.saturating_duration_since(last_at) <= PAUSE =>
        {
            ((last - first) / (last_at - first_at).as_secs_f32()).clamp(-MAX_SPEED, MAX_SPEED)
        }
        _ => 0.0,
    }
}

/// `color-mix(in oklab, from, to amount)`,两色都不透明。
fn mix(from: u32, to: u32, amount: f32) -> Hsla {
    let lab = |value: u32| {
        let linear = |shift: u32| {
            let channel = ((value >> shift) & 0xFF) as f32 / 255.0;
            if channel <= 0.040_45 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        let (r, g, b) = (linear(24), linear(16), linear(8));
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        [
            0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        ]
    };
    let (from, to) = (lab(from), lab(to));
    let [lightness, a, b] = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * amount);
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let srgb = |linear: f32| {
        let linear = linear.clamp(0.0, 1.0);
        if linear <= 0.003_130_8 {
            linear * 12.92
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        }
    };
    Rgba {
        r: srgb(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
        g: srgb(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s),
        b: srgb(-0.004_196_086 * l - 0.703_418_6 * m + 1.707_614_7 * s),
        a: 1.0,
    }
    .into()
}
