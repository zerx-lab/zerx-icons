use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

/// 弹簧与对话框进退场都走完。
const SETTLE: Duration = Duration::from_millis(600);

fn words(values: &[&str]) -> Vec<SharedString> {
    values.iter().map(|&value| value.to_owned().into()).collect()
}

fn item(value: &'static str, label: &'static str, group: &'static str) -> CommandMenuItemData {
    CommandMenuItemData::new(value, label).group(group)
}

fn actions(log: Signal<String>) -> Vec<CommandMenuItemData> {
    vec![
        item("new-file", "New file", "Project")
            .on_select(move || log.update(|log| log.push_str("row;"))),
        item("new-folder", "New folder", "Project"),
        item("export", "Export as PDF", "Project").disabled(true),
        item("invite", "Invite teammate", "Workspace").keywords(["email"]),
    ]
}

fn menu(log: Signal<String>) -> impl IntoElement {
    command_menu()
        .items(actions(log))
        .on_select(move |item: &CommandMenuItemData| {
            log.update(|log| log.push_str(&format!("{};", item.value)))
        })
        .child(command_menu_input())
        .child(
            command_menu_list().child(command_menu_empty().child("No matching action")),
        )
        .child(command_menu_footer())
}

#[component]
fn MenuApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .w(px(520.0))
        .child(view().h(px(360.0)).child(menu(log)))
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn TabsApp() -> impl IntoElement {
    let log = signal(String::new());
    let tab = signal(SharedString::from("all"));
    let tabs = ["all", "files", "people"].map(|value| CommandMenuTab {
        value: value.into(),
        label: value.into(),
        icon: None,
    });
    let items = computed(move || {
        [("roadmap", "Roadmap", "files"), ("ada", "Ada Okafor", "people")]
            .into_iter()
            .filter(|(_, _, group)| tab.with(|tab| tab == "all" || tab == group))
            .map(|(value, label, group)| item(value, label, group))
            .collect::<Vec<_>>()
    });
    view()
        .w(px(520.0))
        .h(px(360.0))
        .child(
            command_menu()
                .items(move || items.get())
                .on_select(move |item: &CommandMenuItemData| {
                    log.update(|log| log.push_str(&format!("{};", item.value)))
                })
                .child(command_menu_input())
                .child(
                    command_menu_tabs()
                        .tabs(tabs.to_vec())
                        .value(move || Some(tab.get()))
                        .on_value_change(move |next: &SharedString| tab.set(next.clone())),
                )
                .child(command_menu_list()),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn DialogApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .size_full()
        .child(text(move || log.get()).test_id("log"))
        .child(command_menu_dialog().child(command_menu().child(command_menu_input())))
        .child(
            command_menu_dialog()
                .on_open_change(move |open: &bool| {
                    log.update(|log| log.push_str(if *open { "open;" } else { "close;" }))
                })
                .child(menu(log)),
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
    app.fast_forward(SETTLE).unwrap();
    app
}

fn log(app: &Headless) -> String {
    let mut texts = app.screen().match_texts("id:log").unwrap();
    texts.pop().unwrap_or_default()
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn type_query(app: &mut Headless, text: &str) {
    app.type_text("id:zx-command-input", text).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn shows(app: &Headless, text: &str) -> bool {
    app.screen().shows(text)
}

#[test]
fn filtering_needs_every_word_and_keeps_the_order() {
    let items = [
        item("a", "Search files", "Project").description("By name"),
        item("b", "Find", "Workspace").keywords(["search", "name"]),
        item("c", "Rename", "Project"),
    ];
    let found = sections(&items, "  NAME search ", None, &[], &"Suggestions".into());
    let flat: Vec<_> = found.iter().map(|s| (s.heading.clone(), s.values.clone())).collect();
    assert_eq!(
        flat,
        [
            (SharedString::from("Project"), words(&["a"])),
            (SharedString::from("Workspace"), words(&["b"])),
        ]
    );
}

#[test]
fn suggestions_lead_until_something_is_typed() {
    let items = [
        item("a", "Alpha", "One"),
        item("b", "Beta", "Two"),
        item("c", "Gamma", "One"),
    ];
    let suggested = words(&["c", "missing", "b"]);
    let label = SharedString::from("Recent");
    let empty = sections(&items, "  ", None, &suggested, &label);
    assert_eq!(empty.len(), 2);
    assert_eq!(empty[0].heading, "Recent");
    assert_eq!(empty[0].values, words(&["c", "b"]));
    assert_eq!(empty[1].values, words(&["a"]));
    let typed = sections(&items, "a", None, &suggested, &label);
    assert_eq!(
        typed.iter().map(|s| s.heading.clone()).collect::<Vec<_>>(),
        ["One", "Two"]
    );
    assert_eq!(typed[0].values, words(&["a", "c"]));
}

#[test]
fn arrows_wrap_skip_disabled_rows_and_enter_runs_the_row_first() {
    let mut app = start::<MenuApp>();
    press(&mut app, "id:zx-command-input");
    key(&mut app, "enter");
    assert_eq!(log(&app), "row;new-file;");
    key(&mut app, "down");
    key(&mut app, "down");
    key(&mut app, "enter");
    assert_eq!(log(&app), "row;new-file;invite;", "禁用行要跳过");
    key(&mut app, "down");
    key(&mut app, "enter");
    assert_eq!(log(&app), "row;new-file;invite;row;new-file;", "末行往下回到首行");
    key(&mut app, "up");
    key(&mut app, "enter");
    assert!(log(&app).ends_with("invite;"), "首行往上到末行");
    key(&mut app, "home");
    key(&mut app, "enter");
    assert!(log(&app).ends_with("row;new-file;"));
}

#[test]
fn typing_filters_and_resets_the_highlight_and_escape_clears() {
    let mut app = start::<MenuApp>();
    press(&mut app, "id:zx-command-input");
    key(&mut app, "down");
    type_query(&mut app, "email");
    assert!(shows(&app, "Invite teammate"));
    assert!(!shows(&app, "New folder"));
    key(&mut app, "enter");
    assert_eq!(log(&app), "invite;");

    type_query(&mut app, "zzz");
    assert!(shows(&app, "No matching action"));
    key(&mut app, "enter");
    assert_eq!(log(&app), "invite;", "没有结果时 Enter 无事");

    key(&mut app, "escape");
    assert!(shows(&app, "New folder"));
    assert!(!shows(&app, "No matching action"));
    key(&mut app, "enter");
    assert_eq!(log(&app), "invite;row;new-file;");
}

#[test]
fn a_click_picks_and_leaves_focus_and_highlight_in_place() {
    let mut app = start::<MenuApp>();
    press(&mut app, "id:zx-command-input");
    app.hover("label:New folder").unwrap();
    press(&mut app, "label:New folder");
    assert_eq!(log(&app), "new-folder;");
    // 焦点还在输入框:方向键和 Enter 照常,高亮停在点过的行
    key(&mut app, "enter");
    assert_eq!(log(&app), "new-folder;new-folder;");
    assert!(app.press("label:Export as PDF").is_err(), "禁用行不可按");
    app.hover("label:Invite teammate").unwrap();
    app.hover("id:log").unwrap();
    app.fast_forward(SETTLE).unwrap();
    key(&mut app, "enter");
    assert!(log(&app).ends_with("invite;"), "指针移开后高亮留在原处");
}

#[test]
fn left_and_right_switch_tabs_and_wrap() {
    let mut app = start::<TabsApp>();
    press(&mut app, "id:zx-command-input");
    key(&mut app, "right");
    assert!(shows(&app, "Roadmap"));
    assert!(!shows(&app, "Ada Okafor"));
    key(&mut app, "right");
    assert!(shows(&app, "Ada Okafor"));
    assert!(!shows(&app, "Roadmap"));
    key(&mut app, "right");
    assert!(shows(&app, "Roadmap") && shows(&app, "Ada Okafor"), "末页签往右回到首个");
    key(&mut app, "left");
    key(&mut app, "enter");
    assert_eq!(log(&app), "ada;");
}

#[test]
fn the_shortcut_toggles_one_dialog_and_a_pick_or_escape_closes_it() {
    let mut app = start::<DialogApp>();
    assert!(!shows(&app, "New folder"));
    key(&mut app, "ctrl+k");
    assert!(shows(&app, "New folder"), "后挂载的对话框响应 {}\n{:?}", log(&app), app.screen());
    assert!(shows(&app, "Close"), "对话框里的页脚带 Close 提示");
    key(&mut app, "ctrl+k");
    assert!(!shows(&app, "New folder"));
    assert_eq!(log(&app), "open;close;");

    key(&mut app, "ctrl+k");
    key(&mut app, "down");
    key(&mut app, "enter");
    assert!(!shows(&app, "New folder"));
    assert_eq!(log(&app), "open;close;open;new-folder;close;");

    key(&mut app, "ctrl+k");
    key(&mut app, "escape");
    assert!(!shows(&app, "New folder"));

    // 退场中再打开保持打开,查询与高亮从头开始
    app.press_key("ctrl+k").unwrap();
    app.fast_forward(SETTLE).unwrap();
    app.press_key("escape").unwrap();
    app.press_key("ctrl+k").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(shows(&app, "New folder"));
}
