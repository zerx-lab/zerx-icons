//! Context menu:dropdown 的弹层与行,锚点换成指针处的点,行为见
//! `components/context-menu/craft.md`。
//!
//! 一个根可以有多个触发区,共用一份内容。内容里直接用 [`crate::dropdown`] 的行与部件。
//!
//! ```ignore
//! let root = ContextMenu::new().mount(doc, parent);
//! let area = ContextMenuTrigger::new().mount(doc, root);
//! ContextMenuContent::new(|rows| {
//!     rows.add(MenuItem::new("Copy"));
//! })
//! .width(224.0)
//! .mount(doc, root);
//! ```

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	sheet,
	ui::{Code, Document, EventKind, Key, NodeId, PointerButton, Sheet, Tag, gfx, top_layer::Anchor},
};

use crate::{
	menu::{self, CloseBy, OnOpenChange, OpenBy, Placing, Rows},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("context_menu.css");

const AREA: &str = "[data-zx-context-area]";
const EDITABLE: &str = "input, textarea, select, [contenteditable]:not([contenteditable='false'])";
/// 键盘打开时,菜单左上角相对元素左下角向内的距离(C6)。
const KEY_INSET: f32 = 8.0;

type Filter = Rc<dyn Fn(&Document, NodeId) -> bool>;
type OnOpen = Rc<dyn Fn(&mut Document)>;

#[derive(Default)]
struct Inner {
	/// 打开菜单的触发区。
	area:     Cell<Option<NodeId>>,
	disabled: Cell<bool>,
	on_open:  RefCell<Option<OnOpenChange>>,
}

struct Handle(Rc<Inner>);

fn inner(doc: &Document, root: NodeId) -> Option<Rc<Inner>> {
	doc.state::<Handle>(root).map(|handle| handle.0.clone())
}

/// 根,持有开合状态。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct ContextMenu {
	on_open_change: Option<OnOpenChange>,
	disabled:       bool,
	size:           Option<Size>,
}

impl ContextMenu {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn on_open_change(mut self, f: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_open_change = Some(Rc::new(f));
		self
	}

	/// 禁用时右键留给系统。
	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 返回根元素;[`ContextMenuTrigger`] 与 [`ContextMenuContent`] 装到它下面。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let shared = Rc::new(Inner {
			area:     Cell::new(None),
			disabled: Cell::new(self.disabled),
			on_open:  RefCell::new(self.on_open_change),
		});
		let state = shared.clone();
		let on_change: OnOpenChange = Rc::new(move |doc, open| {
			if !open && let Some(area) = state.area.take() {
				doc.remove_attr(area, "data-open");
			}
			let user = state.on_open.borrow().clone();
			if let Some(user) = user {
				user(doc, open);
			}
		});
		let root = menu::mount_root(doc, parent, self.size, false, None, false, Some(on_change));
		doc.set_state(root, Handle(shared));
		root
	}
}

/// 禁用或启用整个菜单;打开着时立即关闭。
pub fn set_disabled(doc: &mut Document, root: NodeId, disabled: bool) {
	let Some(inner) = inner(doc, root) else {
		return;
	};
	inner.disabled.set(disabled);
	if disabled {
		menu::close_popup(doc, root, CloseBy::Code);
	}
}

/// 右键生效的区域。
#[must_use = "调用 `mount` 或 `attach` 才会生效"]
#[derive(Clone, Default)]
pub struct ContextMenuTrigger {
	disabled: bool,
	filter:   Option<Filter>,
	on_open:  Option<OnOpen>,
}

impl ContextMenuTrigger {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// 哪些目标打开菜单,返回 `false` 时不拦;可编辑区域总是留给系统。
	pub fn filter(mut self, f: impl Fn(&Document, NodeId) -> bool + 'static) -> Self {
		self.filter = Some(Rc::new(f));
		self
	}

	/// 本区域打开菜单之前调用:在这里记下点中了什么。
	pub fn on_open(mut self, f: impl Fn(&mut Document) + 'static) -> Self {
		self.on_open = Some(Rc::new(f));
		self
	}

	/// 在 `root` 下建一个块级容器作为触发区,返回它。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let area = doc.create(Tag::Div);
		doc.add_class(area, "zx-context-menu");
		doc.append(root, area);
		self.attach(doc, area);
		area
	}

	/// 把行为加到 `area` 上;它要在某个 [`ContextMenu`] 根之内。
	pub fn attach(self, doc: &mut Document, area: NodeId) {
		let root = doc
			.inclusive_ancestors(area)
			.find(|&n| doc.state::<Handle>(n).is_some())
			.expect("ContextMenuTrigger attaches inside a ContextMenu");
		let inner = inner(doc, root).expect("the root has context menu state");
		doc.set_attr(area, "data-zx-context-area", true);

		let allowed: Rc<dyn Fn(&Document, NodeId) -> bool> = {
			let (inner, disabled, filter) = (inner.clone(), self.disabled, self.filter);
			Rc::new(move |doc, target| {
				!disabled
					&& !inner.disabled.get()
					// 嵌套时只有最内层作数(C5)。
					&& doc.closest(target, AREA) == Some(area)
					&& doc.closest(target, EDITABLE).is_none()
					&& filter.as_ref().is_none_or(|filter| filter(doc, target))
			})
		};
		let open: Rc<dyn Fn(&mut Document, gfx::Vec2)> = {
			let on_open = self.on_open;
			Rc::new(move |doc, point| {
				let before = doc
					.focused()
					.filter(|&f| f != doc.body() && doc.is_attached(f));
				let back = before.unwrap_or_else(|| {
					if doc.attr(area, "tabindex").is_none() {
						doc.set_attr(area, "tabindex", "-1");
					}
					area
				});
				menu::set_return_focus(doc, root, Some(back));
				if let Some(previous) = inner.area.replace(Some(area)) {
					doc.remove_attr(previous, "data-open");
				}
				doc.set_attr(area, "data-open", true);
				if let Some(on_open) = &on_open {
					on_open(doc);
				}
				menu::set_anchor(doc, root, Some(Anchor::Point(point)));
				menu::open_popup(doc, root, OpenBy::First);
			})
		};

		let (check, show) = (allowed.clone(), open.clone());
		doc.on(area, EventKind::PointerDown, move |doc, ev| {
			if ev.button != PointerButton::Secondary || ev.is_prevented() || !check(doc, ev.target) {
				return;
			}
			ev.prevent();
			show(doc, gfx::Vec2::new(ev.x, ev.y));
		});
		doc.on(area, EventKind::KeyDown, move |doc, ev| {
			let wanted = match ev.key {
				Some(Key::F(10)) => ev.mods.shift,
				Some(Key::Other(Code::ContextMenu)) => true,
				_ => false,
			};
			if !wanted || ev.is_prevented() || !allowed(doc, ev.target) {
				return;
			}
			ev.prevent();
			ev.stop();
			let rect = doc.rect(ev.target).raw();
			let x = if menu::is_rtl(doc, ev.target) {
				rect.x + rect.w - KEY_INSET
			} else {
				rect.x + KEY_INSET
			};
			open(doc, gfx::Vec2::new(x, rect.y + rect.h));
		});
	}
}

/// 弹层与其中的行。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct ContextMenuContent {
	render:   Rc<dyn Fn(&mut Rows)>,
	multiple: bool,
	placing:  Placing,
}

impl ContextMenuContent {
	pub fn new(render: impl Fn(&mut Rows) + 'static) -> Self {
		Self {
			render:   Rc::new(render),
			multiple: false,
			placing:  Placing { side_offset: 2.0, ..Placing::default() },
		}
	}

	pub fn multiple(mut self, multiple: bool) -> Self {
		self.multiple = multiple;
		self
	}

	pub fn side_offset(mut self, offset: f32) -> Self {
		self.placing.side_offset = offset;
		self
	}

	/// 面板宽度;默认 288。
	pub fn width(mut self, width: f32) -> Self {
		self.placing.width = Some(width);
		self
	}

	pub fn collision_padding(mut self, padding: f32) -> Self {
		self.placing.collision_padding = padding;
		self
	}

	/// 装到 [`ContextMenu`] 根下,返回面板元素。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		let panel = menu::mount_content(doc, root, self.render, self.multiple, self.placing);
		doc.set_attr(panel, "aria-label", "Context menu");
		panel
	}
}
