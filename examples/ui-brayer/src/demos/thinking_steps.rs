use std::{
	cell::{Cell, RefCell},
	rc::Rc,
	time::Duration,
};

use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, NodeId, Tag, TimerId},
};
use serde_json::Value;
use zerx_ui_brayer::{
	BadgeColor, Button, ButtonSize, ButtonVariant, ThinkingStep, ThinkingStepDetails,
	ThinkingStepImage, ThinkingStepSource, ThinkingStepSources, ThinkingStepStatus, ThinkingSteps,
	ThinkingStepsContent, ThinkingStepsHeader, button, thinking_steps,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "thinking-steps",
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

#[derive(Clone, Copy)]
struct Icon(&'static IconData);

impl IconSet for Icon {
	fn data(self) -> &'static IconData {
		self.0
	}
}

/// 与 React 示例的 24 网格路径相同,换算到 16 网格。
macro_rules! icon {
	($name:literal, $path:literal) => {
		Icon(&IconData {
			name:   $name,
			source: concat!(
				r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
				$path,
				r#""/></svg>"#
			),
			size:   Size::new(16.0, 16.0),
			style:  IconStyle::Stroke,
		})
	};
}

const SEARCH: Icon = icon!(
	"search",
	"M7 11.333a4.333 4.333 0 1 0 0-8.666 4.333 4.333 0 0 0 0 8.666zM10.133 10.133L13.333 13.333"
);
const PAGE: Icon = icon!(
	"page",
	"M9 2H5.333a1.333 1.333 0 0 0-1.333 1.333v9.333a1.333 1.333 0 0 0 1.333 1.333h5.333a1.333 1.333 0 0 0 1.333-1.333V5zM9 2v3h3"
);
const CHECK: Icon = icon!("check", "M3.333 8.333l3 3L12.667 5");
const PICTURE: Icon = icon!(
	"picture",
	"M4 2.667h8a1.333 1.333 0 0 1 1.333 1.333v8a1.333 1.333 0 0 1-1.333 1.333H4a1.333 1.333 0 0 1-1.333-1.333V4a1.333 1.333 0 0 1 1.333-1.333zM13.333 10l-3-3L4 13.333"
);
const PENCIL: Icon = icon!(
	"pencil",
	"M3.333 10L10.333 3a1.413 1.413 0 0 1 2 2L5.333 12l-2.667.667zM9 4.333l2 2"
);
const COMPARE: Icon = icon!(
	"compare",
	"M5.333 3.333v9.333M3 10.333l2.333 2.333 2.333-2.333M10.667 12.667V3.333M8.333 5.667l2.333-2.333 2.333 2.333"
);
const EXTERNAL: Icon = icon!(
	"external",
	"M9.333 2.667h4v4M13.333 2.667l-6 6M12 9.333v2.667a1.333 1.333 0 0 1-1.333 1.333H4a1.333 1.333 0 0 1-1.333-1.333V5.333a1.333 1.333 0 0 1 1.333-1.333h2.667"
);

/// 各目标用同一张截图,直接取自 React 示例。
const SCREENSHOT_TS: &str =
	include_str!("../../../ui-react/src/demos/thinking-steps/screenshot.ts");

fn screenshot(caption: &str) -> ThinkingStepImage {
	let src = SCREENSHOT_TS.split('"').nth(1).unwrap_or_default();
	ThinkingStepImage::new(src, 224, 148)
		.alt("Dashboard with a bar chart")
		.caption(caption)
		.delay(Duration::from_millis(200))
}

fn container(doc: &mut Document, parent: NodeId, style: &str) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

/// 标题行加面板,返回(根,标题,面板内容)。
fn steps(
	doc: &mut Document,
	parent: NodeId,
	root: ThinkingSteps,
	header: ThinkingStepsHeader,
) -> (NodeId, NodeId, NodeId) {
	let root = root.mount(doc, parent);
	let header = header.mount(doc, root);
	let content = ThinkingStepsContent::new().mount(doc, root);
	(root, header, content)
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let (.., content) = steps(doc, parent, ThinkingSteps::new(), ThinkingStepsHeader::new());
	ThinkingStep::new("Searched the web").icon(SEARCH).mount(doc, content);
	let read = ThinkingStep::new("Read 3 pages").icon(PAGE).mount(doc, content);
	ThinkingStepDetails::new("Opened 6 files")
		.details([
			"Read docs/overview.md",
			"Read docs/motion.md",
			"Read docs/tokens.md",
			"Read src/spring.ts",
			"Read src/collapse.ts",
			"Read src/highlight.ts",
		])
		.mount(doc, read);
	ThinkingStep::new("Done").icon(CHECK).last(true).mount(doc, content);
}

fn minimal(doc: &mut Document, parent: NodeId, _props: &Value) {
	let (.., content) = steps(doc, parent, ThinkingSteps::new(), ThinkingStepsHeader::new());
	ThinkingStep::new("Ran a command").show_icon(false).mount(doc, content);
	ThinkingStep::new("Done").show_icon(false).last(true).mount(doc, content);
}

/// 回放:时间点推进时按(已过的时间点个数,是否在播)刷新内容。
type Update = Rc<dyn Fn(&mut Document, usize, bool)>;
type Build = fn(&mut Document, NodeId) -> Update;

struct Playback {
	times:   &'static [f64],
	step:    usize,
	playing: bool,
	/// 暂停前已经播过的毫秒数。
	elapsed: f64,
	since:   f64,
	timer:   Option<TimerId>,
	update:  Update,
}

#[derive(Clone)]
struct Player {
	state:  Rc<RefCell<Playback>>,
	slot:   NodeId,
	toggle: NodeId,
}

impl Player {
	/// 刷新按钮与内容,并按需排下一个时间点。
	fn sync(&self, doc: &mut Document) {
		let (step, playing, done, update) = {
			let state = self.state.borrow();
			(state.step, state.playing, state.step >= state.times.len(), state.update.clone())
		};
		button::set_text(doc, self.toggle, if playing { "Pause" } else { "Play" });
		button::set_disabled(doc, self.toggle, done);
		update(doc, step, playing);
		self.schedule(doc);
	}

	fn schedule(&self, doc: &mut Document) {
		let mut state = self.state.borrow_mut();
		let Some(&next) = state.times.get(state.step) else {
			return;
		};
		if !state.playing || state.timer.is_some() {
			return;
		}
		state.since = doc.now - state.elapsed;
		let player = self.clone();
		state.timer = Some(doc.after_for(self.slot, next - state.elapsed, move |doc| {
			{
				let mut state = player.state.borrow_mut();
				state.timer = None;
				state.elapsed = state.times[state.step];
				state.step += 1;
			}
			player.sync(doc);
		}));
	}

	fn stop(&self, doc: &mut Document) {
		let mut state = self.state.borrow_mut();
		if let Some(timer) = state.timer.take() {
			doc.cancel_timer_for(self.slot, timer);
			state.elapsed = doc.now - state.since;
		}
	}
}

fn playback(doc: &mut Document, parent: NodeId, times: &'static [f64], build: Build) {
	let column = container(
		doc,
		parent,
		"display: flex; flex-direction: column; gap: 8px; width: 320px; max-width: 100%",
	);
	let bar = container(doc, column, "display: flex; gap: 4px");
	let toggle = Button::new("Pause")
		.variant(ButtonVariant::Ghost)
		.size(ButtonSize::Compact)
		.mount(doc, bar);
	let reset = Button::new("Reset")
		.variant(ButtonVariant::Ghost)
		.size(ButtonSize::Compact)
		.mount(doc, bar);
	let slot = container(doc, column, "display: flex; flex-direction: column");
	let update = build(doc, slot);
	let player = Player {
		state: Rc::new(RefCell::new(Playback {
			times,
			step: 0,
			playing: true,
			elapsed: 0.0,
			since: 0.0,
			timer: None,
			update,
		})),
		slot,
		toggle,
	};
	player.sync(doc);

	let paused = player.clone();
	doc.on(toggle, brayer::ui::EventKind::Click, move |doc, _| {
		let playing = !paused.state.borrow().playing;
		paused.state.borrow_mut().playing = playing;
		if !playing {
			paused.stop(doc);
		}
		paused.sync(doc);
	});
	doc.on(reset, brayer::ui::EventKind::Click, move |doc, _| {
		player.stop(doc);
		for child in doc.children(player.slot).to_vec() {
			doc.remove(child);
		}
		let update = build(doc, player.slot);
		{
			let mut state = player.state.borrow_mut();
			state.step = 0;
			state.playing = true;
			state.elapsed = 0.0;
			state.update = update;
		}
		player.sync(doc);
	});
}

fn status(index: usize, step: usize, total: usize) -> ThinkingStepStatus {
	if index >= step {
		ThinkingStepStatus::Pending
	} else if index == step - 1 && step < total {
		ThinkingStepStatus::Active
	} else {
		ThinkingStepStatus::Complete
	}
}

/// 按回放进度改各步的状态与连接线;`total` 是时间点个数。
fn advance(doc: &mut Document, nodes: &[NodeId], step: usize, total: usize) {
	for (index, &node) in nodes.iter().enumerate() {
		thinking_steps::set_last(doc, node, index + 1 == step.min(nodes.len()));
		thinking_steps::set_status(doc, node, status(index, step, total));
	}
}

fn pending(label: &str, icon: Option<Icon>) -> ThinkingStep {
	let step = ThinkingStep::new(label).status(ThinkingStepStatus::Pending);
	match icon {
		Some(icon) => step.icon(icon),
		None => step.show_icon(false),
	}
}

fn streaming(doc: &mut Document, parent: NodeId, _props: &Value) {
	playback(doc, parent, &[400.0, 1800.0, 3200.0, 4200.0, 5200.0], |doc, slot| {
		let header = ThinkingStepsHeader::new().title("Research");
		let (.., content) = steps(doc, slot, ThinkingSteps::new(), header);
		let nodes = [
			("Searching the web", SEARCH),
			("Reading the results", PAGE),
			("Comparing the approaches", COMPARE),
			("Writing the answer", PENCIL),
		]
		.map(|(label, icon)| pending(label, Some(icon)).mount(doc, content));
		let sourced = Cell::new(false);
		Rc::new(move |doc, step, _| {
			advance(doc, &nodes, step, 5);
			if step >= 2 && !sourced.replace(true) {
				let row = ThinkingStepSources::mount(doc, nodes[0]);
				for (index, name) in ["react.dev", "developer.mozilla.org", "w3.org"]
					.into_iter()
					.enumerate()
				{
					ThinkingStepSource::new(name)
						.delay(Duration::from_millis(50) * index as u32)
						.mount(doc, row);
				}
			}
		})
	});
}

/// 每个字符的间隔(ms)。
const TYPE_MS: f64 = 20.0;

const TEXTS: [(&str, &str); 6] = [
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

/// 逐字出现的一段说明。
struct Typed {
	node:    NodeId,
	text:    &'static str,
	length:  Cell<usize>,
	typing:  Cell<bool>,
	running: Cell<bool>,
}

fn type_next(doc: &mut Document, typed: Rc<Typed>) {
	let node = typed.node;
	doc.after_for(node, TYPE_MS, move |doc| {
		let length = typed.length.get();
		if !typed.typing.get() || length >= typed.text.len() {
			typed.running.set(false);
			return;
		}
		typed.length.set(length + 1);
		doc.set_text(typed.node, &typed.text[..length + 1]);
		type_next(doc, typed);
	});
}

fn streaming_text(doc: &mut Document, parent: NodeId, _props: &Value) {
	const TIMES: [f64; 7] = [400.0, 6000.0, 12000.0, 18000.0, 24000.0, 30000.0, 32000.0];
	playback(doc, parent, &TIMES, |doc, slot| {
		let header = ThinkingStepsHeader::new().title("Reasoning");
		let (.., content) = steps(doc, slot, ThinkingSteps::new(), header);
		let items = TEXTS.map(|(label, text)| {
			let step = pending(label, None).mount(doc, content);
			let node = container(doc, thinking_steps::column(doc, step), "");
			let typed = Typed {
				node,
				text,
				length: Cell::new(0),
				typing: Cell::new(false),
				running: Cell::new(false),
			};
			(step, Rc::new(typed))
		});
		let nodes = items.each_ref().map(|item| item.0);
		Rc::new(move |doc, step, playing| {
			advance(doc, &nodes, step, TIMES.len());
			for (index, (_, typed)) in items.iter().enumerate() {
				let status = status(index, step, TIMES.len());
				typed.typing.set(status == ThinkingStepStatus::Active && playing);
				if status == ThinkingStepStatus::Complete {
					doc.set_text(typed.node, typed.text);
				} else if typed.typing.get() && !typed.running.replace(true) {
					type_next(doc, typed.clone());
				}
			}
		})
	});
}

fn with_images(doc: &mut Document, parent: NodeId, _props: &Value) {
	playback(doc, parent, &[400.0, 1800.0, 3400.0, 5000.0, 6000.0], |doc, slot| {
		let header = ThinkingStepsHeader::new().title("Vision agent");
		let (.., content) = steps(doc, slot, ThinkingSteps::new(), header);
		let nodes = [
			("Opened the dashboard", EXTERNAL),
			("Captured the page", PICTURE),
			("Inspected the chart", SEARCH),
			("Reported the finding", CHECK),
		]
		.map(|(label, icon)| pending(label, Some(icon)).mount(doc, content));
		screenshot("The weekly chart drops its last label.").mount(doc, nodes[1]);
		Rc::new(move |doc, step, _| advance(doc, &nodes, step, 5))
	});
}

fn full_example(doc: &mut Document, parent: NodeId, _props: &Value) {
	const TIMES: [f64; 7] = [400.0, 1600.0, 2800.0, 3800.0, 5000.0, 6200.0, 7200.0];
	playback(doc, parent, &TIMES, |doc, slot| {
		let header = ThinkingStepsHeader::new().title("Research agent");
		let (_, header, content) = steps(doc, slot, ThinkingSteps::new(), header);
		let search = pending("Searched for prior work", Some(SEARCH)).mount(doc, content);
		let row = ThinkingStepSources::mount(doc, search);
		ThinkingStepSource::new("arxiv.org").mount(doc, row);
		ThinkingStepSource::new("nngroup.com")
			.color(BadgeColor::Blue)
			.delay(Duration::from_millis(50))
			.mount(doc, row);
		ThinkingStepSource::new("web.dev")
			.color(BadgeColor::Violet)
			.delay(Duration::from_millis(100))
			.mount(doc, row);
		let read = pending("Read the two closest papers", Some(PAGE)).mount(doc, content);
		ThinkingStepDetails::new("Opened 2 files")
			.details(["Read motion-perception.pdf", "Read response-times.pdf"])
			.mount(doc, read);
		let compare = pending("Compared the findings", Some(CHECK))
			.description("Both agree that feedback under 100ms feels immediate.")
			.mount(doc, content);
		let checked = pending("Checked the product", Some(PICTURE)).mount(doc, content);
		screenshot("Current dashboard").mount(doc, checked);
		let draft = pending("Drafted the summary", Some(PENCIL)).mount(doc, content);
		let done = pending("Done", Some(CHECK)).last(true).mount(doc, content);
		let nodes = [search, read, compare, checked, draft, done];
		Rc::new(move |doc, step, _| {
			advance(doc, &nodes, step, TIMES.len());
			thinking_steps::set_last(doc, done, true);
			thinking_steps::set_meta(doc, header, (step >= TIMES.len()).then_some("6 steps"));
		})
	});
}

/// 思考过程示例的时长。
const THINK_MS: f64 = 2400.0;

fn reasoning(doc: &mut Document, slot: NodeId) {
	let column = container(
		doc,
		slot,
		"display: flex; flex-direction: column; align-items: flex-start",
	);
	let root = ThinkingSteps::new().running(true).mount(doc, column);
	let header = ThinkingStepsHeader::new().mount(doc, root);
	ThinkingStepsContent::new()
		.text(
			"The user wants the shortest path to a working build. The lockfile is already committed, \
			 so installing with it frozen avoids surprises, and the typecheck is the fastest signal \
			 that nothing is broken.",
		)
		.mount(doc, root);
	let replay = Button::new("Think again")
		.variant(ButtonVariant::Ghost)
		.size(ButtonSize::Compact)
		.disabled(true)
		.on_click(move |doc| {
			doc.remove(column);
			reasoning(doc, slot);
		})
		.mount(doc, column);
	doc.after_for(column, THINK_MS, move |doc| {
		thinking_steps::set_running(doc, root, false);
		thinking_steps::set_title(doc, header, "Thought");
		thinking_steps::set_meta(doc, header, Some("12s"));
		button::set_disabled(doc, replay, false);
	});
}

fn trace(doc: &mut Document, parent: NodeId, _props: &Value) {
	let column = container(
		doc,
		parent,
		"display: flex; flex-direction: column; gap: 16px; width: 320px; max-width: 100%",
	);
	let slot = container(doc, column, "display: flex; flex-direction: column");
	reasoning(doc, slot);

	let header = ThinkingStepsHeader::new().title("Worked").meta("3 steps");
	let (.., content) = steps(doc, column, ThinkingSteps::new(), header);
	ThinkingStep::new("Installed dependencies").meta("0.4s").mount(doc, content);
	ThinkingStep::new("Opened the build guide")
		.href("https://vite.dev/guide/build")
		.mount(doc, content);
	ThinkingStep::new("Typecheck failed")
		.description("Two errors in src/theme.ts.")
		.status(ThinkingStepStatus::Error)
		.last(true)
		.mount(doc, content);

	let header = ThinkingStepsHeader::new().title("Plan").meta("1 of 3 done");
	let (.., content) = steps(doc, column, ThinkingSteps::new(), header);
	ThinkingStep::new("Reproduce the errors").mount(doc, content);
	ThinkingStep::new("Fix the theme types")
		.status(ThinkingStepStatus::Active)
		.mount(doc, content);
	ThinkingStep::new("Run the tests")
		.status(ThinkingStepStatus::Upcoming)
		.last(true)
		.mount(doc, content);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let flag = |key: &str, default: bool| props.get(key).and_then(Value::as_bool).unwrap_or(default);
	let meta = props.get("meta").and_then(Value::as_str).unwrap_or("12s");
	let status = props
		.get("status")
		.and_then(Value::as_str)
		.and_then(ThinkingStepStatus::parse)
		.unwrap_or_default();
	let mut root = ThinkingSteps::new();
	if flag("running", false) {
		root = root.running(true);
	}
	let mut header = ThinkingStepsHeader::new();
	if !meta.is_empty() {
		header = header.meta(meta);
	}
	let (.., content) = steps(doc, parent, root, header);
	let show_icon = flag("showIcon", true);
	ThinkingStep::new("Searched the web")
		.icon(SEARCH)
		.show_icon(show_icon)
		.mount(doc, content);
	ThinkingStep::new("Read 3 pages")
		.icon(PAGE)
		.show_icon(show_icon)
		.mount(doc, content);
	let label = if status == ThinkingStepStatus::Error { "Writing failed" } else { "Wrote the answer" };
	ThinkingStep::new(label)
		.icon(CHECK)
		.show_icon(show_icon)
		.status(status)
		.last(true)
		.mount(doc, content);
}
