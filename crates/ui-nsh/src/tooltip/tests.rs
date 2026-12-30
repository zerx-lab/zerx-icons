use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;
use crate::button::button;
use crate::dialog::{dialog, dialog_content, dialog_title};

#[component]
fn TooltipApp() -> impl IntoElement {
    let pressed = signal(0_u32);
    view()
        .items_start()
        .gap_4()
        .child(
            tooltip().content("Alone hint").child(
                button()
                    .on_click(move || pressed.update(|n| *n += 1))
                    .child("Alone"),
            ),
        )
        .child(
            tooltip_group().child(
                view()
                    .flex_row()
                    .gap_1()
                    .child(
                        tooltip()
                            .content("Copy hint")
                            .child(button().child("Copy")),
                    )
                    .child(
                        tooltip()
                            .content("Edit hint")
                            .child(button().child("Edit")),
                    ),
            ),
        )
        .child(view().test_id("away").w(px(100.0)).h(px(40.0)))
        .child(text(move || format!("presses {}", pressed.get())))
}

#[component]
fn InDialogApp() -> impl IntoElement {
    view().child(
        dialog().default_open(true).child(
            dialog_content()
                .child(dialog_title().child("Settings"))
                .child(
                    tooltip()
                        .content("Save hint")
                        .child(button().child("Save")),
                ),
        ),
    )
}

fn start<C: Component<Props: Default>>() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<C>())
    })
    .unwrap();
    // 时钟只由 `wait` 推进,延迟的时间点才对得上
    app.pause_clock().unwrap();
    app.run_for(Duration::from_millis(20)).unwrap();
    app
}

fn wait(app: &mut Headless, ms: u64) {
    app.run_for(Duration::from_millis(ms)).unwrap();
}

fn hover(app: &mut Headless, selector: &str) {
    app.hover(selector).unwrap();
}

fn shows(app: &Headless, text: &str) -> bool {
    app.screen().shows(text)
}

#[test]
fn hover_shows_it_after_the_delay_and_leaving_hides_it() {
    let mut app = start::<TooltipApp>();
    hover(&mut app, "Alone");
    wait(&mut app, 150);
    assert!(!shows(&app, "Alone hint"));
    wait(&mut app, 100);
    assert!(shows(&app, "Alone hint"));

    hover(&mut app, "id:away");
    wait(&mut app, 300);
    assert!(!shows(&app, "Alone hint"));
}

#[test]
fn pressing_the_trigger_hides_it() {
    let mut app = start::<TooltipApp>();
    hover(&mut app, "Alone");
    wait(&mut app, 250);
    app.press("Alone").unwrap();
    wait(&mut app, 300);
    assert!(!shows(&app, "Alone hint"));
    assert!(shows(&app, "presses 1"));
}

#[test]
fn a_neighbor_in_the_group_takes_over_without_delay() {
    let mut app = start::<TooltipApp>();
    hover(&mut app, "Copy");
    wait(&mut app, 250);
    assert!(shows(&app, "Copy hint"));

    hover(&mut app, "Edit");
    wait(&mut app, 100);
    assert!(shows(&app, "Edit hint"));
    assert!(!shows(&app, "Copy hint"), "同一时刻只有一个气泡");

    // 离开后 300ms 内仍免延迟,过了窗口重新等
    hover(&mut app, "id:away");
    wait(&mut app, 250);
    assert!(!shows(&app, "Edit hint"));
    hover(&mut app, "Copy");
    wait(&mut app, 30);
    assert!(shows(&app, "Copy hint"));
    hover(&mut app, "id:away");
    wait(&mut app, 600);
    hover(&mut app, "Edit");
    wait(&mut app, 100);
    assert!(!shows(&app, "Edit hint"));
}

#[test]
fn a_tooltip_outside_a_group_waits_again() {
    let mut app = start::<TooltipApp>();
    hover(&mut app, "Copy");
    wait(&mut app, 250);
    hover(&mut app, "Alone");
    wait(&mut app, 100);
    assert!(!shows(&app, "Alone hint"));
    wait(&mut app, 150);
    assert!(shows(&app, "Alone hint"));
}

#[test]
fn keyboard_focus_shows_it_at_once() {
    let mut app = start::<TooltipApp>();
    app.press_key("tab").unwrap();
    wait(&mut app, 30);
    assert!(shows(&app, "Alone hint"));
    app.press_key("tab").unwrap();
    wait(&mut app, 300);
    assert!(!shows(&app, "Alone hint"));
    assert!(shows(&app, "Copy hint"));
}

#[test]
fn escape_closes_the_tooltip_before_the_dialog() {
    let mut app = start::<InDialogApp>();
    wait(&mut app, 600);
    hover(&mut app, "Save");
    wait(&mut app, 250);
    assert!(shows(&app, "Save hint"));

    app.press_key("escape").unwrap();
    wait(&mut app, 600);
    assert!(!shows(&app, "Save hint"));
    assert!(shows(&app, "Settings"));
    app.press_key("escape").unwrap();
    wait(&mut app, 600);
    assert!(!shows(&app, "Settings"));
}
