//! 通道输入行。数值框静止时按住横向拖改数,不拖就松开进入编辑;键盘聚焦直接编辑。
//! HEX 是普通文本框。两者都在失焦或 `Enter` 时提交,`Escape` 丢弃草稿。

use std::cell::Cell;
use std::rc::Rc;

use nsh_core::element::input as editor;
use nsh_core::keymap::When;
use nsh_core::platform::Os;
use nsh_core::prelude::*;

use super::{Picker, rgba_of};
use crate::color::{
    ChannelSpec, ColorFormat, channel_text, channel_value, color_channels, hex_text,
    limit_channel, set_channel,
};
use crate::input::editor_text;
use crate::popover::EscapeClaim;
use crate::primitives::{Scrub, ScrubPhase, color_transition, scrub};
use crate::theme::{color, current_size, palette, radius, sizes};
use crate::tooltip::{tooltip, tooltip_group};
use crate::typography::{TextRole, type_role};

/// 开始横向拖动改数的距离(px)。
const SCRUB_START: f32 = 2.0;

pub(super) fn fields(picker: Picker) -> impl IntoElement {
    tooltip_group()
        .delay_duration(300.0)
        .child(dynamic(move || {
            let format = picker.format.get();
            untracked(|| {
                let hex = (format == ColorFormat::Hex).then(|| cell("Hex", hex_field(picker)));
                let channels = color_channels(format)
                    .iter()
                    .map(|spec| cell(spec.label, channel_field(picker, spec)));
                view()
                    .test_id("zx-color-fields")
                    .flex_row()
                    .gap(px(if format == ColorFormat::Hex {
                        8.0
                    } else {
                        4.0
                    }))
                    .child(hex)
                    .children(channels.collect::<Vec<_>>())
            })
        }))
}

/// 一列:等宽,悬停 300ms 出通道名。
fn cell(label: &'static str, field: impl IntoElement) -> impl IntoElement {
    view()
        .flex_grow(1.0)
        .basis(px(0.0))
        .min_w(px(0.0))
        .child(tooltip().content(label).side_offset(8.0).child(field))
}

/// 一个数值框的编辑状态。
#[derive(Clone)]
struct Draft {
    text: Signal<Option<String>>,
    node: ElementRef,
    focused: Signal<bool>,
    commit: Rc<dyn Fn(&str)>,
}

impl Draft {
    fn new(commit: impl Fn(&str) + 'static) -> Self {
        Draft {
            text: signal(None),
            node: element_ref(),
            focused: signal(false),
            commit: Rc::new(commit),
        }
    }

    fn submit(&self) {
        if let Some(text) = self.text.get_untracked() {
            self.text.set(None);
            (self.commit)(&text);
        }
    }

    fn discard(&self) {
        self.text.set(None);
        self.node.blur();
    }

    /// 聚焦时抢过来的键:输入框和外层弹层都收不到。
    fn bind(&self, key: &str, run: impl Fn(&Draft) + 'static) {
        let draft = self.clone();
        on_key_with(
            key,
            KeyOptions {
                when: When::Always,
                repeat: true,
                for_focus: true,
                ..Default::default()
            },
            move |_| run(&draft),
        );
    }

    fn input(&self, label: &'static str, value: impl Fn() -> String + 'static) -> Input {
        let (draft, focused) = (self.text, self.focused);
        let (blurred, submitted) = (self.clone(), self.clone());
        let (escaped, claim) = (self.clone(), use_context::<EscapeClaim>());
        let held = Cell::new(false);
        let node = self.node;
        effect(move || {
            // 离开时提交草稿
            let now = focused.get();
            if held.replace(now) && !now {
                untracked(|| blurred.submit());
            }
        });
        editor_text(editor())
            .element_ref(&node)
            .value(move || draft.get().unwrap_or_else(&value))
            .label(label)
            .auto_correct(false)
            .auto_capitalize(AutoCapitalize::None)
            .submit_behavior(SubmitBehavior::Submit)
            .w_full()
            .h_full()
            .min_w(px(0.0))
            .p(px(0.0))
            .border(px(0.0))
            .bg(rgba_of(0))
            .outline(px(0.0))
            .tabular_nums()
            // 触屏只放大字号
            .text_size(move || -> Length {
                px(if matches!(os(), Os::Ios | Os::Android) {
                    16.0
                } else {
                    type_role(TextRole::Body).size
                })
                .into()
            })
            .on_focus(move || {
                focused.set(true);
                if let Some(claim) = &claim {
                    let field = escaped.clone();
                    *claim.0.borrow_mut() = Some(Rc::new(move || {
                        let held = field.focused.get_untracked();
                        if held {
                            field.discard();
                        }
                        held
                    }));
                }
            })
            .on_blur(move || focused.set(false))
            .on_change(move |text: &str| draft.set(Some(text.to_owned())))
            .on_submit(move |_: &str| {
                submitted.submit();
                select_text(node);
            })
    }
}

/// 全选输入框里的文字。晚一帧:刚写进去的新值会把光标移到末尾。
/// (`ElementRef::select_all` 管的是可选文本的视图,对输入框无效。)
fn select_text(node: ElementRef) {
    request_animation_frame(move |_| node.set_selection(0, u32::MAX));
}

/// 数值框的外框:悬停、按下铺底,聚焦画 1px 环。
fn frame() -> View {
    let hovered = signal(false);
    color_transition(view())
        .relative()
        .flex_row()
        .items_center()
        .w_full()
        .h(move || -> Length { px(sizes(None).control).into() })
        .rounded(radius(|r| r.control))
        .bg(move || rgba_of(if hovered.get() { palette().hover } else { 0 }))
        .active(|s| s.bg(color(|p| p.active)))
        .focus_within(|s| {
            s.outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
                .outline_offset(px(-1.0))
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
}

/// `parseFloat`:取能解析的最长前缀。
fn parse_float(text: &str) -> Option<f64> {
    let text = text.trim_start();
    (1..=text.len())
        .rev()
        .filter(|&end| text.is_char_boundary(end))
        .find_map(|end| text[..end].parse::<f64>().ok().filter(|v| v.is_finite()))
}

fn scrub_id(label: &str) -> &'static str {
    match label {
        "Red" => "zx-color-scrub-red",
        "Green" => "zx-color-scrub-green",
        "Blue" => "zx-color-scrub-blue",
        "Hue" => "zx-color-scrub-hue",
        "Saturation" => "zx-color-scrub-saturation",
        "Lightness" => "zx-color-scrub-lightness",
        "Chroma" => "zx-color-scrub-chroma",
        _ => "zx-color-scrub-alpha",
    }
}

fn channel_field(picker: Picker, spec: &'static ChannelSpec) -> impl IntoElement {
    let suffix = if spec.label == "Alpha" { "%" } else { "" };
    let current = move || {
        let state = picker.current();
        channel_value(state.color, spec.channel, state.ok_hue)
    };
    let shown = move || {
        let state = picker.state.get();
        let value = channel_value(state.color, spec.channel, state.ok_hue);
        channel_text(value, spec) + suffix
    };
    // 拖动、方向键、`Home` / `End`:当场写入
    let apply = move |value: f64| {
        let next = limit_channel(value, spec);
        picker.change(set_channel(picker.current(), spec, next));
    };
    let draft = Draft::new(move |text| {
        if let Some(number) = parse_float(&text.replacen('%', "", 1)) {
            apply(number);
        }
    });
    let input = draft
        .input(spec.label, shown)
        .keyboard_type(KeyboardType::Decimal)
        // 数值框聚焦即全选;hex 框不全选,点哪儿光标落哪儿
        .select_text_on_focus(true)
        .text_center()
        .px(move || -> Length {
            px(if matches!(os(), Os::Ios | Os::Android) {
                4.0
            } else {
                8.0
            })
            .into()
        });

    let keys = draft.clone();
    effect(move || {
        if !keys.focused.get() {
            return;
        }
        keys.bind("escape", Draft::discard);
        for (key, step) in [
            ("up", spec.step),
            ("down", -spec.step),
            ("shift+up", spec.big),
            ("shift+down", -spec.big),
        ] {
            keys.bind(key, move |draft| {
                let typed = draft.text.get_untracked().and_then(|t| parse_float(&t));
                draft.text.set(None);
                apply(typed.unwrap_or_else(current) + step);
                select_text(draft.node);
            });
        }
        if !spec.wrap {
            for (key, to) in [("home", spec.min), ("end", spec.max)] {
                keys.bind(key, move |draft| {
                    draft.text.set(None);
                    apply(to);
                });
            }
        }
    });

    // 盖在没聚焦的输入框上:接住按下,横向拖改数,不拖就松开才聚焦
    let node = draft.node;
    let focused = draft.focused;
    // 累计值、上次的位移、不足 1px 的余数、是否已经开始拖
    let drag = stored((0.0_f64, 0.0_f32, 0.0_f32, false));
    let dragged = Rc::new(Cell::new(false));
    let pressed = dragged.clone();
    let cover = view()
        .absolute()
        .inset(px(0.0))
        .cursor(Cursor::EwResize)
        .focusable(false)
        .accessibility_elements_hidden(true)
        .test_id(scrub_id(spec.label))
        .pointer_events(move || {
            if focused.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .on_press(move |_: &PressEvent| {
            if !pressed.get() {
                node.focus();
            }
        });
    let cover = scrub(
        cover,
        Some(SCRUB_START),
        || false,
        move |step: Scrub| {
            if step.phase == ScrubPhase::Down {
                dragged.set(false);
                drag.replace((current(), 0.0, 0.0, false));
                return;
            }
            if step.phase != ScrubPhase::Move {
                return;
            }
            let (mut raw, last, mut carry, started) = drag.get();
            let delta = step.dx - last;
            if !started && step.dx.abs() < SCRUB_START {
                drag.replace((raw, step.dx, carry, false));
                return;
            }
            dragged.set(true);
            carry += delta;
            let pixels = carry.trunc();
            carry -= pixels;
            raw += f64::from(pixels)
                * if step.modifiers.shift {
                    spec.big
                } else {
                    spec.step
                };
            if !spec.wrap {
                raw = raw.clamp(spec.min, spec.max);
            }
            drag.replace((raw, step.dx, carry, true));
            apply(raw);
        },
    );

    frame().child(input).child(cover)
}

/// `#` 前缀加文本框,3/4/6/8 位 hex 有效,无效输入丢弃。
fn hex_field(picker: Picker) -> impl IntoElement {
    let draft = Draft::new(move |text| {
        let text = text.trim();
        let digits = text.strip_prefix('#').unwrap_or(text);
        if matches!(digits.len(), 3 | 4 | 6 | 8) && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            picker.pick(&format!("#{digits}"));
        }
    });
    let input = draft
        .input("Hex", move || hex_text(picker.state.get().color))
        .uppercase();
    let keys = draft.clone();
    effect(move || {
        if keys.focused.get() {
            keys.bind("escape", Draft::discard);
        }
    });
    let node = draft.node;
    frame()
        .px(px(8.0))
        .child(
            text("#")
                .mr(px(4.0))
                .text_size(move || -> Length { px(type_role(TextRole::Caption).size).into() })
                .text_color(move || {
                    let _ = current_size();
                    rgba(palette().muted_foreground)
                })
                .accessibility_elements_hidden(true),
        )
        .child(view().flex_1().min_w(px(0.0)).h_full().child(input))
        .on_press(move |_: &PressEvent| node.focus())
        // 只为点 `#` 和内距也能聚焦,Tab 只停在输入框上
        .focusable(false)
}
