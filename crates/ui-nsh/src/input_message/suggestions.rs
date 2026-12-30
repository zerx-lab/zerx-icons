//! 建议列表:草稿为空时列在操作行下方。指针与键盘共用一个高亮块,焦点留在文本框。

use std::rc::Rc;

use nsh_core::prelude::*;

use super::region::region;
use crate::field::faded;
use crate::glyphs::{Glyph, glyph_with};
use crate::primitives::{Group, Highlight, color_transition};
use crate::theme::{Size, color, palette, radius};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

/// 高亮与各行引用由输入框持有:键盘移动和 `aria-activedescendant` 要用。
#[derive(Clone)]
pub(super) struct Listbox {
    pub group: Group,
    pub highlight: Highlight,
}

pub(super) fn suggestions(
    items: Prop<Vec<SharedString>>,
    open: impl Fn() -> bool + Copy + 'static,
    listbox: Listbox,
    refs: Stored<Vec<ElementRef>>,
    size: Prop<Option<Size>>,
    fill: Rc<dyn Fn(usize)>,
) -> impl IntoElement {
    // 一输入就收起;首次挂载时有内容就直接显示
    region(
        move || open() && items.with(|items| !items.is_empty()),
        false,
        |outer| outer.mt(px(-4.0)).mx(px(-8.0)),
        move || {
            let fill = fill.clone();
            let listbox = listbox.clone();
            let gap = fill.clone();
            let container = listbox.highlight.attach(
                view()
                    .relative()
                    .mt(px(8.0))
                    .pt(px(6.0))
                    .px(px(6.0))
                    .border_t_1()
                    .border_color(move || -> AdaptiveColor {
                        rgba(faded(palette().border, 0.6)).into()
                    })
                    .role(AccessibilityRole::Listbox)
                    .label("Suggested prompts"),
                move |index| gap(index),
            );
            let rows = listbox.clone();
            container
                .child(listbox.highlight.follower_view().bg(color(|p| p.hover)).rounded(radius(|r| r.item)))
                .child(each(
                    move || items.get().into_iter().enumerate().collect::<Vec<_>>(),
                    |(index, text)| (*index, text.clone()),
                    move |entry, _| {
                        let (index, label) = entry.get_untracked();
                        option(rows.clone(), refs, index, label, size, fill.clone())
                    },
                ))
        },
    )
}

fn option(
    listbox: Listbox,
    refs: Stored<Vec<ElementRef>>,
    index: usize,
    label: SharedString,
    size: Prop<Option<Size>>,
    fill: Rc<dyn Fn(usize)>,
) -> impl IntoElement {
    let item = listbox.group.item(index, || false, || false);
    let node = item.node();
    refs.with(|refs| {
        if refs.len() <= index {
            refs.resize_with(index + 1, element_ref);
        }
        refs[index] = node;
    });
    let highlight = listbox.highlight.clone();
    let active = {
        let highlight = highlight.clone();
        computed(move || highlight.active())
    };
    let lit = move || active.get() == Some(index);
    let idle = move || active.get().is_none() && index == 0;
    let compact = move || size.get() == Some(Size::Compact);
    let hint = move |glyph: Glyph, shown: bool| {
        glyph_with(glyph, Some(13.0), None)
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .opacity(if shown { 1.0 } else { 0.0 })
    };
    let row = color_transition(typed(view(), TextRole::Subtitle, Weight::NORMAL))
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .h(move || -> Length { px(if compact() { 28.0 } else { 32.0 }).into() })
        .px(move || -> Length { px(if compact() { 8.0 } else { 10.0 }).into() })
        .text_color(move || -> AdaptiveColor {
            let p = palette();
            rgba(if lit() {
                p.foreground
            } else {
                p.muted_foreground
            })
            .into()
        })
        .cursor(Cursor::Pointer)
        .role(AccessibilityRole::Option)
        .label(label.clone())
        .accessibility_state(move || AccessibilityState {
            selected: lit(),
            ..AccessibilityState::default()
        })
        .on_press(move |_: &PressEvent| fill(index))
        .child(text(label).flex_1().min_w(px(0.0)).truncate())
        .child(
            view()
                .relative()
                .flex_shrink_0()
                .w(px(13.0))
                .h(px(13.0))
                .accessibility_elements_hidden(true)
                .child(dynamic(move || hint(Glyph::CornerDownLeft, lit())))
                .child(dynamic(move || {
                    hint(Glyph::ArrowDown, idle()).text_color(color(|p| p.muted_foreground))
                })),
        );
    item.attach(row)
}
