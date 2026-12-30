//! 表格,行为见 `components/table/craft.md`。
//!
//! 结构是语义化的 `table` / `thead` / `tbody` / `tr` / `th` / `td`。从下到上三层:选中背景([`Merge`])→
//! 行高亮与表头高亮(两套独立的 [`Highlight`])→ 表格本身。部件按书写顺序装:
//!
//! ```ignore
//! let table = Table::new().mount(doc, parent);
//! let head = TableHeader::mount(doc, table);
//! let row = TableRow::new().mount(doc, head);
//! TableHead::new().text("Name").mount(doc, row);
//! let body = TableBody::mount(doc, table);
//! let row = TableRow::new().index(0).mount(doc, body);
//! TableCell::new().text("Ada").mount(doc, row);
//! ```
//!
//! 行高亮盖到哪里,哪里的分隔线就隐藏:按高亮这一帧画出来的位置判断,不是目标行。
//! `DataTable` 的表身也是本组件,经 [`TableHandle`] 配合。

use std::{
	cell::{Cell, RefCell},
	collections::BTreeSet,
	rc::Rc,
};

use brayer::{
	sheet,
	ui::{
		Document, Event, EventKind, NodeId, PointerButton, PointerType, Sheet, Tag, css::Property, gfx,
	},
};

use crate::{
	primitives::{Highlight, Merge, resize},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("table.css");

/// 高亮动画落定前逐帧对齐分隔线的时长。
const TRACK_MS: f64 = 260.0;
const FRAME_MS: f64 = 8.0;

type Slot = Rc<dyn Fn(&mut Document, NodeId)>;

/// 单元格与表头格内容的对齐。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableAlign {
	#[default]
	Start,
	Center,
	End,
}

impl TableAlign {
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Start => "start",
			Self::Center => "center",
			Self::End => "end",
		}
	}

	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"start" => Some(Self::Start),
			"center" => Some(Self::Center),
			"end" => Some(Self::End),
			_ => None,
		}
	}
}

/// 表格根。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Table {
	size:     Option<Size>,
	selected: Vec<usize>,
	snap_key: String,
}

impl Table {
	pub fn new() -> Self {
		Self::default()
	}

	/// 把所有行固定为 36px 或 28px;不写则跟随外层尺寸设置。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 选中的表体行序号。
	pub fn selected_indices(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
		self.selected = indices.into_iter().collect();
		self
	}

	/// 在增删上方行的同一次更新里改变它,选中背景和高亮当帧跟着行跳到位。
	pub fn snap_key(mut self, key: impl ToString) -> Self {
		self.snap_key = key.to_string();
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-table");
		theme::scope_size(doc, root, self.size);
		doc.append(parent, root);
		let rows = Highlight::attach(doc, root).include_selected();
		let merge = Merge::attach(doc, root);
		let heads = doc.create(Tag::Div);
		doc.add_class(heads, "zx-table-heads");
		doc.append(root, heads);
		let head = Highlight::attach(doc, heads);
		head.add_class(doc, "zx-table-head-fill");
		for fill in fills(doc, heads) {
			let tint = doc.create(Tag::Div);
			doc.add_class(tint, "zx-table-head-tint");
			doc.append(fill, tint);
		}
		let table = doc.create(Tag::Table);
		doc.add_class(table, "zx-table-grid");
		doc.append(heads, table);

		let handle = TableHandle(Rc::new(Inner {
			root,
			heads,
			table,
			rows,
			head,
			merge,
			live: RefCell::new(Live { selected: self.selected.into_iter().collect(), ..Live::default() }),
			snap_key: RefCell::new(self.snap_key),
			scheduled: Cell::new(false),
			ticking: Cell::new(false),
			following: Cell::new(false),
			until: Cell::new(0.0),
			painted: RefCell::default(),
		}));
		doc.set_state(root, handle.clone());
		handle.listen(doc, parent);
		root
	}
}

/// 表头区:里面是不带序号的 [`TableRow`]。
pub struct TableHeader;

impl TableHeader {
	pub fn mount(doc: &mut Document, table: NodeId) -> NodeId {
		section(doc, table, Tag::Thead, "header")
	}
}

/// 表体区:里面是带序号的 [`TableRow`],或一个 [`TableEmpty`]。
pub struct TableBody;

impl TableBody {
	pub fn mount(doc: &mut Document, table: NodeId) -> NodeId {
		section(doc, table, Tag::Tbody, "body")
	}
}

fn section(doc: &mut Document, table: NodeId, tag: Tag, part: &'static str) -> NodeId {
	let element = handle(doc, table).map_or(table, |handle| handle.0.table);
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", part);
	doc.append(element, node);
	node
}

/// 一行。
#[derive(Clone, Copy, Default)]
pub struct TableRow {
	index:     Option<usize>,
	keep_rule: bool,
}

impl TableRow {
	pub fn new() -> Self {
		Self::default()
	}

	/// 表体行的序号;给了才参与高亮和选中。
	pub fn index(mut self, index: usize) -> Self {
		self.index = Some(index);
		self
	}

	/// 表头行:首行被选中时仍保留底线(吸顶表头)。
	pub fn keep_rule(mut self, keep_rule: bool) -> Self {
		self.keep_rule = keep_rule;
		self
	}

	pub fn mount(self, doc: &mut Document, section: NodeId) -> NodeId {
		let row = doc.create(Tag::Tr);
		doc.set_attr(row, "data-part", "row");
		if self.keep_rule {
			doc.set_attr(row, "data-keep-rule", true);
		}
		doc.append(section, row);
		let handle = enclosing(doc, section);
		if let Some(index) = self.index {
			doc.set_attr(row, "data-index", index.to_string());
			if let Some(handle) = &handle
				&& handle.0.live.borrow().selected.contains(&index)
			{
				doc.set_attr(row, "data-selected", true);
			}
		}
		if let Some(handle) = handle {
			handle.schedule(doc);
		}
		row
	}
}

/// 表头格。
#[derive(Clone, Default)]
pub struct TableHead {
	hover_index: Option<usize>,
	align:       TableAlign,
	width:       Option<f32>,
	text:        Option<String>,
}

impl TableHead {
	pub fn new() -> Self {
		Self::default()
	}

	/// 给了就参与表头格高亮。
	pub fn hover_index(mut self, index: usize) -> Self {
		self.hover_index = Some(index);
		self
	}

	pub fn align(mut self, align: TableAlign) -> Self {
		self.align = align;
		self
	}

	/// 固定列宽(px),放不下的内容换行或出省略号。
	pub fn width(mut self, width: f32) -> Self {
		self.width = Some(width);
		self
	}

	pub fn text(mut self, text: impl Into<String>) -> Self {
		self.text = Some(text.into());
		self
	}

	pub fn mount(self, doc: &mut Document, row: NodeId) -> NodeId {
		let head = doc.create(Tag::Th);
		doc.set_attr(head, "data-part", "head");
		doc.set_attr(head, "scope", "col");
		if let Some(index) = self.hover_index {
			doc.set_attr(head, "data-hover-index", index.to_string());
		}
		set_align(doc, head, self.align);
		if let Some(width) = self.width {
			fix_width(doc, head, width);
			doc.set_attr(head, "data-width", width.to_string());
		}
		doc.append(row, head);
		if let Some(text) = &self.text {
			doc.set_text(head, text);
		}
		head
	}
}

/// 单元格。
#[derive(Clone, Default)]
pub struct TableCell {
	align: TableAlign,
	text:  Option<String>,
}

impl TableCell {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn align(mut self, align: TableAlign) -> Self {
		self.align = align;
		self
	}

	pub fn text(mut self, text: impl Into<String>) -> Self {
		self.text = Some(text.into());
		self
	}

	pub fn mount(self, doc: &mut Document, row: NodeId) -> NodeId {
		let cell = doc.create(Tag::Td);
		doc.set_attr(cell, "data-part", "cell");
		set_align(doc, cell, self.align);
		doc.append(row, cell);
		if let Some(text) = &self.text {
			doc.set_text(cell, text);
		}
		cell
	}
}

fn set_align(doc: &mut Document, cell: NodeId, align: TableAlign) {
	if align != TableAlign::Start {
		doc.set_attr(cell, "data-align", align.as_str());
	}
}

/// 定宽列三个都要给:只给宽度时自动表格布局仍会把它压窄或撑宽。
fn fix_width(doc: &mut Document, cell: NodeId, width: f32) {
	doc
		.style(cell)
		.set(Property::Width, width)
		.set(Property::MinWidth, width)
		.set(Property::MaxWidth, width);
}

/// 空状态:整行一个跨列的单元格。
#[derive(Clone, Default)]
pub struct TableEmpty {
	columns:     usize,
	title:       Option<String>,
	description: Option<String>,
	children:    Option<Slot>,
	action:      Option<Slot>,
	rows:        Option<usize>,
}

impl TableEmpty {
	/// `columns` 是表格的列数。
	pub fn new(columns: usize) -> Self {
		Self { columns, ..Self::default() }
	}

	pub fn title(mut self, title: impl Into<String>) -> Self {
		self.title = Some(title.into());
		self
	}

	/// 一句话说明数据从哪里来。
	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = Some(description.into());
		self
	}

	/// 说明与操作之间的额外内容。
	pub fn children(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.children = Some(Rc::new(build));
		self
	}

	/// 操作区,一般是一个按钮。
	pub fn action(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.action = Some(Rc::new(build));
		self
	}

	/// 占几行的高度,默认 3。
	pub fn rows(mut self, rows: usize) -> Self {
		self.rows = Some(rows);
		self
	}

	pub fn mount(self, doc: &mut Document, body: NodeId) -> NodeId {
		let row = doc.create(Tag::Tr);
		doc.set_attr(row, "data-part", "empty-row");
		doc.append(body, row);
		let cell = doc.create(Tag::Td);
		doc.set_attr(cell, "data-part", "empty");
		doc.set_attr(cell, "colspan", self.columns.to_string());
		if let Some(rows) = self.rows {
			doc.style(cell).var("--zx-table-empty-rows", rows.to_string().as_str());
		}
		doc.append(row, cell);
		let content = doc.create(Tag::Div);
		doc.set_attr(content, "data-part", "empty-content");
		doc.append(cell, content);
		for (part, text) in
			[("empty-title", self.title.as_ref()), ("empty-description", self.description.as_ref())]
		{
			if let Some(text) = text {
				let line = doc.create(Tag::P);
				doc.set_attr(line, "data-part", part);
				doc.append(content, line);
				doc.set_text(line, text);
			}
		}
		if let Some(children) = &self.children {
			children(doc, content);
		}
		if let Some(action) = &self.action {
			let slot = doc.create(Tag::Div);
			doc.set_attr(slot, "data-part", "empty-action");
			doc.append(content, slot);
			action(doc, slot);
		}
		if let Some(handle) = enclosing(doc, body) {
			handle.schedule(doc);
		}
		row
	}
}

/// 选中的表体行。
pub fn set_selected_indices(
	doc: &mut Document,
	table: NodeId,
	indices: impl IntoIterator<Item = usize>,
) {
	let Some(handle) = handle(doc, table) else { return };
	let selected: BTreeSet<usize> = indices.into_iter().collect();
	if handle.0.live.borrow().selected == selected {
		return;
	}
	for row in handle.body_rows(doc) {
		let Some(index) = index_of(doc, row) else { continue };
		if selected.contains(&index) {
			doc.set_attr(row, "data-selected", true);
		} else {
			doc.remove_attr(row, "data-selected");
		}
	}
	handle.0.live.borrow_mut().selected = selected;
	handle.selection_changed(doc);
}

/// 见 [`Table::snap_key`]。
pub fn set_snap_key(doc: &mut Document, table: NodeId, key: impl ToString) {
	let Some(handle) = handle(doc, table) else { return };
	let key = key.to_string();
	if *handle.0.snap_key.borrow() == key {
		return;
	}
	*handle.0.snap_key.borrow_mut() = key;
	handle.snap(doc);
}

/// 把行高亮移到 `row`,之后指针移动前滚动不会抢走它(键盘移动行之后用)。
pub fn highlight_row(doc: &mut Document, table: NodeId, row: NodeId) {
	if let Some(handle) = handle(doc, table) {
		handle.set_active(doc, Some(row));
	}
}

/// 表格根上的句柄。
pub(crate) fn handle(doc: &Document, table: NodeId) -> Option<TableHandle> {
	doc.state::<TableHandle>(table).cloned()
}

fn enclosing(doc: &Document, node: NodeId) -> Option<TableHandle> {
	doc.inclusive_ancestors(node)
		.find_map(|n| doc.state::<TableHandle>(n))
		.cloned()
}

fn index_of(doc: &Document, row: NodeId) -> Option<usize> {
	doc.attr(row, "data-index")?.text()?.parse().ok()
}

fn fills(doc: &Document, container: NodeId) -> impl Iterator<Item = NodeId> + use<> {
	let found: Vec<NodeId> = doc
		.children(container)
		.iter()
		.copied()
		.filter(|&n| doc.has_class(n, "zx-highlight"))
		.collect();
	found.into_iter()
}

#[derive(Default)]
struct Live {
	selected:     BTreeSet<usize>,
	/// 按下的表头格。
	pressed:      Option<NodeId>,
	/// 指针在表上的最后位置。
	pointer:      Option<gfx::Vec2>,
	/// 键盘接管了行高亮:指针移动前滚动不换行。
	keyboard:     bool,
	/// 已经监听过滚动的祖先。
	scrollers:    Vec<NodeId>,
	hidden:       Vec<NodeId>,
	rect:         Option<gfx::Rect>,
}

struct Inner {
	root:      NodeId,
	heads:     NodeId,
	table:     NodeId,
	rows:      Highlight,
	head:      Highlight,
	merge:     Merge,
	live:      RefCell<Live>,
	snap_key:  RefCell<String>,
	scheduled: Cell<bool>,
	ticking:   Cell<bool>,
	/// 行在滑动,高亮每帧重新对位。
	following: Cell<bool>,
	until:     Cell<f64>,
	painted:   RefCell<Option<Painted>>,
}

/// 逐帧对齐时回调,参数是亮着的行高亮此刻的位置。
type Painted = Rc<dyn Fn(&mut Document, Option<gfx::Rect>)>;

/// 同一张表的另一个句柄;`DataTable` 用它登记行、移动高亮、读取高亮位置。
#[derive(Clone)]
pub(crate) struct TableHandle(Rc<Inner>);

impl TableHandle {
	/// 行高亮的两块填充:随行标记装在它们里面,跟着高亮滑动。
	pub(crate) fn fills(&self, doc: &Document) -> Vec<NodeId> {
		fills(doc, self.0.root).collect()
	}

	/// 行高亮或选中一变就按帧回调,盖在行上的层(渐隐带)靠它补底色。
	pub(crate) fn on_paint(&self, f: Painted) {
		*self.0.painted.borrow_mut() = Some(f);
	}

	/// 拖选时选中背景走 `fast`。`Merge` 只能切到 `fast`,所以只在开始时调用。
	pub(crate) fn fast_selection(&self) {
		let _ = self.0.merge.clone().fast();
	}

	/// 这个表头格打开着弹层:高亮停在它上面。
	pub(crate) fn set_open_head(&self, doc: &mut Document, head: Option<NodeId>) {
		match head {
			Some(head) => {
				doc.set_attr(self.0.heads, "data-open", true);
				self.0.head.set_held(true);
				self.0.head.set_active(doc, Some(head));
			},
			None => {
				doc.remove_attr(self.0.heads, "data-open");
				self.0.head.set_held(false);
				self.0.head.clear(doc);
			},
		}
	}

	/// 拖动表头期间藏起整套表头高亮。
	pub(crate) fn set_head_hidden(&self, doc: &mut Document, hidden: bool) {
		if hidden {
			doc.set_attr(self.0.root, "data-head-hidden", true);
		} else {
			doc.remove_attr(self.0.root, "data-head-hidden");
		}
	}

	/// 下一次摆放直接到位:行换了位置、按住方向键。
	pub(crate) fn snap(&self, doc: &mut Document) {
		self.0.rows.refresh(doc);
		self.0.head.refresh(doc);
		self.0.merge.refresh(doc);
		self.track(doc);
	}

	/// 键盘移动行高亮。
	pub(crate) fn set_active(&self, doc: &mut Document, row: Option<NodeId>) {
		self.0.live.borrow_mut().keyboard = true;
		self.0.rows.set_active(doc, row);
		self.track(doc);
	}

	/// 行增删或选中变化后调用;同一帧里多次调用只处理一次。
	pub(crate) fn schedule(&self, doc: &mut Document) {
		if self.0.scheduled.replace(true) {
			return;
		}
		let this = self.clone();
		doc.after_layout(self.0.root, move |doc| this.sync(doc));
	}

	/// 选中集合变了:分隔线当帧切换,两帧后恢复过渡。
	pub(crate) fn selection_changed(&self, doc: &mut Document) {
		let root = self.0.root;
		doc.set_attr(root, "data-rules-instant", true);
		doc.after_for(root, 2.0 * FRAME_MS, move |doc| doc.remove_attr(root, "data-rules-instant"));
		self.schedule(doc);
	}

	fn sections(&self, doc: &Document) -> impl Iterator<Item = NodeId> + use<> {
		doc.children(self.0.table).to_vec().into_iter()
	}

	fn all_rows(&self, doc: &Document) -> Vec<NodeId> {
		let mut rows = Vec::new();
		for section in self.sections(doc) {
			rows.extend(doc.children(section).iter().copied().filter(|&n| doc.node(n).tag() == Some(Tag::Tr)));
		}
		rows
	}

	fn body_rows(&self, doc: &Document) -> Vec<NodeId> {
		self.all_rows(doc)
			.into_iter()
			.filter(|&row| doc.attr(row, "data-index").is_some())
			.collect()
	}

	/// 登记新行与表头格,更新合并背景、分隔线、定宽列与空状态宽度。
	fn sync(&self, doc: &mut Document) {
		self.0.scheduled.set(false);
		let rows = self.all_rows(doc);
		let body: Vec<NodeId> =
			rows.iter().copied().filter(|&row| doc.attr(row, "data-index").is_some()).collect();
		for &row in &body {
			self.0.rows.add(doc, row);
		}
		let mut widths: Vec<Option<f32>> = Vec::new();
		for &row in &rows {
			for cell in doc.children(row).to_vec() {
				if doc.attr(cell, "data-hover-index").is_some() {
					self.0.head.add(doc, cell);
				}
				if doc.node(cell).tag() == Some(Tag::Th) {
					widths.push(doc.attr(cell, "data-width").and_then(|v| v.text()?.parse().ok()));
				}
			}
		}
		// 定宽列:表头格给的值抄到同列的表体格上。
		if widths.iter().any(Option::is_some) {
			for &row in &body {
				for (cell, width) in doc.children(row).to_vec().into_iter().zip(&widths) {
					if let Some(width) = *width {
						fix_width(doc, cell, width);
						doc.set_attr(cell, "data-clamped", true);
					}
				}
			}
		}
		for pair in rows.windows(2) {
			let (row, next) = (pair[0], pair[1]);
			// 吸顶表头的底线是它自己的边界,首行选中时保留。
			let mark = doc.attr(next, "data-selected").is_some() && doc.attr(row, "data-keep-rule").is_none();
			toggle(doc, row, "data-before-selected", mark);
		}
		if let Some(&last) = rows.last() {
			toggle(doc, last, "data-before-selected", false);
		}
		self.0.merge.update(doc, &body);
		self.fit_empty(doc);
		self.track(doc);
	}

	/// 表格比可见区宽时,空状态的内容盒留在视野里。
	fn fit_empty(&self, doc: &mut Document) {
		let Some(parent) = doc.parent(self.0.root) else { return };
		let width = doc.client_size(parent).w;
		if width <= 0.0 {
			return;
		}
		for section in self.sections(doc) {
			for row in doc.children(section).to_vec() {
				if doc.attr(row, "data-part").and_then(|v| v.text()).as_deref() != Some("empty-row") {
					continue;
				}
				for cell in doc.children(row).to_vec() {
					for content in doc.children(cell).to_vec() {
						doc.style(content).set(Property::MaxWidth, width);
					}
				}
			}
		}
	}

	fn listen(&self, doc: &mut Document, parent: NodeId) {
		let root = self.0.root;
		let this = self.clone();
		resize::watch(doc, root, move |doc| {
			this.fit_empty(doc);
			this.track(doc);
		});
		let this = self.clone();
		resize::watch(doc, parent, move |doc| {
			if doc.contains(this.0.root) {
				this.fit_empty(doc);
			}
		});
		let this = self.clone();
		doc.on(root, EventKind::PointerMove, move |doc, ev| this.pointer(doc, ev));
		for kind in [EventKind::PointerLeave, EventKind::FocusOut, EventKind::KeyDown] {
			let this = self.clone();
			doc.on(root, kind, move |doc, ev| {
				if ev.kind == EventKind::PointerLeave && ev.target == this.0.root {
					this.0.live.borrow_mut().pointer = None;
				}
				this.track(doc);
			});
		}
		let this = self.clone();
		doc.on(root, EventKind::FocusIn, move |doc, ev| {
			// 键盘聚焦行或行内控件:高亮接管,滚动不换行。
			if doc.node(ev.target).element_state.contains(brayer::ui::ElementState::FOCUS_VISIBLE) {
				this.0.live.borrow_mut().keyboard = true;
			}
			this.track(doc);
		});
		let this = self.clone();
		doc.on(root, EventKind::Click, move |doc, _| this.track(doc));

		let heads = self.0.heads;
		let this = self.clone();
		doc.on(heads, EventKind::PointerDown, move |doc, ev| {
			if ev.button != PointerButton::Primary {
				return;
			}
			let cell = doc
				.inclusive_ancestors(ev.target)
				.take_while(|&n| n != this.0.heads)
				.find(|&n| doc.attr(n, "data-hover-index").is_some());
			this.0.live.borrow_mut().pressed = cell;
			this.press(doc);
		});
		let this = self.clone();
		doc.on(heads, EventKind::PointerMove, move |doc, _| {
			if this.0.live.borrow().pressed.is_some() {
				this.press(doc);
			}
		});
		for kind in [EventKind::PointerUp, EventKind::PointerCancel] {
			let this = self.clone();
			doc.on(heads, kind, move |doc, _| {
				this.0.live.borrow_mut().pressed = None;
				doc.remove_attr(this.0.heads, "data-pressed");
			});
		}
	}

	fn press(&self, doc: &mut Document) {
		let pressed = self.0.live.borrow().pressed;
		let on = pressed.is_some() && pressed == self.0.head.active();
		toggle(doc, self.0.heads, "data-pressed", on);
	}

	fn pointer(&self, doc: &mut Document, ev: &Event) {
		if ev.pointer.kind == PointerType::Touch {
			return;
		}
		{
			let mut live = self.0.live.borrow_mut();
			let at = gfx::Vec2::new(ev.x, ev.y);
			if live.pointer != Some(at) {
				live.keyboard = false;
			}
			live.pointer = Some(at);
		}
		self.hook_scroll(doc);
		self.track(doc);
	}

	/// 指针不动时滚动,亮着的行跟着指针下的内容走。滚动事件不冒泡,逐个祖先监听。
	fn hook_scroll(&self, doc: &mut Document) {
		let fresh: Vec<NodeId> = {
			let live = self.0.live.borrow();
			doc.inclusive_ancestors(self.0.root)
				.skip(1)
				.filter(|n| !live.scrollers.contains(n))
				.collect()
		};
		if fresh.is_empty() {
			return;
		}
		self.0.live.borrow_mut().scrollers.extend_from_slice(&fresh);
		for node in fresh {
			let this = self.clone();
			doc.on(node, EventKind::Scroll, move |doc, _| this.scrolled(doc));
		}
	}

	fn scrolled(&self, doc: &mut Document) {
		if !doc.contains(self.0.root) {
			return;
		}
		let at = {
			let live = self.0.live.borrow();
			live.pointer.filter(|_| !live.keyboard)
		};
		if let Some(at) = at {
			let row = doc.hit_test(at.x, at.y).and_then(|hit| {
				doc.inclusive_ancestors(hit)
					.find(|&n| doc.attr(n, "data-index").is_some() && enclosing(doc, n).is_some_and(|h| h.0.root == self.0.root))
			});
			self.0.rows.hover(doc, row);
		}
		self.track(doc);
	}

	/// 行在滑动(键盘移动行、行序归位):这一轮跟踪里高亮逐帧贴住它。
	pub(crate) fn follow(&self, doc: &mut Document) {
		self.0.following.set(true);
		self.track(doc);
	}

	/// 接下来一段时间逐帧对齐分隔线和随行的绘制。
	pub(crate) fn track(&self, doc: &mut Document) {
		self.0.until.set(doc.now + TRACK_MS);
		if self.0.ticking.replace(true) {
			return;
		}
		let this = self.clone();
		doc.after_layout(self.0.root, move |doc| this.tick(doc));
	}

	fn tick(&self, doc: &mut Document) {
		if self.0.following.get() {
			self.0.rows.refresh(doc);
		}
		let rect = fills(doc, self.0.root)
			.find(|&fill| doc.attr(fill, "data-state").and_then(|v| v.text()).as_deref() == Some("on"))
			.map(|fill| doc.rect(fill).raw());
		let previous = std::mem::replace(&mut self.0.live.borrow_mut().rect, rect);
		self.paint_rules(doc, rect);
		let painted = self.0.painted.borrow().clone();
		if let Some(painted) = painted {
			painted(doc, rect);
		}
		if doc.now < self.0.until.get() || previous != rect {
			let this = self.clone();
			doc.after_for(self.0.root, FRAME_MS, move |doc| this.tick(doc));
		} else {
			self.0.ticking.set(false);
			self.0.following.set(false);
		}
	}

	fn paint_rules(&self, doc: &mut Document, fill: Option<gfx::Rect>) {
		let hidden: Vec<NodeId> = match fill {
			Some(fill) => self
				.all_rows(doc)
				.into_iter()
				.filter(|&row| {
					let rect = doc.rect_now(row).raw();
					let bottom = rect.y + rect.h;
					bottom >= fill.y - 1.5 && bottom <= fill.y + fill.h + 1.5
				})
				.collect(),
			None => Vec::new(),
		};
		let previous = std::mem::take(&mut self.0.live.borrow_mut().hidden);
		for &row in &previous {
			if !hidden.contains(&row) && doc.contains(row) {
				doc.remove_attr(row, "data-rule-hidden");
			}
		}
		for &row in &hidden {
			if !previous.contains(&row) {
				doc.set_attr(row, "data-rule-hidden", true);
			}
		}
		self.0.live.borrow_mut().hidden = hidden;
	}
}

fn toggle(doc: &mut Document, node: NodeId, name: &str, on: bool) {
	let has = doc.attr(node, name).is_some();
	if on && !has {
		doc.set_attr(node, name, true);
	} else if !on && has {
		doc.remove_attr(node, name);
	}
}
