//! 筛选 chip 行:每个筛选一个 chip,运算符和值都在 chip 里改。

use std::cell::Cell;
use std::rc::Rc;

use nsh_core::element::{Owner, View, input};
use nsh_core::prelude::*;

use super::model::*;
use super::state::TableState;
use super::table_state;
use super::toolbar::{addable, column_label, column_picker};
use super::parts::gutter;
use crate::button::{ButtonSize, ButtonSlot, ButtonVariant, button};
use crate::calendar::{CalendarMode, CalendarValue, DateRange};
use crate::date::{Day, today};
use crate::date_picker::{DatePickerVariant, DatePreset, DatePresets, date_picker};
use crate::dropdown::{dropdown_content, dropdown_menu, dropdown_trigger};
use crate::glyphs::{Glyph, glyph, glyph_with};
use crate::menu::menu_item;
use crate::primitives::{
    LayoutItem, Tier, collapse, color_transition, fade, layout,
};
use crate::theme::{Size, color, palette, radius, reduced_motion, scope_size, sizes};
use crate::tokens::FontWeight as Weight;
use crate::tooltip::tooltip;
use crate::typography::{TextRole, typed};

/// The props of [`DataTableFilterChips`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableFilterChipsProps {
    /// Density.
    pub size: Prop<Option<Size>>,
    /// Actions after the + button, such as "Save view".
    #[prop(default)]
    pub children: Prop<Children>,
}

/// One chip per filter, each edited in place.
#[component]
pub fn DataTableFilterChips(props: DataTableFilterChipsProps) -> impl IntoElement {
    let state = table_state();
    let _size = scope_size(move || props.size.get());
    let rows = state.chip_rows;
    rows.update(|n| *n += 1);
    cleanup(move || {
        if rows.try_get().is_some() {
            rows.update(|n| *n -= 1);
        }
    });
    let open = {
        let state = state.clone();
        computed(move || !state.filters.get().is_empty() && !state.filters_hidden.get())
    };
    // 收起时内容保持最后的样子
    let ids = {
        let state = state.clone();
        let last: Stored<Vec<SharedString>> = stored(Vec::new());
        computed(move || {
            if open.get() {
                let next: Vec<SharedString> =
                    state.filters.get().iter().map(|f| f.id.clone()).collect();
                last.with(|last| last.clone_from(&next));
                next
            } else {
                last.with(|last| last.clone())
            }
        })
    };
    let pad = state.clone();
    // 整行收起时不留父级的间距
    view()
        .w_full()
        .style_when(move || !open.get(), |s| s.mt(px(-8.0)))
        .child(collapse(
            move || open.get(),
            move || {
                let (pad, indented) = (pad.clone(), pad.clone());
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(4.0))
                    .py(px(1.0))
                    .pl(move || -> Length { px(gutter(&indented)).into() })
                    .child(chips(&pad, ids))
                    .child(add_button(&pad))
                    .child(props.children)
            },
        ))
}

fn add_button(state: &TableState) -> impl IntoElement + use<> {
    let state = state.clone();
    let any = {
        let state = state.clone();
        computed(move || !addable(&state).is_empty())
    };
    when(
        move || any.get(),
        move || {
            // 跟着菜单一起建:选走最后一列时按钮消失,菜单来不及报告关闭
            let adding = signal(false);
            dropdown_menu()
                .open(move || Some(adding.get()))
                .on_open_change(move |next: &bool| adding.set(*next))
                .child(
                    tooltip()
                        .content("Add filter")
                        .open(move || adding.get().then_some(false))
                        .child(
                            dropdown_trigger().child(
                                button()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .label("Add filter")
                                    .child(glyph(Glyph::Plus)),
                            ),
                        ),
                )
                .child(column_picker(&state, Align::Start))
        },
    )
}

/// chip 列表:增删时其余项滑到新位置。
fn chips(state: &TableState, ids: Memo<Vec<SharedString>>) -> impl IntoElement + use<> {
    let items = signal(ids.with_untracked(|ids| {
        ids.iter()
            .map(|id| LayoutItem::new(id.to_string()))
            .collect::<Vec<_>>()
    }));
    effect(move || {
        let want = ids.get();
        untracked(|| {
            let mut next: Vec<LayoutItem> = items.with(|items| {
                items
                    .iter()
                    .map(|item| {
                        let mut item = item.clone();
                        item.leaving = !want.iter().any(|id| **id == *item.key);
                        item
                    })
                    .collect()
            });
            for id in &want {
                if !next.iter().any(|item| *item.key == **id) {
                    next.push(LayoutItem::new(id.to_string()));
                }
            }
            if items.with(|items| *items != next) {
                items.set(next);
            }
        });
    });
    // 首次挂载不播
    let mounted = Rc::new(Cell::new(false));
    let shown = mounted.clone();
    let state = state.clone();
    let list = layout()
        .items(move || items.get())
        // 内容建在一个 computed 里:这里读到响应值就会整块重建,旧 signal 被释放
        .render(move |key: &SharedString| untracked(|| {
            let key = key.clone();
            let enters = shown.get() && !reduced_motion();
            let opacity = animated_value(if enters { 0.0 } else { 1.0 });
            let scale = animated_value(if enters { 0.96 } else { 1.0 });
            let body = chip(&state, key.clone());
            let (entering, grown) = (opacity.clone(), scale.clone());
            effect(move || {
                let leaving = items.with(|items| {
                    items
                        .iter()
                        .any(|item| item.key == key && item.leaving)
                });
                fade(&entering, if leaving { 0.0 } else { 1.0 }, Tier::Fast);
                fade(&grown, if leaving { 0.96 } else { 1.0 }, Tier::Fast);
            });
            view()
                .flex_shrink_0()
                .max_w_full()
                .bind_opacity(&opacity)
                .bind_scale(&scale)
                .child(body)
        }))
        .on_exit(move |key: &SharedString| {
            items.update(|items| items.retain(|item| item.key != *key));
        })
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(4.0))
        .max_w_full();
    mounted.set(true);
    list
}

/// chip 内层控件的高度:控件高减去边框和内距。
fn inner_height() -> f32 {
    sizes(None).control - 6.0
}

fn chip(state: &TableState, id: SharedString) -> impl IntoElement + use<> {
    let column = untracked(|| {
        state
            .ordered
            .get()
            .iter()
            .find(|c| *c.id == *id)
            .cloned()
    });
    let Some(column) = column else {
        return view().into_element();
    };
    let label = column_label(&column);
    let value = {
        let (filters, id) = (state.filters.clone(), id.clone());
        let last = stored(None::<FilterValue>);
        computed(move || {
            let found = filters
                .get()
                .into_iter()
                .find(|f| f.id == id)
                .map(|f| f.value);
            match found {
                Some(value) => {
                    last.with(|last| *last = Some(value.clone()));
                    value
                }
                // 退场中的 chip 保持最后的值
                None => last.with(|last| last.clone()).unwrap_or_default(),
            }
        })
    };
    let kind = value.with_untracked(|v| v.kind);
    let input_ref = element_ref();
    let menu = signal(false);
    // 一次请求只打开一次:文本和数字直接聚焦,选项菜单打开,日期不自动弹
    {
        let (requested, id) = (state.requested_filter, id.clone());
        // 清掉请求会让这个 effect 重跑,回调挂在 chip 自己的作用域上
        let owner = Rc::new(Owner::current());
        effect(move || {
            if requested.get().as_ref() == Some(&id) {
                let next = owner.clone();
                owner.run(move || {
                    request_animation_frame(move |_| {
                        next.run(move || {
                            request_animation_frame(move |_| match kind {
                                FilterKind::Options => menu.set(true),
                                FilterKind::Date => {}
                                _ => input_ref.focus(),
                            });
                        });
                    });
                });
                requested.set(None);
            }
        });
    }
    let update: Update = {
        let (state, id) = (state.clone(), id.clone());
        Rc::new(move |change: &dyn Fn(&mut FilterValue)| {
            let mut next = value.get_untracked();
            change(&mut next);
            state.set_filter(&id, Some(next));
            state.set_page(0);
        })
    };
    let body = match kind {
        FilterKind::Number => number_body(&label, value, update.clone(), input_ref),
        FilterKind::Date => date_body(&label, value, update.clone()),
        FilterKind::Options => options_body(state, column, value, update.clone(), menu),
        _ => text_body(&label, value, update.clone(), input_ref),
    };
    let remove = {
        let (state, id) = (state.clone(), id.clone());
        move || {
            state.set_filter(&id, None);
            state.set_page(0);
        }
    };
    let remove_label: SharedString = format!("Remove the {label} filter").into();
    let group_label: SharedString = format!("{label} filter").into();
    let focused = signal(false);
    typed(view(), TextRole::Body, Weight::NORMAL)
        .flex_row()
        .items_center()
        .max_w_full()
        .h(move || -> Length { px(sizes(None).control).into() })
        .p(px(2.0))
        .border(px(1.0))
        .rounded(radius(|r| r.control))
        .border_color(move || -> Hsla {
            let p = palette();
            Hsla::from(rgba(if focused.get() {
                p.foreground
            } else {
                p.border
            }))
            .opacity(if focused.get() { 0.4 } else { 1.0 })
        })
        .role(AccessibilityRole::Group)
        .label(group_label)
        .on_key_down(move |event: &KeyEvent| {
            if &*event.key == "Tab" {
                focused.set(false);
            }
        })
        .child(
            view()
                .flex_row()
                .items_center()
                .h_full()
                .child(
                    text(label.clone())
                        .whitespace_nowrap()
                        .text_color(color(|p| p.foreground))
                        .pl(move || -> Length {
                            px(if sizes(None).control < 36.0 {
                                6.0
                            } else {
                                8.0
                            })
                            .into()
                        })
                )
                .child(body)
                .child(
                    tooltip().content("Remove filter").child(
                        chip_button()
                            .label(remove_label)
                            .square(true)
                            .on_click(move || remove())
                            .child(glyph_with(Glyph::Close, Some(14.0), None)),
                    ),
                ),
        )
        .into_element()
}

type Update = Rc<dyn Fn(&dyn Fn(&mut FilterValue))>;

/* ── chip 里的按钮 ── */

/// The props of `ChipButton`.
#[derive(Debug, Clone, PartialEq, Props)]
pub(crate) struct ChipButtonProps {
    /// Accessible name; omitted: the text.
    pub label: Prop<Option<SharedString>>,
    /// The fixed-width remove button.
    #[prop(default)]
    pub square: Prop<bool>,
    #[prop(default)]
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub(crate) enum ChipButtonEvent {
    Click,
}

/// chip 里的一段可按文字,悬停前是次要文字色;放在 `dropdown_trigger` 里时就是菜单的 trigger。
#[component]
pub(crate) fn ChipButton(props: ChipButtonProps, cx: Scope<ChipButtonEvent>) -> impl IntoElement {
    let slot = use_context::<ButtonSlot>().unwrap_or_default();
    provide_context(ButtonSlot::default());
    let hovered = signal(false);
    let expanded = slot.expanded.clone();
    let open = computed(move || expanded.as_ref().is_some_and(|open| open()));
    let on_hover = slot.on_hover;
    let hover = Rc::new(move |over: bool| {
        hovered.set(over);
        on_hover.iter().for_each(|handler| handler(over));
    });
    let (enter, leave) = (hover.clone(), hover);
    let mut root = color_transition(view())
        .flex_row()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .gap(px(4.0))
        .h(move || -> Length { px(inner_height()).into() })
        .rounded(move || -> Length { px((sizes(None).control / 4.5 - 3.0).max(3.0)).into() })
        .cursor_pointer()
        .focusable(true)
        .role(AccessibilityRole::Button)
        .on_mouse_enter(move |_: &MouseEvent| enter(true))
        .on_mouse_leave(move |_: &MouseEvent| leave(false))
        .on_press(move |_: &PressEvent| cx.emit(ChipButtonEvent::Click))
        .style_when(move || !props.square.get(), |s| s.px(px(4.0)))
        .bg(move || -> AdaptiveColor {
            let p = palette();
            rgba(if open.get() {
                p.active
            } else if hovered.get() {
                p.hover
            } else {
                0
            })
            .into()
        })
        .text_color(move || -> AdaptiveColor {
            let p = palette();
            rgba(if hovered.get() {
                p.foreground
            } else {
                p.muted_foreground
            })
            .into()
        });
    if props.square.get_untracked() {
        root = root.w(move || -> Length {
            px(if sizes(None).control < 36.0 {
                24.0
            } else {
                28.0
            })
            .into()
        });
    }
    if let Some(label) = props.label.get_untracked() {
        root = root.label(label);
    }
    if let Some(anchor) = slot.anchor {
        root = root.element_ref(&anchor);
    }
    for handler in slot.on_press {
        root = root.on_press(move |_: &PressEvent| handler());
    }
    for handler in slot.on_press_down {
        root = root.on_press_down(move |_: &PressEvent| handler());
    }
    for handler in slot.on_key_down {
        root = root.on_key_down(move |event: &KeyEvent| handler(event));
    }
    if !slot.on_focus.is_empty() {
        let (focus, blur) = (slot.on_focus.clone(), slot.on_focus);
        root = root
            .on_focus(move || focus.iter().for_each(|handler| handler(true)))
            .on_blur(move || blur.iter().for_each(|handler| handler(false)));
    }
    root.child(props.children)
}

fn word(value: &'static str) -> impl IntoElement {
    text(value)
        .whitespace_nowrap()
        .px(px(4.0))
        .text_color(color(|p| p.muted_foreground))
}

fn capital(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// 运算符:按下弹出单选菜单。
fn operator(
    current: impl Fn() -> SharedString + 'static,
    shown: impl Fn() -> SharedString + 'static,
    choices: &'static [&'static str],
    pick: impl Fn(&'static str) + 'static,
) -> impl IntoElement {
    let current = computed(current);
    let pick = Rc::new(pick);
    let items: Vec<_> = choices
        .iter()
        .map(|&choice| {
            let pick = pick.clone();
            menu_item()
                .value(choice)
                .label(capital(choice))
                .checked(move || Some(current.get() == choice))
                .on_select(move || pick(choice))
        })
        .collect();
    dropdown_menu()
        .child(
            dropdown_trigger()
                .child(chip_button().child(text(shown).whitespace_nowrap())),
        )
        .child(
            dropdown_content()
                .width(144.0)
                .align(Align::Start)
                .child(items),
        )
}

/// 宽度跟着内容走的输入框。
fn chip_input(
    input_ref: ElementRef,
    name: String,
    placeholder: &'static str,
    bounds: (f32, f32),
    shown: impl Fn() -> String + Clone + 'static,
    change: impl Fn(&str) + 'static,
) -> impl IntoElement {
    let sizer = {
        let shown = shown.clone();
        move || -> SharedString {
            let value = shown();
            if value.is_empty() {
                placeholder.into()
            } else {
                value.into()
            }
        }
    };
    view()
        .flex_shrink_0()
        .justify_center()
        .h(move || -> Length { px(inner_height()).into() })
        .min_w(px(bounds.0))
        .max_w(px(bounds.1))
        .px(px(4.0))
        .child(
            view()
                .h(px(0.0))
                .overflow_hidden()
                .accessibility_elements_hidden(true)
                .child(text(sizer).whitespace_nowrap()),
        )
        .child(
            input()
                .element_ref(&input_ref)
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(4.0))
                .right(px(2.0))
                .value(shown)
                .placeholder(placeholder.to_string())
                .auto_correct(false)
                .label(name)
                .text_color(color(|p| p.foreground))
                .placeholder_color(move || Hsla::from(rgba(palette().muted_foreground)))
                .caret_color(move || Hsla::from(rgba(palette().foreground)))
                .on_change(change),
        )
}

fn text_body(
    label: &SharedString,
    value: Memo<FilterValue>,
    update: Update,
    input_ref: ElementRef,
) -> AnyElement {
    let needs = computed(move || {
        value.with(|v| v.operator() != "is empty" && v.operator() != "is not empty")
    });
    let chosen = update.clone();
    let current = move || -> SharedString { value.with(|v| v.operator().to_string().into()) };
    let name = format!("{label} filter text");
    inline()
        .child(operator(current, current, &TEXT_OPS, move |op| {
            chosen(&|v| v.op = op.into());
        }))
        .child(when(
            move || needs.get(),
            move || {
                let update = update.clone();
                chip_input(
                    input_ref,
                    name.clone(),
                    "text",
                    (24.0, 192.0),
                    move || value.with(|v| v.query.to_string()),
                    move |next: &str| update(&|v| v.query = next.to_string().into()),
                )
            },
        ))
        .into_element()
}

/// chip 里并排的几段。
fn inline() -> View {
    view().flex_row().items_center().h_full()
}

/// 数字边界:保留键入中的文本(`-`、`1.`),解析出数字才写回。
fn number_bound(
    input_ref: ElementRef,
    name: String,
    placeholder: &'static str,
    value: impl Fn() -> Option<f64> + Copy + 'static,
    change: impl Fn(Option<f64>) + 'static,
) -> impl IntoElement {
    let parse = |text: &str| {
        let text = text.trim().replace(',', ".");
        text.parse::<f64>().ok().filter(|n| !n.is_nan())
    };
    let written = |n: Option<f64>| n.map_or_else(String::new, |n| value_text(&n.into()));
    let draft = signal(written(untracked(value)));
    effect(move || {
        let next = value();
        untracked(|| {
            if draft.with(|text| parse(text) != next) {
                draft.set(written(next));
            }
        });
    });
    chip_input(
        input_ref,
        name,
        placeholder,
        (16.0, 96.0),
        move || draft.get(),
        move |next: &str| {
            draft.set(next.to_string());
            change(parse(next));
        },
    )
}

fn number_body(
    label: &SharedString,
    value: Memo<FilterValue>,
    update: Update,
    input_ref: ElementRef,
) -> AnyElement {
    let max_ref = element_ref();
    let (low, high) = (update.clone(), update);
    inline()
        .child(word("from"))
        .child(number_bound(
            input_ref,
            format!("{label} min"),
            "min",
            move || value.with(|v| v.min),
            move |next| low(&|v| v.min = next),
        ))
        .child(word("to"))
        .child(number_bound(
            max_ref,
            format!("{label} max"),
            "max",
            move || value.with(|v| v.max),
            move |next| high(&|v| v.max = next),
        ))
        .into_element()
}

fn date_presets() -> DatePresets {
    let today = today();
    let month = today.start_of_month();
    let year = today.iso();
    let year = Day::parse(&format!("{}-01-01", &year[..4])).unwrap_or(month);
    DatePresets(
        [
            ("Today", today),
            ("Last 7 days", today.add_days(-6)),
            ("Last 30 days", today.add_days(-29)),
            ("This month", month),
            ("Last 3 months", today.add_months(-3)),
            ("This year", year),
        ]
        .into_iter()
        .map(|(label, from)| DatePreset {
            label: label.into(),
            range: DateRange {
                from: from.iso().into(),
                to: Some(today.iso().into()),
            },
        })
        .collect(),
    )
}

fn date_body(label: &SharedString, value: Memo<FilterValue>, update: Update) -> AnyElement {
    let range = computed(move || value.with(|v| v.operator() == "between"));
    let chosen = update.clone();
    let current = move || -> SharedString { value.with(|v| v.operator().to_string().into()) };
    let name: SharedString = format!("{label} filter date").into();
    inline()
        .child(operator(current, current, &DATE_OPS, move |op| {
            chosen(&|v| v.op = op.into());
        }))
        .child(dynamic(move || {
            let range = range.get();
            let update = update.clone();
            let mut picker = date_picker()
                .variant(DatePickerVariant::Ghost)
                .typeable(true)
                .fit_label(true)
                .mode(if range {
                    CalendarMode::Range
                } else {
                    CalendarMode::Single
                })
                .placeholder("any day")
                .aria_label(name.clone())
                .value(move || {
                    value.with(|v| match (&v.from, range) {
                        (Some(from), true) => CalendarValue::Range(DateRange {
                            from: from.clone(),
                            to: v.to.clone(),
                        }),
                        (Some(from), false) => CalendarValue::Date(from.clone()),
                        (None, _) => CalendarValue::Empty,
                    })
                })
                .on_value_change(move |next: &CalendarValue| {
                    let (from, to) = match next {
                        CalendarValue::Date(from) => (Some(from.clone()), None),
                        CalendarValue::Range(range) => {
                            (Some(range.from.clone()), range.to.clone())
                        }
                        _ => (None, None),
                    };
                    update(&|v| {
                        v.from = from.clone();
                        v.to = to.clone();
                    });
                });
            if range {
                picker = picker.presets(date_presets());
            }
            picker
        }))
        .into_element()
}

fn options_body(
    state: &TableState,
    column: Column,
    value: Memo<FilterValue>,
    update: Update,
    menu: Signal<bool>,
) -> AnyElement {
    let source = state.column(&column.id);
    let options = {
        let data = state.data;
        computed(move || {
            data.with(|data| Rc::new(filter_options(&column, data.iter().map(|r| &**r))))
        })
    };
    let dot_of = {
        let source = source.clone();
        move |value: &str| {
            source
                .as_ref()
                .and_then(|c| c.option(value))
                .and_then(|o| o.color)
        }
    };
    let dot_of = Rc::new(dot_of);
    let picked = computed(move || {
        let value = value.get();
        options
            .get()
            .iter()
            .filter(|o| value.values.contains(&o.value))
            .cloned()
            .collect::<Vec<_>>()
    });
    let is_not = computed(move || value.with(|v| v.operator() == "is not"));
    let current = move || -> SharedString { value.with(|v| v.operator().to_string().into()) };
    let shown = move || -> SharedString {
        let many = picked.with(|p| p.len() > 1);
        match (is_not.get(), many) {
            (true, true) => "is none of",
            (true, false) => "is not",
            (false, true) => "is any of",
            (false, false) => "is",
        }
        .into()
    };
    let chosen = update.clone();
    let dots = {
        let dot_of = dot_of.clone();
        dynamic(move || {
            let colors: Vec<_> = picked
                .get()
                .iter()
                .filter_map(|o| dot_of(&o.value))
                .take(4)
                .collect();
            (!colors.is_empty()).then(|| {
                // 后一个点压住前一个 2px
                view().flex_row().items_center().children(
                    colors
                        .into_iter()
                        .enumerate()
                        .map(|(i, c)| dot(c).ml(px(if i == 0 { 0.0 } else { -2.0 })))
                        .collect::<Vec<_>>(),
                )
            })
        })
    };
    let summary = move || -> SharedString {
        picked.with(|picked| match picked.len() {
            0 => "any".into(),
            1 => picked[0].label.clone(),
            n => format!("{n} items").into(),
        })
    };
    let items = dynamic(move || {
        options
            .get()
            .iter()
            .map(|option| {
                let id = option.value.clone();
                let checked = {
                    let id = id.clone();
                    computed(move || value.with(|v| v.values.contains(&id)))
                };
                let update = update.clone();
                let mut item = menu_item()
                    .value(option.value.clone())
                    .label(option.label.clone())
                    .checked(move || Some(checked.get()))
                    .close_on_click(Some(false))
                    .on_select(move || {
                        let on = checked.get_untracked();
                        update(&|v| {
                            if on {
                                v.values.retain(|each| *each != id);
                            } else {
                                v.values.push(id.clone());
                            }
                        });
                    });
                if let Some(color) = dot_of(&option.value) {
                    item = item.leading(dot(color));
                }
                item
            })
            .collect::<Vec<_>>()
    });
    inline()
        .child(operator(current, shown, &["is", "is not"], move |op| {
            chosen(&|v| v.op = op.into());
        }))
        .child(
            dropdown_menu()
                .open(move || Some(menu.get()))
                .on_open_change(move |next: &bool| menu.set(*next))
                .child(
                    dropdown_trigger().child(
                        chip_button()
                            .child(dots)
                            .child(text(summary).truncate().max_w(px(216.0))),
                    ),
                )
                .child(dropdown_content().width(192.0).multiple(true).child(items)),
        )
        .into_element()
}

pub(super) fn dot(tone: crate::badge::BadgeColor) -> View {
    view()
        .size(px(7.0))
        .flex_shrink_0()
        .rounded_full()
        .bg(move || -> AdaptiveColor { rgba(tone.pick(&palette()).1).into() })
}
