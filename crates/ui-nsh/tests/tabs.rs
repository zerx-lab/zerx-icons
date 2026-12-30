use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::tabs::{tabs, tabs_item, tabs_list, tabs_panel};

const SETTLE: Duration = Duration::from_millis(600);

/// 默认选中最后一个,药丸停在原点的话就落在别的 tab 上。
#[component]
fn TabsApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            tabs()
                .default_value("members")
                .on_value_change(move |next: &SharedString| {
                    log.update(|log| log.push_str(next))
                })
                .child(
                    view()
                        .items_start()
                        .gap(px(16.0))
                        .child(
                            tabs_list()
                                .aria_label("Views")
                                .child(tabs_item().value("overview").label("Overview"))
                                .child(tabs_item().value("activity").label("Activity"))
                                .child(tabs_item().value("members").label("Members")),
                        )
                        .child(tabs_panel().value("overview").child(text("Overview panel")))
                        .child(tabs_panel().value("activity").child(text("Activity panel")))
                        .child(tabs_panel().value("members").child(text("Members panel"))),
                ),
        )
        .child(text(move || log.get()).test_id("log"))
}

fn start() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<TabsApp>())
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

fn bounds(app: &Headless, selector: &str) -> Bounds<Points> {
    app.screen().layout(selector).unwrap().unwrap().bounds
}

#[test]
fn the_pill_sits_under_the_selected_tab_at_mount() {
    let mut app = start();
    let pill = bounds(&app, "id:zx-tabs-pill");
    let tab = bounds(&app, "role:tab[Members]");
    assert!(tab.size.width.0 > 0.0 && tab.size.height.0 > 0.0);
    assert_eq!(pill.size, tab.size);
    let style = app.screen().view_style("id:zx-tabs-pill").unwrap().unwrap();
    assert_eq!(style.effective_opacity, 1.0);
    assert!(style.background_color.is_some());
    // 布局位置不含位移:在药丸画出来的两个角上按下,落在已选中的 tab 上就不会换选中
    let far = point(
        px(pill.size.width.0 - 0.5),
        px(pill.size.height.0 - 0.5),
    );
    for at in [point(px(0.5), px(0.5)), far] {
        app.press_at("id:zx-tabs-pill", at).unwrap();
        app.fast_forward(SETTLE).unwrap();
    }
    assert!(!app.screen().shows("overview"));
    assert!(!app.screen().shows("activity"));
    assert!(app.screen().shows("Members panel"));
}

#[test]
fn unselected_panels_take_no_space() {
    let app = start();
    let tab = bounds(&app, "role:tab[Members]");
    let panel = bounds(&app, "role:tabpanel");
    assert_eq!(panel.origin.y.0 - (tab.origin.y.0 + tab.size.height.0), 16.0);
}
