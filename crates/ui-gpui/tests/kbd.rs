//! `Kbd`、快捷键写法与监听的行为测试。

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::base::LayoutDirection;
use gpui_kit::base::input::{Input, InputBase, InputState};
use gpui_kit::{
    self as gpui, AnyElement, App, Context, FocusHandle, Focusable as _, InteractiveElement as _,
    IntoElement as _, Keystroke, OperatingSystem, ParentElement as _, PlatformInfo,
    PlatformTarget, Render, SharedString, Styled as _, TestAppContext, VisualTestContext, Window,
    div, px,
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
    cx.run_until_parked();
    cx
}

fn host(cx: &mut TestAppContext, os: OperatingSystem) {
    cx.set_platform_info(PlatformInfo {
        os,
        target: PlatformTarget::Native,
    });
}

fn caps(shortcut: &str, mac: bool) -> Vec<String> {
    shortcut_caps(shortcut, mac)
        .iter()
        .map(SharedString::to_string)
        .collect()
}

#[test]
fn shortcut_parse_and_match() {
    let parsed = Shortcut::parse(" Mod + Shift + P ").unwrap();
    assert!(parsed.primary && parsed.shift);
    assert_eq!(parsed.key, "p");
    assert_eq!(Shortcut::parse("mod++").unwrap().key, "+");
    assert_eq!(Shortcut::parse("esc").unwrap().key, "escape");
    assert_eq!(Shortcut::parse("ctrl+up").unwrap().key, "up");
    assert_eq!(Shortcut::parse("shift"), None);

    let key = |source| Keystroke::parse(source).unwrap();
    let save = Shortcut::parse("mod+s").unwrap();
    assert!(save.matches(&key("cmd-s")));
    assert!(save.matches(&key("ctrl-s")), "Mac 上按 Ctrl 也生效");
    assert!(!save.matches(&key("s")));
    assert!(!save.matches(&key("alt-cmd-s")), "alt 必须一致");
    assert!(save.matches(&key("cmd-shift-s")), "没声明 shift 时不要求");
    assert!(!parsed.matches(&key("cmd-p")));
    let exact = Shortcut::parse("ctrl+k").unwrap();
    assert!(!exact.matches(&key("cmd-k")));
}

#[test]
fn shortcut_format_mac_and_other() {
    assert_eq!(caps("mod+shift+p", true), ["⌘", "⇧", "P"]);
    assert_eq!(caps("mod+shift+p", false), ["Ctrl", "Shift", "P"]);
    assert_eq!(caps("meta+alt+del", false), ["Win", "Alt", "Del"]);
    assert_eq!(caps("ctrl+esc", true), ["⌃", "Esc"]);
    assert_eq!(caps("space", true), ["Space"]);
    assert_eq!(caps("pageup", false), ["Pageup"]);
    assert_eq!(caps("⌘K", false), ["⌘", "K"], "已经画好的写法不换算");
    assert_eq!(caps("alt+↑", false), ["Alt", "↑"]);
    assert_eq!(caps("mod++", false), ["Ctrl", "+"]);
}

#[test]
fn aria_names_follow_drawn_caps() {
    assert_eq!(aria_key_shortcuts(&["⌘", "↵"]), "Meta+Enter");
    assert_eq!(aria_key_shortcuts(&["Ctrl", "S"]), "Control+S");
    assert_eq!(aria_key_shortcuts(&["⇧", "Esc", "+"]), "Shift+Escape+Plus");
}

#[gpui::test]
fn kbd_cap_metrics_and_long_key(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .flex()
            .items_start()
            .child(Kbd::new("K"))
            .child(Kbd::new("Backspace"))
            .into_any_element()
    });
    let short = cx.debug_bounds("zx-kbd-K").unwrap();
    let long = cx.debug_bounds("zx-kbd-Backspace").unwrap();
    assert_eq!(short.size.height, px(18.));
    assert!(short.size.width >= px(18.));
    assert!(long.size.width > short.size.width, "按内容变宽");
    assert_eq!(long.size.height, px(18.), "不换行");
}

#[gpui::test]
fn kbd_group_follows_host_platform(cx: &mut TestAppContext) {
    host(cx, OperatingSystem::Linux);
    let cx = open(cx, |_, _| KbdGroup::new("mod+k").into_any_element());
    assert!(cx.debug_bounds("zx-kbd-Ctrl").is_some());
    assert!(cx.debug_bounds("zx-kbd-⌘").is_none());
}

#[gpui::test]
fn kbd_group_stays_ltr(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| KbdGroup::new(["Ctrl", "K"]).into_any_element());
    cx.update(|_, cx| LayoutDirection::Rtl.set_global(cx));
    cx.run_until_parked();
    let first = cx.debug_bounds("zx-kbd-Ctrl").unwrap();
    let second = cx.debug_bounds("zx-kbd-K").unwrap();
    assert_eq!(second.left() - first.right(), px(2.));
}

#[gpui::test]
fn shortcut_listener_enabled_and_handled_once(cx: &mut TestAppContext) {
    let enabled = Rc::new(Cell::new(true));
    let first = Rc::new(Cell::new(0));
    let second = Rc::new(Cell::new(0));
    let cx = open(cx, {
        let (enabled, first, second) = (enabled.clone(), first.clone(), second.clone());
        move |window, cx| {
            for (id, count) in [("first", first.clone()), ("second", second.clone())] {
                KeyboardShortcut::new(id, "mod+s")
                    .enabled(enabled.get())
                    .listen(move |_, _, _| count.set(count.get() + 1), window, cx);
            }
            div().into_any_element()
        }
    });
    cx.simulate_keystrokes("ctrl-s");
    assert_eq!((first.get(), second.get()), (1, 0), "处理过的事件不再响应");
    enabled.set(false);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-s");
    assert_eq!((first.get(), second.get()), (1, 0));
}

#[gpui::test]
fn shortcut_bare_key_ignored_in_fields(cx: &mut TestAppContext) {
    let slash = Rc::new(Cell::new(0));
    let save = Rc::new(Cell::new(0));
    let field: Rc<RefCell<Option<FocusHandle>>> = Rc::default();
    let cx = open(cx, {
        let (slash, save, field) = (slash.clone(), save.clone(), field.clone());
        move |window, cx| {
            let state = window.use_keyed_state("input", cx, |window, cx| {
                InputState::new(window, cx)
            });
            *field.borrow_mut() = Some(state.read(cx).focus_handle(cx));
            let (slash, save) = (slash.clone(), save.clone());
            KeyboardShortcut::new("slash", "/").listen(
                move |_, _, _| slash.set(slash.get() + 1),
                window,
                cx,
            );
            KeyboardShortcut::new("save", "mod+s").listen(
                move |_, _, _| save.set(save.get() + 1),
                window,
                cx,
            );
            InputBase::new("frame")
                .w(px(200.))
                .h(px(36.))
                .child(Input::new(&state))
                .into_any_element()
        }
    });
    cx.simulate_keystrokes("/");
    assert_eq!(slash.get(), 1);
    let focus = field.borrow().clone().unwrap();
    cx.update(|window, cx| focus.focus(window, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("/");
    assert_eq!(slash.get(), 1, "打字不触发");
    cx.simulate_keystrokes("ctrl-s");
    assert_eq!(save.get(), 1, "带修饰键的组合照常");
}

#[gpui::test]
fn shortcut_scope_and_keyboard_scope_region(cx: &mut TestAppContext) {
    let scoped_count = Rc::new(Cell::new(0));
    let global_count = Rc::new(Cell::new(0));
    let scope = cx.update(|cx| cx.focus_handle());
    let region = cx.update(|cx| cx.focus_handle());
    let outside = cx.update(|cx| cx.focus_handle());
    let cx = open(cx, {
        let (scoped_count, global_count) = (scoped_count.clone(), global_count.clone());
        let (scope, region, outside) = (scope.clone(), region.clone(), outside.clone());
        move |window, cx| {
            let (scoped_count, global_count) = (scoped_count.clone(), global_count.clone());
            KeyboardShortcut::new("scoped", "a").scope(&scope).listen(
                move |_, _, _| scoped_count.set(scoped_count.get() + 1),
                window,
                cx,
            );
            KeyboardShortcut::new("global", "b").listen(
                move |_, _, _| global_count.set(global_count.get() + 1),
                window,
                cx,
            );
            div()
                .child(div().track_focus(&scope).size(px(10.)))
                .child(
                    div()
                        .key_context(KEYBOARD_SCOPE)
                        .child(div().track_focus(&region).size(px(10.))),
                )
                .child(div().track_focus(&outside).size(px(10.)))
                .into_any_element()
        }
    });
    let mut press_in = |focus: &FocusHandle, keys: &str| {
        cx.update(|window, cx| focus.focus(window, cx));
        cx.run_until_parked();
        cx.simulate_keystrokes(keys);
    };
    press_in(&outside, "a");
    press_in(&scope, "a");
    assert_eq!(scoped_count.get(), 1);
    press_in(&region, "b");
    assert_eq!(global_count.get(), 0);
    press_in(&outside, "b");
    assert_eq!(global_count.get(), 1);
}
