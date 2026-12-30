use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::field::{field, field_error, field_label};

fn label() -> impl IntoElement {
    field_label().child("Company")
}

/// 三个字段:没有 `FieldError` 的、带空 `FieldError` 的、按下后出现错误的。
#[component]
fn FormApp() -> impl IntoElement {
    let message = signal(SharedString::default());
    view()
        .w(px(320.0))
        .child(view().test_id("bare").child(field().child(label())))
        .child(
            view().test_id("quiet").child(
                field()
                    .child(label())
                    .child(field_error().children(move || message.get())),
            ),
        )
        .child(
            view()
                .test_id("submit")
                .h(px(20.0))
                .on_press(move |_: &PressEvent| message.set("Company is required".into())),
        )
}

fn height(app: &Headless, id: &str) -> f32 {
    app.screen()
        .layout(&format!("id:{id}"))
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0
}

#[test]
fn an_empty_error_takes_no_space_and_no_gap() {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<FormApp>())
    })
    .unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    let bare = height(&app, "bare");
    assert_eq!(height(&app, "quiet"), bare);
    app.press("id:submit").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    // 出现时当帧到位:4px 间距加一行 caption
    assert_eq!(height(&app, "quiet"), bare + 4.0 + 16.0);
}
