//! ColorPicker 的行为测试,场景见 `components/color-picker/craft.md`。

mod field_stage;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, Modifiers, NodeId};
use field_stage::App;
use zerx_ui_brayer::{ColorFormat, ColorPicker, ColorPickerPopover, color_picker};

type Log = Rc<RefCell<Vec<String>>>;

fn stage(build: impl FnOnce(ColorPicker) -> ColorPicker) -> (App, NodeId, Log) {
	let mut app = App::new();
	let host = app.host();
	let log: Log = Rc::default();
	let sink = log.clone();
	let base = ColorPicker::new()
		.on_value_change(move |_, value, _| sink.borrow_mut().push(value.to_owned()));
	let root = build(base).mount(&mut app.doc, host);
	app.settle();
	(app, root, log)
}

fn drag(app: &mut App, from: (f32, f32), to: (f32, f32)) {
	app.down(from.0, from.1);
	app.move_to(to.0, to.1);
	app.up(to.0, to.1);
}

fn input(app: &App, root: NodeId, label: &str) -> NodeId {
	app.one(root, &format!("input[aria-label='{label}']"))
}

fn text(app: &App, root: NodeId, label: &str) -> String {
	app.doc.input_value(input(app, root, label)).to_owned()
}

fn retype(app: &mut App, root: NodeId, label: &str, value: &str) {
	let field = input(app, root, label);
	app.doc.focus(field);
	app.doc.select_input(field);
	app.type_text(value);
	app.key(Key::Enter);
	app.settle();
}

#[test]
fn square_drag_sets_saturation_and_value_and_keeps_the_hue() {
	let (mut app, root, log) = stage(|p| p.default_value("#00ff00"));
	let square = app.one(root, "[data-part='square']");
	let rect = app.doc.rect(square).raw();
	// 拖到左下角再拖回右上角:途中变黑变灰,色相不能丢。
	drag(&mut app, (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0), (rect.x - 40.0, rect.y + rect.h + 40.0));
	assert_eq!(log.borrow().last().map(String::as_str), Some("#000000"));
	drag(&mut app, (rect.x + 1.0, rect.y + rect.h - 1.0), (rect.x + rect.w + 40.0, rect.y - 40.0));
	assert_eq!(log.borrow().last().map(String::as_str), Some("#00ff00"));
}

#[test]
fn arrows_move_the_square_and_shift_takes_bigger_steps() {
	let (mut app, root, log) = stage(|p| p.default_value("#ff0000"));
	app.doc.focus(app.one(root, "[data-part='square']"));
	app.key_with(Key::Left, Modifiers { shift: true, ..Modifiers::default() });
	app.key(Key::Down);
	assert_eq!(*log.borrow(), ["#ff1919", "#fc1919"]);
}

#[test]
fn switching_format_rebuilds_the_fields_and_reports_the_same_color() {
	let (mut app, root, log) = stage(|p| p.default_value("#6B97FF"));
	app.click(app.one(root, "[data-part='format']"));
	app.settle();
	let rgb = app
		.all(app.doc.root(), "[role='menuitemradio']")
		.into_iter()
		.find(|&row| app.doc.text_content(row).contains("RGB"))
		.expect("RGB row");
	app.click(rgb);
	app.settle();
	assert_eq!(*log.borrow(), ["rgb(107, 151, 255)"]);
	assert_eq!(
		["Red", "Green", "Blue", "Alpha"].map(|label| text(&app, root, label)),
		["107", "151", "255", "100%"]
	);
}

#[test]
fn typed_channels_commit_clamped_and_alpha_shows_in_the_value() {
	let (mut app, root, log) = stage(|p| p.default_format(ColorFormat::Rgb));
	retype(&mut app, root, "Red", "999");
	retype(&mut app, root, "Alpha", "50");
	assert_eq!(log.borrow().last().map(String::as_str), Some("rgba(255, 151, 255, 0.5)"));
	assert_eq!(text(&app, root, "Red"), "255");
}

#[test]
fn hex_field_adds_the_hash_and_drops_nonsense() {
	let (mut app, root, log) = stage(|p| p.default_value("#112233"));
	let hex = input(&app, root, "Hex");
	retype(&mut app, root, "Hex", "red");
	assert!(log.borrow().is_empty());
	assert_eq!(app.doc.input_value(hex), "112233");
	retype(&mut app, root, "Hex", "f80");
	assert_eq!(*log.borrow(), ["#ff8800"]);
	assert_eq!(app.doc.input_value(hex), "FF8800");
}

#[test]
fn escape_drops_the_draft_without_reporting() {
	let (mut app, root, log) = stage(|p| p.default_value("#112233"));
	let hex = input(&app, root, "Hex");
	app.doc.focus(hex);
	app.doc.select_input(hex);
	app.type_text("abc");
	app.key(Key::Escape);
	app.settle();
	assert!(log.borrow().is_empty());
	assert_eq!(app.doc.input_value(hex), "112233");
}

#[test]
fn scrubbing_a_channel_changes_it_and_a_plain_press_edits() {
	let (mut app, root, log) = stage(|p| p.default_value("#808080").default_format(ColorFormat::Rgb));
	let red = input(&app, root, "Red");
	let rect = app.doc.rect(red).raw();
	let (x, y) = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
	drag(&mut app, (x, y), (x + 20.0, y));
	assert_eq!(text(&app, root, "Red"), "148");
	assert!(app.doc.focused() != Some(red));
	app.click(red);
	assert_eq!(app.doc.focused(), Some(red));
	assert_eq!(log.borrow().last().map(String::as_str), Some("rgb(148, 128, 128)"));
}

#[test]
fn an_oklch_hue_survives_zero_chroma() {
	let (mut app, root, _) = stage(|p| p.default_value("#6B97FF").default_format(ColorFormat::Oklch));
	retype(&mut app, root, "Hue", "120");
	retype(&mut app, root, "Chroma", "0");
	assert_eq!(text(&app, root, "Hue"), "120");
}

#[test]
fn swatches_mark_the_current_color_however_it_is_written() {
	let (mut app, root, log) =
		stage(|p| p.default_value("#000000").swatches(["rgb(255,255,255)", "rgba(0,0,0,0.5)"]));
	let cells = app.all(root, "[data-part='swatch']");
	app.click(cells[0]);
	app.settle();
	assert_eq!(*log.borrow(), ["#ffffff"]);
	let pressed: Vec<_> = cells.iter().map(|&cell| app.attr(cell, "aria-pressed")).collect();
	assert_eq!(pressed, [Some("true".to_owned()), Some("false".to_owned())]);
}

#[test]
fn a_controlled_value_echo_is_not_reparsed() {
	let (mut app, root, _) = stage(|p| p.default_value("#6B97FF").default_format(ColorFormat::Hsl));
	retype(&mut app, root, "Saturation", "0");
	let value = color_picker::value_of(&app.doc, root);
	color_picker::set_value(&mut app.doc, root, &value);
	app.settle();
	assert_eq!(text(&app, root, "Hue"), "222");
	color_picker::set_value(&mut app.doc, root, "#00ff00");
	app.settle();
	assert_eq!(text(&app, root, "Hue"), "120");
}

#[test]
fn popover_focuses_the_square_and_escape_returns_to_the_trigger() {
	let mut app = App::new();
	let host = app.host();
	let root = ColorPickerPopover::new()
		.default_value("#6B97FF")
		.trigger_label("Fill")
		.mount(&mut app.doc, host);
	app.settle();
	let trigger = app.one(root, ".zx-color-trigger");
	assert_eq!(app.doc.text_content(trigger), "Fill6B97FF");
	app.click(trigger);
	app.settle();
	assert!(color_picker::is_open(&app.doc, root));
	assert_eq!(app.doc.focused(), Some(app.one(root, "[data-part='square']")));
	app.key(Key::Escape);
	app.settle();
	assert!(!color_picker::is_open(&app.doc, root));
	assert_eq!(app.doc.focused(), Some(trigger));
}

#[test]
fn removing_does_not_open_the_panel() {
	let mut app = App::new();
	let host = app.host();
	let removed = Rc::new(RefCell::new(0));
	let sink = removed.clone();
	let root = ColorPickerPopover::new()
		.trigger_show_remove(true)
		.on_trigger_remove(move |_| *sink.borrow_mut() += 1)
		.mount(&mut app.doc, host);
	app.settle();
	app.click(app.one(root, "[data-part='remove']"));
	app.settle();
	assert_eq!(*removed.borrow(), 1);
	assert!(!color_picker::is_open(&app.doc, root));
}
