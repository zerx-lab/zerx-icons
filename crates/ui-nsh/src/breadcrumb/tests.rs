use std::time::{Duration, SystemTime};

use nsh_engine::{Clock, EngineConfig};
use nsh_testing::{Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(600);

fn link(name: &'static str) -> impl IntoElement {
    breadcrumb_item().child(breadcrumb_link().child(name))
}

#[component]
fn OverflowApp() -> impl IntoElement {
    let width = signal(100.0_f32);
    let hidden = signal(0_u32);
    view()
        .items_start()
        .child(
            view().w(move || -> Length { px(width.get()).into() }).child(
                breadcrumb().child(
                    breadcrumb_list()
                        .count(5)
                        .on_hidden_change(move |next: &u32| hidden.set(*next))
                        .child(link("Home"))
                        .child(link("Workspace"))
                        .child(link("Projects"))
                        .child(link("Components"))
                        .child(breadcrumb_item().child(breadcrumb_page().child("Breadcrumb"))),
                ),
            ),
        )
        .child(text(move || format!("hidden={}", hidden.get())).test_id("log"))
        .child(
            view()
                .focusable(true)
                .on_press(move |_: &PressEvent| width.set(900.0))
                .child(text("widen")),
        )
}

#[component]
fn PressApp() -> impl IntoElement {
    let log = signal(String::new());
    let add = move |name: &str| log.update(|log| log.push_str(name));
    view()
        .items_start()
        .child(
            breadcrumb().child(
                breadcrumb_list()
                    .child(
                        breadcrumb_item()
                            .child(breadcrumb_link().on_click(move || add("link;")).child("Home")),
                    )
                    .child(breadcrumb_item().child(
                        breadcrumb_button().on_click(move || add("open;")).child("Open"),
                    ))
                    .child(
                        breadcrumb_item().child(
                            breadcrumb_button()
                                .disabled(true)
                                .on_click(move || add("locked;"))
                                .child("Locked"),
                        ),
                    )
                    .child(breadcrumb_item().child(breadcrumb_page().child("Here"))),
            ),
        )
        .child(text(move || format!("log={}", log.get())))
}

fn start<C: nsh_core::element::Component>() -> Headless
where
    C::Props: Default,
{
    let mut app = Headless::start(EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<C>())
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

#[test]
fn steps_hide_until_the_path_fits_and_come_back_when_there_is_room() {
    let mut app = start::<OverflowApp>();
    assert_eq!(app.screen().match_texts("id:log").unwrap(), ["hidden=2"]);
    app.press("widen").unwrap();
    app.fast_forward(SETTLE).unwrap();
    app.wait_for("hidden=0").unwrap();
}

#[test]
fn links_and_buttons_report_clicks_and_disabled_ones_do_not() {
    let mut app = start::<PressApp>();
    app.press("Home").unwrap();
    app.press("Open").unwrap();
    let _ = app.press("Locked");
    app.fast_forward(SETTLE).unwrap();
    app.wait_for("log=link;open;").unwrap();
    assert!(app.wait_for("log=link;open;locked;").is_err());
}
