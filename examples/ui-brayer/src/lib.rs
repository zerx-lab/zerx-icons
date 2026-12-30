//! Zerx UI Brayer 组件的示例应用,桌面与网页是同一份代码。
//!
//! 启动参数依次是组件名、示例 id、设置(JSON)、props(JSON)。给了组件和示例就只显示这一个,居中放在
//! 页面背景上,官网的 iframe 用的就是它;什么都不给则列出全部示例。

mod demos;
#[cfg(target_arch = "wasm32")]
pub mod web;

use std::{cell::RefCell, rc::Rc};

use brayer::{
	prelude::*,
	sheet,
	ui::{Document, NodeId, Tag},
	window::{
		Service, Wake,
		system::{self, DialogResult, FileFilter, HasSystem, OpenDialog, System},
	},
};
use serde_json::Value;
use zerx_ui_brayer::{
	Attachment, FilePick, input_message,
	primitives::Highlight,
	theme::{self, Mode as Theme, Radius, Size as Density},
};

use demos::Render;

pub struct Showcase {
	doc:    Document,
	/// 只显示一个示例时的状态;列表模式下是 `None`。
	#[cfg_attr(not(target_arch = "wasm32"), expect(dead_code, reason = "只有网页会改设置和 props"))]
	live:   Option<Live>,
	system: System,
	/// 组件要求打开文件选择器的请求,`refresh` 里交给系统。
	picks:  Rc<RefCell<Vec<FilePick>>>,
	wake:   Rc<RefCell<Wake>>,
}

impl HasSystem for Showcase {
	fn system(&mut self) -> &mut System {
		&mut self.system
	}
}

impl Showcase {
	fn open_picker(&mut self, pick: FilePick) {
		let dialog = OpenDialog {
			multiple: pick.multiple(),
			filters: vec![FileFilter { name: "Attachments".into(), extensions: pick.extensions() }],
			..OpenDialog::default()
		};
		self.system.open_dialog_then(dialog, move |app: &mut Self, result| {
			// 桌面给路径,网页给内容。
			let DialogResult::Open { files, blobs } = result else {
				return;
			};
			let chosen = files
				.iter()
				.filter_map(Attachment::from_path)
				.chain(blobs.iter().map(Attachment::from_blob));
			pick.choose(&mut app.doc, chosen);
		});
	}
}

#[cfg_attr(not(target_arch = "wasm32"), expect(dead_code, reason = "只有网页会改设置和 props"))]
struct Live {
	stage:  NodeId,
	render: Render,
	props:  Value,
}

impl Doc for Showcase {
	const SERVICES: &'static [Service] = &[system::service::<Self>()];

	fn ui(&mut self) -> &mut Document {
		&mut self.doc
	}

	fn waker(&mut self, wake: Wake) {
		#[cfg(target_arch = "wasm32")]
		web::set_wake(wake.clone());
		*self.wake.borrow_mut() = wake;
	}

	fn refresh(&mut self) {
		#[cfg(target_arch = "wasm32")]
		for message in web::take() {
			self.configure(&message);
		}
		let picks = self.picks.take();
		for pick in picks {
			self.open_picker(pick);
		}
	}
}

#[cfg(target_arch = "wasm32")]
impl Showcase {
	/// 页面发来的 `{ config?, props? }`:设置直接改属性,只有 props 变了才重建示例。
	fn configure(&mut self, message: &Value) {
		apply_config(&mut self.doc, &message["config"]);
		let Some(live) = &mut self.live else { return };
		if let Some(props) = message.get("props").filter(|&props| *props != live.props) {
			live.props = props.clone();
			show(&mut self.doc, live.stage, live.render, &live.props);
		}
	}
}

/// 只应用给出的字段。
fn apply_config(doc: &mut Document, config: &Value) {
	let text = |key: &str| config.get(key).and_then(Value::as_str);
	if let Some(mode) = text("theme") {
		theme::set_theme(doc, Theme::parse(mode));
	}
	if let Some(accent) = text("accent") {
		theme::set_accent(doc, Some(accent).filter(|a| !a.is_empty()));
	}
	if let Some(radius) = text("radius").and_then(Radius::parse) {
		theme::set_radius(doc, radius);
	}
	if let Some(size) = text("size").and_then(Density::parse) {
		theme::set_size(doc, size);
	}
}

/// 把示例(重新)装进 `stage`。不叫 `mount`:`#[brayer::app]` 在网页版里生成同名函数。
fn show(doc: &mut Document, stage: NodeId, render: Render, props: &Value) {
	for child in doc.children(stage).to_vec() {
		doc.remove(child);
	}
	let host = doc.create(Tag::Div);
	doc.add_class(host, "demo");
	doc.append(stage, host);
	render(doc, host, props);
}

fn stage(doc: &mut Document, parent: NodeId) -> NodeId {
	let stage = doc.create(Tag::Main);
	doc.set_attr(stage, "id", "stage");
	doc.append(parent, stage);
	stage
}

/// 左边列出全部示例,右边显示选中的那个。
fn gallery(doc: &mut Document) {
	let body = doc.body();
	let shell = doc.create(Tag::Div);
	doc.add_class(shell, "shell");
	doc.append(body, shell);
	let nav = doc.create(Tag::Nav);
	doc.append(shell, nav);
	let stage = stage(doc, shell);

	let highlight = Highlight::attach(doc, nav);
	let mut first = None;
	for component in demos::COMPONENTS {
		for &(demo, render) in component.demos {
			let item = doc.create(Tag::Button);
			doc.set_attr(item, "type", "button");
			doc.set_attr(item, "id", format!("demo-{}-{demo}", component.name));
			doc.set_text(item, &format!("{} / {demo}", component.name));
			doc.append(nav, item);
			highlight.add(doc, item);
			doc.on(item, EventKind::Click, move |doc, _| {
				for other in doc.children(nav).to_vec() {
					doc.remove_attr(other, "aria-current");
				}
				doc.set_attr(item, "aria-current", "page");
				show(doc, stage, render, &Value::Null);
			});
			first.get_or_insert((item, render));
		}
	}
	if let Some((item, render)) = first {
		doc.set_attr(item, "aria-current", "page");
		show(doc, stage, render, &Value::Null);
	}
}

/// 空串和缺省都算没给。
fn argument(args: &[String], index: usize) -> Option<&str> {
	args.get(index).map(String::as_str).filter(|a| !a.is_empty())
}

fn json(args: &[String], index: usize) -> Result<Value, String> {
	argument(args, index).map_or(Ok(Value::Null), |text| {
		serde_json::from_str(text).map_err(|err| format!("argument {index} is not JSON: {err}"))
	})
}

fn window() -> WindowOptions {
	WindowOptions {
		title: "Zerx UI".into(),
		size: Size::new(960.0, 640.0),
		min_size: Size::new(320.0, 320.0),
		..WindowOptions::default()
	}
}

#[brayer::app(
	name = "zerx-ui",
	id = "com.zerxlab.zerxui.brayer",
	display_name = "Zerx UI",
	window = window,
	goldens = "goldens",
	harness,
	extensions = [brayer::window::system::Integration],
	crate = brayer::window,
	harness_crate = brayer::harness
)]
pub fn boot(args: &[String], _mode: Mode) -> Result<Showcase, String> {
	let mut doc = <Showcase as App>::new_ui();
	theme::install(&mut doc);
	doc.add_style(sheet!("app.css"));
	apply_config(&mut doc, &json(args, 2)?);
	let picks = Rc::<RefCell<Vec<FilePick>>>::default();
	let wake = Rc::<RefCell<Wake>>::default();
	let (requests, waker) = (picks.clone(), wake.clone());
	input_message::set_file_picker(&mut doc, move |_, pick| {
		requests.borrow_mut().push(pick);
		waker.borrow().wake();
	});

	let live = match (argument(args, 0), argument(args, 1)) {
		(None, _) => {
			gallery(&mut doc);
			None
		},
		(Some(component), demo) => {
			let demo = demo.unwrap_or("playground");
			let render = demos::find(component, demo)
				.ok_or_else(|| format!("no demo \"{demo}\" for component \"{component}\""))?;
			let props = json(args, 3)?;
			let body = doc.body();
			let stage = stage(&mut doc, body);
			doc.add_class(stage, "solo");
			show(&mut doc, stage, render, &props);
			Some(Live { stage, render, props })
		},
	};
	Ok(Showcase { doc, live, system: System::default(), picks, wake })
}
