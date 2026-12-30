use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "ask-user-questions",
    demos: &[
        ("multiple-questions", multiple_questions),
        ("multi-select", multi_select),
        ("with-other", with_other),
        ("free-text", free_text),
        ("free-text-validation", free_text_validation),
        ("skippable", skippable),
        ("chip-left", chip_left),
        ("stacked", stacked),
        ("controlled", controlled),
        ("playground", playground),
    ],
};

/// 每个示例底部的“重放”:换一个序号重建内容。
fn replay(
    height: f32,
    window: &mut Window,
    cx: &mut App,
    content: impl FnOnce(usize, &mut Window, &mut App) -> Vec<AnyElement>,
) -> AnyElement {
    let run = window.use_keyed_state("replay", cx, |_, _| 0usize);
    let current = *run.read(cx);
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w(px(520.))
        .max_w_full()
        .min_h(px(height))
        .children(content(current, window, cx))
        .child(
            div().mt_auto().flex().child(
                Button::new("replay-button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Compact)
                    .text("Replay")
                    .on_click(move |_, _, cx| {
                        run.update(cx, |run, cx| {
                            *run += 1;
                            cx.notify();
                        })
                    }),
            ),
        )
        .into_any_element()
}

fn card(
    height: f32,
    window: &mut Window,
    cx: &mut App,
    questions: Vec<AskUserQuestion>,
) -> AnyElement {
    replay(height, window, cx, |run, _, _| {
        vec![AskUserQuestions::new(("survey", run), questions).into_any_element()]
    })
}

fn option((title, description): (&'static str, &'static str)) -> AskUserOption {
    let option = AskUserOption::new(title);
    if description.is_empty() {
        option
    } else {
        option.description(description)
    }
}

fn question(
    title: &'static str,
    options: &[(&'static str, &'static str)],
) -> AskUserQuestion {
    AskUserQuestion::new(title).options(options.iter().copied().map(option))
}

pub fn multiple_questions(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let questions = vec![
        question(
            "What is your role?",
            &[
                ("Designer", "Interfaces and flows"),
                ("Engineer", "Code and systems"),
                ("Product manager", "Scope and priorities"),
                ("Founder", "A bit of everything"),
            ],
        ),
        question(
            "Which tool do you use most?",
            &[
                ("Design canvas", "Layouts and prototypes"),
                ("Code editor", "Components and logic"),
                ("Issue tracker", "Plans and status"),
                ("Documents", "Specs and notes"),
            ],
        ),
        question(
            "How big is your team?",
            &[
                ("Just me", "Working solo"),
                ("2 to 5", "A small group"),
                ("6 to 20", "A few squads"),
                ("More than 20", "Several teams"),
            ],
        ),
        question(
            "How long have you been doing this?",
            &[
                ("Under a year", "Still learning the ropes"),
                ("1 to 3 years", "Finding a rhythm"),
                ("4 to 10 years", "Well practiced"),
                ("Over 10 years", "Seen a few cycles"),
            ],
        ),
    ];
    card(500., window, cx, questions)
}

pub fn multi_select(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let questions = vec![
        question(
            "Which features matter most?",
            &[
                ("Dark mode", "Follows the system"),
                ("Keyboard shortcuts", "Every action reachable"),
                ("Offline support", "Works without a network"),
                ("Sharing", "Invite by link"),
            ],
        )
        .multi_select(true)
        .next_label("Continue"),
        question(
            "Which platforms should it run on?",
            &[
                ("Web", "Any modern browser"),
                ("macOS", "Native window"),
                ("Windows", "Native window"),
                ("Mobile", "iOS and Android"),
            ],
        )
        .multi_select(true),
        question(
            "Which integrations do you need?",
            &[
                ("Chat", "Post updates to a channel"),
                ("Calendar", "Sync due dates"),
                ("Source control", "Link commits to tasks"),
                ("Cloud storage", "Attach files"),
                ("Email", "Daily digest"),
            ],
        )
        .multi_select(true),
    ];
    card(500., window, cx, questions)
}

pub fn with_other(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let questions = vec![
        question(
            "What is blocking you right now?",
            &[
                ("Unclear requirements", ""),
                ("Waiting on review", ""),
                ("Flaky tests", ""),
            ],
        )
        .allow_other(true),
        question(
            "What should improve first?",
            &[
                ("Build speed", ""),
                ("Documentation", ""),
                ("Release process", ""),
            ],
        )
        .allow_other(true),
        question(
            "What would make this week easier?",
            &[
                ("Fewer meetings", ""),
                ("A clearer plan", ""),
                ("Another pair of hands", ""),
            ],
        )
        .allow_other(true)
        .other_placeholder("Anything else?"),
    ];
    card(500., window, cx, questions)
}

pub fn free_text(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let questions = vec![
        AskUserQuestion::new("Name your workspace")
            .free_text(true)
            .free_text_multiline(false)
            .free_text_placeholder("Acme design"),
        AskUserQuestion::new("What do you want to build?").free_text(true),
        AskUserQuestion::new("Anything else we should know?")
            .free_text(true)
            .skippable(false)
            .next_label("Finish"),
    ];
    card(500., window, cx, questions)
}

/// 等价于 `^[^@\s]+@[^@\s]+\.[^@\s]+$`。
fn is_email(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.contains('@')
        && !value.contains(char::is_whitespace)
        && domain
            .char_indices()
            .any(|(at, c)| c == '.' && at > 0 && at + 1 < domain.len())
}

pub fn free_text_validation(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let questions = vec![
        AskUserQuestion::new("Where should we send the report?")
            .free_text(true)
            .free_text_multiline(false)
            .free_text_placeholder("you@example.com")
            .free_text_validate(|value| {
                (!is_email(value)).then(|| "Enter a valid email address.".into())
            }),
    ];
    card(500., window, cx, questions)
}

pub fn skippable(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let questions = vec![
        question(
            "How long have you used the app?",
            &[
                ("Less than a week", ""),
                ("A few months", ""),
                ("More than a year", ""),
            ],
        ),
        question(
            "How often do you open it?",
            &[
                ("Every day", ""),
                ("A few times a week", ""),
                ("Rarely", ""),
            ],
        ),
        question(
            "Would you recommend it?",
            &[
                ("Yes, already have", ""),
                ("Probably", ""),
                ("Not yet", ""),
            ],
        ),
    ];
    card(500., window, cx, questions)
}

pub fn chip_left(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let questions = vec![
        question(
            "Pick a plan",
            &[
                ("Free", "For side projects"),
                ("Team", "Shared workspaces"),
                ("Business", "Controls and audit"),
            ],
        ),
        question(
            "How should we bill you?",
            &[
                (
                    "Monthly",
                    "Cancel at any time, billed on the day you signed up.",
                ),
                (
                    "Yearly",
                    "Two months free, billed once with a single invoice.",
                ),
            ],
        )
        .layout(AskUserLayout::Stacked),
        question(
            "Which add-ons do you want?",
            &[
                ("Priority support", ""),
                ("Single sign-on", ""),
                ("Extra storage", ""),
            ],
        )
        .multi_select(true),
        question(
            "How did you hear about us?",
            &[("A colleague", ""), ("Search", ""), ("A conference", "")],
        )
        .allow_other(true),
        question(
            "Accept the terms?",
            &[("I accept", ""), ("I need to read them first", "")],
        )
        .skippable(false),
    ];
    let questions = questions
        .into_iter()
        .map(|question| question.chip_position(AskUserChipPosition::Left))
        .collect();
    card(540., window, cx, questions)
}

pub fn stacked(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let questions = vec![
        question(
            "Where should new tasks go?",
            &[
                (
                    "Inbox",
                    "Everything lands in one place and you sort it into projects when you have a quiet moment.",
                ),
                (
                    "Current project",
                    "Tasks join whatever you are looking at, so capturing never pulls you out of context.",
                ),
                ("Ask every time", "A small picker appears on save."),
            ],
        ),
        question(
            "When should we notify you?",
            &[
                (
                    "Mentions",
                    "Someone writes your name in a comment or a description.",
                ),
                ("Assignments", "A task is given to you or taken away."),
                ("Due dates", "The morning a task is due, in your time zone."),
            ],
        )
        .multi_select(true),
        question(
            "Which view opens first?",
            &[
                ("List", "Dense rows, good for triage."),
                ("Board", "Columns by status, good for planning."),
            ],
        )
        .allow_other(true),
        question(
            "Ready to create the workspace?",
            &[
                ("Create it", "You can change every answer later in settings."),
                ("Not yet", "Keep the draft and come back to it."),
            ],
        )
        .multi_select(true)
        .next_label("Create workspace")
        .skippable(false),
    ];
    let questions = questions
        .into_iter()
        .map(|question| question.layout(AskUserLayout::Stacked))
        .collect();
    card(580., window, cx, questions)
}

#[derive(Default)]
struct Answered {
    index: usize,
    answers: AskUserAnswers,
}

pub fn controlled(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let choice = |id: &'static str, title: &'static str, options: [(&'static str, &'static str); 2]| {
        AskUserQuestion::new(title)
            .id(id)
            .options(options.map(|(id, title)| AskUserOption::new(title).id(id)))
    };
    let questions = vec![
        choice(
            "theme",
            "Which theme do you prefer?",
            [("light", "Light"), ("dark", "Dark")],
        ),
        choice(
            "density",
            "How dense should lists be?",
            [("default", "Comfortable"), ("compact", "Compact")],
        ),
        choice(
            "start",
            "Where do you want to start?",
            [("blank", "Blank project"), ("template", "Template")],
        ),
    ];
    replay(500., window, cx, |run, window, cx| {
        let state = window.use_keyed_state(("answered", run), cx, |_, _| Answered::default());
        let current = state.read(cx);
        let index = current.index;
        let answers = current.answers.clone();
        let answered = answers.values().filter(|answer| !answer.skipped).count();
        let (moved, written, done) = (state.clone(), state.clone(), state.clone());
        let survey = AskUserQuestions::new(("survey", run), questions)
            .current_index(index)
            .answers(answers)
            .on_current_index_change(move |index, _, cx| {
                moved.update(cx, |state, cx| {
                    state.index = index;
                    cx.notify();
                })
            })
            .on_answers_change(move |answers, _, cx| {
                written.update(cx, |state, cx| {
                    state.answers = answers.clone();
                    cx.notify();
                })
            })
            .on_complete(move |_, _, cx| {
                done.update(cx, |state, cx| {
                    state.index = 0;
                    cx.notify();
                })
            });
        let summary = div()
            .text_size(px(12.))
            .text_color(color(cx.zx().colors().muted_foreground))
            .child(format!(
                "Question {} shown, {answered} answered",
                index + 1
            ));
        vec![survey.into_any_element(), summary.into_any_element()]
    })
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    const CONTENT: [(&str, [(&str, &str); 3]); 3] = [
        (
            "What should we focus on next?",
            [
                ("Performance", "Faster loads"),
                ("Accessibility", "Keyboard and screen readers"),
                ("Polish", "Small rough edges"),
            ],
        ),
        (
            "Who is it for?",
            [
                ("New users", "First run"),
                ("Daily users", "Speed matters"),
                ("Admins", "Control and audit"),
            ],
        ),
        (
            "When do you need it?",
            [
                ("This week", "Urgent"),
                ("This month", "Planned"),
                ("No rush", "Whenever it is ready"),
            ],
        ),
    ];
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let layout = match props["layout"].as_str() {
        Some("stacked") => AskUserLayout::Stacked,
        _ => AskUserLayout::Inline,
    };
    let chip = match props["chipPosition"].as_str() {
        Some("left") => AskUserChipPosition::Left,
        _ => AskUserChipPosition::Right,
    };
    let count = props["count"]
        .as_str()
        .and_then(|count| count.parse().ok())
        .unwrap_or(3);
    let questions = CONTENT.iter().take(count).map(|(title, options)| {
        question(title, options)
            .layout(layout)
            .chip_position(chip)
            .multi_select(flag("multiSelect", false))
            .allow_other(flag("allowOther", false))
            .free_text(props["type"].as_str() == Some("freeText"))
            .free_text_multiline(flag("freeTextMultiline", true))
            .skippable(flag("skippable", true))
    });
    div()
        .w(px(520.))
        .max_w_full()
        .child(AskUserQuestions::new("survey", questions))
        .into_any_element()
}
