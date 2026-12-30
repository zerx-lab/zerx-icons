use std::time::{Duration, SystemTime};

use nsh_core::Checked;
use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(900);

fn option(title: &str) -> AskUserOption {
    AskUserOption {
        id: Some(title.to_lowercase().into()),
        title: title.to_owned().into(),
        description: None,
    }
}

fn choice(id: &str, title: &str, options: &[&str]) -> AskUserQuestion {
    AskUserQuestion {
        id: Some(id.to_owned().into()),
        title: title.to_owned().into(),
        options: options.iter().map(|title| option(title)).collect(),
        ..AskUserQuestion::default()
    }
}

/// `q:ids/文字!` 串起来,`!` 表示跳过。
fn summary(answers: &AskUserAnswers) -> String {
    answers
        .values()
        .map(|answer| {
            format!(
                "{}:{}{}{}",
                answer.question_id,
                answer.selected_ids.join("+"),
                answer
                    .other_text
                    .as_ref()
                    .map_or_else(String::new, |text| format!("/{text}")),
                if answer.skipped { "!" } else { "" }
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn survey() -> Vec<AskUserQuestion> {
    vec![
        choice("a", "Plan", &["Free", "Team", "Pro"]),
        AskUserQuestion {
            multi_select: true,
            ..choice("b", "Extras", &["Chat", "Mail", "Disk"])
        },
        AskUserQuestion {
            allow_other: true,
            skippable: Some(false),
            ..choice("c", "Source", &["Friend", "Search"])
        },
    ]
}

#[component]
fn SurveyApp() -> impl IntoElement {
    let log = signal(String::new());
    let note = move |line: String| {
        log.update(|log| {
            log.push_str(&line);
            log.push(';');
        })
    };
    view()
        .items_start()
        .child(
            ask_user_questions()
                .questions(survey())
                .on_answers_change(move |all: &AskUserAnswers| note(summary(all)))
                .on_current_index_change(move |index: &u32| note(format!("at {index}")))
                .on_skip(move |event: &AskUserQuestionsEvent| {
                    if let AskUserQuestionsEvent::Skip(id, index) = event {
                        note(format!("skip {id} {index}"));
                    }
                })
                .on_complete(move |all: &AskUserAnswers| note(format!("done {}", summary(all)))),
        )
        .child(text(move || log.get()).test_id("log"))
}

fn start_with<M: 'static>(root: M, reduced_motion: bool) -> Headless
where
    M: Into<nsh_engine::Root>,
{
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            reduce_motion: reduced_motion,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(root.into())
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

fn start() -> Headless {
    start_with(windowed_root::<SurveyApp>(), false)
}

fn log(app: &Headless) -> String {
    app.screen()
        .match_texts("id:log")
        .unwrap()
        .pop()
        .unwrap_or_default()
}

fn settle(app: &mut Headless) {
    app.fast_forward(SETTLE).unwrap();
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    settle(app);
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    settle(app);
}

fn keys(app: &mut Headless, all: &[&str]) {
    for one in all {
        key(app, one);
    }
}

fn checked(app: &Headless, label: &str) -> Option<Checked> {
    app.screen()
        .accessibility_state(&format!("label:{label}"))
        .unwrap()
        .checked
}

fn shows(app: &Headless, text: &str) -> bool {
    app.screen().shows(text)
}

#[test]
fn single_advances_multi_toggles_and_the_last_completes() {
    let mut app = start();
    press(&mut app, "label:Team");
    assert!(shows(&app, "Question 2 of 3"));
    press(&mut app, "label:Disk");
    press(&mut app, "label:Chat");
    press(&mut app, "label:Disk");
    assert_eq!(checked(&app, "Chat"), Some(Checked::True));
    assert_eq!(checked(&app, "Disk"), Some(Checked::False));
    assert!(shows(&app, "Question 2 of 3"));
    press(&mut app, "label:Continue");
    press(&mut app, "label:Search");
    assert!(log(&app).ends_with("done a:team b:chat c:search;"), "{}", log(&app));
    // 末题之后停在原处
    assert!(shows(&app, "Question 3 of 3"));
}

#[test]
fn back_keeps_answers_and_skip_marks_them() {
    let mut app = start();
    assert!(app.screen().count("label:Back").unwrap() == 0);
    press(&mut app, "label:Skip");
    assert!(log(&app).contains("a:!;skip a 0;at 1;"), "{}", log(&app));
    press(&mut app, "label:Mail");
    press(&mut app, "label:Back");
    assert!(shows(&app, "Question 1 of 3"));
    press(&mut app, "label:Pro");
    assert_eq!(checked(&app, "Mail"), Some(Checked::True));
    press(&mut app, "label:Continue");
    // 末题不可跳,也不是多选:页脚只剩 Back
    assert_eq!(app.screen().count("label:Skip").unwrap(), 0);
    assert_eq!(app.screen().count("label:Finish").unwrap(), 0);
    assert_eq!(app.screen().count("label:Back").unwrap(), 1);
}

#[test]
fn continue_stays_disabled_until_something_is_picked() {
    let mut app = start();
    press(&mut app, "label:Free");
    assert!(app.press("label:Continue").is_err());
    assert!(shows(&app, "Question 2 of 3"));
    press(&mut app, "label:Mail");
    press(&mut app, "label:Continue");
    assert!(shows(&app, "Question 3 of 3"));
}

#[test]
fn keyboard_moves_wraps_switches_questions_and_keeps_focus() {
    let mut app = start();
    // 整组只有一个停靠点,↑ 从首行绕到末行
    keys(&mut app, &["tab", "up", "enter"]);
    assert!(log(&app).starts_with("a:pro;at 1;"), "{}", log(&app));
    // 键盘换题后焦点落在新题第一行
    keys(&mut app, &["space", "down", "space", "home", "space"]);
    assert_eq!(checked(&app, "Chat"), Some(Checked::False));
    assert_eq!(checked(&app, "Mail"), Some(Checked::True));
    key(&mut app, "left");
    assert!(shows(&app, "Question 1 of 3"));
    key(&mut app, "right");
    assert!(shows(&app, "Question 2 of 3"));
    assert!(log(&app).contains("skip a 0;"), "{}", log(&app));
    key(&mut app, "ctrl+enter");
    assert!(shows(&app, "Question 3 of 3"), "{}", log(&app));
}

#[test]
fn a_pointer_switch_leaves_focus_alone() {
    let mut app = start();
    press(&mut app, "label:Team");
    key(&mut app, "space");
    assert_eq!(checked(&app, "Chat"), Some(Checked::False));
}

#[test]
fn digits_pick_options_and_reach_the_write_in_row() {
    let mut app = start();
    key(&mut app, "2");
    assert!(shows(&app, "Question 2 of 3"));
    keys(&mut app, &["1", "3", "1"]);
    assert_eq!(checked(&app, "Chat"), Some(Checked::False));
    assert_eq!(checked(&app, "Disk"), Some(Checked::True));
    key(&mut app, "ctrl+enter");
    // 焦点不在卡内时 ⌘Enter 不提交;回车键帽只是提示
    press(&mut app, "label:Disk");
    press(&mut app, "label:Disk");
    key(&mut app, "ctrl+enter");
    assert!(shows(&app, "Question 3 of 3"), "{}", log(&app));
    key(&mut app, "3");
    app.type_text("label:Type your own answer…", "1 blog").unwrap();
    settle(&mut app);
    assert!(log(&app).contains("c:/1 blog;"), "{}", log(&app));
}

#[test]
fn the_write_in_replaces_a_single_choice_and_enter_submits() {
    let mut app = start();
    keys(&mut app, &["1", "1"]);
    press(&mut app, "label:Continue");
    press(&mut app, "label:Friend");
    app.type_text("label:Type your own answer…", " Podcast ").unwrap();
    settle(&mut app);
    assert_eq!(checked(&app, "Friend"), Some(Checked::False));
    key(&mut app, "enter");
    assert!(
        log(&app).ends_with("done a:free b:chat c:/Podcast;"),
        "{}",
        log(&app)
    );
}

#[test]
fn arrows_leave_the_write_in_only_at_the_ends() {
    let mut app = start();
    keys(&mut app, &["1", "1"]);
    press(&mut app, "label:Continue");
    app.type_text("label:Type your own answer…", "x").unwrap();
    settle(&mut app);
    // 光标在末尾:↓ 绕回首行,Enter 选中它
    keys(&mut app, &["down", "enter"]);
    assert!(log(&app).contains("done a:free b:chat c:friend/x;"), "{}", log(&app));
}

#[component]
fn EmailApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            ask_user_questions()
                .questions(vec![AskUserQuestion {
                    title: "Email".into(),
                    free_text: true,
                    free_text_multiline: Some(false),
                    free_text_validate: JsFn::new(|value: String| {
                        (!value.contains('@')).then(|| SharedString::from("Not an email."))
                    }),
                    ..AskUserQuestion::default()
                }])
                .on_complete(move |all: &AskUserAnswers| log.set(summary(all))),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[test]
fn free_text_autofocuses_validates_on_submit_and_clears_on_edit() {
    let mut app = start_with(windowed_root::<EmailApp>(), false);
    assert_eq!(app.screen().count("label:Finish").unwrap(), 1);
    // 空白不提交
    key(&mut app, "enter");
    assert_eq!(app.screen().count("role:alert").unwrap(), 0);
    app.type_text("label:Email", "ada").unwrap();
    settle(&mut app);
    key(&mut app, "enter");
    assert!(shows(&app, "Not an email."));
    assert_eq!(log(&app), "");
    app.type_text("label:Email", "@x.dev").unwrap();
    settle(&mut app);
    assert!(!shows(&app, "Not an email."));
    key(&mut app, "enter");
    assert_eq!(log(&app), "q-0:/ada@x.dev");
}

#[component]
fn ControlledApp() -> impl IntoElement {
    let index = signal(7);
    let answers = signal(AskUserAnswers::new());
    let tries = signal(String::new());
    on_key("h", move |_| index.set(0));
    view()
        .items_start()
        .child(
            ask_user_questions()
                .questions(survey())
                .current_index(move || Some(index.get()))
                .answers(move || Some(answers.get()))
                .on_current_index_change(move |next: &u32| {
                    tries.update(|log| log.push_str(&format!("{next};")));
                }),
        )
        .child(text(move || tries.get()).test_id("log"))
}

#[test]
fn a_controlled_card_shows_only_what_the_owner_holds() {
    let mut app = start_with(windowed_root::<ControlledApp>(), false);
    // 越界下标夹到末题
    assert!(shows(&app, "Question 3 of 3"));
    key(&mut app, "h");
    press(&mut app, "label:Team");
    assert!(shows(&app, "Question 1 of 3"));
    assert_eq!(checked(&app, "Team"), Some(Checked::False));
    assert_eq!(log(&app), "1;");
}

#[component]
fn TwoApp() -> impl IntoElement {
    let log = signal(String::new());
    let card = move |name: &'static str| {
        ask_user_questions()
            .questions(vec![choice(
                name,
                name,
                &[&format!("{name} one"), &format!("{name} two")],
            )])
            .on_answers_change(move |all: &AskUserAnswers| {
                log.update(|log| log.push_str(&format!("{};", summary(all))));
            })
    };
    view()
        .items_start()
        .child(card("left"))
        .child(card("right"))
        .child(text(move || log.get()).test_id("log"))
}

#[test]
fn digits_go_to_the_card_with_focus_else_the_last_mounted() {
    let mut app = start_with(windowed_root::<TwoApp>(), false);
    key(&mut app, "1");
    assert_eq!(log(&app), "right:right one;");
    press(&mut app, "label:left two");
    key(&mut app, "1");
    assert_eq!(log(&app), "right:right one;left:left two;left:left one;");
}

#[test]
fn reduced_motion_switches_footer_and_questions_at_once() {
    let mut app = start_with(windowed_root::<SurveyApp>(), true);
    app.press("label:Team").unwrap();
    app.fast_forward(Duration::from_millis(200)).unwrap();
    assert!(shows(&app, "Question 2 of 3"));
    assert_eq!(app.screen().count("label:Back").unwrap(), 1);
}
