use std::sync::Arc;
use std::time::Duration;

use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "thinking-steps",
    demos: &[
        ("basic", basic),
        ("minimal", minimal),
        ("streaming", streaming),
        ("streaming-text", streaming_text),
        ("with-images", with_images),
        ("full-example", full_example),
        ("trace", trace),
        ("playground", playground),
    ],
};

const SEARCH: &[&str] = &["M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20"];
const PAGE: &[&str] = &[
    "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18",
];
const PICTURE: &[&str] = &[
    "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM20 15l-4.5-4.5L6 20",
];
const PENCIL: &[&str] = &["M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3"];
const CHECK: &[&str] = &["M5 12.5l4.5 4.5L19 7.5"];
const COMPARE: &[&str] = &["M8 5v14M4.5 15.5L8 19l3.5-3.5M16 19V5M12.5 8.5L16 5l3.5 3.5"];
const EXTERNAL: &[&str] = &[
    "M14 4h6v6M20 4l-9 9M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4",
];

fn icon(paths: &'static [&'static str]) -> Glyph {
    Glyph::Custom(paths)
}

fn screenshot() -> Arc<Image> {
    Arc::new(Image::from_bytes(
        ImageFormat::Png,
        include_bytes!("../../assets/dashboard.png").to_vec(),
    ))
}

fn header(text: &'static str) -> ThinkingStepsHeader {
    ThinkingStepsHeader::new().text(text)
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let files = [
        "Read docs/overview.md",
        "Read docs/motion.md",
        "Read docs/tokens.md",
        "Read src/spring.ts",
        "Read src/collapse.ts",
        "Read src/highlight.ts",
    ];
    ThinkingSteps::new("steps")
        .child(ThinkingStepsHeader::new())
        .child(
            ThinkingStepsContent::new()
                .child(ThinkingStep::new("search", "Searched the web").icon(icon(SEARCH)))
                .child(
                    ThinkingStep::new("read", "Read 3 pages")
                        .icon(icon(PAGE))
                        .child(ThinkingStepDetails::new("files", "Opened 6 files").details(files)),
                )
                .child(
                    ThinkingStep::new("done", "Done")
                        .icon(icon(CHECK))
                        .last(true),
                ),
        )
        .into_any_element()
}

pub fn minimal(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    ThinkingSteps::new("steps")
        .child(ThinkingStepsHeader::new())
        .child(
            ThinkingStepsContent::new()
                .child(ThinkingStep::new("command", "Ran a command").show_icon(false))
                .child(
                    ThinkingStep::new("done", "Done")
                        .show_icon(false)
                        .last(true),
                ),
        )
        .into_any_element()
}

/// 按时间点推进的回放:`step` 是已经过去的时间点个数。
struct Playback {
    times: &'static [u64],
    tick: u64,
    elapsed: u64,
    step: usize,
    playing: bool,
    /// 重置一次加一,用作整段内容的 id。
    run: usize,
    task: Option<Task<()>>,
}

impl Playback {
    fn done(&self) -> bool {
        self.step >= self.times.len()
    }

    fn schedule(&mut self, cx: &mut Context<Self>) {
        self.task = (self.playing && !self.done()).then(|| {
            let tick = Duration::from_millis(self.tick);
            cx.spawn(async move |playback, cx| {
                cx.background_executor().timer(tick).await;
                let _ = playback.update(cx, |playback, cx| {
                    playback.elapsed += playback.tick;
                    let step = playback.step;
                    while playback
                        .times
                        .get(playback.step)
                        .is_some_and(|&time| playback.elapsed >= time)
                    {
                        playback.step += 1;
                    }
                    // 打字的示例每一拍都要重绘,其余只在换步时重绘。
                    if playback.step != step || playback.tick < 100 {
                        cx.notify();
                    }
                    playback.schedule(cx);
                });
            })
        });
    }

    fn status(&self, index: usize) -> ThinkingStepStatus {
        if index >= self.step {
            ThinkingStepStatus::Pending
        } else if index + 1 == self.step && !self.done() {
            ThinkingStepStatus::Active
        } else {
            ThinkingStepStatus::Complete
        }
    }
}

fn playback(
    times: &'static [u64],
    tick: u64,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Playback> {
    window.use_keyed_state("playback", cx, |_, cx| {
        let mut playback = Playback {
            times,
            tick,
            elapsed: 0,
            step: 0,
            playing: true,
            run: 0,
            task: None,
        };
        playback.schedule(cx);
        playback
    })
}

/// 播放控制条加面板。
fn stage(state: &Entity<Playback>, panel: ThinkingSteps, cx: &App) -> AnyElement {
    let (toggle, reset) = (state.clone(), state.clone());
    let playback = state.read(cx);
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .w(px(320.))
        .max_w_full()
        .child(
            div()
                .flex()
                .gap(px(4.))
                .child(
                    Button::new("play")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .text(if playback.playing { "Pause" } else { "Play" })
                        .disabled(playback.done())
                        .on_click(move |_, _, cx| {
                            toggle.update(cx, |playback, cx| {
                                playback.playing = !playback.playing;
                                playback.schedule(cx);
                                cx.notify();
                            })
                        }),
                )
                .child(
                    Button::new("reset")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .text("Reset")
                        .on_click(move |_, _, cx| {
                            reset.update(cx, |playback, cx| {
                                playback.elapsed = 0;
                                playback.step = 0;
                                playback.playing = true;
                                playback.run += 1;
                                playback.schedule(cx);
                                cx.notify();
                            })
                        }),
                ),
        )
        .child(panel)
        .into_any_element()
}

pub fn streaming(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    const TIMES: &[u64] = &[400, 1800, 3200, 4200, 5200];
    let state = playback(TIMES, 100, window, cx);
    let current = state.read(cx);
    let steps = [
        ("Searching the web", SEARCH),
        ("Reading the results", PAGE),
        ("Comparing the approaches", COMPARE),
        ("Writing the answer", PENCIL),
    ];
    let shown = current.step.min(steps.len());
    let mut content = ThinkingStepsContent::new();
    for (index, (label, paths)) in steps.into_iter().enumerate() {
        let mut step = ThinkingStep::new(("step", index), label)
            .icon(icon(paths))
            .status(current.status(index))
            .last(index + 1 == shown);
        if index == 0 && current.step >= 2 {
            step = step.child(
                ThinkingStepSources::new()
                    .child(ThinkingStepSource::new("react", "react.dev"))
                    .child(
                        ThinkingStepSource::new("mdn", "developer.mozilla.org")
                            .delay(Duration::from_millis(50)),
                    )
                    .child(
                        ThinkingStepSource::new("w3", "w3.org").delay(Duration::from_millis(100)),
                    ),
            );
        }
        content = content.child(step);
    }
    let panel = ThinkingSteps::new(("steps", current.run))
        .child(header("Research"))
        .child(content);
    stage(&state, panel, cx)
}

pub fn streaming_text(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    const TIMES: &[u64] = &[400, 6000, 12000, 18000, 24000, 30000, 32000];
    /// 每个字符的间隔(ms)。
    const TYPE_MS: u64 = 20;
    const STEPS: [(&str, &str); 6] = [
        (
            "Understanding the request",
            "The question is how the three spring tiers differ and when each one applies. A short comparison with one concrete example per tier will answer it better than a long definition.",
        ),
        (
            "Collecting the constraints",
            "Every tier has its own entrance duration and a matching exit. Only the slowest one is allowed to bounce, and even that bounce is small enough to read as weight rather than play.",
        ),
        (
            "Looking for examples",
            "Hover fills and tooltips use the fast tier, selection indicators and switches use the moderate tier, and dialogs use the slow tier because the moving surface is large.",
        ),
        (
            "Checking the exceptions",
            "A few motions fall outside the three tiers, such as looping indicators and the recoil of a queued card. Each of them is listed by name and may not be reused elsewhere.",
        ),
        (
            "Drafting the answer",
            "Lead with the rule that size picks the tier, then give the three examples, then mention that exits never bounce and follow the tier of the entrance.",
        ),
        (
            "Reviewing the draft",
            "The draft is accurate and short. One sentence repeats the rule about size, so it can go. Reduced motion deserves a closing note because it changes all three tiers.",
        ),
    ];
    let state = playback(TIMES, TYPE_MS, window, cx);
    let current = state.read(cx);
    let shown = current.step.min(STEPS.len());
    let mut content = ThinkingStepsContent::new();
    for (index, (label, description)) in STEPS.into_iter().enumerate() {
        let status = current.status(index);
        // 文案全是 ASCII,按字节截。
        let typed = match status {
            ThinkingStepStatus::Complete => description,
            ThinkingStepStatus::Active => {
                let length = (current.elapsed - TIMES[index]) / TYPE_MS;
                &description[..description.len().min(length as usize)]
            }
            _ => "",
        };
        content = content.child(
            ThinkingStep::new(("step", index), label)
                .status(status)
                .show_icon(false)
                .last(index + 1 == shown)
                .child(typed),
        );
    }
    let panel = ThinkingSteps::new(("steps", current.run))
        .child(header("Reasoning"))
        .child(content);
    stage(&state, panel, cx)
}

pub fn with_images(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    const TIMES: &[u64] = &[400, 1800, 3400, 5000, 6000];
    let state = playback(TIMES, 100, window, cx);
    let current = state.read(cx);
    let steps = [
        ("Opened the dashboard", EXTERNAL),
        ("Captured the page", PICTURE),
        ("Inspected the chart", SEARCH),
        ("Reported the finding", CHECK),
    ];
    let shown = current.step.min(steps.len());
    let mut content = ThinkingStepsContent::new();
    for (index, (label, paths)) in steps.into_iter().enumerate() {
        let mut step = ThinkingStep::new(("step", index), label)
            .icon(icon(paths))
            .status(current.status(index))
            .last(index + 1 == shown);
        if index == 1 {
            step = step.child(
                ThinkingStepImage::new("chart", screenshot())
                    .alt("Dashboard with a bar chart")
                    .caption("The weekly chart drops its last label.")
                    .delay(Duration::from_millis(200)),
            );
        }
        content = content.child(step);
    }
    let panel = ThinkingSteps::new(("steps", current.run))
        .child(header("Vision agent"))
        .child(content);
    stage(&state, panel, cx)
}

pub fn full_example(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    const TIMES: &[u64] = &[400, 1600, 2800, 3800, 5000, 6200, 7200];
    let state = playback(TIMES, 100, window, cx);
    let current = state.read(cx);
    let shown = current.step.min(6);
    let step = |index: usize, id: &'static str, label: &'static str, paths| {
        ThinkingStep::new(id, label)
            .icon(icon(paths))
            .status(current.status(index))
            .last(index + 1 == shown)
    };
    let title = header("Research agent");
    let title = if current.done() {
        title.meta("6 steps")
    } else {
        title
    };
    let content = ThinkingStepsContent::new()
        .child(
            step(0, "search", "Searched for prior work", SEARCH).child(
                ThinkingStepSources::new()
                    .child(ThinkingStepSource::new("arxiv", "arxiv.org"))
                    .child(
                        ThinkingStepSource::new("nngroup", "nngroup.com")
                            .color(BadgeColor::Blue)
                            .delay(Duration::from_millis(50)),
                    )
                    .child(
                        ThinkingStepSource::new("webdev", "web.dev")
                            .color(BadgeColor::Violet)
                            .delay(Duration::from_millis(100)),
                    ),
            ),
        )
        .child(
            step(1, "papers", "Read the two closest papers", PAGE).child(
                ThinkingStepDetails::new("files", "Opened 2 files").details([
                    "Read motion-perception.pdf",
                    "Read response-times.pdf",
                ]),
            ),
        )
        .child(
            step(2, "compare", "Compared the findings", CHECK)
                .description("Both agree that feedback under 100ms feels immediate."),
        )
        .child(
            step(3, "product", "Checked the product", PICTURE).child(
                ThinkingStepImage::new("chart", screenshot())
                    .alt("Dashboard with a bar chart")
                    .caption("Current dashboard")
                    .delay(Duration::from_millis(200)),
            ),
        )
        .child(step(4, "draft", "Drafted the summary", PENCIL))
        .child(step(5, "done", "Done", CHECK).last(true));
    let panel = ThinkingSteps::new(("steps", current.run))
        .child(title)
        .child(content);
    stage(&state, panel, cx)
}

struct Reasoning {
    running: bool,
    run: usize,
    task: Option<Task<()>>,
}

impl Reasoning {
    fn think(&mut self, cx: &mut Context<Self>) {
        self.running = true;
        self.task = Some(cx.spawn(async move |reasoning, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(2400))
                .await;
            let _ = reasoning.update(cx, |reasoning, cx| {
                reasoning.running = false;
                cx.notify();
            });
        }));
    }
}

pub fn trace(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("reasoning", cx, |_, cx| {
        let mut reasoning = Reasoning {
            running: true,
            run: 0,
            task: None,
        };
        reasoning.think(cx);
        reasoning
    });
    let (running, run) = {
        let current = state.read(cx);
        (current.running, current.run)
    };
    let title = header(if running { "Thinking" } else { "Thought" });
    let title = if running { title } else { title.meta("12s") };
    let replay = state.clone();
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .w(px(320.))
        .max_w_full()
        .child(
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(
                    ThinkingSteps::new(("reasoning-steps", run))
                        .running(running)
                        .child(title)
                        .child(ThinkingStepsContent::new().child(
                            "The user wants the shortest path to a working build. The lockfile is already committed, so installing with it frozen avoids surprises, and the typecheck is the fastest signal that nothing is broken.",
                        )),
                )
                .child(
                    Button::new("think-again")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Compact)
                        .text("Think again")
                        .disabled(running)
                        .on_click(move |_, _, cx| {
                            replay.update(cx, |reasoning, cx| {
                                reasoning.run += 1;
                                reasoning.think(cx);
                                cx.notify();
                            })
                        }),
                ),
        )
        .child(
            ThinkingSteps::new("worked")
                .child(header("Worked").meta("3 steps"))
                .child(
                    ThinkingStepsContent::new()
                        .child(ThinkingStep::new("install", "Installed dependencies").meta("0.4s"))
                        .child(
                            ThinkingStep::new("guide", "Opened the build guide")
                                .href("https://vite.dev/guide/build"),
                        )
                        .child(
                            ThinkingStep::new("typecheck", "Typecheck failed")
                                .description("Two errors in src/theme.ts.")
                                .status(ThinkingStepStatus::Error)
                                .last(true),
                        ),
                ),
        )
        .child(
            ThinkingSteps::new("plan")
                .child(header("Plan").meta("1 of 3 done"))
                .child(
                    ThinkingStepsContent::new()
                        .child(ThinkingStep::new("reproduce", "Reproduce the errors"))
                        .child(
                            ThinkingStep::new("fix", "Fix the theme types")
                                .status(ThinkingStepStatus::Active),
                        )
                        .child(
                            ThinkingStep::new("tests", "Run the tests")
                                .status(ThinkingStepStatus::Upcoming)
                                .last(true),
                        ),
                ),
        )
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let running = props["running"].as_bool().unwrap_or(false);
    let show_icon = props["showIcon"].as_bool().unwrap_or(true);
    let meta = props["meta"].as_str().unwrap_or("12s");
    let status = match props["status"].as_str() {
        Some("active") => ThinkingStepStatus::Active,
        Some("pending") => ThinkingStepStatus::Pending,
        Some("upcoming") => ThinkingStepStatus::Upcoming,
        Some("error") => ThinkingStepStatus::Error,
        _ => ThinkingStepStatus::Complete,
    };
    let mut title = ThinkingStepsHeader::new();
    if !meta.is_empty() {
        title = title.meta(meta.to_owned());
    }
    ThinkingSteps::new("steps")
        .running(running.then_some(true))
        .child(title)
        .child(
            ThinkingStepsContent::new()
                .child(
                    ThinkingStep::new("search", "Searched the web")
                        .show_icon(show_icon)
                        .icon(icon(SEARCH)),
                )
                .child(
                    ThinkingStep::new("read", "Read 3 pages")
                        .show_icon(show_icon)
                        .icon(icon(PAGE)),
                )
                .child(
                    ThinkingStep::new(
                        "write",
                        if status == ThinkingStepStatus::Error {
                            "Writing failed"
                        } else {
                            "Wrote the answer"
                        },
                    )
                    .status(status)
                    .show_icon(show_icon)
                    .icon(icon(CHECK))
                    .last(true),
                ),
        )
        .into_any_element()
}
