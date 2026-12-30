//! 保存的视图:标签行、就地改名、删除和拖动排序。

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	ui::{Document, EventKind, Key, NodeId, Tag, css::Property},
};

use super::{
	model::DataTableView,
	reorder::{self, Reorder},
	state::{DataTableViewsState, gutter},
};
use crate::{
	glyphs::Glyph,
	tabs::{self, Tabs, TabsItem, TabsList},
	theme::{self, Size},
	tooltip::Tooltip,
};

/// 固定的第一个标签的值。
const ALL: &str = "__all";

type OnDelete = Rc<dyn Fn(&mut Document, &DataTableView, Rc<dyn Fn(&mut Document)>)>;

/// 保存的视图标签行;没有视图时不显示。
#[must_use = "调用 `mount` 才会显示"]
pub struct DataTableViews {
	state:     DataTableViewsState,
	first:     String,
	on_delete: Option<OnDelete>,
	size:      Option<Size>,
}

struct Editing {
	id:     String,
	/// 改名前的名字:取消时标签文字还原成它。
	name:   String,
	tab:    NodeId,
	input:  NodeId,
	button: NodeId,
}

/// 改一个标签上的文字(两层叠放,见 `choice::stacked_text`)。
fn set_label(doc: &mut Document, tab: NodeId, text: &str) {
	let Some(&wrap) = doc.children(tab).iter().find(|&&n| {
		doc.attr(n, "data-part").and_then(|v| v.text()).as_deref() == Some("label")
	}) else {
		return;
	};
	let Some(&stack) = doc.children(wrap).first() else { return };
	for layer in doc.children(stack).to_vec() {
		doc.set_text(layer, text);
	}
}

/// 把输入框叠到标签文字上,删除按钮放在标签末端。
fn place(doc: &mut Document, root: NodeId, tab: NodeId, input: NodeId, button: NodeId) {
	let base = doc.rect(root).raw();
	let rect = doc.rect(tab).raw();
	doc
		.style(input)
		.set(Property::Left, rect.x - base.x + 12.0)
		.set(Property::Top, rect.y - base.y)
		.set(Property::Width, (rect.w - 40.0).max(40.0))
		.set(Property::Height, rect.h);
	doc
		.style(button)
		.set(Property::Left, rect.x - base.x + rect.w - 26.0)
		.set(Property::Top, rect.y - base.y + rect.h / 2.0 - 12.0);
}

struct Bar {
	state:   DataTableViewsState,
	first:   String,
	size:    Option<Size>,
	root:    NodeId,
	/// 标签集合变了才重建。
	tabs:    Cell<Option<NodeId>>,
	items:   RefCell<Vec<(NodeId, String)>>,
	shape:   RefCell<String>,
	editing: RefCell<Option<Editing>>,
	/// 按下时已经打开的标签,这次点击进入改名。
	was:     RefCell<Option<String>>,
	/// 见过的视图:新存下的立即命名。
	known:   RefCell<Vec<String>>,
	on_delete: Option<OnDelete>,
}

impl DataTableViews {
	pub fn new(views: &DataTableViewsState) -> Self {
		Self { state: views.clone(), first: "All".to_owned(), on_delete: None, size: None }
	}

	pub fn first_label(mut self, label: impl Into<String>) -> Self {
		self.first = label.into();
		self
	}

	/// 删除后回调,第三个参数撤销删除。
	pub fn on_delete(
		mut self,
		f: impl Fn(&mut Document, &DataTableView, Rc<dyn Fn(&mut Document)>) + 'static,
	) -> Self {
		self.on_delete = Some(Rc::new(f));
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &super::SHEET);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-data-table-views");
		theme::scope_size(doc, root, self.size);
		doc.append(parent, root);
		let line = doc.create(Tag::Div);
		doc.set_attr(line, "data-part", "drop-line");
		doc.set_attr(line, "aria-hidden", "true");
		doc.append(root, line);
		let known = self.state.views().into_iter().map(|v| v.id).collect();
		let bar = Rc::new(Bar {
			state: self.state,
			first: self.first,
			size: self.size,
			root,
			tabs: Cell::new(None),
			items: RefCell::default(),
			shape: RefCell::default(),
			editing: RefCell::default(),
			was: RefCell::default(),
			known: RefCell::new(known),
			on_delete: self.on_delete,
		});
		bar.render(doc);
		let this = bar.clone();
		reorder::attach(doc, root, Reorder {
			horizontal: true,
			handle:     None,
			ignore:     Some("rename"),
			items:      Rc::new(move |_: &mut Document| {
				this.items.borrow().iter().filter(|(_, id)| id != ALL).cloned().collect()
			}),
			line:       Some(line),
			on_start:   None,
			on_end:     None,
			on_move:    {
				let state = bar.state.clone();
				Rc::new(move |doc, id, before| state.move_view(doc, id, before.as_deref()))
			},
			ghost: None,
			keys:       true,
		});
		let this = bar.clone();
		bar.state.subscribe(root, move |doc| this.render(doc));
		let this = bar.clone();
		bar.state.table().subscribe(root, move |doc| {
			let width = gutter(&this.state.table());
			doc.style(this.root).set(Property::PaddingLeft, width);
		});
		let state = bar.state.clone();
		doc.after_layout(root, move |doc| state.apply_initial(doc));
		root
	}
}

impl Bar {
	fn render(self: &Rc<Self>, doc: &mut Document) {
		let views = self.state.views();
		if views.is_empty() {
			doc.set_attr(self.root, "hidden", "");
		} else {
			doc.remove_attr(self.root, "hidden");
		}
		doc.style(self.root).set(Property::PaddingLeft, gutter(&self.state.table()));
		let shape: String = views.iter().map(|v| format!("{}\u{1}{}\u{2}", v.id, v.name)).collect();
		let value = self.state.value().unwrap_or_else(|| ALL.to_owned());
		if *self.shape.borrow() != shape {
			*self.shape.borrow_mut() = shape;
			self.rebuild(doc, &views, &value);
		} else if let Some(tabs) = self.tabs.get()
			&& tabs::value_of(doc, tabs) != value
		{
			tabs::set_value(doc, tabs, &value);
		}
		let fresh = views
			.iter()
			.find(|v| v.id == value && !self.known.borrow().contains(&v.id))
			.map(|v| v.id.clone());
		self.known.borrow_mut().extend(views.iter().map(|v| v.id.clone()));
		if let Some(id) = fresh {
			let this = self.clone();
			doc.after_layout(self.root, move |doc| this.rename(doc, &id));
		}
	}

	fn rebuild(self: &Rc<Self>, doc: &mut Document, views: &[DataTableView], value: &str) {
		self.stop(doc);
		// 整行重建:焦点在标签上时(`Alt + ←/→` 移动)交给同一个视图的新标签。
		let focused = doc.focused().and_then(|focused| {
			self.items
				.borrow()
				.iter()
				.find(|(tab, _)| doc.inclusive_ancestors(focused).any(|n| n == *tab))
				.map(|(_, id)| id.clone())
		});
		if let Some(old) = self.tabs.take() {
			doc.remove(old);
		}
		self.items.borrow_mut().clear();
		if views.is_empty() {
			return;
		}
		let state = self.state.clone();
		let mut tabs = Tabs::new().default_value(value).on_change(move |doc, value| {
			state.open(doc, (value != ALL).then_some(value));
		});
		if let Some(size) = self.size {
			tabs = tabs.size(size);
		}
		let tabs = tabs.mount(doc, self.root);
		let list = TabsList::new().label("Saved views").mount(doc, tabs);
		let all = TabsItem::new(ALL, self.first.clone()).mount(doc, list);
		self.items.borrow_mut().push((all, ALL.to_owned()));
		for view in views {
			let tab = TabsItem::new(view.id.clone(), view.name.clone()).mount(doc, list);
			doc.set_attr(tab, "data-reorder-id", view.id.clone());
			self.items.borrow_mut().push((tab, view.id.clone()));
			let (this, id) = (self.clone(), view.id.clone());
			doc.on_capture(tab, EventKind::PointerDown, move |_, _| {
				let open = this.state.value().as_ref() == Some(&id);
				*this.was.borrow_mut() = open.then(|| id.clone());
			});
			let (this, id) = (self.clone(), view.id.clone());
			doc.on(tab, EventKind::Click, move |doc, _| {
				if this.was.borrow_mut().take().as_ref() == Some(&id) {
					this.rename(doc, &id);
				}
			});
		}
		self.tabs.set(Some(tabs));
		let tab = focused.and_then(|id| {
			self.items.borrow().iter().find(|(_, each)| *each == id).map(|(tab, _)| *tab)
		});
		if let Some(tab) = tab {
			doc.focus(tab);
		}
	}

	/// 就地改名:裸输入框叠在标签文字上,末端放删除按钮。
	fn rename(self: &Rc<Self>, doc: &mut Document, id: &str) {
		self.stop(doc);
		let Some(view) = self.state.views().into_iter().find(|v| v.id == id) else { return };
		let Some(tab) = self.items.borrow().iter().find(|(_, each)| each == id).map(|(n, _)| *n) else {
			return;
		};
		doc.set_attr(tab, "data-renaming", "");
		let input = doc.create(Tag::Input);
		doc.set_attr(input, "data-part", "rename");
		doc.set_attr(input, "aria-label", "View name");
		doc.append(self.root, input);
		doc.set_input_value(input, &view.name);
		let button = doc.create(Tag::Button);
		doc.set_attr(button, "type", "button");
		doc.set_attr(button, "data-part", "delete");
		doc.set_attr(button, "aria-label", "Delete view");
		doc.append(self.root, button);
		Glyph::Close.mount(doc, button);
		place(doc, self.root, tab, input, button);
		Tooltip::new("Delete view").attach(doc, button);
		*self.editing.borrow_mut() = Some(Editing {
			id: id.to_owned(),
			name: view.name.clone(),
			tab,
			input,
			button,
		});

		// 标签自己的文字就是草稿:随输入变宽,推开其他标签。
		let root = self.root;
		doc.on(input, EventKind::Input, move |doc, _| {
			let draft = doc.input_value(input).to_owned();
			set_label(doc, tab, if draft.is_empty() { " " } else { &draft });
			doc.after_layout(root, move |doc| {
				if doc.contains(input) {
					place(doc, root, tab, input, button);
				}
			});
		});

		let this = self.clone();
		doc.on(input, EventKind::KeyDown, move |doc, ev| match ev.key {
			Some(Key::Enter) => {
				ev.prevent();
				this.commit(doc);
			},
			Some(Key::Escape) => {
				ev.prevent();
				ev.stop();
				this.stop(doc);
			},
			_ => {},
		});
		let this = self.clone();
		doc.on(input, EventKind::FocusOut, move |doc, _| {
			let this = this.clone();
			doc.after_for(input, 0.0, move |doc| {
				if doc.focused() != Some(button) {
					this.commit(doc);
				}
			});
		});
		doc.on(button, EventKind::PointerDown, |_, ev| ev.prevent());
		let (this, view) = (self.clone(), view.clone());
		doc.on(button, EventKind::Click, move |doc, _| {
			this.stop(doc);
			let restore: Rc<dyn Fn(&mut Document)> = Rc::new(this.state.remove(doc, &view.id));
			if let Some(on_delete) = &this.on_delete {
				on_delete(doc, &view, restore);
			}
		});
		doc.focus(input);
		let end = doc.input_value(input).len();
		doc.select_input_range(input, 0, end);
	}

	fn commit(&self, doc: &mut Document) {
		let Some((id, input)) =
			self.editing.borrow().as_ref().map(|e| (e.id.clone(), e.input))
		else {
			return;
		};
		let name = doc.input_value(input).trim().to_owned();
		self.stop(doc);
		if !name.is_empty() {
			self.state.rename(doc, &id, &name);
		}
	}

	fn stop(&self, doc: &mut Document) {
		let Some(editing) = self.editing.borrow_mut().take() else { return };
		if doc.contains(editing.tab) {
			set_label(doc, editing.tab, &editing.name);
		}
		for (tab, _) in self.items.borrow().iter() {
			if doc.contains(*tab) {
				doc.remove_attr(*tab, "data-renaming");
			}
		}
		for node in [editing.input, editing.button] {
			if doc.contains(node) {
				doc.remove(node);
			}
		}
	}
}
