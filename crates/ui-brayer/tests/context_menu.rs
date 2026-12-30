//! Context menu 的行为测试,场景编号见 `components/context-menu/craft.md`。

mod field_stage;

use std::{cell::Cell, rc::Rc};

use brayer::ui::{
	InputEvent, Key, Modifiers, NodeId, Pointer, PointerButton, Tag,
};
use field_stage::App;
use zerx_ui_brayer::{
	ContextMenu, ContextMenuContent, ContextMenuTrigger, MenuItem, Rows, menu,
};

fn actions(rows: &mut Rows) {
	rows.add(MenuItem::new("Copy")).add(MenuItem::new("Paste"));
}

fn element(app: &mut App, parent: NodeId, tag: Tag, style: &str) -> NodeId {
	let node = app.doc.create(tag);
	app.doc.set_style(node, style);
	app.doc.append(parent, node);
	node
}

/// 装一个带 200×100 触发区的菜单,返回根与触发区。
fn mount(app: &mut App, trigger: ContextMenuTrigger, content: ContextMenuContent) -> (NodeId, NodeId) {
	let host = app.host();
	let root = ContextMenu::new().mount(&mut app.doc, host);
	let area = trigger.mount(&mut app.doc, root);
	app.doc.set_style(area, "width: 200px; height: 100px");
	content.mount(&mut app.doc, root);
	app.settle();
	(root, area)
}

fn secondary(app: &mut App, x: f32, y: f32) {
	app.move_to(x, y);
	let mods = Modifiers::default();
	app.input(InputEvent::PointerDown {
		x,
		y,
		button: PointerButton::Secondary,
		clicks: 1,
		pointer: Pointer::MOUSE,
		mods,
	});
	app.input(InputEvent::PointerUp {
		x,
		y,
		button: PointerButton::Secondary,
		pointer: Pointer::MOUSE,
		mods,
	});
}

fn right_click(app: &mut App, node: NodeId) -> (f32, f32) {
	let (x, y) = app.center(node);
	secondary(app, x, y);
	(x, y)
}

fn panel(app: &App, root: NodeId) -> NodeId {
	app.one(root, ".zx-menu-popup")
}

fn focused(app: &App) -> Option<String> {
	app.attr(app.doc.focused()?, "aria-label")
}

#[test]
fn right_press_opens_at_the_pointer_and_release_picks_nothing() {
	let mut app = App::new();
	let picked = Rc::new(Cell::new(0));
	let count = picked.clone();
	let content = ContextMenuContent::new(move |rows| {
		let count = count.clone();
		rows.add(MenuItem::new("Copy").on_select(move |_| count.set(count.get() + 1)));
	});
	let (root, area) = mount(&mut app, ContextMenuTrigger::new(), content);

	let (x, y) = right_click(&mut app, area);
	app.settle();
	assert!(menu::is_open(&app.doc, root));
	assert_eq!(focused(&app).as_deref(), Some("Copy"));
	assert_eq!(picked.get(), 0);
	let node = panel(&app, root);
	let rect = app.doc.rect(node).raw();
	assert!((rect.x - x).abs() < 1.0 && (rect.y - y - 2.0).abs() < 1.0, "{rect:?} vs {x},{y}");
	assert!((rect.w - 288.0).abs() < 1.0, "默认宽度 {}", rect.w);
	assert!(app.doc.attr(area, "data-open").is_some(), "打开期间触发区保持标记");
}

#[test]
fn outside_press_only_closes_and_focus_returns() {
	let mut app = App::new();
	let (root, area) =
		mount(&mut app, ContextMenuTrigger::new(), ContextMenuContent::new(actions).width(160.0));
	let (x, y) = right_click(&mut app, area);
	app.settle();
	// 遮挡层上的右键:只关闭,不在原地重开。
	secondary(&mut app, x - 60.0, y - 20.0);
	app.settle();
	assert!(!menu::is_open(&app.doc, root));
	assert!(app.doc.attr(area, "data-open").is_none());

	right_click(&mut app, area);
	app.settle();
	app.key(Key::Escape);
	app.settle();
	assert!(!menu::is_open(&app.doc, root));
	assert_eq!(app.doc.focused(), Some(area), "原来没有焦点时回到触发区");
}

#[test]
fn flips_back_inside_the_viewport_near_the_corner() {
	let mut app = App::new();
	let (root, area) = mount(&mut app, ContextMenuTrigger::new(), ContextMenuContent::new(actions));
	app.doc
		.set_style(area, "position: fixed; left: 0; top: 0; width: 800px; height: 640px");
	secondary(&mut app, 790.0, 630.0);
	app.settle();
	assert!(menu::is_open(&app.doc, root));
	let node = panel(&app, root);
	let rect = app.doc.rect(node).raw();
	assert!(rect.x >= 0.0 && rect.x + rect.w <= 800.0, "{rect:?}");
	assert!(rect.y >= 0.0 && rect.y + rect.h <= 630.0, "{rect:?}");
}

#[test]
fn editable_filtered_and_disabled_targets_are_left_alone() {
	let mut app = App::new();
	let trigger = ContextMenuTrigger::new()
		.filter(|doc, node| doc.closest(node, "[data-skip]").is_none());
	let (root, area) = mount(&mut app, trigger, ContextMenuContent::new(actions));
	let input = element(&mut app, area, Tag::Input, "width: 100px; height: 24px");
	let skipped = element(&mut app, area, Tag::Div, "width: 100px; height: 24px");
	app.doc.set_attr(skipped, "data-skip", true);
	app.settle();
	for target in [input, skipped] {
		right_click(&mut app, target);
		app.settle();
		assert!(!menu::is_open(&app.doc, root));
	}
	zerx_ui_brayer::context_menu::set_disabled(&mut app.doc, root, true);
	right_click(&mut app, area);
	app.settle();
	assert!(!menu::is_open(&app.doc, root));
}

#[test]
fn innermost_area_wins() {
	let mut app = App::new();
	let (outer, area) = mount(&mut app, ContextMenuTrigger::new(), ContextMenuContent::new(actions));
	let inner = ContextMenu::new().mount(&mut app.doc, area);
	let inner_area = ContextMenuTrigger::new().mount(&mut app.doc, inner);
	app.doc.set_style(inner_area, "width: 100px; height: 40px");
	ContextMenuContent::new(actions).mount(&mut app.doc, inner);
	app.settle();

	right_click(&mut app, inner_area);
	app.settle();
	assert!(menu::is_open(&app.doc, inner));
	assert!(!menu::is_open(&app.doc, outer));
}

#[test]
fn shift_f10_opens_under_the_focused_element_and_escape_returns_to_it() {
	let mut app = App::new();
	let (root, area) =
		mount(&mut app, ContextMenuTrigger::new(), ContextMenuContent::new(actions).width(160.0));
	let file = element(&mut app, area, Tag::Div, "width: 120px; height: 24px");
	app.doc.set_attr(file, "tabindex", "0");
	app.settle();
	app.doc.focus(file);
	app.key_with(Key::F(10), Modifiers { shift: true, ..Modifiers::default() });
	app.settle();
	assert!(menu::is_open(&app.doc, root));
	assert_eq!(focused(&app).as_deref(), Some("Copy"));
	let at = app.doc.rect(file).raw();
	let node = panel(&app, root);
	let rect = app.doc.rect(node).raw();
	assert!((rect.x - at.x - 8.0).abs() < 1.0, "{rect:?} vs {at:?}");
	assert!((rect.y - at.y - at.h - 2.0).abs() < 1.0, "{rect:?} vs {at:?}");

	app.key(Key::Escape);
	app.settle();
	assert_eq!(app.doc.focused(), Some(file));
}
