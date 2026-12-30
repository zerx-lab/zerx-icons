//! Slider 的行为测试,场景见 `components/slider/craft.md`。

mod selection_app;

use std::{cell::RefCell, rc::Rc};

use brayer::ui::{Key, Modifiers, NodeId};
use selection_app::App;
use zerx_ui_brayer::{Slider, SliderValue, SliderVariant, slider, theme};

type Calls = Rc<RefCell<Vec<SliderValue>>>;

fn mount(app: &mut App, control: Slider) -> (NodeId, Calls) {
	let calls: Calls = Rc::default();
	let log = calls.clone();
	let host = app.host;
	let node = control
		.on_change(move |_, value| log.borrow_mut().push(value))
		.mount(&mut app.doc, host);
	app.settle();
	(node, calls)
}

fn part(app: &App, root: NodeId, name: &str) -> NodeId {
	app.all(root, "data-part", name)[0]
}

fn now(app: &App, root: NodeId) -> Vec<String> {
	app.roles(root, "slider")
		.into_iter()
		.map(|thumb| app.attr(thumb, "aria-valuenow").unwrap())
		.collect()
}

/// 紧凑版里滑块中心对准比例 `p` 时的指针位置。
fn compact_point(app: &mut App, root: NodeId, p: f32) -> (f32, f32) {
	let hit = part(app, root, "hit");
	let (x, y, w, h) = app.rect(hit);
	(x + 10.0 + p * (w - 20.0), y + h / 2.0)
}

/// 默认版里行内比例 `p` 处的指针位置。
fn row_point(app: &mut App, root: NodeId, p: f32) -> (f32, f32) {
	let row = part(app, root, "row");
	let (x, y, w, h) = app.rect(row);
	(x + 1.0 + p * (w - 2.0), y + h / 2.0)
}

fn press(app: &mut App, (x, y): (f32, f32)) {
	app.down(x, y);
	app.up(x, y);
	app.settle();
}

#[test]
fn design_follows_size_value_and_compact_only_props() {
	let mut app = App::new();
	let design = |app: &mut App, control: Slider| {
		let (node, _) = mount(app, control);
		app.attr(node, "data-design").unwrap()
	};
	assert_eq!(design(&mut app, Slider::new()), "row");
	assert_eq!(design(&mut app, Slider::new().size(theme::Size::Compact)), "compact");
	assert_eq!(design(&mut app, Slider::new().default_value([1.0, 2.0])), "compact");
	assert_eq!(design(&mut app, Slider::new().show_value(false)), "compact");

	let (node, _) = mount(&mut app, Slider::new());
	theme::set_size(&mut app.doc, theme::Size::Compact);
	app.settle();
	assert_eq!(app.attr(node, "data-design").as_deref(), Some("compact"));
}

#[test]
fn press_and_drag_snap_to_the_step() {
	let mut app = App::new();
	let (node, calls) = mount(&mut app, Slider::new().size(theme::Size::Compact).step(10.0));
	let at = compact_point(&mut app, node, 0.42);
	app.down(at.0, at.1);
	assert_eq!(now(&app, node), ["40"]);
	let to = compact_point(&mut app, node, 0.78);
	app.move_to(to.0, to.1);
	app.up(to.0, to.1);
	assert_eq!(now(&app, node), ["80"]);
	assert_eq!(*calls.borrow(), [SliderValue::Single(40.0), SliderValue::Single(80.0)]);
}

#[test]
fn custom_steps_snap_and_keys_walk_the_list() {
	let mut app = App::new();
	let (node, _) =
		mount(&mut app, Slider::new().steps([1.3, 0.1, 0.5, 0.7, 1.1]).default_value(0.7));
	let thumb = app.roles(node, "slider")[0];
	app.doc.focus(thumb);
	app.key(Key::Right);
	assert_eq!(now(&app, node), ["1.1"]);
	app.key(Key::Home);
	app.key(Key::Right);
	assert_eq!(now(&app, node), ["0.5"]);
	// 0.9 正中间时取较小的 0.7。
	let at = compact_point(&mut app, node, (0.9 - 0.1) / 1.2 - 0.001);
	press(&mut app, at);
	assert_eq!(now(&app, node), ["0.7"]);
}

#[test]
fn keyboard_steps_big_steps_and_ends() {
	let mut app = App::new();
	let (node, _) = mount(&mut app, Slider::new().default_value(50.0).step(5.0).label("Volume"));
	let thumb = app.roles(node, "slider")[0];
	app.doc.focus(thumb);
	app.key(Key::Up);
	assert_eq!(now(&app, node), ["55"]);
	app.key(Key::PageDown);
	assert_eq!(now(&app, node), ["45"]);
	app.key_with(Key::Left, Modifiers { shift: true, ..Modifiers::default() });
	assert_eq!(now(&app, node), ["35"]);
	app.key(Key::End);
	app.key(Key::Right);
	assert_eq!(now(&app, node), ["100"]);
	app.key(Key::Home);
	assert_eq!(now(&app, node), ["0"]);
	assert_eq!(app.attr(thumb, "aria-label").as_deref(), Some("Volume"));
}

#[test]
fn rtl_mirrors_keys_and_pointer() {
	let mut app = App::new();
	app.doc.set_attr(app.host, "dir", "rtl");
	let (node, _) = mount(&mut app, Slider::new().size(theme::Size::Compact).default_value(50.0));
	let thumb = app.roles(node, "slider")[0];
	app.doc.focus(thumb);
	app.key(Key::Left);
	assert_eq!(now(&app, node), ["51"]);
	let at = compact_point(&mut app, node, 0.25);
	press(&mut app, at);
	assert_eq!(now(&app, node), ["75"]);
}

#[test]
fn range_thumbs_never_cross() {
	let mut app = App::new();
	let (node, _) = mount(&mut app, Slider::new().default_value([25.0, 75.0]).label("Price"));
	let thumbs = app.roles(node, "slider");
	assert_eq!(app.attr(thumbs[0], "aria-label").as_deref(), Some("Price minimum"));
	assert_eq!(app.attr(thumbs[1], "aria-label").as_deref(), Some("Price maximum"));
	app.doc.focus(thumbs[0]);
	app.key(Key::End);
	assert_eq!(now(&app, node), ["75", "75"]);
	app.key(Key::Home);
	// 按在左滑块附近再拖到最右:停在右滑块之前,两个圆心至少相距 10px。
	let from = compact_point(&mut app, node, 0.0);
	let to = compact_point(&mut app, node, 1.0);
	app.down(from.0, from.1);
	app.move_to(to.0, to.1);
	app.up(to.0, to.1);
	app.settle();
	let values: Vec<f64> = now(&app, node).iter().map(|v| v.parse().unwrap()).collect();
	assert!(values[0] < values[1] && values[1] == 75.0, "{values:?}");
}

#[test]
fn outset_hit_area_reaches_the_ends_and_disabled_ignores_input() {
	let mut app = App::new();
	let (node, _) = mount(&mut app, Slider::new().size(theme::Size::Compact).default_value(50.0));
	let hit = part(&app, node, "hit");
	let (x, y, _, h) = app.rect(hit);
	press(&mut app, (x - 6.0, y + h / 2.0));
	assert_eq!(now(&app, node), ["0"]);

	let (off, calls) = mount(&mut app, Slider::new().default_value(50.0).disabled(true));
	let at = row_point(&mut app, off, 0.9);
	press(&mut app, at);
	let thumb = app.roles(off, "slider")[0];
	app.doc.focus(thumb);
	app.key(Key::End);
	assert_eq!(now(&app, off), ["50"]);
	assert!(calls.borrow().is_empty());
}

#[test]
fn row_press_picks_the_nearest_stop_and_scrubber_snaps() {
	let mut app = App::new();
	let (pips, _) = mount(&mut app, Slider::new().max(4.0).default_value(2.0));
	let at = row_point(&mut app, pips, 0.9);
	press(&mut app, at);
	assert_eq!(now(&app, pips), ["4"]);
	assert_eq!(app.doc.text_content(part(&app, pips, "number")), "4");

	let (scrubber, _) = mount(&mut app, Slider::new().variant(SliderVariant::Scrubber).step(25.0));
	let from = row_point(&mut app, scrubber, 0.3);
	let to = row_point(&mut app, scrubber, 0.7);
	app.down(from.0, from.1);
	assert_eq!(now(&app, scrubber), ["25"]);
	app.move_to(to.0, to.1);
	app.up(to.0, to.1);
	assert_eq!(now(&app, scrubber), ["75"]);
}

#[test]
fn controlled_value_follows_the_app() {
	let mut app = App::new();
	let (node, calls) = mount(&mut app, Slider::new().value(20.0));
	let at = row_point(&mut app, node, 0.8);
	press(&mut app, at);
	assert_eq!(calls.borrow().len(), 1);
	assert_eq!(now(&app, node), ["20"]);
	slider::set_value(&mut app.doc, node, 60.0);
	app.settle();
	assert_eq!(now(&app, node), ["60"]);
}

#[test]
fn typed_values_are_clamped_snapped_and_cancellable() {
	let mut app = App::new();
	let (node, _) =
		mount(&mut app, Slider::new().size(theme::Size::Compact).step(10.0).default_value(20.0));
	let number = app.all(node, "data-part", "number")[0];
	let input = part(&app, node, "editor");
	let enter = |app: &mut App, text: &str, key: Key| {
		app.click(number);
		app.settle();
		app.doc.set_input_value(input, text);
		app.key(key);
		app.settle();
	};
	enter(&mut app, "46", Key::Enter);
	assert_eq!(now(&app, node), ["50"]);
	enter(&mut app, "900", Key::Enter);
	assert_eq!(now(&app, node), ["100"]);
	enter(&mut app, "30", Key::Escape);
	enter(&mut app, "abc", Key::Enter);
	assert_eq!(now(&app, node), ["100"]);
}

#[test]
fn hover_bubble_waits_and_hides_on_press() {
	let mut app = App::new();
	let (node, _) = mount(&mut app, Slider::new().size(theme::Size::Compact));
	let bubble = part(&app, node, "bubble");
	let text = part(&app, node, "bubble-text");
	let at = compact_point(&mut app, node, 0.3);
	app.move_to(at.0, at.1);
	app.run(50.0);
	assert_ne!(app.attr(bubble, "data-state").as_deref(), Some("open"));
	app.run(100.0);
	assert_eq!(app.attr(bubble, "data-state").as_deref(), Some("open"));
	assert_eq!(app.doc.text_content(text), "30");
	app.down(at.0, at.1);
	assert_eq!(app.attr(bubble, "data-state").as_deref(), Some("closed"));
	app.up(at.0, at.1);
}
