use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_core::{EventKind, EventPayload, ViewKind};
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(900);

#[component]
fn PrecedenceApp() -> impl IntoElement {
    let running = signal(true);
    let log = signal(String::new());
    let report = move |open: &bool| log.update(|log| log.push_str(if *open { "开;" } else { "合;" }));
    view()
        .items_start()
        .child(view().on_press(move |_: &PressEvent| running.set(false)).child(text("stop")))
        .child(
            thinking_steps()
                .running(move || Some(running.get()))
                .child(thinking_steps_header().children("Following"))
                .child(thinking_steps_content().child("following body")),
        )
        .child(
            thinking_steps()
                .running(move || Some(running.get()))
                .on_open_change(report)
                .child(thinking_steps_header().children("Touched"))
                .child(thinking_steps_content().child("touched body")),
        )
        .child(
            thinking_steps()
                .open(Some(true))
                .on_open_change(report)
                .child(thinking_steps_header().children("Held"))
                .child(thinking_steps_content().child("held body")),
        )
        .child(
            thinking_steps()
                .default_open(Some(false))
                .child(thinking_steps_header().children("Shut"))
                .child(thinking_steps_content().child("shut body")),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn TraceApp() -> impl IntoElement {
    view().w(px(400.0)).items_start().child(
        thinking_steps()
            .child(thinking_steps_header().meta(Some("12s".into())))
            .child(
                thinking_steps_content()
                    .child(
                        thinking_step()
                            .label("Guide")
                            .href(Some("https://vite.dev/guide/build".into())),
                    )
                    .child(
                        thinking_step()
                            .label("Script")
                            .href(Some("javascript:alert(1)".into())),
                    )
                    .child(
                        thinking_step()
                            .label("Working")
                            .status(ThinkingStepStatus::Active),
                    )
                    .child(
                        thinking_step()
                            .label("Last")
                            .is_last(true)
                            .child(
                                thinking_step_details()
                                    .summary("Opened 2 files")
                                    .details(vec!["Read a.md".into(), "Read b.md".into()]),
                            ),
                    ),
            ),
    )
}

#[component]
fn StreamApp() -> impl IntoElement {
    let second = signal(ThinkingStepStatus::Pending);
    view()
        .items_start()
        .child(
            view()
                .on_press(move |_: &PressEvent| second.set(ThinkingStepStatus::Complete))
                .child(text("append")),
        )
        .child(
            thinking_steps()
                .child(thinking_steps_header())
                .child(
                    thinking_steps_content()
                        .child(thinking_step().label("First"))
                        .child(
                            thinking_step()
                                .label("Second")
                                .status(second)
                                .is_last(true),
                        ),
                ),
        )
        .child(text("below"))
}

#[component]
fn LateApp() -> impl IntoElement {
    view().items_start().child(
        thinking_steps()
            .default_open(Some(false))
            .child(thinking_steps_header())
            .child(thinking_steps_content().child(thinking_step().label("Waiting").is_last(true))),
    )
}

#[component]
fn ImageApp() -> impl IntoElement {
    view().w(px(400.0)).items_start().child(
        thinking_steps().child(
            thinking_steps_content().child(
                thinking_step().label("Captured").is_last(true).child(
                    thinking_step_image()
                        .src("https://a.dev/shot.png")
                        .alt("Chart"),
                ),
            ),
        ),
    )
}

#[component]
fn LongApp() -> impl IntoElement {
    view().w(px(600.0)).items_start().child(
        view().test_id("root").child(
            thinking_steps()
                .child(thinking_steps_header())
                .child(thinking_steps_content().child(
                    thinking_step()
                        .label("A label that keeps going until it has to wrap onto a second line")
                        .description(Some(
                            "A description long enough to need several lines inside a 320 point wide trace."
                                .into(),
                        ))
                        .is_last(true)
                        .child(thinking_step_sources().child(thinking_step_source().children(
                            "a-very-long-source-name.example.com/with/a/very/long/path/that/never/breaks",
                        ))),
                )),
        ),
    )
}

fn start_with<C: nsh_core::element::Component>(reduce_motion: bool, rtl: bool) -> Headless
where
    C::Props: Default,
{
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            reduce_motion,
            rtl,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<C>())
    })
    .unwrap();
    app.pause_clock().unwrap();
    app
}

fn start<C: nsh_core::element::Component>() -> Headless
where
    C::Props: Default,
{
    let mut app = start_with::<C>(false, false);
    wait(&mut app, SETTLE);
    app
}

fn wait(app: &mut Headless, time: Duration) {
    app.run_for(time).unwrap();
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    wait(app, SETTLE);
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    wait(app, SETTLE);
}

fn shows(app: &Headless, text: &str) -> bool {
    app.screen().shows(text)
}

fn bounds(app: &Headless, selector: &str) -> Bounds<Points> {
    app.screen().layout(selector).unwrap().unwrap().bounds
}

fn top(app: &Headless, selector: &str) -> f32 {
    bounds(app, selector).origin.y.0
}

/// 画面上的连接线:步骤图标列里 1 点宽的竖线。
fn connectors(app: &Headless) -> Vec<Bounds<Points>> {
    app.screen()
        .layout_nodes()
        .into_iter()
        .filter(|node| !node.hidden && node.bounds.size.width.0 == 1.0)
        .map(|node| node.bounds)
        .collect()
}

fn opacity(app: &Headless, selector: &str) -> f32 {
    app.screen()
        .view_style(selector)
        .unwrap()
        .unwrap()
        .effective_opacity
}

#[test]
fn thinking_steps_open_precedence_with_running() {
    let mut app = start::<PrecedenceApp>();
    // running 时展开;受控与 default_open 各自生效
    assert!(shows(&app, "following body"));
    assert!(shows(&app, "touched body"));
    assert!(shows(&app, "held body"));
    assert!(!shows(&app, "shut body"));
    // 读者合上又打开:之后流结束不再改
    press(&mut app, "Touched");
    assert!(!shows(&app, "touched body"));
    press(&mut app, "Touched");
    press(&mut app, "stop");
    assert!(!shows(&app, "following body"));
    assert!(shows(&app, "touched body"));
    // 受控:只上报,不自己改
    press(&mut app, "Held");
    assert!(shows(&app, "held body"));
    assert_eq!(
        app.screen().match_texts("id:log").unwrap(),
        ["合;开;合;"]
    );
}

#[test]
fn thinking_steps_header_keyboard_and_aria() {
    let mut app = start::<TraceApp>();
    let expanded = |app: &Headless| {
        app.screen()
            .accessibility_state("role:button >> nth=0")
            .unwrap()
            .expanded
    };
    assert_eq!(expanded(&app), Some(true));
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert_eq!(expanded(&app), Some(false));
    // 收起后面板里的链接和二级标题不在 Tab 顺序里
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert!(app.screen().opened_urls().is_empty());
    let mut app = start::<TraceApp>();
    key(&mut app, "tab");
    key(&mut app, "space");
    assert!(!shows(&app, "Guide"));
    key(&mut app, "space");
    assert!(shows(&app, "Guide"));
    // 依次:步骤里的链接、二级标题
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert_eq!(app.screen().opened_urls(), ["https://vite.dev/guide/build"]);
    assert!(!shows(&app, "Read a.md"));
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert!(shows(&app, "Read a.md"));
    // 二级开合不影响根
    assert_eq!(expanded(&app), Some(true));
}

#[test]
fn thinking_steps_panel_collapse_interruptible() {
    let mut app = start::<PrecedenceApp>();
    // 收起途中再展开:内容不被隐藏
    app.press("Following").unwrap();
    wait(&mut app, Duration::from_millis(30));
    app.press("Following").unwrap();
    wait(&mut app, SETTLE);
    assert!(shows(&app, "following body"));
    // 快速连点:最终状态等于最后一次点击
    for _ in 0..3 {
        app.press("Following").unwrap();
        wait(&mut app, Duration::from_millis(20));
    }
    wait(&mut app, SETTLE);
    assert!(!shows(&app, "following body"));
    // 收起后下面的内容上移,再展开回到原位
    let closed = top(&app, "Touched >> nth=0");
    press(&mut app, "Following");
    assert!(top(&app, "Touched >> nth=0") > closed + 20.0);
}

#[test]
fn thinking_steps_pending_hidden_and_two_phase_entry() {
    let mut app = start::<StreamApp>();
    assert!(shows(&app, "First"));
    assert!(!shows(&app, "Second"));
    let before = top(&app, "below");
    press(&mut app, "append");
    // 追加的步骤撑开自己的高度,把下面的内容推开,并淡入到实
    assert!(top(&app, "below") > before + 20.0);
    assert_eq!(opacity(&app, "Second"), 1.0);
}

#[test]
fn thinking_steps_entry_independent_of_creation_order() {
    // 面板收着时建出的步骤:展开后撑到自己的高度,不停在 0
    let mut app = start::<LateApp>();
    assert!(!shows(&app, "Waiting"));
    press(&mut app, "Thinking");
    let label = app.screen().layout("Waiting").unwrap().unwrap();
    assert!(!label.clipped);
    assert!(label.bounds.size.height.0 > 0.0);
}

#[test]
fn thinking_steps_connector_hidden_on_last() {
    let app = start::<TraceApp>();
    // 四步,最后一步不画
    assert_eq!(connectors(&app).len(), 3);
}

#[test]
fn thinking_steps_image_takes_the_loaded_aspect_ratio() {
    let mut app = start::<ImageApp>();
    let image = |app: &Headless| {
        app.screen()
            .layout_nodes()
            .into_iter()
            .find(|node| node.kind == ViewKind::Image)
            .unwrap()
    };
    // 量到原图前不占高度
    assert_eq!(image(&app).bounds.size.height.0, 0.0);
    let id = image(&app).id;
    app.engine().control().dispatch_event(
        id,
        EventKind::Load,
        EventPayload::Image(nsh_core::Size::new(DevicePixels(400), DevicePixels(160))),
    );
    wait(&mut app, SETTLE);
    let size = image(&app).bounds.size;
    assert_eq!((size.width.0, size.height.0), (200.0, 80.0));
    // 图片撑高后步骤跟着长,图不被裁掉
    assert!(!app.screen().layout("label:Chart").unwrap().unwrap().clipped);
}

#[test]
fn thinking_steps_href_allows_only_web_and_paths() {
    for href in [
        "https://a.dev",
        "HTTP://a.dev/x",
        "/docs/a",
        "/",
    ] {
        assert!(safe_href(href), "{href}");
    }
    for href in [
        "javascript:alert(1)",
        "data:text/html,x",
        "//evil.dev",
        "/\\evil.dev",
        "a.dev",
        "",
        " https://a.dev",
        "https://a.dev\n",
    ] {
        assert!(!safe_href(href), "{href:?}");
    }
    let app = start::<TraceApp>();
    assert_eq!(app.screen().count("label:Guide (opens in a new tab)").unwrap(), 1);
    assert_eq!(app.screen().count("role:link").unwrap(), 1);
    assert!(shows(&app, "Script"));
}

#[test]
fn thinking_steps_active_label_shimmer_ellipsis() {
    let app = start::<TraceApp>();
    assert!(shows(&app, "Working…"));
    assert!(!shows(&app, "Last…"));
}

#[test]
fn thinking_steps_rtl_mirrors() {
    let mut app = start_with::<TraceApp>(false, true);
    wait(&mut app, SETTLE);
    // 图标列在右:文字列右边留出图标列、间距与内边距,左边没有
    let label = bounds(&app, "Last");
    let meta = bounds(&app, "12s");
    let title = bounds(&app, "Thinking >> nth=0");
    assert!(meta.origin.x.0 < title.origin.x.0);
    for line in connectors(&app) {
        assert!(line.origin.x.0 > label.origin.x.0 + label.size.width.0);
    }
}

#[test]
fn thinking_steps_reduced_motion() {
    let mut app = start_with::<StreamApp>(true, false);
    wait(&mut app, SETTLE);
    let before = top(&app, "below");
    app.press("append").unwrap();
    wait(&mut app, Duration::from_millis(20));
    let grown = top(&app, "below");
    assert!(grown > before + 20.0);
    wait(&mut app, SETTLE);
    assert_eq!(top(&app, "below"), grown);
    // 仍然淡入
    assert_eq!(opacity(&app, "Second"), 1.0);
}

#[test]
fn thinking_steps_long_text_wraps() {
    let app = start::<LongApp>();
    assert_eq!(bounds(&app, "id:root").size.width.0, 320.0);
    let line = bounds(&app, "Thinking >> nth=0").size.height.0;
    let right = bounds(&app, "id:root").origin.x.0 + 320.0;
    for words in [
        "text:/A label that keeps going/",
        "text:/A description long enough/",
    ] {
        let found = bounds(&app, words);
        assert!(found.size.height.0 > line * 1.5, "{words} 没有换行");
        assert!(found.origin.x.0 + found.size.width.0 <= right, "{words} 撑出了根");
    }
    let source = bounds(&app, "text:/a-very-long-source-name/");
    assert!(source.origin.x.0 + source.size.width.0 <= right, "{source:?} 超过 {right}");
}
