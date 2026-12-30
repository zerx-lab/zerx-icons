use std::time::{Duration, SystemTime};

use nsh_core::platform::{Environment, Os};
use nsh_engine::{Clock, EngineConfig};
use nsh_testing::{Headless, windowed_root};

use super::*;

const COUNT: usize = 6;

fn id(index: usize) -> String {
    format!("s{}", index + 1)
}

/// 六节各高 200 的正文,视口高 300;目录浮在左侧页边距里。
fn article(active: TocActive) -> impl IntoElement {
    let log = signal(String::new());
    let items: Vec<TocItem> = (0..COUNT)
        .map(|i| TocItem::new(id(i), format!("Section {}", i + 1)))
        .collect();
    view()
        .items_start()
        .child(
            view()
                .relative()
                .flex_col()
                .w(px(600.0))
                .h(px(300.0))
                .child(
                    table_of_contents_scroll().focusable(false).child(
                        view().test_id("article").flex_col().pl(px(72.0)).children(
                            (0..COUNT)
                                .map(|i| {
                                    view()
                                        .flex_col()
                                        .h(px(200.0))
                                        .child(
                                            table_of_contents_anchor().id(id(i)).child(
                                                view()
                                                    .test_id(&format!("heading-{}", id(i)))
                                                    .h(px(40.0)),
                                            ),
                                        )
                                        .into_element()
                                })
                                .collect::<Vec<_>>(),
                        ),
                    ),
                )
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .left(px(24.0))
                        .flex_col()
                        .justify_center()
                        .child(
                            table_of_contents()
                                .items(items)
                                .active_id(active)
                                .on_active_change(move |next: &Option<SharedString>| {
                                    let next = next.clone().unwrap_or_default();
                                    log.update(|log| log.push_str(&format!("{next};")));
                                }),
                        ),
                ),
        )
        .child(view().test_id("away").w(px(200.0)).h(px(100.0)).on_press(|_: &PressEvent| {}))
        .child(text(move || format!("log={}", log.get())).test_id("log"))
}

#[component]
fn Followed() -> impl IntoElement {
    article(TocActive::Follow)
}

#[component]
fn Unmarked() -> impl IntoElement {
    article(TocActive::Set(None))
}

fn start<C: nsh_core::element::Component<Props: Default>>() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<C>())
    })
    .unwrap();
    app.pause_clock().unwrap();
    wait(&mut app, 100);
    app
}

fn wait(app: &mut Headless, ms: u64) {
    app.run_for(Duration::from_millis(ms)).unwrap();
}

/// 展开时才挂着「在别处按下」的浮层。
fn open(app: &Headless) -> bool {
    app.screen().matches("id:zx-toc-open").unwrap()
}

fn current(app: &Headless) -> Vec<String> {
    (0..COUNT)
        .map(id)
        .filter(|id| {
            app.screen()
                .accessibility(Some(&format!("id:zx-toc-link-{id}")))
                .unwrap()
                .unwrap()
                .current
                == Some(AccessibilityCurrent::Location)
        })
        .collect()
}

fn log(app: &Headless) -> String {
    app.screen().match_texts("id:log").unwrap().remove(0)
}

fn bounds(app: &Headless, selector: &str) -> Bounds<Points> {
    app.screen().layout(selector).unwrap().unwrap().bounds
}

#[test]
fn opens_after_resting_on_the_rail_and_closes_after_leaving() {
    let mut app = start::<Followed>();
    app.hover("id:zx-toc-rail").unwrap();
    wait(&mut app, 80);
    assert!(!open(&app), "停不足 100ms 不展开");
    wait(&mut app, 60);
    assert!(open(&app));
    app.hover("id:away").unwrap();
    wait(&mut app, 100);
    assert!(open(&app), "离开 150ms 内保持");
    wait(&mut app, 100);
    assert!(!open(&app));

    // 只是穿过轨道不打开
    app.hover("id:zx-toc-rail").unwrap();
    wait(&mut app, 50);
    app.hover("id:away").unwrap();
    wait(&mut app, 400);
    assert!(!open(&app));
}

#[test]
fn the_pointed_row_stays_on_its_bar_line() {
    let mut app = start::<Followed>();
    let nav = bounds(&app, "id:zx-toc");
    // 轨道中心落在第 4 根短线的格子里
    app.hover("id:zx-toc-rail").unwrap();
    wait(&mut app, 600);
    let row = bounds(&app, "id:zx-toc-link-s4");
    let line = nav.origin.y.0 + 35.0;
    let center = row.origin.y.0 + row.size.height.0 / 2.0;
    assert!((center - line).abs() < 1.0, "行中心 {center},短线 {line}");
    // 面板按内容定宽,夹在 128 与 280 之间
    let panel = bounds(&app, "id:zx-toc-panel");
    assert_eq!(panel.size.width.0, 128.0);
}

#[test]
fn the_mark_follows_the_scroll_and_reaches_the_last_section_at_the_bottom() {
    let mut app = start::<Followed>();
    assert_eq!(current(&app), ["s1"]);
    app.scroll("id:article", px(420.0)).unwrap();
    wait(&mut app, 400);
    assert_eq!(current(&app), ["s3"]);
    app.scroll("id:article", px(2000.0)).unwrap();
    wait(&mut app, 400);
    assert_eq!(current(&app), ["s6"]);
}

#[test]
fn a_click_jumps_to_the_heading_without_visiting_the_sections_between() {
    let mut app = start::<Followed>();
    let top = bounds(&app, "id:heading-s1").origin.y.0;
    app.hover("id:zx-toc-rail").unwrap();
    wait(&mut app, 600);
    app.press("id:zx-toc-link-s5").unwrap();
    wait(&mut app, 1500);
    assert!(!open(&app), "点完立即收起,指针还在原处也不重开");
    assert_eq!(current(&app), ["s5"]);
    assert_eq!(log(&app), "log=s5;");
    let landed = bounds(&app, "id:heading-s5").origin.y.0 - top;
    assert!((landed - 24.0).abs() < 1.0, "落点 {landed}");

    // 滚动结束后照常追踪
    app.scroll("id:article", px(-2000.0)).unwrap();
    wait(&mut app, 400);
    assert_eq!(current(&app), ["s1"]);
}

#[test]
fn keyboard_opens_moves_and_jumps() {
    let mut app = start::<Followed>();
    app.press_key("tab").unwrap();
    wait(&mut app, 300);
    assert!(open(&app), "键盘焦点落到链接上即展开");
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    wait(&mut app, 100);
    app.press_key("escape").unwrap();
    wait(&mut app, 300);
    assert!(!open(&app));
    // Escape 保留焦点:方向键继续从第三项走
    app.press_key("down").unwrap();
    wait(&mut app, 300);
    assert!(open(&app));
    app.press_key("enter").unwrap();
    wait(&mut app, 1500);
    assert_eq!(current(&app), ["s4"]);
    assert!(!open(&app));

    app.press_key("tab").unwrap();
    app.press_key("end").unwrap();
    app.press_key("enter").unwrap();
    wait(&mut app, 1500);
    assert_eq!(current(&app), ["s6"]);
}

#[test]
fn a_controlled_null_marks_nothing_and_still_reports() {
    let mut app = start::<Unmarked>();
    assert!(current(&app).is_empty());
    app.scroll("id:article", px(420.0)).unwrap();
    wait(&mut app, 400);
    assert!(current(&app).is_empty());
    assert!(log(&app).ends_with("s3;"), "{}", log(&app));
}

#[test]
fn pressing_elsewhere_closes_at_once() {
    let mut app = start::<Followed>();
    app.press_key("tab").unwrap();
    wait(&mut app, 300);
    assert!(open(&app));
    app.press("id:away").unwrap();
    wait(&mut app, 40);
    assert!(!open(&app), "按下当时就收起");
}
