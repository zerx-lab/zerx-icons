//! Tabs 的行为测试,场景见 `components/tabs/craft.md`。

mod selection_app;

use std::{cell::RefCell, rc::Rc};

use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Key, NodeId},
};
use selection_app::App;
use zerx_ui_brayer::{Tabs, TabsItem, TabsList, TabsPanel, tabs};

#[derive(Clone, Copy)]
struct Dot;

impl IconSet for Dot {
	fn data(self) -> &'static IconData {
		const DOT: IconData = IconData {
			name:   "dot",
			source: r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M8 8h1"/></svg>"#,
			size:   Size::new(16.0, 16.0),
			style:  IconStyle::Stroke,
		};
		&DOT
	}
}

struct Fixture {
	root:   NodeId,
	tabs:   Vec<NodeId>,
	panels: Vec<NodeId>,
	calls:  Rc<RefCell<Vec<String>>>,
}

fn mount(app: &mut App, config: Tabs) -> Fixture {
	let calls: Rc<RefCell<Vec<String>>> = Rc::default();
	let log = calls.clone();
	let host = app.host;
	let root = config
		.on_change(move |_, value| log.borrow_mut().push(value.to_owned()))
		.mount(&mut app.doc, host);
	let list = TabsList::new().label("Views").mount(&mut app.doc, root);
	for (value, label) in [("overview", "Overview"), ("activity", "Activity"), ("members", "Members")]
	{
		TabsItem::new(value, label).icon(Dot).mount(&mut app.doc, list);
		let panel = TabsPanel::new(value).mount(&mut app.doc, root);
		app.doc.set_text(panel, label);
	}
	app.settle();
	Fixture { root, tabs: app.roles(root, "tab"), panels: app.roles(root, "tabpanel"), calls }
}

fn shown(app: &App, fixture: &Fixture) -> Vec<bool> {
	fixture.panels.iter().map(|&panel| app.doc.attr(panel, "hidden").is_none()).collect()
}

#[test]
fn first_tab_is_selected_and_click_switches_panels() {
	let mut app = App::new();
	let fixture = mount(&mut app, Tabs::new());
	assert_eq!(shown(&app, &fixture), [true, false, false]);
	app.click(fixture.tabs[2]);
	app.settle();
	assert_eq!(shown(&app, &fixture), [false, false, true]);
	assert_eq!(*fixture.calls.borrow(), ["members"]);
}

#[test]
fn arrows_move_focus_and_enter_selects() {
	let mut app = App::new();
	let fixture = mount(&mut app, Tabs::new());
	app.doc.focus(fixture.tabs[0]);
	app.key(Key::Right);
	assert_eq!(app.doc.focused(), Some(fixture.tabs[1]));
	assert_eq!(tabs::value_of(&app.doc, fixture.root), "overview");
	app.key(Key::Enter);
	app.settle();
	assert_eq!(shown(&app, &fixture), [false, true, false]);
}

#[test]
fn controlled_value_follows_the_app() {
	let mut app = App::new();
	let fixture = mount(&mut app, Tabs::new().value("activity"));
	app.click(fixture.tabs[0]);
	app.settle();
	assert_eq!(shown(&app, &fixture), [false, true, false]);
	assert_eq!(*fixture.calls.borrow(), ["overview"]);
	tabs::set_value(&mut app.doc, fixture.root, "members");
	app.settle();
	assert_eq!(shown(&app, &fixture), [false, false, true]);
}

#[test]
fn active_label_folds_the_others_and_keeps_their_names() {
	let mut app = App::new();
	let fixture = mount(&mut app, Tabs::new().active_label(true));
	let widths =
		|app: &App| fixture.tabs.iter().map(|&tab| app.doc.box_size(tab).w).collect::<Vec<_>>();
	let before = widths(&app);
	assert!(before[0] > before[1] && before[1] == before[2]);
	assert_eq!(app.attr(fixture.tabs[1], "aria-label").as_deref(), Some("Activity"));
	app.click(fixture.tabs[1]);
	app.settle();
	let after = widths(&app);
	assert!(after[1] > after[0] && after[0] == after[2]);
	assert_eq!(app.attr(fixture.tabs[0], "aria-label").as_deref(), Some("Overview"));
}
