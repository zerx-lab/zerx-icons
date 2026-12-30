//! 时间分段和它的时间列表(craft.md「时间分段」)。
//!
//! 焦点始终在输入框上,列表里的高亮行就是回车要提交的行;行高固定,滚动和高亮位置按
//! 行号算,不逐行测量。

use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::element::{layout_rtl, on_key_with};
use nsh_core::keymap::When;
use nsh_core::platform::{InputModality, Os};
use nsh_core::prelude::*;
use nsh_core::{FadingEdge, LineHeight};

use super::format::{self, Slot, Style};
use crate::glyphs::{Glyph, glyph};
use crate::input::{TOUCH_FONT, editor_text};
use crate::popover::{EscapeClaim, Popover, popover};
use crate::primitives::{Highlight, Item, Rect, color_transition, group, highlight};
use crate::theme::{color, palette, radii, radius, sizes};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, type_role, typed};

/// 列表内距与行间距。
const LIST_PAD: f32 = 4.0;
const ROW_GAP: f32 = 2.0;
/// 列表最高,以及上下渐隐。
const LIST_MAX: f32 = 240.0;
const FADE: f32 = 32.0;
/// 键盘移动时目标行离边缘至少这么远。
const PEEK: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Field {
    Single,
    Start,
    End,
}

impl Field {
    fn name(self) -> &'static str {
        match self {
            Field::Single => "Time",
            Field::Start => "Start time",
            Field::End => "End time",
        }
    }

    fn placeholder(self) -> &'static str {
        match self {
            Field::Single => "Time",
            Field::Start => "Start",
            Field::End => "End",
        }
    }

    fn id(self) -> &'static str {
        match self {
            Field::Single => "zx-date-picker-time",
            Field::Start => "zx-date-picker-start",
            Field::End => "zx-date-picker-end",
        }
    }
}

/// 时间分段从选择器拿到的接线。
#[derive(Clone)]
pub(super) struct TimeContext {
    pub time: Memo<Option<u32>>,
    pub range: Memo<Option<(u32, u32)>>,
    pub step: Prop<u32>,
    pub style: Memo<Style>,
    pub twelve: Memo<bool>,
    pub disabled: Memo<bool>,
    /// 打开着时间列表的分段。
    pub open: Signal<Option<Field>>,
    /// 整个字段,时间弹层的遮挡层在它这里留口。
    pub hole: ElementRef,
    /// 分段左右内距、图标与文字间距。
    pub pad: Memo<f32>,
    pub gap: Memo<f32>,
    /// 分段与其高亮的圆角。
    pub inner_radius: Memo<f32>,
    /// 两行时分段高。
    pub row_height: Memo<Option<f32>>,
    pub commit: Rc<dyn Fn(Field, u32)>,
}

fn text_size() -> f32 {
    if matches!(os(), Os::Ios | Os::Android) {
        TOUCH_FONT
    } else {
        type_role(TextRole::Body).size
    }
}

/// 一行时间文字,与输入框里的字同大小,量出来的宽度才对得上。
pub(super) fn field_text(content: impl IntoReactive<SharedString>) -> View {
    typed(
        view()
            .whitespace_nowrap()
            .child(typed(text(content), TextRole::Body, Weight::NORMAL)
                .text_size(|| -> Length { px(text_size()).into() })
                .tabular_nums()),
        TextRole::Body,
        Weight::NORMAL,
    )
}

/// 不占高度、只撑宽度的占位。
pub(super) fn measure(child: impl IntoElement) -> View {
    view()
        .h(px(0.0))
        .overflow_hidden()
        .opacity(0.0)
        .accessibility_elements_hidden(true)
        .child(child)
}

/// 时间列表的行高与各行顶边。
fn row_height() -> f32 {
    sizes(None).control
}

fn row_top(index: usize) -> f32 {
    LIST_PAD + index as f32 * (row_height() + ROW_GAP)
}

/// 打开着的列表:键盘与输入要动它的高亮和滚动位置。
#[derive(Clone)]
struct List {
    highlight: Highlight,
    viewport: ElementRef,
    /// 视口高度和滚动偏移。
    seen: Stored<(f32, f32)>,
}

#[derive(Clone)]
struct Segment {
    ctx: TimeContext,
    field: Field,
    value: Memo<Option<u32>>,
    label: Memo<SharedString>,
    shown: Signal<String>,
    dirty: Signal<bool>,
    active: Signal<Option<usize>>,
    /// 打开那一刻的当前时间。
    now: Signal<u32>,
    slots: Memo<Rc<Vec<Slot>>>,
    list: Stored<Option<List>>,
}

impl Segment {
    fn is_open(&self) -> bool {
        self.ctx.open.get_untracked() == Some(self.field)
    }

    fn open(&self) {
        if !self.is_open() && !self.ctx.disabled.get_untracked() {
            self.now.set(crate::date::local_now().1);
            self.ctx.open.set(Some(self.field));
        }
    }

    fn close(&self) {
        self.active.set(None);
        if self.is_open() {
            self.ctx.open.set(None);
        }
    }

    fn settle(&self) {
        self.dirty.set(false);
        self.shown.set(self.label.get_untracked().to_string());
    }

    /// 结束时间里不晚于开始的值丢弃。
    fn commit(&self, time: Option<u32>) {
        let start = match self.field {
            Field::End => self.ctx.range.get_untracked().map(|(start, _)| start),
            _ => None,
        };
        if let Some(time) = time
            && start.is_none_or(|start| time > start)
        {
            (self.ctx.commit)(self.field, time);
        }
        self.settle();
    }

    /// 草稿能解析就提交它。
    fn commit_draft(&self) {
        let draft = self
            .dirty
            .get_untracked()
            .then(|| self.shown.with_untracked(|text| format::parse_time(text)))
            .flatten();
        self.commit(draft);
    }

    /// 打开时居中的行:当前值,没有则最接近后备时间。
    fn home(&self) -> usize {
        let now = self.now.get_untracked();
        let fallback = match self.field {
            Field::End => {
                let start = self.ctx.range.get_untracked().map(|(start, _)| start);
                (start.unwrap_or(now) + 60).min(format::LAST_MINUTE)
            }
            _ => now,
        };
        let target = self.value.get_untracked().unwrap_or(fallback);
        self.slots
            .with_untracked(|slots| format::nearest_slot(slots, target))
    }

    /// 高亮移到第 `index` 行并滚过去。
    fn point(&self, index: usize, center: bool) {
        self.active.set(Some(index));
        let Some(list) = self.list.with(|list| list.clone()) else {
            return;
        };
        list.highlight.set(Some(index));
        let (height, offset) = list.seen.with(|seen| *seen);
        if height <= 0.0 {
            return;
        }
        let (top, row) = (row_top(index), row_height());
        let count = self.slots.with_untracked(|slots| slots.len());
        let limit = (row_top(count) - ROW_GAP + LIST_PAD - height).max(0.0);
        let next = if center {
            top - (height - row) / 2.0
        } else if top - PEEK < offset {
            top - PEEK
        } else if top + row + PEEK > offset + height {
            top + row + PEEK - height
        } else {
            return;
        }
        .clamp(0.0, limit);
        list.seen.with(|seen| seen.1 = next);
        list.viewport.scroll_to(point(px(0.0), px(next)), false);
    }

    /// 高亮停在离草稿最近的一行;解析不了时不动。
    fn locate(&self) {
        let Some(time) = self.shown.with_untracked(|text| format::parse_time(text)) else {
            return;
        };
        let index = self
            .slots
            .with_untracked(|slots| format::nearest_slot(slots, time));
        self.point(index, true);
    }

    fn step(&self, forward: bool) {
        if !self.is_open() {
            return self.open();
        }
        let count = self.slots.with_untracked(|slots| slots.len());
        let from = self.active.get_untracked().unwrap_or_else(|| self.home());
        let next = if forward {
            (from + 1).min(count.saturating_sub(1))
        } else {
            from.saturating_sub(1)
        };
        self.point(next, false);
        let Some(slot) = self.slots.with_untracked(|slots| slots.get(next).copied()) else {
            return;
        };
        let (style, twelve) = (self.ctx.style.get_untracked(), self.ctx.twelve.get_untracked());
        self.shown.set(format::format_time(slot.time, style, twelve));
        self.dirty.set(true);
    }

    fn enter(&self) {
        let draft = self
            .dirty
            .get_untracked()
            .then(|| self.shown.with_untracked(|text| format::parse_time(text)))
            .flatten();
        let row = self.active.get_untracked().filter(|_| self.is_open()).and_then(|index| {
            self.slots
                .with_untracked(|slots| slots.get(index).map(|slot| slot.time))
        });
        self.commit(draft.or(row));
        self.close();
    }

    /// `Escape` 和外部点击以外的关闭理由都走这里:提交能解析的草稿。
    fn leave(&self) {
        self.commit_draft();
        self.close();
    }
}

/// `[图标][输入框][结束分段另有时长]`;`item` 是它在整组高亮里的登记。
pub(super) fn segment(ctx: TimeContext, field: Field, item: Item) -> impl IntoElement {
    let value = {
        let (time, range) = (ctx.time, ctx.range);
        computed(move || match field {
            Field::Single => time.get(),
            Field::Start => range.get().map(|(start, _)| start),
            Field::End => range.get().map(|(_, end)| end),
        })
    };
    let label = {
        let (style, twelve) = (ctx.style, ctx.twelve);
        computed(move || {
            SharedString::from(
                value
                    .get()
                    .map(|time| format::format_time(time, style.get(), twelve.get()))
                    .unwrap_or_default(),
            )
        })
    };
    let now = signal(crate::date::local_now().1);
    let slots = {
        let (range, step) = (ctx.range, ctx.step);
        computed(move || {
            Rc::new(match field {
                Field::End => format::end_slots(
                    range.get().map(|(start, _)| start),
                    step.get(),
                    now.get(),
                ),
                _ => format::time_slots(step.get()),
            })
        })
    };
    let segment = Segment {
        ctx: ctx.clone(),
        field,
        value,
        label,
        shown: signal(label.get_untracked().to_string()),
        dirty: signal(false),
        active: signal(None),
        now,
        slots,
        list: stored(None),
    };
    let (shown, dirty) = (segment.shown, segment.dirty);
    effect(move || {
        let label = label.get();
        untracked(|| {
            if !dirty.get_untracked() {
                shown.set(label.to_string());
            }
        });
    });

    let node = item.node();
    let input = element_ref();
    let focused = signal(false);
    let keyboard = signal(false);
    let open = {
        let state = ctx.open;
        computed(move || state.get() == Some(field))
    };
    let list_ref = element_ref();

    let keys = segment.clone();
    effect(move || {
        if !focused.get() {
            return;
        }
        let bind = |key: &str, repeat: bool, run: Box<dyn Fn()>| {
            on_key_with(
                key,
                KeyOptions {
                    when: When::Always,
                    repeat,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| run(),
            );
        };
        for (key, forward) in [("down", true), ("up", false)] {
            let segment = keys.clone();
            bind(key, true, Box::new(move || segment.step(forward)));
        }
        // 列表关着、没有草稿时放行,让外层关闭
        if open.get() || keys.dirty.get() {
            let segment = keys.clone();
            bind(
                "escape",
                false,
                Box::new(move || {
                    segment.settle();
                    segment.close();
                }),
            );
        }
    });

    let measures = {
        let (style, twelve) = (ctx.style, ctx.twelve);
        dynamic(move || {
            let (style, twelve) = (style.get(), twelve.get());
            [10 * 60, 22 * 60, 12 * 60, 0]
                .into_iter()
                .map(|time| {
                    measure(field_text(SharedString::from(format::format_time(
                        time, style, twelve,
                    ))))
                    .into_element()
                })
                .collect::<Vec<_>>()
        })
    };

    let (changed, submitted, focusing, blurring, pressed_input) = (
        segment.clone(),
        segment.clone(),
        segment.clone(),
        segment.clone(),
        segment.clone(),
    );
    let disabled = ctx.disabled;
    let field_input = editor_text(input_element())
        .element_ref(&input)
        .absolute()
        .inset(px(0.0))
        .tabular_nums()
        .value(move || shown.get())
        .placeholder(field.placeholder().to_owned())
        .select_text_on_focus(true)
        .auto_correct(false)
        .auto_capitalize(AutoCapitalize::None)
        .submit_behavior(SubmitBehavior::Submit)
        .disabled(move || disabled.get())
        .test_id(field.id())
        .role(AccessibilityRole::Combobox)
        .label(field.name())
        .accessibility_state(move || AccessibilityState {
            expanded: Some(open.get()),
            has_popup: true,
            disabled: disabled.get(),
            ..AccessibilityState::default()
        })
        .accessibility_controls(move || open.get().then_some(list_ref))
        .on_change(move |text: &str| {
            changed.dirty.set(true);
            changed.shown.set(text.to_owned());
            changed.open();
            changed.locate();
        })
        .on_submit(move |_: &str| submitted.enter())
        .on_focus(move || {
            focused.set(true);
            keyboard.set(input_modality() == Some(InputModality::Keyboard));
            focusing.open();
        })
        .on_blur(move || {
            focused.set(false);
            blurring.leave();
        })
        .on_press(move |_: &PressEvent| pressed_input.open());

    let sizer = view()
        .relative()
        .flex_col()
        .justify_center()
        .flex_shrink_0()
        .child(measures)
        .child(measure(field_text(SharedString::from(field.placeholder()))))
        .child(measure(field_text(Prop::bind(move || {
            SharedString::from(shown.get())
        }))))
        .child(view().opacity(0.0).child(field_text(SharedString::from(" "))))
        .child(field_input);

    let icon = dynamic(move || {
        let shape = match field {
            Field::End if layout_rtl() => Glyph::ArrowLeft,
            Field::End => Glyph::ArrowRight,
            _ => Glyph::Clock,
        };
        view()
            .flex_shrink_0()
            .accessibility_elements_hidden(true)
            .text_color(color(|p| p.muted_foreground))
            .child(glyph(shape))
            .into_element()
    });

    let (pressed, inner, pad, gap, height) = (
        segment.clone(),
        ctx.inner_radius,
        ctx.pad,
        ctx.gap,
        ctx.row_height,
    );
    let mut body = view()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .self_stretch()
        .h(move || -> Length {
            height
                .get()
                .map_or(Length::Auto, |height| px(height).into())
        })
        .gap(move || -> Length { px(gap.get()).into() })
        .px(move || -> Length { px(pad.get()).into() })
        .rounded(move || -> Length { px(inner.get()).into() })
        .outline(px(1.0))
        .outline_offset(px(-1.0))
        .outline_color(move || -> AdaptiveColor {
            rgba(if focused.get() && keyboard.get() {
                palette().focus_ring
            } else {
                0
            })
            .into()
        })
        .cursor(Cursor::Text)
        .on_press(move |_: &PressEvent| {
            if !pressed.ctx.disabled.get_untracked() {
                input.focus();
                pressed.open();
            }
        })
        .focusable(false)
        .child(icon)
        .child(sizer);
    if field == Field::End {
        let (range, editing) = (ctx.range, segment.dirty);
        body = body.child(
            typed(
                text(move || {
                    SharedString::from(
                        range
                            .get()
                            .map(|(start, end)| format::format_duration(end.saturating_sub(start)))
                            .unwrap_or_default(),
                    )
                }),
                TextRole::Body,
                Weight::NORMAL,
            )
            .flex_shrink_0()
            .whitespace_nowrap()
            .tabular_nums()
            .ml(move || -> Length {
                px(if sizes(None).control < 32.0 { 2.0 } else { 0.0 }).into()
            })
            .text_color(color(|p| p.muted_foreground))
            // 编辑结束时间时让位,但宽度保留
            .opacity(move || if open.get() || editing.get() { 0.0_f32 } else { 1.0 }),
        );
    }

    let close = {
        let segment = segment.clone();
        // 点在外面:同网页端的失焦,提交草稿并让出焦点
        Rc::new(move || {
            segment.leave();
            input.blur();
        })
    };
    let available = signal(LIST_MAX);
    let content = segment.clone();
    view()
        .flex_row()
        .flex_shrink_0()
        .self_stretch()
        .child(color_transition(item.attach(body)))
        .child(popover(
            Popover {
                open,
                close,
                anchor: node,
                hole: ctx.hole,
                available,
                initial_focus: element_ref(),
                trigger: element_ref(),
            },
            radius(|r| r.container.min(12.0)),
            move || time_list(content.clone(), list_ref, available),
        ))
}

fn input_element() -> Input {
    nsh_core::element::input()
}

fn time_list(segment: Segment, list_ref: ElementRef, available: Signal<f32>) -> impl IntoElement {
    // 浮层的 `Escape` 绑定优先于输入框的:在这里接走,丢弃草稿而不是当成点外部提交
    if let Some(claim) = use_context::<EscapeClaim>() {
        let segment = segment.clone();
        *claim.0.borrow_mut() = Some(Rc::new(move || {
            segment.settle();
            segment.close();
            true
        }));
    }
    let group = group();
    let lit = highlight(group.clone());
    let viewport = element_ref();
    let seen = stored((0.0_f32, 0.0_f32));
    segment.list.with(|list| {
        *list = Some(List {
            highlight: lit.clone(),
            viewport,
            seen,
        });
    });
    let holder = segment.list;
    cleanup(move || {
        holder.try_with(|list| *list = None);
    });

    let (field, slots, value) = (segment.field, segment.slots, segment.value);
    let with_duration = {
        let range = segment.ctx.range;
        computed(move || field == Field::End && range.get().is_some())
    };
    let width = signal(0.0_f32);
    let time_width = signal(0.0_f32);
    // 行的位置按行号算好交给高亮
    let rects = group.clone();
    effect(move || {
        let (count, width, height) = (slots.with(|slots| slots.len()), width.get(), row_height());
        rects.rects.set(
            (0..count)
                .map(|index| {
                    let rect = Rect {
                        x: LIST_PAD,
                        y: row_top(index),
                        width: (width - 2.0 * LIST_PAD).max(0.0),
                        height,
                    };
                    (index, rect)
                })
                .collect::<BTreeMap<_, _>>(),
        );
    });

    let (style, twelve) = (segment.ctx.style, segment.ctx.twelve);
    // 时间列同宽,时长才能对齐成一列
    let samples = dynamic(move || {
        let (style, twelve) = (style.get(), twelve.get());
        view()
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .items_start()
            .on_layout(move |bounds: &Bounds<Points>| time_width.set(bounds.size.width.0))
            .children([10 * 60, 22 * 60, 12 * 60, 0].map(|time| {
                measure(field_text(SharedString::from(format::format_time(
                    time, style, twelve,
                ))))
            }))
            .into_element()
    });

    let (rows_of, lit_rows) = (segment.clone(), lit.clone());
    let rows = dynamic(move || {
        let (style, twelve) = (style.get(), twelve.get());
        let durations = with_duration.get();
        let current = value.get();
        slots.with(|slots| {
            slots
                .iter()
                .enumerate()
                .map(|(index, slot)| {
                    let row = Row {
                        index,
                        slot: *slot,
                        selected: current == Some(slot.time),
                        label: format::format_time(slot.time, style, twelve),
                        duration: slot
                            .duration
                            .filter(|_| durations)
                            .map(format::format_duration),
                    };
                    option(rows_of.clone(), lit_rows.clone(), row, time_width).into_element()
                })
                .collect::<Vec<_>>()
        })
    });

    let (moved, left, pressed) = (segment.clone(), segment.clone(), segment.clone());
    let pointed = lit.clone();
    let list = view()
        .element_ref(&list_ref)
        .relative()
        .flex_col()
        .p(px(LIST_PAD))
        .gap(px(ROW_GAP))
        .min_w(move || -> Length { px(if with_duration.get() { 180.0 } else { 112.0 }).into() })
        .role(AccessibilityRole::Listbox)
        .label(field.name())
        .on_layout(move |bounds: &Bounds<Points>| width.set(bounds.size.width.0))
        .on_mouse_move(move |event: &MouseEvent| {
            if event.pointer_type == PointerType::Touch {
                return;
            }
            let at = (event.position.y.0 - LIST_PAD) / (row_height() + ROW_GAP);
            let count = moved.slots.with_untracked(|slots| slots.len());
            if at >= 0.0 && (at as usize) < count {
                moved.active.set(Some(at as usize));
                pointed.set(Some(at as usize));
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            if let Some(list) = left.list.with(|list| list.clone()) {
                list.highlight.set(None);
            }
        })
        .child(samples)
        .child(lit.follower_view().bg(color(|p| p.hover)).rounded(row_radius))
        .child(rows);

    let placed = stored(false);
    scroll()
        .element_ref(&viewport)
        .max_h(move || -> Length { px(LIST_MAX.min(available.get())).into() })
        .fading_edge_length(|| FadingEdge {
            start: px(FADE),
            end: px(FADE),
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            seen.with(|seen| seen.0 = bounds.size.height.0);
            // 每次打开只居中一次
            if bounds.size.height.0 > 0.0 && !placed.with(|done| std::mem::replace(done, true)) {
                pressed.point(pressed.home(), true);
            }
        })
        .on_scroll(move |event: &ScrollEvent| seen.with(|seen| seen.1 = event.offset.y.0))
        .child(list)
}

fn row_radius() -> Length {
    px(radii().item.min(8.0)).into()
}

struct Row {
    index: usize,
    slot: Slot,
    selected: bool,
    label: String,
    duration: Option<String>,
}

fn option(
    segment: Segment,
    lit: Highlight,
    row: Row,
    time_width: Signal<f32>,
) -> impl IntoElement {
    let (index, time, selected) = (row.index, row.slot.time, row.selected);
    let highlighted = computed(move || lit.active() == Some(index));
    let weight = if selected {
        Weight::SEMIBOLD
    } else {
        Weight::NORMAL
    };
    let mut option = view()
        .relative()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .gap(px(6.0))
        .h(move || -> Length { px(row_height()).into() })
        .px(move || -> Length { px(if sizes(None).control < 32.0 { 6.0 } else { 8.0 }).into() })
        .whitespace_nowrap()
        .tabular_nums()
        .cursor(Cursor::Pointer)
        .focusable(false)
        .role(AccessibilityRole::Option)
        .accessibility_state(AccessibilityState {
            selected,
            ..AccessibilityState::default()
        })
        .test_id(&format!("zx-time-{}", format::time_of(time)))
        .on_press(move |_: &PressEvent| {
            segment.commit(Some(time));
            segment.close();
        })
        .child(
            typed(
                text(SharedString::from(row.label)),
                TextRole::Body,
                weight,
            )
            .min_w(move || -> Length { px(time_width.get()).into() })
            .line_height(LineHeight::from(px(20.0)))
            .text_color(move || -> AdaptiveColor {
                let p = palette();
                rgba(if selected || highlighted.get() {
                    p.foreground
                } else {
                    p.muted_foreground
                })
                .into()
            }),
        );
    if let Some(duration) = row.duration {
        option = option.child(
            typed(
                text(SharedString::from(duration)),
                TextRole::Body,
                Weight::NORMAL,
            )
            .text_color(move || -> AdaptiveColor {
                rgba(crate::field::faded(palette().muted_foreground, 0.6)).into()
            }),
        );
    }
    color_transition(option)
}
