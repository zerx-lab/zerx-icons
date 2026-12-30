//! 选中行时浮在表底部的操作栏和它的 Actions 对话框。

use std::rc::Rc;

use nsh_core::JsonValue;
use nsh_core::prelude::*;

use super::state::DataTableAction;
use super::table_state;
use crate::kbd::{Keys, group_caps, shortcut_mac};
use crate::button::{ButtonSize, ButtonVariant, button};
use crate::command_menu::{
    CommandMenuItemData, command_menu, command_menu_dialog, command_menu_empty,
    command_menu_footer, command_menu_input, command_menu_list,
};
use crate::glyphs::{Glyph, glyph};
use crate::primitives::{PresenceMotion, Tier, presence, travel};
use crate::theme::{POPUP_SHADOW, Size, box_shadows, color, palette, radii, scope_size};
use crate::tokens::{FontWeight as Weight, Z_STICKY};
use crate::tooltip::tooltip;
use crate::typography::{TextRole, typed};

/// 选中行上执行的一个动作。
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DataTableSelectionCall {
    pub value: SharedString,
    pub row_ids: Vec<SharedString>,
    pub rows: Vec<JsonValue>,
}

/// The props of [`DataTableSelectionBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableSelectionBarProps {
    /// Actions on the selected rows, listed in the Actions dialog.
    #[prop(default)]
    pub actions: Prop<Vec<DataTableAction>>,
    /// Opens the dialog while rows are selected; empty turns it off.
    #[prop(default = "mod+k".into())]
    pub shortcut: Prop<SharedString>,
    /// Placeholder of the dialog's search field.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Density.
    pub size: Prop<Option<Size>>,
}

/// The events of a [`DataTableSelectionBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataTableSelectionBarEvent {
    /// An action of the dialog was chosen.
    #[args(call)]
    Action(DataTableSelectionCall),
}

/// The floating bar of the selected rows.
#[component]
pub fn DataTableSelectionBar(
    props: DataTableSelectionBarProps,
    cx: Scope<DataTableSelectionBarEvent>,
) -> impl IntoElement {
    let state = table_state();
    let size = scope_size(move || props.size.get());
    let count = {
        let state = state.clone();
        computed(move || {
            state.selection.get();
            state.selected_nodes().len()
        })
    };
    // 退场期间保留最后的数字
    let shown = {
        let last = stored(0_usize);
        computed(move || {
            let n = count.get();
            if n > 0 {
                last.with(|last| *last = n);
                n
            } else {
                last.with(|last| *last)
            }
        })
    };
    let mac = shortcut_mac();
    let menu = signal(false);
    let by_pointer = stored(false);
    let anchor = element_ref();
    // 条底边距表底边 20px
    let lift = signal(0.0_f32);
    {
        let (root, table, moved) = (state.root_ref, state.table_ref, state.table_layout);
        effect(move || {
            moved.get();
            if count.get() == 0 {
                return;
            }
            spawn(async move {
                let (Some(root), Some(table)) = (root.measure().await, table.measure().await)
                else {
                    return;
                };
                let bottom = root.page.y.0 + root.frame.size.height.0
                    - (table.page.y.0 + table.frame.size.height.0 - 20.0);
                if lift.try_get().is_some() {
                    lift.set(bottom.max(0.0));
                }
            });
        });
    }
    let set_menu = {
        let state = state.clone();
        move |next: bool| {
            menu.set(next);
            if next || !by_pointer.with(std::mem::take) {
                return;
            }
            // 鼠标打开的:焦点回表格当前的行,不回 Actions 按钮
            let state = state.clone();
            request_animation_frame(move |_| {
                request_animation_frame(move |_| state.focus_rows(false));
            });
        }
    };
    let clear = {
        let state = state.clone();
        move || state.clear_selection()
    };
    let has_actions = computed(move || props.actions.with(|a| !a.is_empty()));
    let bar = {
        let clear = clear.clone();
        move || {
            let (clear, pressed) = (clear.clone(), clear.clone());
            let actions = when(
                move || has_actions.get(),
                move || {
                    button()
                        .variant(ButtonVariant::Ghost)
                        // Button 按字符拆键,"mod" 要先换成本平台的键帽
                        .shortcut(move || -> SharedString {
                            let keys = Keys::Text(props.shortcut.get().into());
                            group_caps(&keys, mac())
                                .iter()
                                .map(|cap| cap.as_ref())
                                .collect::<Vec<&str>>()
                                .join("+")
                                .into()
                        })
                        .on_click(move || {
                            by_pointer.with(|by| {
                                *by = input_modality()
                                    != Some(nsh_core::platform::InputModality::Keyboard)
                            });
                            menu.set(true);
                        })
                        .child("Actions")
                },
            );
            typed(view(), TextRole::Body, Weight::NORMAL)
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .p(px(4.0))
                .pl(move || -> Length {
                    px(if size() == Size::Compact { 18.0 } else { 20.0 }).into()
                })
                .rounded(move || -> Length { px(radii().container).into() })
                .bg(color(|p| p.surface_3))
                // `shadow` 不能绑定闭包,换主题时重建阴影层
                .child(dynamic(|| {
                    view()
                        .absolute()
                        .inset(px(0.0))
                        .pointer_events(nsh_core::PointerEvents::None)
                        .rounded(px(radii().container))
                        .shadow(box_shadows(palette().shadow(POPUP_SHADOW)))
                }))
                .text_color(color(|p| p.foreground))
                .role(AccessibilityRole::Toolbar)
                .label("Selected rows")
                .on_key_down(move |event: &KeyEvent| {
                    if &*event.key == "Escape" && !menu.get_untracked() {
                        clear();
                    }
                })
                .child(counter(shown))
                .child(actions)
                .child(
                    tooltip()
                        .content("Clear selection")
                        .shortcut("escape")
                        .child(
                            button()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Icon)
                                .label("Clear selection")
                                .on_click(move || pressed())
                                .child(glyph(Glyph::Close)),
                        ),
                )
        }
    };
    let items = move || -> Vec<CommandMenuItemData> {
        props
            .actions
            .get()
            .into_iter()
            .map(|action| {
                let mut item = CommandMenuItemData::new(action.value, action.label)
                    .destructive(action.destructive)
                    .disabled(action.disabled);
                if let Some(icon) = action.icon {
                    item = item.icon(icon.paths().join(" "));
                }
                item
            })
            .collect()
    };
    let select = {
        let state = state.clone();
        Rc::new(move |value: SharedString| {
            let nodes = state.selected_nodes();
            cx.emit(DataTableSelectionBarEvent::Action(DataTableSelectionCall {
                value,
                row_ids: nodes.iter().map(|n| n.id.clone()).collect(),
                rows: nodes.iter().map(|n| (*n.row).clone()).collect(),
            }));
        })
    };
    let dialog = when(
        move || has_actions.get(),
        move || {
            let set_menu = set_menu.clone();
            let select = select.clone();
            let noun = move || if shown.get() == 1 { "row" } else { "rows" };
            command_menu_dialog()
                .open(move || Some(menu.get()))
                .on_open_change(move |next: &bool| set_menu(*next))
                .shortcut(move || {
                    let shortcut = props.shortcut.get();
                    (count.get() > 0 && !shortcut.is_empty()).then_some(shortcut)
                })
                .title("Selection actions")
                .description(move || -> SharedString {
                    format!("Actions for the {} selected {}.", shown.get(), noun()).into()
                })
                .child(
                    command_menu()
                        .items(items)
                        .on_select(move |item: &CommandMenuItemData| select(item.value.clone()))
                        .child(command_menu_input().placeholder(move || -> SharedString {
                            let text = props.placeholder.get();
                            if text.is_empty() {
                                format!("Act on {} {}…", shown.get(), noun()).into()
                            } else {
                                text
                            }
                        }))
                        .child(
                            command_menu_list()
                                .child(command_menu_empty().child("No action matches.")),
                        )
                        .child(command_menu_footer()),
                )
        },
    );
    view()
        .element_ref(&anchor)
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .bottom(move || -> Length { px(lift.get()).into() })
        .z_index(Z_STICKY)
        .flex_row()
        .justify_center()
        .pointer_events(nsh_core::PointerEvents::BoxNone)
        .child(presence(
            move || count.get() > 0,
            PresenceMotion {
                tier: Tier::Moderate,
                x: 0.0,
                y: 8.0,
            },
            bar,
        ))
        .child(dialog)
}

/// 「3 selected」:每位数字单独滚动。
fn counter(shown: Memo<usize>) -> impl IntoElement {
    let places = computed(move || shown.get().to_string().len());
    view()
        .flex_row()
        .items_center()
        .mr(px(4.0))
        .label(move || -> SharedString { format!("{} selected", shown.get()).into() })
        .child(dynamic(move || {
            let len = places.get();
            (0..len)
                .map(|at| digit(shown, len - 1 - at))
                .collect::<Vec<_>>()
        }))
        .child(
            text(" selected")
                .tabular_nums()
                .whitespace_nowrap()
                .text_color(move || -> AdaptiveColor { rgba(palette().foreground).into() }),
        )
}

/// 从个位起第 `power` 位。
fn digit(shown: Memo<usize>, power: usize) -> impl IntoElement {
    let value = computed(move || shown.get() / 10_usize.pow(power as u32) % 10);
    let y = animated_value(0.0);
    let previous = stored((value.get_untracked(), shown.get_untracked()));
    let moving = y.clone();
    effect(move || {
        let next = value.get();
        let total = untracked(|| shown.get());
        let (digit, before) = previous.with(|p| std::mem::replace(p, (next, total)));
        if digit != next {
            moving.set(if total > before { 10.0 } else { -10.0 });
            travel(&moving, 0.0, Tier::Moderate);
        }
    });
    view()
        .bind_translate_y(&y)
        .child(text(move || value.get().to_string()).tabular_nums())
}
