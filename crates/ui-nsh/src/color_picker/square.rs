//! 色彩方块:横轴饱和度、纵轴明度的二维拖动区,键盘用方向键。

use nsh_core::canvas::CanvasGradient;
use nsh_core::keymap::When;
use nsh_core::prelude::*;
use nsh_core::{TouchEvent, TouchPhase};

use super::{CONTENT, Picker, area, corner, rgba_of};
use crate::color::{ColorState, Hsva, hsv_to_rgb};
use crate::theme::{RadiusStyle, color, config};

const HEIGHT: f32 = 156.0;
/// 拇指和幽灵圈的直径。
const DOT: f32 = 18.0;

fn round_dot() -> Length {
    px(if config().radius == RadiusStyle::Sharp {
        0.0
    } else {
        DOT / 2.0
    })
    .into()
}

fn unit(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
}

/// 拇指或幽灵圈:中心在 `at` 处,可超出方块边缘一半。
fn dot(at: impl Fn() -> (f32, f32) + Copy + 'static) -> View {
    view()
        .absolute()
        .left(move || -> Length { px(at().0 - DOT / 2.0).into() })
        .top(move || -> Length { px(at().1 - DOT / 2.0).into() })
        .w(px(DOT))
        .h(px(DOT))
        .rounded(round_dot)
        .pointer_events(PointerEvents::None)
}

fn ring(spread: f32, color: u32) -> [BoxShadow; 1] {
    [BoxShadow {
        offset_x: px(0.0),
        offset_y: px(0.0),
        blur: px(0.0),
        spread: px(spread),
        color: rgba(color).into(),
        inset: false,
    }]
}

pub(super) fn square(picker: Picker, node: ElementRef) -> impl IntoElement {
    // 按住的触点
    let held = signal(None::<u32>);
    // 鼠标悬停处,夹在方块内
    let ghost = signal(None::<(f32, f32)>);
    let focused = signal(false);

    let pick = move |s: f64, v: f64| {
        let state = picker.current();
        picker.change(ColorState {
            color: Hsva {
                s: unit(s),
                v: unit(v),
                ..state.color
            },
            ok_hue: state.ok_hue,
        });
    };
    let at = move |x: f32, y: f32| {
        pick(
            f64::from(x / CONTENT),
            1.0 - unit(f64::from(y / HEIGHT)),
        );
    };

    effect(move || {
        if !focused.get() {
            return;
        }
        for (key, ds, dv) in [
            ("left", -0.01, 0.0),
            ("right", 0.01, 0.0),
            ("up", 0.0, 0.01),
            ("down", 0.0, -0.01),
            ("shift+left", -0.1, 0.0),
            ("shift+right", 0.1, 0.0),
            ("shift+up", 0.0, 0.1),
            ("shift+down", 0.0, -0.1),
        ] {
            // 抢走方向键,页面不跟着滚
            on_key_with(
                key,
                KeyOptions {
                    when: When::Always,
                    repeat: true,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    let color = picker.current().color;
                    pick(color.s + ds, color.v + dv);
                },
            );
        }
    });

    let gradients = canvas(move || {
        let hue = hsv_to_rgb(picker.state.get().color.h, 1.0, 1.0);
        let [r, g, b] = [hue.r, hue.g, hue.b].map(|c| (c * 255.0).round() as u8);
        let across = CanvasGradient::linear(point(px(0.0), px(0.0)), point(px(CONTENT), px(0.0)))
            .add_color_stop(Percentage(0.0), rgba(0xFFFF_FFFF))
            .add_color_stop(Percentage(1.0), rgba(u32::from_be_bytes([r, g, b, 0xFF])));
        let up = CanvasGradient::linear(point(px(0.0), px(HEIGHT)), point(px(0.0), px(0.0)))
            .add_color_stop(Percentage(0.0), rgba(0x0000_00FF))
            .add_color_stop(Percentage(1.0), rgba(0x0000_0000));
        Painter::new()
            .begin_path()
            .round_rect(area(CONTENT, HEIGHT), px(corner(0.0, 12.0)))
            .clip()
            .fill_style(across)
            .fill_rect(px(0.0), px(0.0), px(CONTENT), px(HEIGHT))
            .fill_style(up)
            .fill_rect(px(0.0), px(0.0), px(CONTENT), px(HEIGHT))
    })
    .w(px(CONTENT))
    .h(px(HEIGHT));

    let thumb = dot(move || {
        let color = picker.state.get().color;
        (
            color.s as f32 * CONTENT,
            (1.0 - color.v) as f32 * HEIGHT,
        )
    })
    .border(px(1.0))
    .border_color(Rgba::from(rgba(0xFFFF_FFFF)))
    .bg(move || {
        let [r, g, b] = picker.rgb();
        rgba_of(u32::from_be_bytes([r, g, b, 0xFF]))
    })
    .shadow(ring(1.0, 0x0000_00FF));

    let phantom = when(
        move || ghost.get().is_some() && held.get().is_none(),
        move || {
            dot(move || ghost.get().unwrap_or_default())
                .test_id("zx-color-ghost")
                .border(px(2.0))
                .border_color(Rgba::from(rgba(0xFFFF_FF8C)))
                .shadow(ring(1.0, 0x0000_0033))
        },
    );

    view()
        .element_ref(&node)
        .test_id("zx-color-square")
        .relative()
        .w(px(CONTENT))
        .h(px(HEIGHT))
        .rounded(move || -> Length { px(corner(0.0, 12.0)).into() })
        .cursor(Cursor::None)
        .focusable(true)
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_color(color(|p| p.focus_ring))
                .outline_offset(px(0.0))
        })
        .role(AccessibilityRole::Group)
        .label("Saturation and brightness")
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        // 可按才能拿到焦点
        .on_press(|_: &PressEvent| {})
        .claim_touches(TouchClaim::on_start().ask(|request: &ClaimRequest| request.claim()))
        .keep_touches(true)
        .on_touch(move |event: &TouchEvent| {
            let Some(touch) = event.points.iter().find(|point| point.changed) else {
                return;
            };
            let (x, y) = (touch.location.x.0, touch.location.y.0);
            match event.phase {
                TouchPhase::Start => {
                    // 只认主键、触摸和笔
                    if touch.pointer_type == PointerType::Mouse && touch.pressure == 0.0 {
                        return;
                    }
                    held.set(Some(touch.id));
                    node.focus();
                    at(x, y);
                }
                TouchPhase::Move if held.get_untracked() == Some(touch.id) => at(x, y),
                TouchPhase::End | TouchPhase::Cancel
                    if held.get_untracked() == Some(touch.id) =>
                {
                    held.set(None);
                }
                _ => {}
            }
        })
        .on_mouse_move(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                ghost.set(Some((
                    event.position.x.0.clamp(0.0, CONTENT),
                    event.position.y.0.clamp(0.0, HEIGHT),
                )));
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| ghost.set(None))
        .child(view().pointer_events(PointerEvents::None).child(gradients))
        .child(thumb)
        .child(phantom)
}
