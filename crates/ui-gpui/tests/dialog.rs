//! `Dialog` 的行为测试:量几何、回放输入,时间由测试时钟推进。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::Root;
use gpui_kit::{
    self as gpui, AnyElement, App, AppContext as _, Bounds, Context, FocusHandle,
    InteractiveElement as _, IntoElement as _, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    MouseButton, ParentElement as _, Pixels, Render, Styled as _, TestAppContext,
    VisualTestContext, Window, div, px, size,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child((self.0)(window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Host(Box::new(build)));
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.run_until_parked();
    cx
}

fn frame(cx: &mut VisualTestContext, millis: u64) {
    cx.executor().advance_clock(Duration::from_millis(millis));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

/// 走过足够多帧,让进退场落定。
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..80 {
        frame(cx, 16);
    }
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

fn panel(cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    cx.debug_bounds("zx-dialog-panel")
}

/// 缩放只作用在表面层上:表面与面板的宽度比就是当前缩放。
fn scale(cx: &mut VisualTestContext) -> f32 {
    let surface = cx.debug_bounds("zx-dialog-surface").expect("面板应当在画面上");
    surface.size.width / panel(cx).expect("面板应当在画面上").size.width
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx.debug_bounds(selector).expect("部件应当在画面上").center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn activate(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    cx.run_until_parked();
}

fn escape(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
}

fn focused(cx: &mut VisualTestContext, focus: &FocusHandle) -> bool {
    cx.update(|window, _| focus.is_focused(window))
}

#[derive(Clone, Default)]
struct Log {
    changes: Rc<RefCell<Vec<bool>>>,
    page_clicks: Rc<Cell<usize>>,
}

impl Log {
    fn changes(&self) -> Vec<bool> {
        self.changes.borrow().clone()
    }
}

/// 页面左上角一个按钮,下面是触发器和对话框。
fn page(
    log: Log,
    focus: FocusHandle,
    dialog: impl Fn() -> Dialog + 'static,
    content: impl Fn() -> DialogContent + 'static,
) -> impl Fn(&mut Window, &mut App) -> AnyElement + 'static {
    move |_, _| {
        let clicks = log.page_clicks.clone();
        let changes = log.changes.clone();
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                div().debug_selector(|| "page-button".into()).child(
                    Button::new("page")
                        .text("Page")
                        .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
                ),
            )
            .child(
                dialog()
                    .on_open_change(move |open, _, _| changes.borrow_mut().push(open))
                    .child(
                        DialogTrigger::new("trigger").as_child(true).child(
                            div()
                                .debug_selector(|| "trigger".into())
                                .child(Button::new("open").text("Open").track_focus(&focus)),
                        ),
                    )
                    .child(content()),
            )
            .into_any_element()
    }
}

fn titled() -> DialogContent {
    DialogContent::new().child(DialogHeader::new().child(DialogTitle::new("Title")))
}

#[gpui::test]
fn dialog_keyboard_only_focus_returns(cx: &mut TestAppContext) {
    let log = Log::default();
    let focus = cx.update(|cx| cx.focus_handle());
    let cx = open(
        cx,
        page(log.clone(), focus.clone(), || Dialog::new("dialog"), titled),
    );
    cx.update(|window, cx| window.focus(&focus, cx));
    cx.run_until_parked();

    activate(cx, "enter");
    assert_eq!(log.changes(), [true]);
    settle(cx);
    assert!(panel(cx).is_some());
    assert!(!focused(cx, &focus), "焦点移进了对话框");

    escape(cx);
    assert_eq!(log.changes(), [true, false]);
    assert!(focused(cx, &focus), "关闭时立即归还焦点,不等退场");
    assert!(panel(cx).is_some(), "退场还在进行");
    settle(cx);
    assert!(panel(cx).is_none());
}

/// Tab 由 `Root` 接管,所以这里的视图要像应用里一样包一层。
#[gpui::test]
fn dialog_tab_cycles_inside_panel(cx: &mut TestAppContext) {
    cx.update(zerx_ui_gpui::init);
    let [outside, cancel, create] = cx.update(|cx| [(); 3].map(|()| cx.focus_handle()));
    let handles = (outside.clone(), cancel.clone(), create.clone());
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|_| {
            Host(Box::new(move |_, _| {
                let (outside, cancel, create) = handles.clone();
                div()
                    .child(Button::new("before").text("Before").track_focus(&outside))
                    .child(
                        Dialog::new("dialog").default_open(true).child(
                            titled().child(
                                DialogFooter::new()
                                    .child(
                                        Button::new("cancel").text("Cancel").track_focus(&cancel),
                                    )
                                    .child(
                                        Button::new("create").text("Create").track_focus(&create),
                                    ),
                            ),
                        ),
                    )
                    .child(Button::new("after").text("After"))
                    .into_any_element()
            }))
        });
        Root::new(view, window, cx)
    });
    cx.run_until_parked();
    settle(cx);
    assert!(focused(cx, &cancel), "打开时落在第一个可聚焦元素上");

    let mut tab = |key: &str| {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        (focused(cx, &cancel), focused(cx, &create), focused(cx, &outside))
    };
    // 关闭按钮排在最后,它没有外部可查的焦点句柄。
    let close = (false, false, false);
    assert_eq!(tab("tab"), (false, true, false));
    assert_eq!(tab("tab"), close);
    assert_eq!(tab("tab"), (true, false, false), "末尾回到开头");
    assert_eq!(tab("shift-tab"), close, "开头回到末尾");
    assert_eq!(tab("shift-tab"), (false, true, false));
}

#[gpui::test]
fn dialog_modal_backdrop_dismisses_without_reaching_page(cx: &mut TestAppContext) {
    let log = Log::default();
    let focus = cx.update(|cx| cx.focus_handle());
    let cx = open(
        cx,
        page(
            log.clone(),
            focus,
            || Dialog::new("dialog").default_open(true),
            titled,
        ),
    );
    settle(cx);

    let at = cx.debug_bounds("page-button").unwrap().center();
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    cx.run_until_parked();
    assert!(log.changes().is_empty(), "只有主键按下才关闭");

    click(cx, "page-button");
    assert_eq!(log.changes(), [false]);
    assert_eq!(log.page_clicks.get(), 0);
}

#[gpui::test]
fn dialog_non_modal_leaves_page_live(cx: &mut TestAppContext) {
    let log = Log::default();
    let focus = cx.update(|cx| cx.focus_handle());
    let cx = open(
        cx,
        page(
            log.clone(),
            focus,
            || Dialog::new("dialog").modal(false).default_open(true),
            titled,
        ),
    );
    settle(cx);

    click(cx, "page-button");
    assert_eq!(log.page_clicks.get(), 1);
    assert_eq!(log.changes(), [false]);
}

#[gpui::test]
fn dialog_exit_does_not_block_input(cx: &mut TestAppContext) {
    let log = Log::default();
    let focus = cx.update(|cx| cx.focus_handle());
    let cx = open(
        cx,
        page(
            log.clone(),
            focus,
            || Dialog::new("dialog").default_open(true),
            titled,
        ),
    );
    settle(cx);

    escape(cx);
    assert!(panel(cx).is_some());
    click(cx, "page-button");
    assert_eq!(log.page_clicks.get(), 1, "退场中的遮罩不接收指针");
}

#[gpui::test]
fn dialog_enter_scales_and_exit_unmounts(cx: &mut TestAppContext) {
    let log = Log::default();
    let focus = cx.update(|cx| cx.focus_handle());
    let cx = open(cx, page(log, focus, || Dialog::new("dialog"), titled));

    click(cx, "trigger");
    assert!((scale(cx) - 0.97).abs() < 0.005, "进场从 0.97 开始");
    settle(cx);
    assert!((scale(cx) - 1.0).abs() < 0.002);

    escape(cx);
    frame(cx, 80);
    assert!(scale(cx) < 1.0, "退场中缩小");
    settle(cx);
    assert!(panel(cx).is_none());
}

#[gpui::test]
fn dialog_reopen_mid_exit_continuous(cx: &mut TestAppContext) {
    let shown = Rc::new(Cell::new(true));
    let source = shown.clone();
    let cx = open(cx, move |_, _| {
        Dialog::new("dialog")
            .open(source.get())
            .child(titled())
            .into_any_element()
    });
    settle(cx);

    shown.set(false);
    redraw(cx);
    frame(cx, 96);
    let leaving = scale(cx);
    assert!(leaving < 0.998 && leaving > 0.97, "受控关闭也播退场: {leaving}");

    shown.set(true);
    redraw(cx);
    assert!(
        (scale(cx) - leaving).abs() < 0.003,
        "重新打开从当前状态继续"
    );
    settle(cx);
    assert!((scale(cx) - 1.0).abs() < 0.002);
}

#[gpui::test]
fn dialog_rapid_toggle(cx: &mut TestAppContext) {
    let log = Log::default();
    let focus = cx.update(|cx| cx.focus_handle());
    let cx = open(
        cx,
        page(log.clone(), focus.clone(), || Dialog::new("dialog"), titled),
    );
    cx.update(|window, cx| window.focus(&focus, cx));
    cx.run_until_parked();

    for _ in 0..5 {
        activate(cx, "enter");
        frame(cx, 10);
        escape(cx);
        frame(cx, 10);
    }
    settle(cx);
    assert_eq!(log.changes(), [true, false].repeat(5));
    assert!(panel(cx).is_none());
    assert!(focused(cx, &focus));
}

#[gpui::test]
fn dialog_nested_closes_top_only(cx: &mut TestAppContext) {
    let closed = Rc::new(RefCell::new(Vec::new()));
    let log = closed.clone();
    let cx = open(cx, move |_, _| {
        let (outer, inner) = (log.clone(), log.clone());
        Dialog::new("outer")
            .default_open(true)
            .on_open_change(move |_, _, _| outer.borrow_mut().push("outer"))
            .child(
                DialogContent::new().child(
                    Dialog::new("inner")
                        .default_open(true)
                        .on_open_change(move |_, _, _| inner.borrow_mut().push("inner"))
                        .child(titled()),
                ),
            )
            .into_any_element()
    });
    settle(cx);

    escape(cx);
    assert_eq!(*closed.borrow(), ["inner"]);
    settle(cx);
    escape(cx);
    assert_eq!(*closed.borrow(), ["inner", "outer"]);
}

#[gpui::test]
fn dialog_width_by_size(cx: &mut TestAppContext) {
    let dialog_size = Rc::new(Cell::new(DialogSize::Sm));
    let source = dialog_size.clone();
    let cx = open(cx, move |_, _| {
        Dialog::new("dialog")
            .default_open(true)
            .child(titled().size(source.get()))
            .into_any_element()
    });
    for (next, width) in [
        (DialogSize::Sm, 400.),
        (DialogSize::Lg, 540.),
        (DialogSize::Xl, 880.),
    ] {
        dialog_size.set(next);
        redraw(cx);
        settle(cx);
        assert_eq!(panel(cx).unwrap().size.width, px(width));
    }
}

#[gpui::test]
fn dialog_close_button_geometry(cx: &mut TestAppContext) {
    let visible = Rc::new(Cell::new(true));
    let log = Log::default();
    let cx = open(cx, {
        let (visible, changes) = (visible.clone(), log.changes.clone());
        move |_, _| {
            let changes = changes.clone();
            Dialog::new("dialog")
                .default_open(true)
                .on_open_change(move |open, _, _| changes.borrow_mut().push(open))
                .child(titled().show_close_button(visible.get()))
                .into_any_element()
        }
    });
    settle(cx);

    let panel = panel(cx).unwrap();
    let close = cx.debug_bounds("zx-dialog-close").unwrap();
    assert_eq!(close.top() - panel.top(), px(12.));
    assert_eq!(panel.right() - close.right(), px(12.));

    visible.set(false);
    redraw(cx);
    assert!(cx.debug_bounds("zx-dialog-close").is_none());

    visible.set(true);
    redraw(cx);
    click(cx, "zx-dialog-close");
    assert_eq!(log.changes(), [false]);
}

#[gpui::test]
fn dialog_position_top_edge_stable(cx: &mut TestAppContext) {
    let height = Rc::new(Cell::new(40.));
    let source = height.clone();
    let cx = open(cx, move |_, _| {
        Dialog::new("dialog")
            .default_open(true)
            .child(
                DialogContent::new()
                    .position(DialogPosition::Top)
                    .child(div().h(px(source.get()))),
            )
            .into_any_element()
    });
    settle(cx);
    let before = panel(cx).unwrap();
    assert!((before.top() - px(96.)).abs() <= px(1.), "视口高度的 12%");

    height.set(300.);
    redraw(cx);
    let after = panel(cx).unwrap();
    assert_eq!(after.top(), before.top());
    assert!(after.size.height > before.size.height);
}

#[gpui::test]
fn dialog_reduced_motion_no_scale(cx: &mut TestAppContext) {
    let log = Log::default();
    let focus = cx.update(|cx| cx.focus_handle());
    let cx = open(cx, page(log, focus, || Dialog::new("dialog"), titled));
    cx.update(|_, cx| ZxTheme::set_reduced_motion(Some(true), cx));

    click(cx, "trigger");
    assert_eq!(scale(cx), 1.0);
}
