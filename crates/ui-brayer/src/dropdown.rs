//! Dropdown:常驻面板与弹出菜单,行为见 `components/dropdown/craft.md`。引擎在 [`crate::menu`]。
//!
//! 内容用渲染闭包给出,每次变化都重新列一遍全部行;引擎按 [`MenuItem::value`] 保住节点与动画。
//!
//! ```ignore
//! let root = DropdownMenu::new().mount(doc, parent);
//! let trigger = Button::new("Options").mount(doc, root);
//! DropdownTrigger::new().attach(doc, trigger);
//! DropdownContent::new(|rows| {
//!     rows.add(MenuItem::new("Rename"));
//! })
//! .mount(doc, root);
//! ```

use std::rc::Rc;

use brayer::{
	sheet,
	ui::{Document, NodeId, Sheet},
};

pub use crate::menu::{
	MenuAlign as DropdownAlign, MenuEmpty as DropdownEmpty, MenuItem, MenuLabel as DropdownLabel,
	MenuSearch as DropdownSearch, MenuSeparator as DropdownSeparator, MenuSide as DropdownSide,
	MenuSub as DropdownSub, MenuSubContent as DropdownSubContent,
	MenuSubTrigger as DropdownSubTrigger, Rows, is_open, refresh, set_disabled, set_open,
};
use crate::{
	menu::{self, OnOpenChange, Placing, TriggerOptions},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("dropdown.css");

/// 悬停打开前指针要静止的时间(ms)。
const HOVER_REST_MS: f64 = 100.0;

/// 不区分大小写的包含匹配,保持原顺序。
pub fn filter_by_query<'a, T>(
	items: &'a [T],
	query: &str,
	text_of: impl Fn(&T) -> &str,
) -> Vec<&'a T> {
	let needle = query.trim().to_lowercase();
	items
		.iter()
		.filter(|item| needle.is_empty() || text_of(item).to_lowercase().contains(&needle))
		.collect()
}

/// 查询非空且与任何标签都不完全相同时,可以由它新建一项(排在所有匹配之后)。
pub fn can_create(query: &str, labels: impl IntoIterator<Item = impl AsRef<str>>) -> bool {
	let needle = query.trim().to_lowercase();
	!needle.is_empty()
		&& !labels
			.into_iter()
			.any(|label| label.as_ref().to_lowercase() == needle)
}

/// 新建行的文字:`Create “查询”`。
pub fn create_item_label(query: &str) -> String {
	format!("Create “{}”", query.trim())
}

/// 常驻在页面里的菜单面板,没有 trigger、定位和关闭逻辑。
#[derive(Clone)]
pub struct Dropdown {
	render:   Rc<dyn Fn(&mut Rows)>,
	multiple: bool,
	size:     Option<Size>,
	label:    Option<String>,
}

impl Dropdown {
	pub fn new(render: impl Fn(&mut Rows) + 'static) -> Self {
		Self { render: Rc::new(render), multiple: false, size: None, label: None }
	}

	/// 面板的可访问名称。
	pub fn aria_label(mut self, label: impl Into<String>) -> Self {
		self.label = Some(label.into());
		self
	}

	/// 可选行变为复选行,相邻的选中行共用一块背景。
	pub fn multiple(mut self, multiple: bool) -> Self {
		self.multiple = multiple;
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 返回面板元素。渲染闭包读到的数据在面板之外变化后,对它调用 [`refresh`]。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let panel = menu::mount_inline(
			doc,
			parent,
			self.render,
			self.multiple,
			self.size,
			self.label.as_deref(),
		);
		doc.add_class(panel, "zx-dropdown");
		panel
	}
}

/// 弹出菜单的根,持有开合状态。
#[derive(Clone, Default)]
pub struct DropdownMenu {
	open:           Option<bool>,
	default_open:   bool,
	on_open_change: Option<OnOpenChange>,
	disabled:       bool,
	size:           Option<Size>,
}

impl DropdownMenu {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控的打开状态;之后用 [`set_open`] 改。
	pub fn open(mut self, open: bool) -> Self {
		self.open = Some(open);
		self
	}

	pub fn default_open(mut self, open: bool) -> Self {
		self.default_open = open;
		self
	}

	pub fn on_open_change(mut self, f: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_open_change = Some(Rc::new(f));
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 返回根元素;trigger 和 [`DropdownContent`] 装到它下面。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		menu::mount_root(
			doc,
			parent,
			self.size,
			self.disabled,
			self.open,
			self.default_open,
			self.on_open_change,
		)
	}
}

/// 让一个可按元素(通常是 `Button`)打开菜单。
#[derive(Clone, Copy)]
pub struct DropdownTrigger {
	options: TriggerOptions,
}

impl Default for DropdownTrigger {
	fn default() -> Self {
		Self {
			options: TriggerOptions {
				disabled:      false,
				open_on_hover: false,
				delay:         HOVER_REST_MS,
				close_delay:   0.0,
			},
		}
	}
}

impl DropdownTrigger {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.options.disabled = disabled;
		self
	}

	/// 指针停在上面也打开(预览,不移动焦点)。
	pub fn open_on_hover(mut self, open_on_hover: bool) -> Self {
		self.options.open_on_hover = open_on_hover;
		self
	}

	/// 悬停打开前的静止时间(ms)。
	pub fn delay(mut self, ms: f64) -> Self {
		self.options.delay = ms;
		self
	}

	/// 悬停打开的菜单在指针离开后多久关闭(ms)。
	pub fn close_delay(mut self, ms: f64) -> Self {
		self.options.close_delay = ms;
		self
	}

	/// `node` 要在某个 [`DropdownMenu`] 根之内。
	pub fn attach(self, doc: &mut Document, node: NodeId) {
		menu::attach_trigger(doc, node, self.options);
	}
}

/// 弹层面板。
#[derive(Clone)]
pub struct DropdownContent {
	render:   Rc<dyn Fn(&mut Rows)>,
	multiple: bool,
	placing:  Placing,
}

impl DropdownContent {
	pub fn new(render: impl Fn(&mut Rows) + 'static) -> Self {
		Self { render: Rc::new(render), multiple: false, placing: Placing::default() }
	}

	/// 可选行变为复选行:菜单保持打开,相邻的选中行共用一块背景。
	pub fn multiple(mut self, multiple: bool) -> Self {
		self.multiple = multiple;
		self
	}

	pub fn side(mut self, side: DropdownSide) -> Self {
		self.placing.side = side;
		self
	}

	pub fn align(mut self, align: DropdownAlign) -> Self {
		self.placing.align = align;
		self
	}

	pub fn side_offset(mut self, offset: f32) -> Self {
		self.placing.side_offset = offset;
		self
	}

	pub fn align_offset(mut self, offset: f32) -> Self {
		self.placing.align_offset = offset;
		self
	}

	pub fn collision_padding(mut self, padding: f32) -> Self {
		self.placing.collision_padding = padding;
		self
	}

	/// 面板宽度;默认取 288 与 trigger 宽度中较大者。
	pub fn width(mut self, width: f32) -> Self {
		self.placing.width = Some(width);
		self
	}

	/// 装到 [`DropdownMenu`] 根下,返回面板元素。
	pub fn mount(self, doc: &mut Document, root: NodeId) -> NodeId {
		menu::mount_content(doc, root, self.render, self.multiple, self.placing)
	}
}
