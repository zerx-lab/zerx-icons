use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(600);
const LONG: &str = "An unbroken run of words that has to wrap well before it reaches the far edge of the conversation column, more than once.";

#[component]
fn Conversation() -> impl IntoElement {
    let file = ThumbnailFile {
        url: "https://example.invalid/report.pdf".into(),
        media_type: "application/pdf".into(),
        filename: Some("report.pdf".into()),
    };
    view()
        .w(px(400.0))
        .items_start()
        .child(
            view().w_full().test_id("only-files").child(
                chat_message().files(vec![file]),
            ),
        )
        .child(
            view().w_full().child(
                chat_message()
                    .time(Some(SharedString::from("Monday 9:12 AM")))
                    .test_id("user")
                    .child(LONG),
            ),
        )
        .child(
            view().w_full().child(
                chat_message()
                    .from(ChatMessageFrom::Assistant)
                    .time(Some(SharedString::from("Monday 9:13 AM")))
                    .test_id("assistant")
                    .child("Short answer."),
            ),
        )
}

fn start() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<Conversation>())
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

#[test]
fn time_belongs_to_user_messages_only() {
    let app = start();
    let screen = app.screen();
    assert_eq!(screen.count("Monday 9:12 AM").unwrap(), 1);
    assert_eq!(screen.count("Monday 9:13 AM").unwrap(), 0);
}

#[test]
fn a_message_of_only_files_shows_the_named_attachment() {
    let app = start();
    assert_eq!(app.screen().count("label:report.pdf").unwrap(), 1);
}

#[test]
fn long_text_wraps_within_four_fifths_and_sides_differ() {
    let app = start();
    let bounds = |id: &str| app.screen().layout(id).unwrap().unwrap().bounds;
    let (user, assistant) = (bounds("id:user"), bounds("id:assistant"));
    assert!(user.size.width.0 <= 320.5, "{user:?}");
    assert!(user.size.height.0 > assistant.size.height.0 * 1.5, "{user:?}");
    assert!((user.origin.x.0 + user.size.width.0 - 400.0).abs() < 1.0, "{user:?}");
    assert!(assistant.origin.x.0.abs() < 1.0, "{assistant:?}");
}
