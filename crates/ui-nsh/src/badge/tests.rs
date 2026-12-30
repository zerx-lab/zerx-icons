use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

#[component]
fn NarrowApp() -> impl IntoElement {
    view()
        .w(px(256.0))
        .items_start()
        .child(badge().child("a-very-long-source-name.example.com/with/a/path/that/never/breaks"))
        .child(badge().child("docs"))
}

#[test]
fn long_text_is_truncated_inside_its_container() {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<NarrowApp>())
    })
    .unwrap();
    app.fast_forward(Duration::from_millis(100)).unwrap();
    let bounds = |selector: &str| app.screen().layout(selector).unwrap().unwrap().bounds;
    let long = bounds("text:/a-very-long-source-name/");
    assert!(long.origin.x.0 + long.size.width.0 <= 256.0, "{long:?}");
    // 放得下的文字不被压缩
    let short = bounds("docs");
    assert!(short.size.width.0 > 20.0 && short.size.width.0 < 40.0, "{short:?}");
}
