//! DatePicker 与 ColorPickerPopover 共用的非模态弹层外壳,同 `packages/ui-core` 的 popover:
//! 锚点下方左对齐、放不下翻上;页面被透明遮挡层挡住(锚点处留口,仍可点),点外部、
//! `Escape`、焦点用 `Tab` 移出时关闭;进退场同下拉菜单。

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nsh_core::prelude::*;

use crate::primitives::{Tier, presence_popup};
use crate::theme::{POPUP_SHADOW, box_shadows, color, palette, raise_surface};

/// 弹层与锚点的间距,与窗口边缘的最小距离。
const OFFSET: f32 = 6.0;
const MARGIN: f32 = 8.0;

/// 弹层里的原生输入框抢不到 `Escape`(浮层的绑定最优先):聚焦时把自己的处理登记在这里,
/// 弹层取消时先交给它,返回 `true` 表示已处理、弹层不关。
#[derive(Clone, Default)]
pub(crate) struct EscapeClaim(pub Rc<RefCell<Option<Rc<dyn Fn() -> bool>>>>);

/// [`popover`] 的接线。
#[derive(Clone)]
pub(crate) struct Popover {
    pub open: Memo<bool>,
    /// 弹层请求关闭时调用。
    pub close: Rc<dyn Fn()>,
    /// 弹层对齐它。
    pub anchor: ElementRef,
    /// 这个元素的范围不被遮挡层盖住,打开时仍可点。
    pub hole: ElementRef,
    /// 锚点所在一侧还能放下的高度,弹层摆好后写入。
    pub available: Signal<f32>,
    /// 打开后焦点落在它上面。
    pub initial_focus: ElementRef,
    /// 关闭后焦点回到它(关闭时焦点还在弹层里)。
    pub trigger: ElementRef,
}

/// 放在触发器旁边。打开时挂载 `content`,退场播完卸载。面板的底色比所在表面高两级、
/// 带 3 级阴影,圆角取 `radius`。
pub(crate) fn popover<E: IntoElement + 'static>(
    config: Popover,
    radius: impl Fn() -> Length + Copy + 'static,
    content: impl Fn() -> E + 'static,
) -> impl IntoElement {
    let Popover {
        open,
        close,
        anchor,
        hole: clear,
        available,
        initial_focus,
        trigger,
    } = config;
    let side = signal(Placement::Bottom);
    let presence = presence_popup(move || open.get(), move || side.get(), Tier::Fast);
    let body = element_ref();
    // `Tab` 把焦点带出去时不归还焦点
    let tabbed = Rc::new(Cell::new(false));

    let was_open = Cell::new(false);
    let left = tabbed.clone();
    effect(move || {
        let on = open.get();
        if on == was_open.replace(on) {
            return;
        }
        untracked(|| {
            if on {
                trigger.focus_back_origin();
                request_animation_frame(move |_| initial_focus.focus());
            } else if !left.replace(false) {
                trigger.focus_back(body);
            }
        });
    });
    {
        let close = close.clone();
        let tabbed = tabbed.clone();
        body.on_focus_out(move || {
            if tabbed.get() && open.get_untracked() {
                close();
            }
        });
    }

    let mounted = presence.mounted;
    let build = move || {
        side.set(Placement::Bottom);
        let level = raise_surface(|| 2);
        // 留口在根视图里的范围,量到之前整页遮住
        let hole = signal((0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32));
        let measure = move || {
            spawn(async move {
                if let Some(at) = clear.measure().await {
                    hole.try_set((
                        at.page.x.0,
                        at.page.y.0,
                        at.frame.size.width.0,
                        at.frame.size.height.0,
                    ));
                }
            });
        };
        measure();
        let claim = EscapeClaim::default();
        provide_context(claim.clone());

        let pressed = close.clone();
        let cover = move || {
            let pressed = pressed.clone();
            view()
                .absolute()
                .pointer_events(move || {
                    if open.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .on_press(move |_: &PressEvent| pressed())
                .focusable(false)
                .test_id("zx-popover-cover")
        };
        let shield = overlay()
            .inset_0()
            .focusable(false)
            .accessibility_elements_hidden(true)
            .test_id("zx-popover-shield")
            .pointer_events(PointerEvents::BoxNone)
            .child(
                cover()
                    .left(px(0.0))
                    .right(px(0.0))
                    .top(px(0.0))
                    .h(move || -> Length { px(hole.get().1).into() }),
            )
            .child(
                cover()
                    .left(px(0.0))
                    .right(px(0.0))
                    .top(move || -> Length { px(hole.get().1 + hole.get().3).into() })
                    .bottom(px(0.0)),
            )
            .child(
                cover()
                    .left(px(0.0))
                    .top(move || -> Length { px(hole.get().1).into() })
                    .h(move || -> Length { px(hole.get().3).into() })
                    .w(move || -> Length { px(hole.get().0).into() }),
            )
            .child(
                cover()
                    .right(px(0.0))
                    .top(move || -> Length { px(hole.get().1).into() })
                    .h(move || -> Length { px(hole.get().3).into() })
                    .left(move || -> Length { px(hole.get().0 + hole.get().2).into() }),
            );

        let tabbed = tabbed.clone();
        let panel = view()
            .element_ref(&body)
            .role(AccessibilityRole::Dialog)
            .test_id("zx-popover")
            .rounded(radius)
            .bg(move || -> AdaptiveColor { rgba(palette().surface(level.get())).into() })
            .text_color(color(|p| p.foreground))
            .on_key_down(move |event: &KeyEvent| {
                if &*event.key == "Tab" {
                    tabbed.set(true);
                    let tabbed = tabbed.clone();
                    request_animation_frame(move |_| tabbed.set(false));
                }
            })
            // `shadow` 不能绑定闭包,换主题时重建阴影层
            .child(dynamic(move || {
                view()
                    .absolute()
                    .inset(px(0.0))
                    .pointer_events(PointerEvents::None)
                    .rounded(radius)
                    .shadow(box_shadows(palette().shadow(POPUP_SHADOW)))
            }))
            .child(content());

        let cancelled = close.clone();
        let popup = overlay()
            .anchor(&anchor)
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(px(OFFSET))
            .margin(px(MARGIN))
            .closing(move || !open.get())
            .on_cancel(move || {
                let field = claim.0.borrow().clone();
                if !field.is_some_and(|handle| handle()) {
                    cancelled();
                }
            })
            .on_position(move |at: &OverlayPosition| {
                side.set(at.placement);
                available.set(at.available.height.0);
                measure();
            })
            .child(presence.wrap().flex_col().child(panel));
        vec![shield.into_element(), popup.into_element()]
    };
    dynamic(move || {
        if mounted.get() {
            untracked(&build)
        } else {
            Vec::new()
        }
    })
}
