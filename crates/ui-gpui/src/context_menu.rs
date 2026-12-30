//! `ContextMenu`:右键(或 `Shift+F10`)在指针处打开的菜单。手感记录见
//! `components/context-menu/craft.md`;行、子菜单、搜索与动效都是 `menu.rs` 的。
//!
//! ```ignore
//! ContextMenu::new("page")
//!     .child(ContextMenuTrigger::new("area").child(area))
//!     .content(ContextMenuContent::new().child(MenuItem::new("Back")))
//! ```

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::base::input::SelectAll;
use gpui_kit::base::{Align, LayoutDirection, Placement, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Entity, FocusHandle, KeyDownEvent, MouseButton, Pixels,
    Point, StyleRefinement, Window, canvas, div, point, px, size,
};

use crate::dialog::provide;
use crate::dropdown::DropdownContent;
use crate::menu::{
    self, Initial, ListOptions, MenuEntry, MenuState, OpenChange, PanelSpec, Placing, Shield,
    WIDTH,
};
use crate::theme::{ZxSize, resolve_size};

/// 菜单与指针的间距。
const OFFSET: f32 = 2.0;
/// 键盘打开时锚点离元素起始边的距离。
const KEY_INSET: f32 = 8.0;

/// 一个根给它里面的触发区的东西。
#[derive(Clone)]
struct Root {
    menu: Entity<MenuState>,
    /// 这次是哪个触发区打开的。
    opener: Entity<Option<FocusHandle>>,
}

thread_local! {
    static ROOTS: RefCell<Vec<Root>> = const { RefCell::new(Vec::new()) };
}

/// 菜单内容;行、分组、子菜单、搜索框与 `DropdownContent` 相同。
pub struct ContextMenuContent(DropdownContent);

impl Default for ContextMenuContent {
    fn default() -> Self {
        Self(DropdownContent::new().side_offset(px(OFFSET)))
    }
}

impl ContextMenuContent {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(self, entry: impl Into<MenuEntry>) -> Self {
        Self(self.0.child(entry))
    }

    pub fn children(self, entries: impl IntoIterator<Item = impl Into<MenuEntry>>) -> Self {
        Self(self.0.children(entries))
    }

    /// 可选行变为复选行。
    pub fn multiple(self, multiple: bool) -> Self {
        Self(self.0.multiple(multiple))
    }

    pub fn aria_label(self, label: impl Into<gpui_kit::SharedString>) -> Self {
        Self(self.0.aria_label(label))
    }

    /// 面板宽度,默认 288。
    pub fn width(self, width: Pixels) -> Self {
        Self(self.0.width(width))
    }

    /// 与指针的间距,默认 2。
    pub fn side_offset(self, offset: Pixels) -> Self {
        Self(self.0.side_offset(offset))
    }

    pub fn collision_padding(self, padding: Pixels) -> Self {
        Self(self.0.collision_padding(padding))
    }
}

/// 根:子元素里放 [`ContextMenuTrigger`],多个触发区共用一份内容。
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    disabled: bool,
    size: Option<ZxSize>,
    on_open_change: Option<OpenChange>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
    content: ContextMenuContent,
}

impl ContextMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            disabled: false,
            size: None,
            on_open_change: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
            content: ContextMenuContent::new(),
        }
    }

    /// 所有触发区都不接管右键。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 固定行与字段的密度档位;不传时继承祖先的设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub fn content(mut self, content: ContextMenuContent) -> Self {
        self.content = content;
        self
    }
}

impl Styled for ContextMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ContextMenu {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(self.size, cx);
        let (menu, opener) = window.with_id(self.id, |window| {
            let menu = window.use_keyed_state("zx-context-menu", cx, |window, cx| {
                MenuState::new(false, window, cx)
            });
            let opener =
                window.use_keyed_state("zx-context-opener", cx, |_, _| None::<FocusHandle>);
            (menu, opener)
        });
        let disabled = self.disabled;
        let on_open_change = self.on_open_change;
        menu.update(cx, |state, _| {
            state.on_open_change = on_open_change;
            state.disabled = disabled;
            state.restore_on_outside = true;
        });
        let sample = menu::reconcile(&menu, window, cx);
        let popup = sample.mounted.then(|| {
            let content = self.content.0;
            let anchor = menu.read(cx).trigger_bounds.get();
            menu::popup(
                &menu,
                anchor,
                PanelSpec {
                    entries: content.entries,
                    multiple: content.multiple,
                    list: ListOptions::default(),
                },
                Placing {
                    side: Placement::Bottom,
                    align: Align::Start,
                    side_offset: content.side_offset,
                    collision_padding: content.collision_padding,
                    width: Some(content.width.unwrap_or(px(WIDTH))),
                    label: content.label,
                    size,
                    max_height: None,
                    shield: Shield::Full,
                },
                sample,
                window,
                cx,
            )
        });
        let scope = menu.read(cx).scope.clone();
        let mut root = div().max_w_full();
        gpui_kit::Refineable::refine(root.style(), &self.style);
        let children = self.children;
        provide(
            &ROOTS,
            Root {
                menu: menu.clone(),
                opener,
            },
            root.children(children).child(
                div()
                    .absolute()
                    .track_focus(&scope)
                    .children(popup.into_iter().flatten()),
            ),
        )
    }
}

type OpenHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// 右键生效的区域。嵌套时最内层生效;里面的输入框保留自己的菜单。
#[derive(IntoElement)]
pub struct ContextMenuTrigger {
    id: ElementId,
    disabled: bool,
    tab_stop: bool,
    style: StyleRefinement,
    open_style: Option<StyleRefinement>,
    on_open: Option<OpenHandler>,
    key_anchor: Option<KeyAnchor>,
    children: Vec<AnyElement>,
}

type KeyAnchor = Rc<dyn Fn(&mut Window, &mut App) -> Option<Point<Pixels>>>;

impl ContextMenuTrigger {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            disabled: false,
            tab_stop: false,
            style: StyleRefinement::default(),
            open_style: None,
            on_open: None,
            key_anchor: None,
            children: Vec::new(),
        }
    }

    /// 键盘打开时的落点(区域里有多行时指到当前行);返回 `None` 不打开。
    pub(crate) fn key_anchor(
        mut self,
        anchor: impl Fn(&mut Window, &mut App) -> Option<Point<Pixels>> + 'static,
    ) -> Self {
        self.key_anchor = Some(Rc::new(anchor));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 本区域进 Tab 顺序(默认只能用指针聚焦)。
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// 菜单由本区域打开期间叠加的样式(保持点亮)。
    pub fn open_style(mut self, style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.open_style = Some(style(StyleRefinement::default()));
        self
    }

    /// 本区域打开了菜单。
    pub fn on_open(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(handler));
        self
    }
}

impl Styled for ContextMenuTrigger {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ContextMenuTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ContextMenuTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let root = ROOTS
            .with_borrow(|roots| roots.last().cloned())
            .expect("ContextMenuTrigger 必须放在 ContextMenu 里面");
        let id = self.id.clone();
        let (focus, bounds, previous) = window.with_id(id, |window| {
            let focus = window
                .use_keyed_state("zx-context-focus", cx, |_, cx| {
                    cx.focus_handle().tab_stop(false)
                })
                .read(cx)
                .clone();
            let state = window.use_keyed_state("zx-context-bounds", cx, |_, _| {
                (
                    Rc::new(Cell::new(Bounds::<Pixels>::default())),
                    Rc::new(RefCell::new(None::<FocusHandle>)),
                )
            });
            let (bounds, previous) = state.read(cx).clone();
            (focus, bounds, previous)
        });
        let focus = focus.tab_stop(self.tab_stop);
        let shown = root.menu.read(cx).shown && root.opener.read(cx).as_ref() == Some(&focus);
        let enabled = !self.disabled && !root.menu.read(cx).disabled;

        let open = {
            let Root { menu, opener } = root;
            let focus = focus.clone();
            let on_open = self.on_open;
            // `before` 是打开前持有焦点的元素;没有时回到触发区。
            Rc::new(move |at: Point<Pixels>, before: Option<FocusHandle>, window: &mut Window, cx: &mut App| {
                menu.update(cx, |state, _| {
                    state
                        .trigger_bounds
                        .set(Bounds::new(at, size(px(0.), px(0.))));
                    state.trigger = before.unwrap_or_else(|| focus.clone());
                });
                opener.update(cx, |opener, _| *opener = Some(focus.clone()));
                if let Some(on_open) = &on_open {
                    on_open(window, cx);
                }
                menu::open(&menu, Initial::First, false, window, cx);
                // 退场途中重开时开合没有变化,也要按新位置重画。
                window.refresh();
            })
        };

        let measured = bounds.clone();
        let mut area = div()
            .id(self.id)
            .test_support()
            .track_focus(&focus)
            .relative()
            .children(self.children)
            .child(
                canvas(move |rect, _, _| measured.set(rect), |_, _, _, _| {})
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            );
        gpui_kit::Refineable::refine(area.style(), &self.style);
        if shown && let Some(style) = &self.open_style {
            gpui_kit::Refineable::refine(area.style(), style);
        }
        if !enabled {
            return area;
        }
        let press = open.clone();
        let key_anchor = self.key_anchor;
        area.capture_any_mouse_down({
            let previous = previous.clone();
            move |event, window, cx| {
                if event.button == MouseButton::Right {
                    *previous.borrow_mut() = window.focused(cx);
                }
            }
        })
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            // 里面的输入框先认领了这次按下:留给它自己的菜单。
            if window.default_prevented() && window.is_action_available(&SelectAll, cx) {
                return;
            }
            cx.stop_propagation();
            window.prevent_default();
            let before = previous.borrow_mut().take();
            press(event.position, before, window, cx);
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let keystroke = &event.keystroke;
            let menu_key = match keystroke.key.as_str() {
                "menu" => !keystroke.modifiers.modified(),
                "f10" => {
                    keystroke.modifiers.shift
                        && !keystroke.modifiers.control
                        && !keystroke.modifiers.alt
                        && !keystroke.modifiers.platform
                }
                _ => false,
            };
            if !menu_key || window.is_action_available(&SelectAll, cx) {
                return;
            }
            cx.stop_propagation();
            let at = match &key_anchor {
                Some(anchor) => match anchor(window, cx) {
                    Some(at) => at,
                    None => return,
                },
                None => {
                    let rect = bounds.get();
                    let x = if LayoutDirection::global(cx).is_rtl() {
                        rect.right() - px(KEY_INSET)
                    } else {
                        rect.left() + px(KEY_INSET)
                    };
                    point(x, rect.bottom())
                }
            };
            let before = window.focused(cx);
            open(at, before, window, cx);
        })
    }
}
