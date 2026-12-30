//! `components/ask-user-questions/craft.md` 的行为。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Document, ElementState, Key, Modifiers, NodeId};
use field_stage::App;
use zerx_ui_brayer::{
	AskUserAnswers, AskUserOption, AskUserQuestion, AskUserQuestions, ask_user_questions,
};

fn primary() -> Modifiers {
	Modifiers { primary: true, ..Modifiers::default() }
}

fn choice(title: &str, options: &[&str]) -> AskUserQuestion {
	AskUserQuestion::new(title).options(options.iter().map(|&o| AskUserOption::new(o)))
}

fn three() -> [AskUserQuestion; 3] {
	[
		choice("First", &["Alpha", "Beta", "Gamma"]),
		choice("Second", &["Delta", "Epsilon"]),
		choice("Third", &["Zeta", "Eta"]),
	]
}

#[derive(Default)]
struct Log {
	completed: Vec<AskUserAnswers>,
	skipped:   Vec<(String, usize)>,
	latest:    AskUserAnswers,
}

fn mount(app: &mut App, card: AskUserQuestions) -> (NodeId, Rc<RefCell<Log>>) {
	let log = Rc::new(RefCell::new(Log::default()));
	let host = app.host();
	let (done, skip, change) = (log.clone(), log.clone(), log.clone());
	let root = card
		.on_complete(move |_, answers| done.borrow_mut().completed.push(answers.clone()))
		.on_skip(move |_, id, index| skip.borrow_mut().skipped.push((id.to_owned(), index)))
		.on_answers_change(move |_, answers| change.borrow_mut().latest.clone_from(answers))
		.mount(&mut app.doc, host);
	app.settle();
	(root, log)
}

fn text(app: &App, node: NodeId) -> String {
	app.doc.text_content(node)
}

fn counter(app: &App, root: NodeId) -> String {
	let node = app.one(root, "[data-part='counter']");
	text(app, node)
}

fn rows(app: &App, root: NodeId) -> Vec<NodeId> {
	app.all(root, "[data-part='item']")
}

fn row(app: &App, root: NodeId, title: &str) -> NodeId {
	rows(app, root)
		.into_iter()
		.find(|&n| text(app, n).contains(title))
		.unwrap_or_else(|| panic!("no row {title}"))
}

/// 在场(不算退场中)的页脚按钮。
fn button(app: &App, root: NodeId, label: &str) -> Option<NodeId> {
	app.all(root, "[data-part='action']:not(.zx-layout-leaving) > button")
		.into_iter()
		.find(|&n| text(app, n).contains(label))
}

fn click_row(app: &mut App, root: NodeId, title: &str) {
	let node = row(app, root, title);
	app.click(node);
	app.settle();
}

fn click_button(app: &mut App, root: NodeId, label: &str) {
	let node = button(app, root, label).unwrap_or_else(|| panic!("no button {label}"));
	app.click(node);
	app.settle();
}

fn press(app: &mut App, key: Key) {
	app.key(key);
	app.settle();
}

fn focused_text(app: &App) -> String {
	app.doc.focused().map_or_else(String::new, |n| text(app, n))
}

fn ring_on(app: &App, root: NodeId) -> bool {
	app.attr(app.one(root, ".zx-ring"), "data-state").as_deref() == Some("on")
}

fn checked(app: &App, root: NodeId, title: &str) -> bool {
	app.attr(row(app, root, title), "aria-checked").as_deref() == Some("true")
}

fn field(app: &App, root: NodeId) -> NodeId {
	app.one(root, "[data-part='field']")
}

#[test]
fn single_choice_advances_and_completes() {
	let mut app = App::new();
	let (root, log) = mount(&mut app, AskUserQuestions::new(three()));
	assert_eq!(counter(&app, root), "Question 1 of 3");

	click_row(&mut app, root, "Beta");
	assert_eq!(counter(&app, root), "Question 2 of 3");
	click_button(&mut app, root, "Back");
	assert!(checked(&app, root, "Beta"), "返回后答案回显");

	click_row(&mut app, root, "Gamma");
	click_row(&mut app, root, "Delta");
	click_row(&mut app, root, "Eta");
	assert_eq!(counter(&app, root), "Question 3 of 3", "末题之后停在末题");
	let log = log.borrow();
	assert_eq!(log.completed.len(), 1);
	let answers = &log.completed[0];
	assert_eq!(answers["q-0"].selected_ids, ["o-2"]);
	assert_eq!(answers["q-1"].selected_ids, ["o-0"]);
	assert_eq!(answers["q-2"].selected_ids, ["o-1"]);
}

#[test]
fn skip_keeps_the_answer_and_reports() {
	let mut app = App::new();
	let (root, log) = mount(&mut app, AskUserQuestions::new(three()));
	click_row(&mut app, root, "Alpha");
	click_button(&mut app, root, "Back");
	click_button(&mut app, root, "Skip");
	assert_eq!(counter(&app, root), "Question 2 of 3");
	let log = log.borrow();
	assert_eq!(log.skipped, [("q-0".to_owned(), 0)]);
	assert!(log.latest["q-0"].skipped);
	assert_eq!(log.latest["q-0"].selected_ids, ["o-0"]);
}

#[test]
fn footer_follows_the_question() {
	let mut app = App::new();
	let questions = [
		choice("First", &["Alpha"]),
		choice("Second", &["Delta"]).skippable(false).multi_select(true),
		choice("Third", &["Zeta"]).multi_select(true),
	];
	let (root, _) = mount(&mut app, AskUserQuestions::new(questions));
	assert!(button(&app, root, "Back").is_none(), "首题没有 Back");
	assert!(button(&app, root, "Continue").is_none(), "单选没有提交按钮");
	assert!(button(&app, root, "Skip").is_some());

	click_row(&mut app, root, "Alpha");
	assert!(button(&app, root, "Back").is_some());
	assert!(button(&app, root, "Skip").is_none(), "不可跳");
	let submit = button(&app, root, "Continue").expect("多选有提交按钮");
	assert!(app.attr(submit, "disabled").is_some(), "没有选中时禁用");

	click_row(&mut app, root, "Delta");
	let submit = button(&app, root, "Continue").unwrap();
	assert!(app.attr(submit, "disabled").is_none());
	click_button(&mut app, root, "Continue");
	assert!(button(&app, root, "Finish").is_some(), "末题默认 Finish");
	assert_eq!(app.all(root, "[data-part='action']").len(), 3, "退场播完后不留旧按钮");

	let mut app = App::new();
	let (root, _) = mount(&mut app, AskUserQuestions::new([choice("Only", &["Alpha"])]));
	let footer = app.one(root, "[data-part='footer']");
	assert_eq!(app.height(footer), 0.0, "单题单选没有页脚");
}

#[test]
fn button_returning_during_its_exit_is_reused() {
	let mut app = App::new();
	let (root, _) = mount(&mut app, AskUserQuestions::new(three()));
	click_row(&mut app, root, "Alpha");
	let back = button(&app, root, "Back").unwrap();
	app.click(back);
	// Back 还在退场时就回到第二题。
	let node = row(&app, root, "Beta");
	app.click(node);
	app.settle();
	assert_eq!(counter(&app, root), "Question 2 of 3");
	assert_eq!(app.all(root, "[data-part='action']").len(), 2, "Back 与 Skip 各一个");
	assert!(button(&app, root, "Back").is_some());
}

#[test]
fn multi_select_toggles_and_submits_by_chord() {
	let mut app = App::new();
	let questions = [
		choice("First", &["Alpha", "Beta", "Gamma"]).multi_select(true),
		choice("Second", &["Delta"]),
	];
	let (root, log) = mount(&mut app, AskUserQuestions::new(questions));
	click_row(&mut app, root, "Alpha");
	click_row(&mut app, root, "Beta");
	click_row(&mut app, root, "Alpha");
	assert!(!checked(&app, root, "Alpha") && checked(&app, root, "Beta"));
	assert_eq!(counter(&app, root), "Question 1 of 2", "多选停在本题");

	app.key_with(Key::Enter, primary());
	app.settle();
	assert_eq!(counter(&app, root), "Question 2 of 2");
	assert_eq!(log.borrow().latest["q-0"].selected_ids, ["o-1"]);
}

#[test]
fn chord_without_an_answer_does_nothing() {
	let mut app = App::new();
	let questions = [choice("First", &["Alpha"]).multi_select(true), choice("Second", &["Delta"])];
	let (root, log) = mount(&mut app, AskUserQuestions::new(questions));
	press(&mut app, Key::Tab);
	app.key_with(Key::Enter, primary());
	app.settle();
	assert_eq!(counter(&app, root), "Question 1 of 2");
	assert!(!checked(&app, root, "Alpha"), "组合键不能顺带切换聚焦的行");
	assert!(log.borrow().latest.is_empty());
}

#[test]
fn keyboard_moves_selects_and_keeps_focus_across_questions() {
	let mut app = App::new();
	let (root, _) = mount(&mut app, AskUserQuestions::new(three()));
	press(&mut app, Key::Tab);
	assert!(focused_text(&app).contains("Alpha"));
	assert!(ring_on(&app, root));
	press(&mut app, Key::Up);
	assert!(focused_text(&app).contains("Gamma"), "首尾循环");
	press(&mut app, Key::Home);
	press(&mut app, Key::Down);
	assert!(focused_text(&app).contains("Beta"));

	press(&mut app, Key::Space);
	assert_eq!(counter(&app, root), "Question 2 of 3");
	assert!(focused_text(&app).contains("Delta"), "键盘换题焦点落到首行");
	assert!(ring_on(&app, root));

	press(&mut app, Key::Right);
	assert_eq!(counter(&app, root), "Question 3 of 3", "→ 跳过");
	press(&mut app, Key::Left);
	assert_eq!(counter(&app, root), "Question 2 of 3", "← 上一题");
	assert!(focused_text(&app).contains("Delta"));
	press(&mut app, Key::Enter);
	assert_eq!(counter(&app, root), "Question 3 of 3", "Enter 只选一次");
}

#[test]
fn group_has_one_tab_stop_on_the_first_selected_row() {
	let mut app = App::new();
	let questions = [choice("First", &["Alpha", "Beta", "Gamma"]).multi_select(true)];
	let (root, _) = mount(&mut app, AskUserQuestions::new(questions));
	let stops = |app: &App| -> Vec<String> {
		rows(app, root).into_iter().map(|n| app.attr(n, "tabindex").unwrap()).collect()
	};
	assert_eq!(stops(&app), ["0", "-1", "-1"]);
	click_row(&mut app, root, "Gamma");
	click_row(&mut app, root, "Beta");
	assert_eq!(stops(&app), ["-1", "0", "-1"]);
}

#[test]
fn pointer_neither_shows_the_ring_nor_restores_focus() {
	let mut app = App::new();
	let (root, _) = mount(&mut app, AskUserQuestions::new(three()));
	click_row(&mut app, root, "Alpha");
	assert!(!ring_on(&app, root));
	assert!(app.doc.focused().is_none(), "鼠标换题不把焦点放回来");
}

#[test]
fn digits_choose_options_and_reach_the_write_in_row() {
	let mut app = App::new();
	let questions = [
		choice("First", &["Alpha", "Beta"]),
		choice("Second", &["Delta", "Epsilon"]).allow_other(true),
	];
	let (root, log) = mount(&mut app, AskUserQuestions::new(questions));
	app.key_with(Key::Char('2'), primary());
	app.settle();
	assert_eq!(counter(&app, root), "Question 1 of 2", "带修饰键的数字不算");
	press(&mut app, Key::Char('2'));
	assert_eq!(counter(&app, root), "Question 2 of 2");
	assert_eq!(log.borrow().latest["q-0"].selected_ids, ["o-1"]);

	press(&mut app, Key::Char('3'));
	let area = field(&app, root);
	assert_eq!(app.doc.focused(), Some(area));
	press(&mut app, Key::Char('1'));
	assert!(!checked(&app, root, "Delta"), "文本框里的数字是打字");
	assert!(log.borrow().completed.is_empty());
}

#[test]
fn digits_reach_only_one_instance() {
	let mut app = App::new();
	let (first, _) = mount(&mut app, AskUserQuestions::new(three()));
	let (second, _) = mount(&mut app, AskUserQuestions::new(three()));
	press(&mut app, Key::Char('1'));
	assert_eq!(counter(&app, first), "Question 1 of 3", "焦点在外时归最后挂载的");
	assert_eq!(counter(&app, second), "Question 2 of 3");

	let node = row(&app, first, "Alpha");
	app.doc.focus(node);
	press(&mut app, Key::Char('2'));
	assert_eq!(counter(&app, first), "Question 2 of 3", "含焦点的实例优先");
	assert_eq!(counter(&app, second), "Question 2 of 3");
}

#[test]
fn write_in_row_excludes_options_and_submits_on_enter() {
	let mut app = App::new();
	let questions =
		[choice("First", &["Alpha", "Beta"]).allow_other(true), choice("Second", &["Delta"])];
	let (root, log) = mount(&mut app, AskUserQuestions::new(questions));
	click_row(&mut app, root, "Alpha");
	click_button(&mut app, root, "Back");

	let area = field(&app, root);
	app.click(area);
	app.type_text("own words");
	app.settle();
	assert!(!checked(&app, root, "Alpha"), "有字后取消已选选项");
	let other = app.one(root, "[data-other]");
	assert!(app.attr(other, "data-selected").is_some());
	assert!(app.attr(other, "data-multiline").is_none());

	app.key_with(Key::Enter, Modifiers { shift: true, ..Modifiers::default() });
	app.type_text("more");
	app.settle();
	assert_eq!(app.doc.input_value(area), "own words\nmore");
	assert!(app.attr(other, "data-multiline").is_some(), "两行后顶对齐");

	// 光标在末尾:↑ 只移动光标;光标回到最末尾后 ↓ 才离开,绕回首行。
	press(&mut app, Key::Up);
	assert_eq!(app.doc.focused(), Some(area));
	for _ in 0..3 {
		if app.doc.focused() == Some(area) {
			press(&mut app, Key::Down);
		}
	}
	assert!(focused_text(&app).contains("Alpha"), "{}", focused_text(&app));

	app.doc.focus(area);
	app.settle();
	press(&mut app, Key::Enter);
	assert_eq!(counter(&app, root), "Question 2 of 2");
	let log = log.borrow();
	assert_eq!(log.latest["q-0"].other_text.as_deref(), Some("own words\nmore"));
	assert!(log.latest["q-0"].selected_ids.is_empty());
}

#[test]
fn write_in_arrow_submits_and_ring_skips_the_row() {
	let mut app = App::new();
	let questions = [choice("First", &["Alpha"]).allow_other(true), choice("Second", &["Delta"])];
	let (root, _) = mount(&mut app, AskUserQuestions::new(questions));
	press(&mut app, Key::Tab);
	press(&mut app, Key::Down);
	assert_eq!(app.doc.focused(), Some(field(&app, root)));
	assert!(!ring_on(&app, root), "自定义行不画环");

	app.type_text("x");
	app.settle();
	let arrow = app.one(root, "[data-submit]");
	app.click(arrow);
	app.settle();
	assert_eq!(counter(&app, root), "Question 2 of 2");
}

#[test]
fn free_text_focuses_and_enter_depends_on_lines() {
	let mut app = App::new();
	let questions = [
		AskUserQuestion::new("Name").free_text(true).free_text_multiline(false),
		AskUserQuestion::new("Story").free_text(true),
	];
	let (root, log) = mount(&mut app, AskUserQuestions::new(questions));
	let area = field(&app, root);
	assert_eq!(app.doc.focused(), Some(area), "题目出现时自动聚焦");
	press(&mut app, Key::Enter);
	assert_eq!(counter(&app, root), "Question 1 of 2", "空文字忽略");
	assert_eq!(app.doc.input_value(area), "", "单行不插换行");

	app.type_text("  Acme  ");
	press(&mut app, Key::Enter);
	assert_eq!(counter(&app, root), "Question 2 of 2");
	assert_eq!(log.borrow().latest["q-0"].other_text.as_deref(), Some("Acme"), "去首尾空白");

	let area = field(&app, root);
	assert_eq!(app.doc.focused(), Some(area));
	app.type_text("a");
	press(&mut app, Key::Enter);
	app.type_text("b");
	assert_eq!(app.doc.input_value(area), "a\nb");
	app.key_with(Key::Enter, primary());
	app.settle();
	assert_eq!(log.borrow().completed.len(), 1);
	assert_eq!(log.borrow().completed[0]["q-1"].other_text.as_deref(), Some("a\nb"));

	click_button(&mut app, root, "Back");
	assert_eq!(app.doc.input_value(field(&app, root)), "  Acme  ".trim());
}

#[test]
fn validation_blocks_until_the_text_changes() {
	let mut app = App::new();
	let questions = [AskUserQuestion::new("Mail")
		.free_text(true)
		.free_text_multiline(false)
		.free_text_validate(|v| (!v.contains('@')).then(|| "Bad address".to_owned()))];
	let (root, log) = mount(&mut app, AskUserQuestions::new(questions));
	let area = field(&app, root);
	app.type_text("nope");
	click_button(&mut app, root, "Finish");
	assert!(log.borrow().completed.is_empty());
	let alert = app.one(root, "[role='alert']");
	assert_eq!(text(&app, alert), "Bad address");
	assert_eq!(app.attr(area, "aria-invalid").as_deref(), Some("true"));
	assert_eq!(app.description(area), ["Bad address"]);

	app.doc.focus(area);
	app.settle();
	app.type_text("@");
	app.settle();
	assert!(app.all(root, "[role='alert']").is_empty(), "一改文字就清掉");
	assert!(app.attr(area, "aria-invalid").is_none());
	press(&mut app, Key::Enter);
	assert_eq!(log.borrow().completed.len(), 1);
}

#[test]
fn controlled_index_and_answers_wait_for_the_owner() {
	let mut app = App::new();
	let asked = Rc::new(RefCell::new(Vec::new()));
	let sink = asked.clone();
	let card = AskUserQuestions::new(three())
		.current_index(0)
		.answers(AskUserAnswers::new())
		.on_current_index_change(move |_: &mut Document, index| sink.borrow_mut().push(index));
	let (root, log) = mount(&mut app, card);
	click_row(&mut app, root, "Alpha");
	assert_eq!(*asked.borrow(), [1]);
	assert_eq!(counter(&app, root), "Question 1 of 3", "父级没接受就不换题");
	assert!(!checked(&app, root, "Alpha"));

	let answers = log.borrow().latest.clone();
	ask_user_questions::set_answers(&mut app.doc, root, answers);
	app.settle();
	assert!(checked(&app, root, "Alpha"));
	ask_user_questions::set_current_index(&mut app.doc, root, 9);
	app.settle();
	assert_eq!(counter(&app, root), "Question 3 of 3", "越界夹到末题");
}

#[test]
fn rapid_clicks_apply_to_the_shown_question() {
	let mut app = App::new();
	let (root, log) = mount(&mut app, AskUserQuestions::new(three()));
	for title in ["Alpha", "Delta", "Zeta"] {
		let node = row(&app, root, title);
		app.click(node);
	}
	app.settle();
	let log = log.borrow();
	assert_eq!(log.completed.len(), 1);
	assert_eq!(log.completed[0].len(), 3);
}

#[test]
fn highlight_follows_a_fast_sweep_and_marks_one_row() {
	let mut app = App::new();
	let (root, _) = mount(&mut app, AskUserQuestions::new(three()));
	for _ in 0..3 {
		for title in ["Alpha", "Gamma", "Beta"] {
			let node = row(&app, root, title);
			let (x, y) = app.center(node);
			app.move_to(x, y);
		}
	}
	app.settle();
	let lit = app.all(root, "[data-highlighted]");
	assert_eq!(lit, [row(&app, root, "Beta")]);
}

#[test]
fn rtl_mirrors_the_arrow_keys() {
	let mut app = App::new();
	let body = app.doc.body();
	app.doc.set_attr(body, "dir", "rtl");
	let (root, _) = mount(&mut app, AskUserQuestions::new(three()));
	press(&mut app, Key::Tab);
	press(&mut app, Key::Left);
	assert_eq!(counter(&app, root), "Question 2 of 3", "← 变为跳过");
	press(&mut app, Key::Right);
	assert_eq!(counter(&app, root), "Question 1 of 3", "→ 变为上一题");
}

#[test]
fn height_glides_unless_motion_is_reduced() {
	let questions = || {
		[
			choice("First", &["Alpha"]),
			choice("Second", &["Delta", "Epsilon", "Zeta", "Eta", "Theta"]),
		]
	};
	for reduced in [false, true] {
		let mut app = App::new();
		app.doc.reduced_motion = reduced;
		let (root, _) = mount(&mut app, AskUserQuestions::new(questions()));
		let before = app.height(root);
		let node = row(&app, root, "Alpha");
		app.click(node);
		app.frame(8.0);
		let during = app.height(root);
		app.run(800.0);
		let after = app.height(root);
		assert!(after > before + 100.0);
		if reduced {
			assert!((during - after).abs() < 1.0, "直接到位:{during} {after}");
		} else {
			assert!(during < after - 20.0, "逐渐长高:{before} {during} {after}");
		}
	}
}

#[test]
fn long_text_wraps_and_tenth_option_has_no_digit() {
	let mut app = App::new();
	let many: Vec<String> = (1..=10).map(|i| format!("Choice {i}")).collect();
	let questions = [
		AskUserQuestion::new("Many")
			.options(many.iter().map(|t| AskUserOption::new(t.clone())))
			.option(AskUserOption::new("Long").description("word ".repeat(40)))
			.multi_select(true),
	];
	let (root, _) = mount(&mut app, AskUserQuestions::new(questions));
	let all = rows(&app, root);
	assert!(app.height(all[10]) > app.height(all[0]) * 1.5, "长描述换行撑高行");
	let chip = app.one(all[10], "[data-part='slot']");
	assert_eq!(app.doc.rect(chip).raw().w, 28.0, "序号格不收缩");
	press(&mut app, Key::Char('9'));
	assert_eq!(app.attr(all[8], "aria-checked").as_deref(), Some("true"));
}

#[test]
fn roles_name_the_group_and_empty_is_announced() {
	let mut app = App::new();
	let (root, _) = mount(&mut app, AskUserQuestions::new(three()));
	let group = app.one(root, "[role='radiogroup']");
	let label = app.attr(group, "aria-labelledby").unwrap();
	let title = app.doc.get_element_by_id(&label).unwrap();
	assert_eq!(text(&app, title), "First");
	let node = row(&app, root, "Alpha");
	assert_eq!(app.attr(node, "role").as_deref(), Some("radio"));
	assert!(!app.doc.node(node).element_state.contains(ElementState::FOCUS));

	let mut app = App::new();
	let (root, _) = mount(&mut app, AskUserQuestions::new([]));
	assert_eq!(text(&app, root), "No questions.");
}
