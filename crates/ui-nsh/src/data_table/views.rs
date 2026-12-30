//! 保存的视图:标签行(就地改名、拖动与 Alt+←/→ 排序、删除可撤销)与「Save view」按钮。

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use nsh_core::element::{
    JsHost, JsIn, JsOwned, JsValue, Owner, PropError, TsTypes, input, on_key_with,
};
use nsh_core::keymap::When;
use nsh_core::prelude::*;
use nsh_core::{PointerEvents, TouchEvent, TouchPhase};

use super::model::View as SavedView;
use super::parts::gutter;
use super::state::TableState;
use super::table_state;
use crate::button::{ButtonVariant, button};
use crate::glyphs::{Glyph, glyph_with};
use crate::primitives::{Tier, collapse, color_transition, travel};
use crate::tabs::{BLEED, TabDecor, tabs, tabs_item, tabs_list};
use crate::theme::{Size, color, palette, radius, scope_size, sizes};
use crate::tokens::FontWeight as Weight;
use crate::tooltip::tooltip;
use crate::typography::{TextRole, typed};

/// 固定的第一个标签的值。
const ALL: &str = "__all";
/// 位移达到它才算拖动。
const DRAG_THRESHOLD: f32 = 4.0;
/// 名字最宽,超出省略。
const NAME_MAX: f32 = 192.0;
/// 改名时标签末端留给删除按钮的宽度。
const DELETE_ROOM: f32 = 28.0;

/// 删掉一个视图后拿到的撤销:放回原位置并打开。TSX 里是一个函数。
#[derive(Clone)]
pub struct DataTableViewRestore(Rc<dyn Fn()>);

impl DataTableViewRestore {
    pub fn restore(&self) {
        (self.0)();
    }
}

impl std::fmt::Debug for DataTableViewRestore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DataTableViewRestore")
    }
}

impl PartialEq for DataTableViewRestore {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl JsValue for DataTableViewRestore {
    fn ts_type(_types: &mut TsTypes) -> String {
        "() => void".into()
    }

    // 只会从 Rust 交给 JS
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Err(value.expected("a restore function"))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let run = self.0.clone();
        let function = host.new_function(Box::new(move || run()))?;
        Ok(JsOwned::new(host, function))
    }
}

/// The props of [`DataTableViews`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableViewsProps {
    /// The fixed first tab.
    #[prop(default = "All".into())]
    pub first_label: Prop<SharedString>,
    /// Density.
    pub size: Prop<Option<Size>>,
}

/// The events of a [`DataTableViews`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataTableViewsEvent {
    /// A view was deleted; `restore` puts it back.
    #[args(view, restore)]
    Delete(SavedView, DataTableViewRestore),
}

/// 正在拖的标签。
#[derive(Debug, Clone, PartialEq)]
struct Drag {
    id: SharedString,
    start: f32,
    at: f32,
    /// 标签行左边缘的页面坐标,量到之前是 `None`。
    origin: Option<f32>,
    moved: bool,
}

#[derive(Clone)]
struct Views {
    state: TableState,
    list: Memo<Vec<SavedView>>,
    /// `(视图 id, 草稿)`。
    renaming: Signal<Option<(SharedString, SharedString)>>,
    /// 各视图标签相对标签行的位置。
    frames: Signal<HashMap<SharedString, Bounds<Points>>>,
    /// 各视图标签的节点,键盘移动后把焦点放回去。
    nodes: Stored<HashMap<SharedString, ElementRef>>,
    drag: Signal<Option<Drag>>,
    /// 顺序刚变,重新布局的标签从原位滑过来。
    sliding: Stored<bool>,
    /// 组件自己的作用域:下一帧的回调挂在它上面,标签或改名框卸载时不会跟着取消。
    owner: Rc<Owner>,
}

impl Views {
    fn next_frame(&self, run: impl FnOnce() + 'static) {
        self.owner.run(|| {
            request_animation_frame(move |_| run());
        });
    }

    /// 下一帧把焦点放回 `id` 的标签。
    fn refocus(&self, id: SharedString) {
        let nodes = self.nodes;
        self.next_frame(move || {
            if let Some(node) = nodes.try_with(|nodes| nodes.get(&id).copied()).flatten() {
                node.focus();
            }
        });
    }
    fn name(&self, id: &SharedString) -> SharedString {
        self.list.with(|list| {
            list.iter()
                .find(|view| view.id == *id)
                .map(|view| view.name.clone())
                .unwrap_or_default()
        })
    }

    fn commit(&self) {
        let Some((id, draft)) = self.renaming.get_untracked() else {
            return;
        };
        self.renaming.set(None);
        self.state.rename_view(&id, &draft);
    }

    /// 把 `id` 移到 `before` 之前(`None` 为末尾)。
    fn move_to(&self, id: &SharedString, before: Option<&SharedString>) {
        let ids: Vec<SharedString> =
            untracked(|| self.list.get()).into_iter().map(|v| v.id).collect();
        let Some(from) = ids.iter().position(|each| each == id) else {
            return;
        };
        if before == Some(id) || ids.get(from + 1) == before {
            return;
        }
        self.sliding.with(|sliding| *sliding = true);
        self.state.move_view(id, before.map(|id| &**id));
        let (views, sliding) = (self.clone(), self.sliding);
        self.next_frame(move || {
            views.next_frame(move || {
                sliding.try_with(|sliding| *sliding = false);
            });
        });
    }

    /// 键盘移动一位,焦点留在这个标签上。
    fn step(&self, id: &SharedString, delta: isize) {
        let ids: Vec<SharedString> =
            untracked(|| self.list.get()).into_iter().map(|v| v.id).collect();
        let Some(from) = ids.iter().position(|each| each == id) else {
            return;
        };
        let to = from.saturating_add_signed(delta).min(ids.len() - 1);
        if to == from {
            return;
        }
        let before = if to > from { to + 1 } else { to };
        self.move_to(id, ids.get(before));
        self.refocus(id.clone());
    }

    /// 指针所在位置的落点:第一个中心在指针右侧的视图;`None` 是末尾。
    fn target(&self, pointer: f32) -> Option<SharedString> {
        self.frames.with_untracked(|frames| {
            untracked(|| self.list.get())
                .into_iter()
                .map(|view| view.id)
                .find(|id| {
                    frames
                        .get(id)
                        .is_some_and(|f| pointer < f.origin.x.0 + f.size.width.0 / 2.0)
                })
        })
    }

    fn end_drag(&self, drop: bool) {
        let Some(drag) = self.drag.get_untracked() else {
            return;
        };
        if drop && drag.moved {
            if let Some(origin) = drag.origin {
                let before = self.target(drag.at - origin);
                self.move_to(&drag.id, before.as_ref());
            }
        }
        if !drag.moved {
            self.drag.set(None);
            return;
        }
        // 这次松手的点击不算:等它过去再清掉
        let signal = self.drag;
        self.next_frame(move || {
            signal.try_set(None);
        });
    }

    fn dragged(&self) -> bool {
        self.drag
            .with_untracked(|drag| drag.as_ref().is_some_and(|d| d.moved))
    }
}

/// The saved views of a table, as tabs. Nothing shows until a view is saved.
#[component]
pub fn DataTableViews(
    props: DataTableViewsProps,
    cx: Scope<DataTableViewsEvent>,
) -> impl IntoElement {
    let state = table_state();
    let _size = scope_size(move || props.size.get());
    let list = {
        let views = state.views.clone();
        computed(move || views.get())
    };
    let has = computed(move || list.with(|list| !list.is_empty()));
    let renaming = signal(None::<(SharedString, SharedString)>);
    // 刚存下的视图(打开着、之前没见过)立即进入命名
    {
        let known: Stored<HashSet<SharedString>> = stored(
            list.with_untracked(|list| list.iter().map(|view| view.id.clone()).collect()),
        );
        let current = state.view.clone();
        effect(move || {
            let open = current.get();
            list.with(|list| {
                if let Some(view) = list.iter().find(|view| view.id == open)
                    && !known.with(|known| known.contains(&view.id))
                {
                    renaming.set(Some((view.id.clone(), view.name.clone())));
                }
                known.with(|known| known.extend(list.iter().map(|view| view.id.clone())));
            });
        });
    }
    // 正在改名的视图从外部没了
    effect(move || {
        list.with(|list| {
            let gone = renaming.with_untracked(|renaming| {
                renaming
                    .as_ref()
                    .is_some_and(|(id, _)| list.iter().all(|view| view.id != *id))
            });
            if gone {
                renaming.set(None);
            }
        });
    });
    let views = Views {
        state: state.clone(),
        list,
        renaming,
        frames: signal(HashMap::new()),
        nodes: stored(HashMap::new()),
        drag: signal(None),
        sliding: stored(false),
        owner: Rc::new(Owner::current()),
    };
    let remove = {
        let views = views.clone();
        Rc::new(move |id: SharedString| {
            views.renaming.set(None);
            let state = views.state.clone();
            let all = untracked(|| views.list.get());
            let Some(index) = all.iter().position(|view| view.id == id) else {
                return;
            };
            let removed = all[index].clone();
            state.remove_view(&id);
            let restore = {
                let removed = removed.clone();
                DataTableViewRestore(Rc::new(move || {
                    let mut next = state.views.peek();
                    if next.iter().any(|view| view.id == removed.id) {
                        return;
                    }
                    next.insert(index.min(next.len()), removed.clone());
                    state.set_views(next);
                    state.open_view(removed.id.clone());
                }))
            };
            cx.emit(DataTableViewsEvent::Delete(removed, restore));
        })
    };
    let pad = state.clone();
    // 标签行向外出血 `BLEED`(焦点环画在标签外面):收合层会裁剪,连它一起放大,再用负边距抵掉
    view()
        .w_full()
        .min_w(px(0.0))
        .style_when(move || has.get(), |s| s.my(px(-BLEED)))
        .style_when(move || !has.get(), |s| s.mt(px(-8.0)))
        .child(view().mx(px(-BLEED)).child(collapse(
            move || has.get(),
            move || {
                strip(
                    views.clone(),
                    pad.clone(),
                    props.first_label,
                    props.size,
                    remove.clone(),
                )
            },
        )))
}

/// 标签行和叠在上面的改名框、拖动副本、落点线。
fn strip(
    views: Views,
    pad: TableState,
    first_label: Prop<SharedString>,
    size: Prop<Option<Size>>,
    remove: Rc<dyn Fn(SharedString)>,
) -> impl IntoElement {
    provide_context(views.clone());
    let content = element_ref();
    let left = {
        let pad = pad.clone();
        computed(move || gutter(&pad))
    };
    let current = {
        let (views, view) = (views.clone(), views.state.view.clone());
        computed(move || -> SharedString {
            let open = view.get();
            let known = views.list.with(|list| list.iter().any(|v| v.id == open));
            if known { open } else { ALL.into() }
        })
    };
    let pick = {
        let views = views.clone();
        move |next: &SharedString| {
            if views.dragged() {
                return;
            }
            let id = if &**next == ALL {
                SharedString::default()
            } else {
                next.clone()
            };
            views.state.open_view(id);
        }
    };
    let ids = {
        let list = views.list;
        computed(move || {
            list.with(|list| list.iter().map(|v| v.id.clone()).collect::<Vec<_>>())
        })
    };
    let row = tabs()
        .value(move || Some(current.get()))
        .on_value_change(pick)
        .size(move || size.get())
        .child(
            tabs_list()
                .aria_label("Saved views")
                .child(tabs_item().value(ALL).label(move || first_label.get()))
                .child(dynamic(move || {
                    ids.get()
                        .into_iter()
                        .map(|id| view_tab().id(id))
                        .collect::<Vec<_>>()
                })),
        );
    let touching = {
        let views = views.clone();
        move |event: &TouchEvent| {
            let Some(point) = event.points.iter().find(|p| p.changed) else {
                return;
            };
            match event.phase {
                TouchPhase::Start => {}
                TouchPhase::Move => {
                    let at = point.page.x.0;
                    views.drag.update(|drag| {
                        if let Some(drag) = drag {
                            drag.at = at;
                            drag.moved |= (at - drag.start).abs() >= DRAG_THRESHOLD;
                        }
                    });
                }
                TouchPhase::End => views.end_drag(true),
                TouchPhase::Cancel => views.end_drag(false),
            }
        }
    };
    // 按下某个标签时量一次标签行的页面位置
    {
        let (drag, left) = (views.drag, left);
        let pressed = computed(move || {
            drag.with(|drag| {
                drag.as_ref()
                    .filter(|d| d.origin.is_none())
                    .map(|d| d.id.clone())
            })
        });
        effect(move || {
            if pressed.get().is_none() {
                return;
            }
            spawn(async move {
                let Some(measured) = content.measure().await else {
                    return;
                };
                if drag.try_get().is_some() {
                    let origin = measured.page.x.0 + untracked(|| left.get());
                    drag.update(|drag| {
                        if let Some(drag) = drag {
                            drag.origin = Some(origin);
                        }
                    });
                }
            });
        });
    }
    let overlay = {
        let views = views.clone();
        let renamed = computed({
            let renaming = views.renaming;
            move || renaming.with(|r| r.as_ref().map(|(id, _)| id.clone()))
        });
        dynamic(move || {
            renamed
                .get()
                .map(|id| rename_box(views.clone(), id, left, remove.clone()))
        })
    };
    // 内距收下标签行的出血:否则这层纵向能滚(聚焦改名框时整行上移),
    // 叠在上面的改名框、副本、落点线也会偏
    scroll().horizontal().child(
        view()
            .element_ref(&content)
            .relative()
            .flex_row()
            .min_w(relative(1.0))
            .p(px(BLEED))
            .pl(move || -> Length { px(left.get() + BLEED).into() })
            .on_touch(touching)
            .child(row)
            .child(overlay)
            .child(ghost(views.clone(), left))
            .child(drop_line(views, left)),
    )
}

/// The props of `ViewTab`.
#[derive(Debug, Clone, PartialEq, Props)]
pub(crate) struct ViewTabProps {
    #[prop(default)]
    pub id: Prop<SharedString>,
}

/// 一个已存视图的标签:在 `TabsItem` 上接改名、拖动和移动。
#[component]
pub(crate) fn ViewTab(props: ViewTabProps) -> impl IntoElement {
    let views = use_context::<Views>().expect("ViewTab 要放在 DataTableViews 里");
    let id = props.id.get_untracked();
    let renaming = {
        let (renaming, id) = (views.renaming, id.clone());
        computed(move || renaming.with(|r| r.as_ref().is_some_and(|(held, _)| *held == id)))
    };
    let lifted = {
        let (drag, id) = (views.drag, id.clone());
        computed(move || {
            drag.with(|drag| drag.as_ref().is_some_and(|d| d.moved && d.id == id))
        })
    };
    let offset = animated_value(0.0);
    // 按下那一刻它是否已经打开:只有打开着的再点才改名
    let was_open = stored(false);
    cleanup({
        let (nodes, id) = (views.nodes, id.clone());
        move || {
            nodes.try_with(|nodes| nodes.remove(&id));
        }
    });
    let decorate = {
        let (views, id, offset) = (views.clone(), id.clone(), offset.clone());
        Rc::new(move |tab: View, node: ElementRef| {
            views.nodes.with(|nodes| nodes.insert(id.clone(), node));
            let (down, pressed, keyed, placed, touched) = (
                (views.clone(), id.clone()),
                (views.clone(), id.clone()),
                (views.clone(), id.clone()),
                (views.clone(), id.clone(), offset.clone()),
                (views.clone(), id.clone()),
            );
            tab.style_when(
                move || renaming.get(),
                |s| s.pr(px(DELETE_ROOM)),
            )
            .style_when(move || lifted.get(), |s| s.opacity(0.0))
            .bind_translate_x(&offset)
            .on_layout(move |bounds: &Bounds<Points>| {
                let (views, id, offset) = &placed;
                let before = views.frames.with_untracked(|f| f.get(id).copied());
                if before == Some(*bounds) {
                    return;
                }
                let bounds = *bounds;
                views.frames.update(|frames| {
                    frames.insert(id.clone(), bounds);
                });
                if let Some(before) = before
                    && views.sliding.with(|sliding| *sliding)
                {
                    offset.set(before.origin.x.0 - bounds.origin.x.0);
                    travel(offset, 0.0, Tier::Moderate);
                }
            })
            .on_press_down(move |_: &PressEvent| {
                let (views, id) = &down;
                was_open.with(|open| *open = views.state.view.peek() == *id);
            })
            .on_press(move |_: &PressEvent| {
                let (views, id) = &pressed;
                let again = was_open.with(std::mem::take);
                if again && !views.dragged() && input_modality() != Some(nsh_core::platform::InputModality::Keyboard) {
                    views.renaming.set(Some((id.clone(), views.name(id))));
                }
            })
            .on_touch(move |event: &TouchEvent| {
                let (views, id) = &touched;
                if event.phase != TouchPhase::Start || renaming.get_untracked() {
                    return;
                }
                if let Some(point) = event.points.iter().find(|p| p.changed) {
                    views.drag.set(Some(Drag {
                        id: id.clone(),
                        start: point.page.x.0,
                        at: point.page.x.0,
                        origin: None,
                        moved: false,
                    }));
                }
            })
            .on_key_down(move |event: &KeyEvent| {
                if !event.modifiers.alt {
                    return;
                }
                let (views, id) = &keyed;
                match &*event.key {
                    "ArrowLeft" => views.step(id, -1),
                    "ArrowRight" => views.step(id, 1),
                    _ => {}
                }
            })
        })
    };
    provide_context(TabDecor {
        ghost: renaming,
        label_max: NAME_MAX,
        decorate,
    });
    let label = {
        let (views, id) = (views, id.clone());
        computed(move || -> SharedString {
            let draft = views.renaming.with(|renaming| {
                renaming
                    .as_ref()
                    .filter(|(held, _)| *held == id)
                    .map(|(_, draft)| draft.clone())
            });
            match draft {
                Some(draft) if draft.is_empty() => " ".into(),
                Some(draft) => draft,
                None => views.name(&id),
            }
        })
    };
    tabs_item().value(id).label(move || label.get())
}

/// 改名框叠在标签文字上,删除按钮在标签末端。
fn rename_box(
    views: Views,
    id: SharedString,
    left: Memo<f32>,
    remove: Rc<dyn Fn(SharedString)>,
) -> impl IntoElement {
    let frame = {
        let (frames, id) = (views.frames, id.clone());
        computed(move || frames.with(|f| f.get(&id).copied()).unwrap_or_default())
    };
    let pad = || sizes(None).pad_control;
    let input_ref = element_ref();
    // 节点提交后才能聚焦
    request_animation_frame(move |_| {
        input_ref.focus();
    });
    let draft = {
        let renaming = views.renaming;
        computed(move || {
            renaming.with(|r| r.as_ref().map(|(_, draft)| draft.clone()).unwrap_or_default())
        })
    };
    let change = {
        let (renaming, id) = (views.renaming, id.clone());
        move |next: &str| renaming.set(Some((id.clone(), next.to_string().into())))
    };
    // Enter、Esc 抢在输入框自己的处理前面:否则 Esc 会让它失焦(失焦即保存)
    let focused = signal(false);
    {
        let (views, id) = (views.clone(), id.clone());
        effect(move || {
            if !focused.get() {
                return;
            }
            for (key, save) in [("enter", true), ("escape", false)] {
                let (views, id) = (views.clone(), id.clone());
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::Always,
                        for_focus: true,
                        ..Default::default()
                    },
                    move |_| {
                        if save {
                            views.commit();
                        } else {
                            views.renaming.set(None);
                        }
                        views.refocus(id.clone());
                    },
                );
            }
        });
    }
    let blur = {
        let views = views.clone();
        move || views.commit()
    };
    let hovered = signal(false);
    let gone = id.clone();
    view()
        .absolute()
        .inset(px(0.0))
        .pointer_events(PointerEvents::BoxNone)
        .child(
        typed(input(), TextRole::Body, Weight::SEMIBOLD)
            .element_ref(&input_ref)
            .absolute()
            .left(move || -> Length { px(left.get() + frame.get().origin.x.0 + pad()).into() })
            .top(move || -> Length { px(frame.get().origin.y.0).into() })
            .w(move || -> Length {
                px((frame.get().size.width.0 - pad() - DELETE_ROOM).max(0.0)).into()
            })
            .h(move || -> Length { px(frame.get().size.height.0).into() })
            .value(move || draft.get().to_string())
            .auto_correct(false)
            .select_text_on_focus(true)
            .label("View name")
            .text_color(color(|p| p.foreground))
            .caret_color(move || Hsla::from(rgba(palette().foreground)))
            .on_change(change)
            .on_focus(move || focused.set(true))
            .on_blur(move || {
                focused.set(false);
                blur();
            }),
        )
        .child(
        view()
            .absolute()
            .left(move || -> Length {
                let frame = frame.get();
                px(left.get() + frame.origin.x.0 + frame.size.width.0 - 24.0).into()
            })
            .top(move || -> Length {
                let frame = frame.get();
                px(frame.origin.y.0 + (frame.size.height.0 - 24.0) / 2.0).into()
            })
            .child(
                tooltip().content("Delete view").child(
                    color_transition(view())
                        .size(px(24.0))
                        .items_center()
                        .justify_center()
                        .rounded(radius(|r| r.item))
                        .cursor_pointer()
                        // 按下它不让输入框失焦(失焦即保存)
                        .focusable(false)
                        .role(AccessibilityRole::Button)
                        .label("Delete view")
                        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                        .text_color(move || -> AdaptiveColor {
                            let p = palette();
                            rgba(if hovered.get() {
                                p.destructive
                            } else {
                                p.muted_foreground
                            })
                            .into()
                        })
                        .on_press(move |_: &PressEvent| remove(gone.clone()))
                        .child(glyph_with(Glyph::Close, Some(14.0), None)),
                ),
            ),
        )
}

/// 拖动时跟手的副本。
fn ghost(views: Views, left: Memo<f32>) -> impl IntoElement {
    let held = {
        let drag = views.drag;
        computed(move || {
            drag.with(|drag| drag.as_ref().filter(|d| d.moved).map(|d| d.id.clone()))
        })
    };
    dynamic(move || {
        let id = held.get()?;
        let frame = views.frames.with_untracked(|f| f.get(&id).copied())?;
        let (drag, frames) = (views.drag, views.frames);
        let name = views.name(&id);
        let row = frames.with_untracked(|f| {
            f.values()
                .map(|f| f.origin.x.0 + f.size.width.0)
                .fold(0.0, f32::max)
        });
        let x = move || -> Length {
            let dx = drag.with(|d| d.as_ref().map_or(0.0, |d| d.at - d.start));
            let max = (row - frame.size.width.0).max(0.0);
            px(left.get() + (frame.origin.x.0 + dx).clamp(0.0, max)).into()
        };
        Some(
            view()
                .absolute()
                .left(x)
                .top(px(frame.origin.y.0))
                .w(px(frame.size.width.0))
                .h(px(frame.size.height.0))
                .pointer_events(PointerEvents::None)
                .rounded(radius(|r| r.item))
                .bg(color(|p| p.background))
                .opacity(0.8)
                .child(
                    view()
                        .absolute()
                        .inset(px(0.0))
                        .items_center()
                        .justify_center()
                        .rounded(radius(|r| r.item))
                        .bg(color(|p| p.active))
                        .child(
                            typed(text(name), TextRole::Body, Weight::NORMAL)
                                .truncate()
                                .max_w(px(NAME_MAX))
                                .text_color(color(|p| p.foreground)),
                        ),
                ),
        )
    })
}

/// 落点的竖线。
fn drop_line(views: Views, left: Memo<f32>) -> impl IntoElement {
    let at = {
        let views = views.clone();
        computed(move || {
            let drag = views.drag.get().filter(|d| d.moved)?;
            let origin = drag.origin?;
            let before = views.target(drag.at - origin);
            views.frames.with(|frames| {
                let (x, frame) = match before {
                    Some(id) => {
                        let frame = *frames.get(&id)?;
                        (frame.origin.x.0, frame)
                    }
                    None => {
                        let last = views.list.with(|list| list.last().map(|v| v.id.clone()))?;
                        let frame = *frames.get(&last)?;
                        (frame.origin.x.0 + frame.size.width.0, frame)
                    }
                };
                Some((x - 1.0, frame.origin.y.0 + 4.0, frame.size.height.0 - 8.0))
            })
        })
    };
    dynamic(move || {
        at.get().map(|(x, y, height)| {
            view()
                .absolute()
                .left(move || -> Length { px(left.get() + x).into() })
                .top(px(y))
                .w(px(2.0))
                .h(px(height))
                .pointer_events(PointerEvents::None)
                .bg(color(|p| p.accent))
                .test_id("zx-data-table-view-drop")
        })
    })
}

/// The props of [`DataTableSaveView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableSaveViewProps {
    /// Text of the button.
    #[prop(default = "Save view".into())]
    pub label: Prop<SharedString>,
    /// Density.
    pub size: Prop<Option<Size>>,
}

/// Saves the table's state as a new view; only shows while it differs from the open view. Put
/// it inside `DataTableFilterChips`.
#[component]
pub fn DataTableSaveView(props: DataTableSaveViewProps) -> impl IntoElement {
    let state = table_state();
    let _size = scope_size(move || props.size.get());
    let dirty = {
        let state = state.clone();
        computed(move || state.view_dirty())
    };
    // 没有改动时整个不占位:`when` 自己也会在父级的 gap 里占一项
    view()
        .self_start()
        .style_when(move || !dirty.get(), |s| s.hidden())
        .child(when(
            move || dirty.get(),
            move || {
                let state = state.clone();
                button()
                    .variant(ButtonVariant::Ghost)
                    .on_click(move || {
                        batch(|| state.save_view());
                    })
                    .child(dynamic(move || text(props.label.get())))
            },
        ))
}
