use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::card::{
    CardOrientation, card, card_button, card_description, card_feature, card_footer, card_group,
    card_header, card_media, card_title,
};
use zerx_ui_nsh::carousel_dots::JsFn;
use zerx_ui_nsh::glyphs::icon;

const SETTLE: Duration = Duration::from_millis(400);

fn note(log: Signal<String>, entry: &'static str) -> impl Fn() + Copy + 'static {
    move || log.update(|log| log.push_str(entry))
}

fn titled(title: &'static str) -> impl IntoElement {
    card_header().child(card_title().children(title))
}

fn marked(id: &'static str) -> impl IntoElement {
    view().test_id(id).child(icon().d("M6 16h12"))
}

#[component]
fn IconApp() -> impl IntoElement {
    view().w(px(360.0)).child(
        card()
            .child(card_media().icon(marked("media-icon")))
            .child(
                card_feature()
                    .icon(marked("feature-icon"))
                    .title("Fast")
                    .description("Loads early"),
            ),
    )
}

#[component]
fn ClickApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            card()
                .on_click(note(log, "card;"))
                .child(titled("Clickable"))
                .child(card_footer().child(card_button().on_click(note(log, "open;")).child("Open"))),
        )
        .child(card().child(titled("Plain")))
        .child(
            card()
                .on_click(note(log, "off-card;"))
                .disabled(true)
                .child(titled("Off"))
                .child(
                    card_footer()
                        .child(card_button().on_click(note(log, "off-open;")).child("Blocked")),
                ),
        )
        .child(
            card()
                .child(titled("Actions"))
                .child(
                    card_footer().child(
                        card_button()
                            .disabled(true)
                            .on_click(note(log, "disabled;"))
                            .child("Disabled"),
                    ),
                ),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn LinkApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            card()
                .href("https://example.com/card")
                .on_click(note(log, "card;"))
                .child(titled("Docs"))
                .child(
                    card_footer().child(
                        card_button()
                            .href("https://example.com/button")
                            .external(true)
                            .child("Read"),
                    ),
                ),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn RowApp() -> impl IntoElement {
    view().w(px(520.0)).child(
        card_group().orientation(CardOrientation::Inline).child(
            card()
                .on_click(|| {})
                .child(
                    card_header()
                        .child(card_title().children("Spring motion"))
                        .child(card_description().child("Three speed tiers")),
                )
                .child(card_footer().child(card_button().child("Start"))),
        ),
    )
}

#[component]
fn SelectApp() -> impl IntoElement {
    let selected = signal(0);
    view().items_start().child(
        card_group()
            .child(
                card()
                    .selected(move || selected.get() == 0)
                    .on_click(move || selected.set(0))
                    .child(titled("First")),
            )
            .child(
                card()
                    .selected(move || selected.get() == 1)
                    .on_click(move || selected.set(1))
                    .child(titled("Second")),
            ),
    )
}

#[component]
fn DismissApp() -> impl IntoElement {
    let log = signal(String::new());
    let shown = signal(true);
    view()
        .items_start()
        .child(when(
            move || shown.get(),
            move || {
                card()
                    .dismissible(true)
                    .on_dismiss(JsFn::new(move |()| {
                        note(log, "dismiss;")();
                        shown.set(false);
                    }))
                    .on_click(note(log, "card;"))
                    .child(titled("Notice"))
            },
        ))
        .child(text(move || log.get()).test_id("log"))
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
    app.fast_forward(SETTLE).unwrap();
    app
}

fn log(app: &Headless) -> String {
    app.screen()
        .match_texts("id:log")
        .unwrap()
        .into_iter()
        .next()
        .unwrap_or_default()
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

#[test]
fn slot_icons_take_the_size_of_their_card_part() {
    let app = start::<IconApp>();
    let width = |id: &str| {
        let layout = app.screen().layout(id).unwrap();
        layout.unwrap_or_else(|| panic!("{id} is not on screen")).bounds.size.width.0
    };
    assert_eq!(width("id:media-icon"), 18.0);
    assert_eq!(width("id:feature-icon"), 16.0);
}

#[test]
fn card_click_target_follows_listeners_and_disabled() {
    let mut app = start::<ClickApp>();
    // 只有带 onClick 且未禁用的卡是按钮;另有 Open / Blocked / Disabled 三个动作按钮
    assert!(app.screen().matches("role:button[Clickable]").unwrap());
    assert!(!app.screen().matches("role:button[Plain]").unwrap());
    assert!(!app.screen().matches("role:button[Off]").unwrap());
    // 标题是两层叠放,取第一层
    press(&mut app, "text:Clickable >> nth=0");
    assert_eq!(log(&app), "card;");
    press(&mut app, "text:Plain >> nth=0");
    assert!(app.press("text:Disabled").is_err());
    assert_eq!(log(&app), "card;");
    // 卡内按钮不冒到整卡
    press(&mut app, "text:Open");
    assert_eq!(log(&app), "card;open;");
}

#[test]
fn card_keyboard_reaches_card_then_its_button() {
    let mut app = start::<ClickApp>();
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert_eq!(log(&app), "card;");
    key(&mut app, "tab");
    key(&mut app, "space");
    assert_eq!(log(&app), "card;open;");
}

#[test]
fn card_and_button_links_open_their_address() {
    let mut app = start::<LinkApp>();
    press(&mut app, "text:Docs >> nth=0");
    assert_eq!(app.screen().opened_urls(), ["https://example.com/card"]);
    assert_eq!(log(&app), "card;");
    press(&mut app, "text:Read");
    assert_eq!(
        app.screen().opened_urls(),
        ["https://example.com/card", "https://example.com/button"]
    );
    assert_eq!(log(&app), "card;");
}

#[test]
fn card_link_opens_once_from_keyboard() {
    let mut app = start::<LinkApp>();
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert_eq!(app.screen().opened_urls(), ["https://example.com/card"]);
    assert_eq!(log(&app), "card;");
}

#[test]
fn card_selection_moves_with_click() {
    let mut app = start::<SelectApp>();
    assert!(app.screen().selected("role:button[First]").unwrap());
    assert!(!app.screen().selected("role:button[Second]").unwrap());
    press(&mut app, "text:Second >> nth=0");
    assert!(!app.screen().selected("role:button[First]").unwrap());
    assert!(app.screen().selected("role:button[Second]").unwrap());
}

#[test]
fn feature_trims_the_title_line_box() {
    let app = start::<IconApp>();
    let top = |text: &str| app.screen().layout(text).unwrap().unwrap().bounds.origin.y.0;
    // 20px 行高裁掉下半截空隙(13px 字号约 5.3)+ 2px 间距,位置对齐到整像素;不裁是 22
    let step = top("Loads early") - top("Fast");
    assert!((step - 16.7).abs() < 1.0, "title to description {step}");
}
#[test]
fn inline_row_trims_the_title_line_box() {
    let app = start::<RowApp>();
    let row = app
        .screen()
        .layout("role:button[Spring motion]")
        .unwrap()
        .unwrap();
    // 上下 14px + 标题大写字母高(14px 字号约 10.2)+ 4px 间距 + 说明整行 20px
    let height = row.bounds.size.height.0;
    assert!((height - 62.2).abs() < 0.5, "row height {height}");
}

#[test]
fn card_group_has_one_tab_stop_per_card() {
    let mut app = start::<SelectApp>();
    key(&mut app, "tab");
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert!(app.screen().selected("role:button[Second]").unwrap());
}

#[test]
fn card_dismiss_reports_without_clicking_the_card() {
    let mut app = start::<DismissApp>();
    app.hover("text:Notice >> nth=0").unwrap();
    app.fast_forward(SETTLE).unwrap();
    press(&mut app, "label:Dismiss");
    assert_eq!(log(&app), "dismiss;");
    assert!(!app.shows("Notice"));
}

#[test]
fn card_dismiss_is_reachable_by_keyboard() {
    let mut app = start::<DismissApp>();
    // 第一次到整卡,第二次到 ✕
    key(&mut app, "tab");
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert_eq!(log(&app), "dismiss;");
}
