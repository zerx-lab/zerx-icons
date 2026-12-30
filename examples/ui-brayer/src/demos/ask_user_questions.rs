use std::{cell::Cell, rc::Rc};

use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{
	AskUserAnswers, AskUserChipPosition, AskUserLayout, AskUserOption, AskUserQuestion,
	AskUserQuestions, Button, ButtonSize, ButtonVariant, ask_user_questions,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "ask-user-questions",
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

/// 带底部“重放”的框:重放时整块重建,受控状态一并清空。
fn replay(doc: &mut Document, parent: NodeId, height: u32, build: fn(&mut Document, NodeId)) {
	let frame = doc.create(Tag::Div);
	doc.set_style(
		frame,
		&format!(
			"display: flex; flex-direction: column; gap: 12px; width: 520px; max-width: 100%; min-height: {height}px"
		),
	);
	doc.append(parent, frame);
	let content = doc.create(Tag::Div);
	doc.set_style(content, "display: flex; flex-direction: column; gap: 12px");
	doc.append(frame, content);
	build(doc, content);
	let bar = doc.create(Tag::Div);
	doc.set_style(bar, "margin-top: auto");
	doc.append(frame, bar);
	Button::new("Replay")
		.variant(ButtonVariant::Ghost)
		.size(ButtonSize::Compact)
		.on_click(move |doc| {
			for child in doc.children(content).to_vec() {
				doc.remove(child);
			}
			build(doc, content);
		})
		.mount(doc, bar);
}

/// 标题加描述的选项。
fn described(options: &[(&str, &str)]) -> impl Iterator<Item = AskUserOption> {
	options
		.iter()
		.map(|&(title, description)| AskUserOption::new(title).description(description))
}

fn titled(titles: &[&str]) -> impl Iterator<Item = AskUserOption> {
	titles.iter().map(|&title| AskUserOption::new(title))
}

fn multiple_questions(doc: &mut Document, parent: NodeId, _props: &Value) {
	replay(doc, parent, 500, |doc, parent| {
		AskUserQuestions::new([
			AskUserQuestion::new("What is your role?").options(described(&[
				("Designer", "Interfaces and flows"),
				("Engineer", "Code and systems"),
				("Product manager", "Scope and priorities"),
				("Founder", "A bit of everything"),
			])),
			AskUserQuestion::new("Which tool do you use most?").options(described(&[
				("Design canvas", "Layouts and prototypes"),
				("Code editor", "Components and logic"),
				("Issue tracker", "Plans and status"),
				("Documents", "Specs and notes"),
			])),
			AskUserQuestion::new("How big is your team?").options(described(&[
				("Just me", "Working solo"),
				("2 to 5", "A small group"),
				("6 to 20", "A few squads"),
				("More than 20", "Several teams"),
			])),
			AskUserQuestion::new("How long have you been doing this?").options(described(&[
				("Under a year", "Still learning the ropes"),
				("1 to 3 years", "Finding a rhythm"),
				("4 to 10 years", "Well practiced"),
				("Over 10 years", "Seen a few cycles"),
			])),
		])
		.mount(doc, parent);
	});
}

fn multi_select(doc: &mut Document, parent: NodeId, _props: &Value) {
	replay(doc, parent, 500, |doc, parent| {
		AskUserQuestions::new([
			AskUserQuestion::new("Which features matter most?")
				.multi_select(true)
				.next_label("Continue")
				.options(described(&[
					("Dark mode", "Follows the system"),
					("Keyboard shortcuts", "Every action reachable"),
					("Offline support", "Works without a network"),
					("Sharing", "Invite by link"),
				])),
			AskUserQuestion::new("Which platforms should it run on?")
				.multi_select(true)
				.options(described(&[
					("Web", "Any modern browser"),
					("macOS", "Native window"),
					("Windows", "Native window"),
					("Mobile", "iOS and Android"),
				])),
			AskUserQuestion::new("Which integrations do you need?")
				.multi_select(true)
				.options(described(&[
					("Chat", "Post updates to a channel"),
					("Calendar", "Sync due dates"),
					("Source control", "Link commits to tasks"),
					("Cloud storage", "Attach files"),
					("Email", "Daily digest"),
				])),
		])
		.mount(doc, parent);
	});
}

fn with_other(doc: &mut Document, parent: NodeId, _props: &Value) {
	replay(doc, parent, 500, |doc, parent| {
		AskUserQuestions::new([
			AskUserQuestion::new("What is blocking you right now?")
				.allow_other(true)
				.options(titled(&["Unclear requirements", "Waiting on review", "Flaky tests"])),
			AskUserQuestion::new("What should improve first?")
				.allow_other(true)
				.options(titled(&["Build speed", "Documentation", "Release process"])),
			AskUserQuestion::new("What would make this week easier?")
				.allow_other(true)
				.other_placeholder("Anything else?")
				.options(titled(&["Fewer meetings", "A clearer plan", "Another pair of hands"])),
		])
		.mount(doc, parent);
	});
}

fn free_text(doc: &mut Document, parent: NodeId, _props: &Value) {
	replay(doc, parent, 500, |doc, parent| {
		AskUserQuestions::new([
			AskUserQuestion::new("Name your workspace")
				.free_text(true)
				.free_text_multiline(false)
				.free_text_placeholder("Acme design"),
			AskUserQuestion::new("What do you want to build?").free_text(true),
			AskUserQuestion::new("Anything else we should know?")
				.free_text(true)
				.skippable(false)
				.next_label("Finish"),
		])
		.mount(doc, parent);
	});
}

/// 同 `^[^@\s]+@[^@\s]+\.[^@\s]+$`。
fn is_email(value: &str) -> bool {
	!value.chars().any(char::is_whitespace)
		&& value.split_once('@').is_some_and(|(name, host)| {
			!name.is_empty()
				&& !host.contains('@')
				&& host.char_indices().any(|(at, c)| c == '.' && at > 0 && at + 1 < host.len())
		})
}

fn free_text_validation(doc: &mut Document, parent: NodeId, _props: &Value) {
	replay(doc, parent, 500, |doc, parent| {
		AskUserQuestions::new([AskUserQuestion::new("Where should we send the report?")
			.free_text(true)
			.free_text_multiline(false)
			.free_text_placeholder("you@example.com")
			.free_text_validate(|value| {
				(!is_email(value)).then(|| "Enter a valid email address.".to_owned())
			})])
		.mount(doc, parent);
	});
}

fn skippable(doc: &mut Document, parent: NodeId, _props: &Value) {
	replay(doc, parent, 500, |doc, parent| {
		AskUserQuestions::new([
			AskUserQuestion::new("How long have you used the app?").options(titled(&[
				"Less than a week",
				"A few months",
				"More than a year",
			])),
			AskUserQuestion::new("How often do you open it?").options(titled(&[
				"Every day",
				"A few times a week",
				"Rarely",
			])),
			AskUserQuestion::new("Would you recommend it?").options(titled(&[
				"Yes, already have",
				"Probably",
				"Not yet",
			])),
		])
		.mount(doc, parent);
	});
}

fn chip_left(doc: &mut Document, parent: NodeId, _props: &Value) {
	replay(doc, parent, 540, |doc, parent| {
		let question =
			|title| AskUserQuestion::new(title).chip_position(AskUserChipPosition::Left);
		AskUserQuestions::new([
			question("Pick a plan").options(described(&[
				("Free", "For side projects"),
				("Team", "Shared workspaces"),
				("Business", "Controls and audit"),
			])),
			question("How should we bill you?")
				.layout(AskUserLayout::Stacked)
				.options(described(&[
					("Monthly", "Cancel at any time, billed on the day you signed up."),
					("Yearly", "Two months free, billed once with a single invoice."),
				])),
			question("Which add-ons do you want?")
				.multi_select(true)
				.options(titled(&["Priority support", "Single sign-on", "Extra storage"])),
			question("How did you hear about us?")
				.allow_other(true)
				.options(titled(&["A colleague", "Search", "A conference"])),
			question("Accept the terms?")
				.skippable(false)
				.options(titled(&["I accept", "I need to read them first"])),
		])
		.mount(doc, parent);
	});
}

fn stacked(doc: &mut Document, parent: NodeId, _props: &Value) {
	replay(doc, parent, 580, |doc, parent| {
		let question = |title| AskUserQuestion::new(title).layout(AskUserLayout::Stacked);
		AskUserQuestions::new([
			question("Where should new tasks go?").options(described(&[
				(
					"Inbox",
					"Everything lands in one place and you sort it into projects when you have a quiet moment.",
				),
				(
					"Current project",
					"Tasks join whatever you are looking at, so capturing never pulls you out of context.",
				),
				("Ask every time", "A small picker appears on save."),
			])),
			question("When should we notify you?")
				.multi_select(true)
				.options(described(&[
					("Mentions", "Someone writes your name in a comment or a description."),
					("Assignments", "A task is given to you or taken away."),
					("Due dates", "The morning a task is due, in your time zone."),
				])),
			question("Which view opens first?")
				.allow_other(true)
				.options(described(&[
					("List", "Dense rows, good for triage."),
					("Board", "Columns by status, good for planning."),
				])),
			question("Ready to create the workspace?")
				.multi_select(true)
				.next_label("Create workspace")
				.skippable(false)
				.options(described(&[
					("Create it", "You can change every answer later in settings."),
					("Not yet", "Keep the draft and come back to it."),
				])),
		])
		.mount(doc, parent);
	});
}

fn controlled(doc: &mut Document, parent: NodeId, _props: &Value) {
	replay(doc, parent, 500, |doc, parent| {
		let option = |id, title| AskUserOption::new(title).id(id);
		let host = doc.create(Tag::Div);
		doc.append(parent, host);
		let status = doc.create(Tag::P);
		doc.set_style(status, "margin: 0; font-size: 12px; color: var(--zx-muted-foreground)");
		doc.append(parent, status);

		// 下标和答案放在卡片外面。
		let index = Rc::new(Cell::new(0));
		let answered = Rc::new(Cell::new(0));
		let report = {
			let (index, answered) = (index.clone(), answered.clone());
			Rc::new(move |doc: &mut Document| {
				let text = format!("Question {} shown, {} answered", index.get() + 1, answered.get());
				doc.set_text(status, &text);
			})
		};
		let card = Rc::new(Cell::new(None));
		let go = {
			let (card, index, report) = (card.clone(), index.clone(), report.clone());
			Rc::new(move |doc: &mut Document, next: usize| {
				index.set(next);
				if let Some(node) = card.get() {
					ask_user_questions::set_current_index(doc, node, next);
				}
				report(doc);
			})
		};
		let node = AskUserQuestions::new([
			AskUserQuestion::new("Which theme do you prefer?")
				.id("theme")
				.option(option("light", "Light"))
				.option(option("dark", "Dark")),
			AskUserQuestion::new("How dense should lists be?")
				.id("density")
				.option(option("default", "Comfortable"))
				.option(option("compact", "Compact")),
			AskUserQuestion::new("Where do you want to start?")
				.id("start")
				.option(option("blank", "Blank project"))
				.option(option("template", "Template")),
		])
		.current_index(0)
		.answers(AskUserAnswers::new())
		.on_current_index_change({
			let go = go.clone();
			move |doc, next| go(doc, next)
		})
		.on_answers_change({
			let (card, answered, report) = (card.clone(), answered.clone(), report.clone());
			move |doc, answers| {
				answered.set(answers.values().filter(|answer| !answer.skipped).count());
				if let Some(node) = card.get() {
					ask_user_questions::set_answers(doc, node, answers.clone());
				}
				report(doc);
			}
		})
		.on_complete(move |doc, _| go(doc, 0))
		.mount(doc, host);
		card.set(Some(node));
		report(doc);
	});
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |key: &str| props.get(key).and_then(Value::as_str).unwrap_or("");
	let on = |key: &str, default| props.get(key).and_then(Value::as_bool).unwrap_or(default);
	let content = [
		("What should we focus on next?", [
			("Performance", "Faster loads"),
			("Accessibility", "Keyboard and screen readers"),
			("Polish", "Small rough edges"),
		]),
		("Who is it for?", [
			("New users", "First run"),
			("Daily users", "Speed matters"),
			("Admins", "Control and audit"),
		]),
		("When do you need it?", [
			("This week", "Urgent"),
			("This month", "Planned"),
			("No rush", "Whenever it is ready"),
		]),
	];
	let count = text("count").parse().unwrap_or(3);
	let questions = content.into_iter().take(count).map(|(title, options)| {
		AskUserQuestion::new(title)
			.options(described(&options))
			.layout(AskUserLayout::parse(text("layout")).unwrap_or_default())
			.chip_position(AskUserChipPosition::parse(text("chipPosition")).unwrap_or_default())
			.multi_select(on("multiSelect", false))
			.allow_other(on("allowOther", false))
			.free_text(text("type") == "freeText")
			.free_text_multiline(on("freeTextMultiline", true))
			.skippable(on("skippable", true))
	});
	let frame = doc.create(Tag::Div);
	doc.set_style(frame, "width: 520px; max-width: 100%");
	doc.append(parent, frame);
	AskUserQuestions::new(questions).mount(doc, frame);
}
