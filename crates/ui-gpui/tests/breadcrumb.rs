//! `Breadcrumb` 的行为测试:链接、当前页、溢出折叠与步骤菜单。

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, Modifiers, ParentElement as _, Render,
    Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};
use zerx_ui_gpui::*;

type Log = Rc<RefCell<Vec<String>>>;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(20.))
            .child((self.0)(window, cx))
    }
}

const STEPS: [&str; 5] = [
    "Home",
    "Workspace",
    "Projects",
    "Components",
    "Breadcrumb",
];

fn open(cx: &mut TestAppContext, width: f32) -> (&mut VisualTestContext, Log) {
    let log = Log::default();
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view({
        let log = log.clone();
        move |_, _| {
            Host(Box::new(move |_, _| {
                let link = |name: &'static str| {
                    let log = log.clone();
                    BreadcrumbLink::new(name)
                        .on_click(move |_, _| log.borrow_mut().push(name.into()))
                };
                let menu_log = log.clone();
                let breadcrumb = Breadcrumb::new("breadcrumb")
                    .children(STEPS[..4].iter().map(|&name| link(name)))
                    .child(BreadcrumbPage::new(STEPS[4]))
                    .overflow(move |hidden: Range<usize>| {
                        let menu = STEPS[hidden].iter().fold(
                            BreadcrumbMenu::new(),
                            |menu, &name| {
                                let log = menu_log.clone();
                                menu.option(name, false, move |_, _| {
                                    log.borrow_mut().push(format!("menu {name}"))
                                })
                            },
                        );
                        BreadcrumbButton::ellipsis().menu(menu)
                    });
                div().w(px(width)).child(breadcrumb).into_any_element()
            }))
        }
    });
    settle(cx);
    (cx, log)
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..40 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx
        .debug_bounds(selector)
        .expect("步骤应当在画面上")
        .center();
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
}

#[gpui::test]
fn breadcrumb_links_are_clickable_and_the_page_is_not(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, 700.);
    assert!(cx.debug_bounds("zx-crumb-ellipsis").is_none());
    click(cx, "zx-crumb-Projects");
    click(cx, "zx-crumb-Breadcrumb");
    assert_eq!(log.borrow().as_slice(), ["Projects"]);
}

#[gpui::test]
fn breadcrumb_overflow_hides_middle_steps_behind_a_menu(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, 260.);
    assert!(cx.debug_bounds("zx-crumb-Workspace").is_none());
    for kept in ["zx-crumb-Home", "zx-crumb-Components", "zx-crumb-Breadcrumb"] {
        assert!(cx.debug_bounds(kept).is_some(), "{kept} 应当保留");
    }
    click(cx, "zx-crumb-ellipsis");
    click(cx, "zx-menu-row-Workspace");
    assert_eq!(log.borrow().as_slice(), ["menu Workspace"]);
}
