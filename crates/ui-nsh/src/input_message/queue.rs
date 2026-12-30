//! 内置队列行:文本框上方,队首在上。可拖动重排,键盘可编辑、移除、换位。

use std::collections::HashMap;
use std::rc::Rc;

use nsh_base::button as base_button;
use nsh_core::element::{os, request_animation_frame};
use nsh_core::keymap::Keystroke;
use nsh_core::platform::Os;
use nsh_core::TransformKind;
use nsh_core::prelude::*;

use super::QueuedMessage;
use super::region::{Exiting, region};
use crate::button::ring;
use crate::glyphs::{Glyph, glyph_with};
use crate::primitives::{
    DragAxis, DragMove, DragSnap, Layout, LayoutApi, Tier, color_transition, drag, layout,
    travel,
};
use crate::theme::{Size, color, reduced_motion};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

/// 队列行固定的圆角,不随 shape 变。
const ROW_RADIUS: f32 = 8.0;
/// 行进出时的缩放。
const ROW_SCALE: f32 = 0.97;

/// 行里能做的事,由输入框实现。
#[derive(Clone)]
pub(super) struct QueueActions {
    pub edit: Rc<dyn Fn(&str)>,
    pub remove: Rc<dyn Fn(&str)>,
    /// 把这一项挪到下标 `usize`。
    pub move_to: Rc<dyn Fn(&str, usize)>,
    pub focus_field: Rc<dyn Fn()>,
}

/// 卡片与队列行里显示、读屏念的文字。
pub(super) fn queued_text(item: &QueuedMessage) -> SharedString {
    if !item.text.is_empty() {
        item.text.clone().into()
    } else if item.files.len() == 1 {
        "1 attachment".into()
    } else {
        format!("{} attachments", item.files.len()).into()
    }
}

/// 按按键名解析成 [`KeyCapture`] 用的键。
pub(super) fn keystrokes(names: &[&str]) -> Vec<Keystroke> {
    let os = os();
    names
        .iter()
        .filter_map(|name| Keystroke::parse(name, os).ok())
        .collect()
}

#[derive(Clone)]
struct Rows {
    shown: Exiting<QueuedMessage>,
    actions: QueueActions,
    /// 各行的引用,移除、换位后交还焦点。
    nodes: Stored<HashMap<SharedString, ElementRef>>,
    size: Prop<Option<Size>>,
}

impl Rows {
    /// 未退场的 id,按显示顺序。
    fn live(&self) -> Vec<SharedString> {
        self.shown.entries.with_untracked(|entries| {
            entries
                .iter()
                .filter(|entry| !entry.leaving)
                .map(|entry| entry.key.clone())
                .collect()
        })
    }

    /// 移除并把焦点交给同下标的行,否则上一行,否则文本框。
    fn remove(&self, id: &str) {
        let live = self.live();
        let at = live.iter().position(|kept| **kept == *id).unwrap_or(0);
        let next = live
            .get(at + 1)
            .or_else(|| at.checked_sub(1).and_then(|at| live.get(at)));
        match next.and_then(|next| self.nodes.with(|nodes| nodes.get(next).copied())) {
            Some(node) => node.focus(),
            None => (self.actions.focus_field)(),
        }
        (self.actions.remove)(id);
    }

    /// Alt+↑/↓:与邻项交换,焦点跟着这一项。
    fn nudge(&self, id: &str, down: bool) {
        let Some(at) = self.live().iter().position(|kept| **kept == *id) else {
            return;
        };
        let to = if down { at + 1 } else { at.wrapping_sub(1) };
        if to >= self.live().len() {
            return;
        }
        (self.actions.move_to)(id, to);
        if let Some(node) = self.nodes.with(|nodes| nodes.get(id).copied()) {
            request_animation_frame(move |_| node.focus());
        }
    }
}

pub(super) fn queue_rows(
    queue: impl Fn() -> Vec<QueuedMessage> + Copy + 'static,
    open: impl Fn() -> bool + Copy + 'static,
    actions: QueueActions,
    size: Prop<Option<Size>>,
) -> impl IntoElement {
    let shown = Exiting::new(move || {
        queue()
            .into_iter()
            .map(|item| (SharedString::from(item.id.clone()), item))
            .collect()
    });
    let rows = Rows {
        shown,
        actions,
        nodes: stored(HashMap::new()),
        size,
    };
    region(
        open,
        true,
        |outer| outer,
        move || {
            let rows = rows.clone();
            let exited = rows.clone();
            let list = component_ref::<Layout>();
            layout()
                .items(move || shown.items())
                .component_ref(&list)
                .render(move |key: &SharedString| row(rows.clone(), list, key.clone()))
                .on_exit(move |key: &SharedString| {
                    exited.nodes.with(|nodes| nodes.remove(key));
                    shown.exited(key);
                })
                .gap(px(4.0))
                .pb(px(4.0))
        },
    )
}

fn row(rows: Rows, list: ComponentRef<Layout>, key: SharedString) -> impl IntoElement {
    let shown = rows.shown;
    let id = key.clone();
    let entry = computed(move || shown.get(&id));
    let leaving = computed(move || entry.get().is_none_or(|entry| entry.leaving));
    let item = computed(move || entry.get().map(|entry| entry.item).unwrap_or_default());
    let size = rows.size;
    let compact = move || size.get() == Some(Size::Compact);

    let fresh = shown.entries.with_untracked(|entries| !entries.is_empty()) && !reduced_motion();
    let scale = animated_value(if fresh { ROW_SCALE } else { 1.0 });
    effect(move || {
        let to = if leaving.get() { ROW_SCALE } else { 1.0 };
        travel(&scale, to, Tier::Fast);
    });

    let node = element_ref();
    rows.nodes.with(|nodes| nodes.insert(key.clone(), node));
    let touch = matches!(os(), Os::Ios | Os::Android);
    let hovered = signal(false);
    let focused = signal(false);
    let remove_focused = signal(false);
    let remove_node = element_ref();
    remove_node.on_focus_in(move || remove_focused.set(true));
    remove_node.on_focus_out(move || remove_focused.set(false));
    let position = {
        let key = key.clone();
        move || {
            shown.entries.with(|entries| {
                let live = entries.iter().filter(|entry| !entry.leaving);
                let at = live
                    .clone()
                    .position(|entry| entry.key == key)
                    .unwrap_or(0);
                (at + 1, live.count())
            })
        }
    };
    let label = move || {
        let (at, count) = position();
        SharedString::from(format!(
            "Queued message {at} of {count}: {}",
            item.with(queued_text)
        ))
    };

    let keys = {
        let rows = rows.clone();
        let key = key.clone();
        move |event: &KeyEvent| {
            // 行里的移除按钮按回车是它自己的事
            if remove_focused.get_untracked() {
                return;
            }
            let name: &str = &event.key;
            match name {
                "Enter" | "F2" => (rows.actions.edit)(&key),
                "Delete" | "Backspace" => rows.remove(&key),
                "ArrowUp" | "ArrowDown" if event.modifiers.alt => {
                    rows.nudge(&key, name == "ArrowDown");
                }
                _ => {}
            }
        }
    };
    let press = {
        let edit = rows.actions.edit.clone();
        let key = key.clone();
        move |event: &PressEvent| {
            if event.clicks == 2 {
                edit(&key);
            }
        }
    };
    let remove = {
        let rows = rows.clone();
        let key = key.clone();
        move || rows.remove(&key)
    };
    let moved = {
        let move_to = rows.actions.move_to.clone();
        let key = key.clone();
        move |moved: &DragMove| {
            let Some(api) = list.api::<LayoutApi>() else {
                return;
            };
            if let Some(to) = api.reorder_index(key.to_string(), moved.y, moved.dy, false) {
                move_to(&key, to as usize);
            }
        }
    };
    let icon_count = move || item.with(|item| item.files.len());
    let ink = color(|p| p.muted_foreground);

    let body = color_transition(typed(view(), TextRole::Body, Weight::NORMAL))
        .element_ref(&node)
        .group()
        .flex_row()
        .items_center()
        .gap(move || -> Length { px(if compact() { 6.0 } else { 8.0 }).into() })
        .h(move || -> Length { px(if compact() { 28.0 } else { 32.0 }).into() })
        .px(move || -> Length { px(if compact() { 8.0 } else { 10.0 }).into() })
        .rounded(px(ROW_RADIUS))
        .bg(color(|p| p.muted))
        .text_color(color(|p| p.foreground))
        .cursor(Cursor::Grab)
        .focusable(true)
        .role(AccessibilityRole::Group)
        .label(label)
        .focus_visible(|style| {
            style
                .outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
                .outline_offset(px(-1.0))
        })
        .capture_keys(move || {
            if remove_focused.get() {
                KeyCapture::None
            } else {
                KeyCapture::keys(keystrokes(&[
                    "enter",
                    "delete",
                    "backspace",
                    "alt+up",
                    "alt+down",
                    "f2",
                ]))
            }
        })
        .on_key_down(keys)
        .on_press(press)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_mouse_enter(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(when(
            move || icon_count() > 0,
            move || {
                view()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(2.0))
                    .text_color(ink)
                    .child(glyph_with(Glyph::Image, Some(13.0), None))
                    .child(when(
                        move || item.with(|item| !item.text.is_empty()),
                        move || text(move || icon_count().to_string()).tabular_nums(),
                    ))
            },
        ))
        .child(
            text(move || item.with(queued_text))
                .flex_1()
                .min_w(px(0.0))
                .truncate(),
        )
        .child(
            base_button()
                .element_ref(&remove_node)
                .flex_shrink_0()
                .w(px(20.0))
                .h(px(20.0))
                .hit_slop(EdgeInsets::all(px(6.0)))
                .items_center()
                .justify_center()
                .rounded_full()
                .text_color(ink)
                .cursor(Cursor::Pointer)
                .opacity(move || {
                    if touch || hovered.get() || remove_focused.get() {
                        1.0_f32
                    } else {
                        0.0_f32
                    }
                })
                .transition_opacity()
                .hover(|style| style.bg(color(|p| p.hover)).text_color(color(|p| p.foreground)))
                .active(|style| style.bg(color(|p| p.active)).text_color(color(|p| p.foreground)))
                .focus_visible(ring)
                .accessibility_label(move || {
                    SharedString::from(format!(
                        "Remove queued message: {}",
                        item.with(queued_text)
                    ))
                })
                .on_press(remove)
                .child(glyph_with(Glyph::Close, Some(13.0), Some(2.0))),
        );

    view()
        .bind_transform(TransformKind::Scale, &scale)
        .child(
            drag()
                .axis(DragAxis::Y)
                .snap(DragSnap {
                    x: Vec::new(),
                    y: vec![0.0],
                })
                .on_move(moved)
                .child(body),
        )
}
