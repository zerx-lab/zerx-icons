use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

const SOURCE: &str = "const a = 1;\nconst b = 2;\n";

#[component]
fn CodeApp() -> impl IntoElement {
    let copies = signal(0_u32);
    let long = (1..=30).map(|n| format!("line {n}")).collect::<Vec<_>>().join("\n");
    view()
        .w(px(384.0))
        .child(
            view().test_id("first").child(
                code_block()
                    .code(SOURCE)
                    .language("ts")
                    .line_numbers(true)
                    .on_copy(move || copies.update(|n| *n += 1)),
            ),
        )
        .child(
            view()
                .test_id("capped")
                .child(code_block().code(long).max_height(Some(80.0))),
        )
        .child(text(move || format!("copies {}", copies.get())))
}

fn start() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<CodeApp>())
    })
    .unwrap();
    app.pause_clock().unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    app
}

fn wait(app: &mut Headless, ms: u64) {
    app.run_for(Duration::from_millis(ms)).unwrap();
}

#[test]
fn copying_takes_the_raw_source_and_confirms_for_two_seconds() {
    let mut app = start();
    app.press("id:first >> label:Copy code").unwrap();
    wait(&mut app, 100);
    // 行号和高亮不进剪贴板,末尾换行保留
    assert_eq!(app.screen().clipboard(), Some(SOURCE));
    assert!(app.screen().shows("copies 1"));
    assert_eq!(app.screen().count("id:first >> label:Copied").unwrap(), 1);
    assert_eq!(app.screen().count("id:first >> id:code-copied").unwrap(), 1);
    wait(&mut app, 2100);
    assert_eq!(app.screen().count("id:first >> label:Copied").unwrap(), 0);
}

#[test]
fn a_tall_body_stops_at_its_height_cap_and_scrolls_by_keyboard() {
    let mut app = start();
    let height = app
        .screen()
        .layout("id:capped >> label:Code")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0;
    assert!(height <= 80.0, "{height}");
    // 依次是:第一块的复制按钮、代码区,第二块的复制按钮、代码区
    for _ in 0..4 {
        app.press_key("tab").unwrap();
    }
    let top = |app: &Headless| {
        app.screen()
            .layout("id:capped >> text:/^line 1/")
            .unwrap()
            .unwrap()
            .bounds
            .origin
            .y
            .0
    };
    let before = top(&app);
    app.press_key("down").unwrap();
    wait(&mut app, 50);
    assert_eq!(top(&app), before - 16.0);
}
