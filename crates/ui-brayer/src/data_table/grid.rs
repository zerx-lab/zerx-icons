//! `DataTable`:表头、表身、行的鼠标与键盘交互、单元格编辑、子行、行拖动和加载态。
//!
//! 状态全部在 [`DataTableState`] 里,这里订阅它、按行 id 增量更新节点:数据没变的行原样保留,
//! 编辑器不重建,焦点不丢。

use std::{
	cell::{Cell, RefCell},
	collections::{BTreeSet, HashMap},
	rc::Rc,
};

use brayer::{
	ui::{
		Code, Document, Event, EventKind, Key, Modifiers, NodeId, PointerButton, PointerType, Tag,
		css::Property, css::Transform,
	},
};

use super::{
	cells::{self, Editor},
	head,
	layout::Layout,
	model::*,
	reorder::{self, Reorder},
	state::{Core, DataTableState},
};
use crate::{
	button::{Button, ButtonVariant},
	checkbox::{self, Checkbox},
	context_menu::{ContextMenu, ContextMenuContent, ContextMenuTrigger},
	dialog::{self, Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogSize, DialogTitle},
	dropdown::{DropdownAlign, DropdownContent, DropdownMenu, DropdownTrigger, MenuItem},
	glyphs::Glyph,
	menu::Rows,
	table::{self, Table, TableBody, TableCell, TableEmpty, TableHeader, TableRow},
	theme::{self, Size},
	tooltip::{Tooltip, TooltipSide},
};

const DRAG_THRESHOLD: f32 = 4.0;
/// 编辑器失焦后隔这么久再放开冻结的行序:弹层关闭把焦点还给触发器需要时间。
const RELEASE_MS: f64 = 60.0;
const EDGE: f32 = 48.0;
/// 横向渐隐带的宽度,编辑前滚动时要避开。
const FADE: f32 = 48.0;
const SKELETON_WIDTHS: [u8; 7] = [72, 56, 88, 64, 48, 80, 60];

/// 单元格的纵向对齐。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellAlign {
	/// 有两行或换行列时顶对齐,否则居中。
	#[default]
	Auto,
	Center,
	Top,
}

/// 没有行时表身里的内容。
#[derive(Clone, Default)]
pub struct DataTableEmpty {
	pub(super) title:       Option<String>,
	pub(super) description: Option<String>,
	pub(super) action:      Option<Rc<dyn Fn(&mut Document, NodeId)>>,
}

impl DataTableEmpty {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn title(mut self, title: impl Into<String>) -> Self {
		self.title = Some(title.into());
		self
	}

	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = Some(description.into());
		self
	}

	pub fn action(mut self, action: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.action = Some(Rc::new(action));
		self
	}
}

/// 一次单元格改动。
pub struct DataTableCellEdit<R> {
	pub row_id:    String,
	pub row:       R,
	pub column_id: String,
	pub value:     Value,
}

/// 一次行移动:交给 [`move_rows`] 应用到数据上。
pub struct DataTableRowMove<R> {
	pub rows:      Vec<R>,
	pub row_ids:   Vec<String>,
	pub target:    R,
	pub target_id: String,
	pub place:     Place,
}

type OnRow = Rc<dyn Fn(&mut Document, &RowData)>;
type OnEdit = Rc<dyn Fn(&mut Document, &str, &RowData, &str, Value)>;
type OnMove = Rc<dyn Fn(&mut Document, Vec<String>, String, Place)>;
type OnAction = Rc<dyn Fn(&mut Document)>;

#[derive(Clone, Default)]
pub(super) struct Options {
	pub size:            Option<Size>,
	pub resize_columns:  bool,
	pub reorder_columns: bool,
	pub cell_align:      CellAlign,
	pub fill:            bool,
	pub loading:         bool,
	pub loading_rows:    Option<usize>,
	pub row_hover:       Option<bool>,
	pub empty:           DataTableEmpty,
	pub label:           Option<String>,
	on_row_click:        Option<OnRow>,
	pub on_cell_edit:    Option<OnEdit>,
	on_row_reorder:      Option<OnMove>,
	on_undo:             Option<OnAction>,
	on_redo:             Option<OnAction>,
}

/// 表头和表身。
#[must_use = "调用 `mount` 才会显示"]
pub struct DataTable<R> {
	state:   DataTableState<R>,
	options: Options,
}

fn typed<R: Clone + 'static>(row: &RowData) -> R {
	row.downcast_ref::<R>().expect("列定义与数据是同一个行类型").clone()
}

impl<R: Clone + PartialEq + 'static> DataTable<R> {
	pub fn new(state: &DataTableState<R>) -> Self {
		Self { state: state.clone(), options: Options::default() }
	}

	pub fn size(mut self, size: Size) -> Self {
		self.options.size = Some(size);
		self
	}

	/// 拖表头右缘调列宽。
	pub fn resize_columns(mut self, resize: bool) -> Self {
		self.options.resize_columns = resize;
		self
	}

	/// 拖表头或 `Alt + ←/→` 移动列。
	pub fn reorder_columns(mut self, reorder: bool) -> Self {
		self.options.reorder_columns = reorder;
		self
	}

	pub fn cell_align(mut self, align: CellAlign) -> Self {
		self.options.cell_align = align;
		self
	}

	/// 占满父级弹性列,表头吸顶,纵横都在表内滚动。
	pub fn fill(mut self, fill: bool) -> Self {
		self.options.fill = fill;
		self
	}

	pub fn loading(mut self, loading: bool) -> Self {
		self.options.loading = loading;
		self
	}

	pub fn loading_rows(mut self, rows: usize) -> Self {
		self.options.loading_rows = Some(rows);
		self
	}

	/// 不写时,行能响应点击才显示悬停底色。
	pub fn row_hover(mut self, hover: bool) -> Self {
		self.options.row_hover = Some(hover);
		self
	}

	pub fn empty(mut self, empty: DataTableEmpty) -> Self {
		self.options.empty = empty;
		self
	}

	pub fn aria_label(mut self, label: impl Into<String>) -> Self {
		self.options.label = Some(label.into());
		self
	}

	pub fn on_row_click(mut self, f: impl Fn(&mut Document, R) + 'static) -> Self {
		self.options.on_row_click = Some(Rc::new(move |doc, row| f(doc, typed(row))));
		self
	}

	/// 给了它,`editable` 的列才能编辑。
	pub fn on_cell_edit(mut self, f: impl Fn(&mut Document, DataTableCellEdit<R>) + 'static) -> Self {
		self.options.on_cell_edit = Some(Rc::new(move |doc, row_id, row, column_id, value| {
			f(doc, DataTableCellEdit {
				row_id: row_id.to_owned(),
				row: typed(row),
				column_id: column_id.to_owned(),
				value,
			});
		}));
		self
	}

	/// 给了它,手柄列才能移动行。表格只回报移动,不自己改数据。
	pub fn on_row_reorder(mut self, f: impl Fn(&mut Document, DataTableRowMove<R>) + 'static) -> Self {
		let core = self.state.core();
		self.options.on_row_reorder = Some(Rc::new(move |doc, ids, target_id, place| {
			let rows = ids.iter().filter_map(|id| core.node(id)).map(|n| typed(&n.row)).collect();
			let Some(target) = core.node(&target_id).map(|n| typed(&n.row)) else { return };
			f(doc, DataTableRowMove { rows, row_ids: ids, target, target_id, place });
		}));
		self
	}

	pub fn on_undo(mut self, f: impl Fn(&mut Document) + 'static) -> Self {
		self.options.on_undo = Some(Rc::new(f));
		self
	}

	pub fn on_redo(mut self, f: impl Fn(&mut Document) + 'static) -> Self {
		self.options.on_redo = Some(Rc::new(f));
		self
	}

	/// 返回表格根节点。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		Grid::mount(doc, parent, self.state.core(), self.options)
	}
}

/// 改加载态。
pub fn set_loading(doc: &mut Document, table: NodeId, loading: bool) {
	let Some(grid) = doc.state::<Rc<Grid>>(table).cloned() else { return };
	if grid.loading.replace(loading) != loading {
		grid.render(doc);
		if !loading {
			doc.set_attr(grid.root, "data-loaded", true);
		}
	}
}

/// 一行的节点。
struct RowNode {
	node:     NodeId,
	row:      RowData,
	depth:    usize,
	/// 建行时的子行数:展开按钮和它的提示按它画。
	children: usize,
	cells:    Vec<CellNode>,
	expander: Option<NodeId>,
	checkbox: Option<NodeId>,
}

struct CellNode {
	td:     NodeId,
	/// 设宽度的内容盒。
	boxed:  NodeId,
	editor: Option<Editor>,
}

/// 编辑期间冻结的行序,和引起冻结的单元格。
struct Held {
	cell:  NodeId,
	order: Vec<String>,
}

#[derive(Default)]
pub(super) struct Dom {
	pub columns: Vec<Column>,
	pub heads:   Vec<head::HeadNode>,
	col_key:     String,
	rows:        HashMap<String, RowNode>,
	/// 当前显示的行 id,按顺序。
	pub order:   Vec<String>,
	/// `TableEmpty` 或骨架行。
	extra:       Vec<NodeId>,
	/// 编辑期间冻结的行序。
	held:        Option<Held>,
	/// roving tab stop。
	active:      Option<String>,
	/// Shift 范围选择的锚点。
	anchor:      Option<String>,
}

struct SelectDrag {
	pointer: u32,
	start:   String,
	base:    Vec<String>,
	value:   bool,
}

struct RowDrag {
	pointer: u32,
	id:      String,
	origin:  (f32, f32),
	moving:  Vec<String>,
	ghost:   Option<NodeId>,
	/// 副本未位移时的顶边与高度(窗口坐标)。
	frame:   (f32, f32),
	drop:    Option<(String, Place)>,
}

pub(super) struct Grid {
	pub core:    Core,
	pub options: Options,
	pub loading: Cell<bool>,
	pub root:    NodeId,
	pub viewport: NodeId,
	pub table:   NodeId,
	pub head_row: NodeId,
	pub body:    NodeId,
	pub drop_line: NodeId,
	row_line:    NodeId,
	dialog:      NodeId,
	pub dom:     RefCell<Dom>,
	pub layout:  RefCell<Layout>,
	select_drag: RefCell<Option<SelectDrag>>,
	row_drag:    RefCell<Option<RowDrag>>,
	/// 排序中拖行时待确认的移动。
	pending:     RefCell<Option<(Vec<String>, String, Place)>>,
	releasing:   Cell<u64>,
	/// 全表共用的行右键菜单根(`display: contents`)。
	context:     NodeId,
	/// 右键菜单指向的行:id 与 `tr`。
	context_row: Rc<RefCell<Option<(String, NodeId)>>>,
	/// 指针最后所在的位置,与上次按键之后它是否移动过。
	pointer:       Cell<(f32, f32)>,
	pointer_moved: Cell<bool>,
}

/// 页面上最后用过(按下或聚焦过)的表:焦点落回页面本体时,撤销与重做仍归它。
#[derive(Default)]
struct LastUsed(Option<NodeId>);

/// 表认的快捷键修饰键:`⌘` 或 `Ctrl`,两个平台都认。
fn command(mods: Modifiers) -> bool {
	mods.primary || mods.secondary
}

/// 会作用在指针所在行上的按键。
fn row_key(key: Key, mods: Modifiers) -> bool {
	match key {
		Key::Up | Key::Down => true,
		Key::Left | Key::Right => mods.alt,
		Key::Home | Key::End | Key::Enter | Key::Space | Key::Escape | Key::Char('x' | 'X') => true,
		Key::Char('a' | 'A') => command(mods),
		_ => false,
	}
}

fn element(doc: &mut Document, parent: NodeId, tag: Tag, part: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", part);
	doc.append(parent, node);
	node
}

fn flag(doc: &mut Document, node: NodeId, name: &str, on: bool) {
	if on {
		doc.set_attr(node, name, "");
	} else {
		doc.remove_attr(node, name);
	}
}

impl Grid {
	fn mount(doc: &mut Document, parent: NodeId, core: Core, options: Options) -> NodeId {
		theme::use_sheet(doc, &super::SHEET);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-data-table");
		theme::scope_size(doc, root, options.size);
		flag(doc, root, "data-fill", options.fill);
		flag(doc, root, "data-row-click", options.on_row_click.is_some());
		doc.append(parent, root);
		let viewport = element(doc, root, Tag::Div, "viewport");
		let context_row: Rc<RefCell<Option<(String, NodeId)>>> = Rc::default();
		let current = context_row.clone();
		let context = ContextMenu::new()
			.on_open_change(move |doc, open| {
				if let Some((_, tr)) = *current.borrow() {
					flag(doc, tr, "data-menu-open", open);
				}
			})
			.mount(doc, viewport);
		let mut frame = Table::new();
		if let Some(size) = options.size {
			frame = frame.size(size);
		}
		let frame = frame.mount(doc, context);
		let header = TableHeader::mount(doc, frame);
		let head_row = TableRow::new().keep_rule(options.fill).mount(doc, header);
		let body = TableBody::mount(doc, frame);
		if let Some(label) = &options.label {
			doc.set_attr(root, "aria-label", label.clone());
		}
		for side in ["start", "end", "bottom"] {
			if side == "bottom" && !options.fill {
				continue;
			}
			let fade = element(doc, root, Tag::Div, "fade");
			doc.set_attr(fade, "data-side", side);
			doc.set_attr(fade, "aria-hidden", "true");
			element(doc, fade, Tag::Div, "tint");
		}
		if let Some(handle) = table::handle(doc, frame) {
			let body = body;
			handle.on_paint(Rc::new(move |doc, fill| super::layout::tint(doc, root, body, fill)));
		}
		let drop_line = element(doc, root, Tag::Div, "drop-line");
		let row_line = element(doc, root, Tag::Div, "row-line");
		let dialog = Dialog::new().mount(doc, root);
		let grid = Rc::new(Grid {
			loading: Cell::new(options.loading),
			options,
			root,
			viewport,
			table: frame,
			head_row,
			body,
			drop_line,
			row_line,
			dialog,
			dom: RefCell::default(),
			layout: RefCell::default(),
			select_drag: RefCell::default(),
			row_drag: RefCell::default(),
			pending: RefCell::default(),
			releasing: Cell::new(0),
			context,
			context_row,
			pointer: Cell::default(),
			pointer_moved: Cell::default(),
			core,
		});
		grid.context_menu(doc);
		core_element(&grid, root);
		doc.set_state(root, grid.clone());
		grid.sort_dialog(doc);
		grid.listen(doc);
		let this = grid.clone();
		grid.core.subscribe(root, move |doc| this.render(doc));
		grid.render(doc);
		root
	}

	fn columns_key(&self, columns: &[Column]) -> String {
		let pinning = self.core.view(|view| view.pinning.clone());
		let mut key = String::new();
		for column in columns {
			let side = if pinning.left.contains(&column.id) {
				'l'
			} else if pinning.right.contains(&column.id) {
				'r'
			} else {
				' '
			};
			let lines = self.core.lines_of(column).map_or("", Lines::as_str);
			key.push_str(&format!("{}:{lines}{side}|", column.id));
		}
		key.push_str(if self.core.chip_rows() > 0 { "f" } else { "" });
		key.push_str(if self.core.has_sub_rows() { "t" } else { "" });
		key
	}

	fn has(columns: &[Column], helper: Helper) -> bool {
		columns.iter().any(|c| c.helper == Some(helper))
	}

	fn selectable(&self) -> bool {
		Self::has(&self.dom.borrow().columns, Helper::Select)
	}

	fn movable_rows(&self) -> bool {
		self.options.on_row_reorder.is_some() && Self::has(&self.dom.borrow().columns, Helper::Handle)
	}

	/// 画出来的行里有展开的子行。
	pub(super) fn has_nested_rows(&self) -> bool {
		self.dom.borrow().rows.values().any(|row| row.depth > 0)
	}

	/// 行是否进 Tab 顺序。
	fn focusable(&self) -> bool {
		self.selectable()
			|| self.options.on_row_click.is_some()
			|| self.movable_rows()
			|| self.core.has_sub_rows()
	}

	pub(super) fn render(self: &Rc<Self>, doc: &mut Document) {
		if !doc.contains(self.root) {
			return;
		}
		let view = self.core.snapshot();
		let key = self.columns_key(&view.visible);
		let rebuild = self.dom.borrow().col_key != key;
		let refocus = if rebuild { self.focused_head(doc) } else { None };
		if rebuild {
			let old: Vec<NodeId> = {
				let mut dom = self.dom.borrow_mut();
				dom.columns = view.visible.clone();
				dom.col_key = key;
				dom.order.clear();
				dom.heads.clear();
				dom.rows.drain().map(|(_, row)| row.node).collect()
			};
			for node in old {
				doc.remove(node);
			}
			for child in doc.children(self.head_row).to_vec() {
				doc.remove(child);
			}
			let heads = head::build(doc, self, &view.visible);
			self.dom.borrow_mut().heads = heads;
			self.markers(doc);
		} else {
			self.dom.borrow_mut().columns = view.visible.clone();
		}
		self.root_attrs(doc, &view.visible);
		head::update(doc, self);
		self.render_rows(doc, &view.rows);
		self.schedule_layout(doc);
		if let Some((column, resizer)) = refocus {
			self.focus_head(doc, &column, resizer);
		}
	}

	/// 焦点所在的表头:列 id,以及焦点是否在抓取条上。
	fn focused_head(&self, doc: &Document) -> Option<(String, bool)> {
		let focused = doc.focused()?;
		let dom = self.dom.borrow();
		let head = dom.heads.iter().find(|head| doc.inclusive_ancestors(focused).any(|n| n == head.th))?;
		let resizer = doc.attr(focused, "data-part").and_then(|v| v.text()).as_deref() == Some("resizer");
		Some((head.column.clone(), resizer))
	}

	/// 表头整行重建后把焦点交还给同一列,键盘才能接着移动或调宽。
	fn focus_head(&self, doc: &mut Document, column: &str, resizer: bool) {
		let Some(th) = self.dom.borrow().heads.iter().find(|head| head.column == column).map(|h| h.th)
		else {
			return;
		};
		let selector = if resizer {
			"[data-part='resizer']"
		} else {
			":is(button[data-part='head-content'], [data-part='checkbox'])"
		};
		if let Some(&control) = doc.query_all_in(th, selector).unwrap_or_default().first() {
			doc.focus(control);
		}
	}

	/// 随行高亮滑动的空框与手柄:没固定的勾选列和手柄列用它们提示当前行可操作。
	fn markers(&self, doc: &mut Document) {
		let Some(handle) = table::handle(doc, self.table) else { return };
		let pinned = self.core.view(|v| v.pinning.left.clone());
		let shown = |id: &str| !pinned.iter().any(|each| each == id);
		let marker_box = self.selectable() && shown("__select");
		let marker_grip = self.movable_rows() && shown("__handle");
		for fill in handle.fills(doc) {
			for child in doc.children(fill).to_vec() {
				doc.remove(child);
			}
			if marker_box {
				element(doc, fill, Tag::Span, "marker-box");
			}
			if marker_grip {
				let grip = element(doc, fill, Tag::Span, "marker-grip");
				Glyph::Grip.mount(doc, grip);
			}
		}
	}

	fn root_attrs(&self, doc: &mut Document, columns: &[Column]) {
		let top = match self.options.cell_align {
			CellAlign::Top => true,
			CellAlign::Center => false,
			CellAlign::Auto => columns
				.iter()
				.any(|c| matches!(self.core.lines_of(c), Some(Lines::Two | Lines::Wrap))),
		};
		doc.set_attr(self.root, "data-align", if top { "top" } else { "center" });
		let hover = self.options.row_hover.unwrap_or_else(|| {
			self.focusable()
				|| Self::has(columns, Helper::Actions)
				|| Self::has(columns, Helper::Handle)
				|| (self.options.on_cell_edit.is_some() && columns.iter().any(|c| c.editable))
		});
		if hover {
			doc.remove_attr(self.root, "data-row-hover");
		} else {
			doc.set_attr(self.root, "data-row-hover", "off");
		}
		flag(doc, self.root, "data-has-handle", Self::has(columns, Helper::Handle));
		let table = doc.parent(self.head_row).and_then(|header| doc.parent(header));
		if let Some(table) = table {
			if self.focusable() {
				let role = if self.core.has_sub_rows() { "treegrid" } else { "grid" };
				doc.set_attr(table, "role", role);
				doc.set_attr(table, "aria-rowcount", (self.core.view(|v| v.total) + 1).to_string());
				if Self::has(columns, Helper::Select) {
					doc.set_attr(table, "aria-multiselectable", "true");
				}
			}
			if let Some(label) = &self.options.label {
				doc.set_attr(table, "aria-label", label.clone());
			}
			if self.loading.get() {
				doc.set_attr(table, "aria-busy", "true");
			} else {
				doc.remove_attr(table, "aria-busy");
			}
		}
	}

	fn clear_extra(&self, doc: &mut Document) {
		let extra = std::mem::take(&mut self.dom.borrow_mut().extra);
		for node in extra {
			doc.remove(node);
		}
	}

	fn render_rows(self: &Rc<Self>, doc: &mut Document, rows: &[Node]) {
		self.clear_extra(doc);
		let loading = self.loading.get();
		let mut ids: Vec<String> = if loading {
			Vec::new()
		} else if let Some(held) = &self.dom.borrow().held {
			held.order.iter().filter(|id| self.core.node(id).is_some()).cloned().collect()
		} else {
			rows.iter().map(|n| n.id.clone()).collect()
		};
		let nodes: Vec<Node> = ids.iter().filter_map(|id| self.core.node(id)).collect();
		ids = nodes.iter().map(|n| n.id.clone()).collect();

		let gone: Vec<NodeId> = {
			let mut dom = self.dom.borrow_mut();
			let keep: BTreeSet<&String> = ids.iter().collect();
			let stale: Vec<String> =
				dom.rows.keys().filter(|id| !keep.contains(id)).cloned().collect();
			stale.iter().filter_map(|id| dom.rows.remove(id)).map(|row| row.node).collect()
		};
		let focused_gone = doc
			.focused()
			.is_some_and(|f| gone.iter().any(|&row| doc.inclusive_ancestors(f).any(|n| n == row)));
		for node in gone {
			doc.remove(node);
		}

		for node in &nodes {
			let fresh = match self.dom.borrow().rows.get(&node.id) {
				Some(row) => row.depth != node.depth || row.children != node.children.len(),
				None => true,
			};
			if fresh {
				if let Some(old) = self.dom.borrow_mut().rows.remove(&node.id) {
					doc.remove(old.node);
				}
				let row = self.build_row(doc, node);
				self.dom.borrow_mut().rows.insert(node.id.clone(), row);
			} else {
				self.update_row(doc, node);
			}
		}

		// 只挪位置不对的行,带焦点的行尽量不动。
		for (at, id) in ids.iter().enumerate() {
			let Some(row) = self.dom.borrow().rows.get(id).map(|r| r.node) else { continue };
			let current = doc.children(self.body).get(at).copied();
			if current != Some(row) {
				doc.insert_before(self.body, row, current);
			}
		}
		self.dom.borrow_mut().order = ids.clone();
		self.row_states(doc, &nodes);

		if loading {
			self.skeleton(doc);
		} else if ids.is_empty() {
			self.empty_state(doc);
		}
		if focused_gone && let Some(row) = self.active_row() {
			doc.focus(row);
		}
	}

	/// 行的序号、选中、展开、引导线和 tab stop。
	fn row_states(&self, doc: &mut Document, nodes: &[Node]) {
		let selection = self.core.view(|view| view.selection.clone());
		let expanded = self.core.expanded();
		let focusable = self.focusable();
		let selectable = self.selectable();
		let tree = self.core.has_sub_rows();
		let offset = self.core.view(|v| v.page_index) * self.core.page_size() + 2;
		let active = {
			let dom = self.dom.borrow();
			dom.active
				.clone()
				.filter(|id| dom.rows.contains_key(id))
				.or_else(|| dom.order.first().cloned())
		};
		self.dom.borrow_mut().active.clone_from(&active);
		let mut selected_indices = Vec::new();
		for (index, node) in nodes.iter().enumerate() {
			let dom = self.dom.borrow();
			let Some(row) = dom.rows.get(&node.id) else { continue };
			let selected = selection.contains(&node.id);
			if selected {
				selected_indices.push(index);
			}
			doc.set_attr(row.node, "data-index", index.to_string());
			let open = !node.children.is_empty()
				&& match &expanded {
					Expanded::All => true,
					Expanded::Ids(list) => list.contains(&node.id),
				};
			flag(doc, row.node, "data-expanded", open);
			let in_group = nodes.get(index + 1).is_some_and(|next| next.depth > 0);
			flag(doc, row.node, "data-group-inner", in_group);
			if focusable {
				let stop = active.as_ref() == Some(&node.id);
				doc.set_attr(row.node, "tabindex", if stop { "0" } else { "-1" });
				doc.set_attr(row.node, "aria-rowindex", (index + offset).to_string());
				if selectable {
					doc.set_attr(row.node, "aria-selected", if selected { "true" } else { "false" });
				}
				if tree {
					doc.set_attr(row.node, "aria-level", (node.depth + 1).to_string());
					if !node.children.is_empty() {
						doc.set_attr(row.node, "aria-expanded", if open { "true" } else { "false" });
					}
					doc.set_attr(row.node, "aria-posinset", node.position.to_string());
					doc.set_attr(row.node, "aria-setsize", node.siblings.to_string());
				}
			}
			if let Some(checkbox) = row.checkbox {
				let mut all = Vec::new();
				subtree_ids(node, &mut all);
				let partial =
					!selected && !node.children.is_empty() && all.iter().any(|id| selection.contains(id));
				checkbox::set_checked(doc, checkbox, selected);
				checkbox::set_indeterminate(doc, checkbox, partial);
			}
			if let Some(expander) = row.expander {
				doc.set_attr(expander, "aria-expanded", if open { "true" } else { "false" });
				let count = node.children.len();
				let noun = if count == 1 { "sub-row" } else { "sub-rows" };
				let verb = if open { "Collapse" } else { "Expand" };
				doc.set_attr(expander, "aria-label", format!("{verb} {count} {noun}"));
			}
			if tree {
				let guide = if open {
					Some("start")
				} else if node.depth > 0 {
					Some(if in_group { "line" } else { "end" })
				} else {
					None
				};
				let first = dom.columns.iter().position(Column::is_data);
				if let Some(cell) = first.and_then(|at| row.cells.get(at)) {
					match guide {
						Some(guide) => doc.set_attr(cell.td, "data-guide", guide),
						None => doc.remove_attr(cell.td, "data-guide"),
					}
				}
			}
		}
		table::set_selected_indices(doc, self.table, selected_indices);
		head::update_select_all(doc, self);
	}

	fn build_row(self: &Rc<Self>, doc: &mut Document, node: &Node) -> RowNode {
		let columns = self.dom.borrow().columns.clone();
		let tr = TableRow::new().index(0).mount(doc, self.body);
		doc.set_attr(tr, "data-row-id", node.id.clone());
		if Self::has(&columns, Helper::Select) {
			doc.set_attr(tr, "data-selectable", "");
		}
		if !node.children.is_empty() {
			doc.set_attr(tr, "data-expandable", "");
		}
		let first = columns.iter().position(Column::is_data);
		let mut row = RowNode {
			node:     tr,
			row:      node.row.clone(),
			depth:    node.depth,
			children: node.children.len(),
			cells:    Vec::with_capacity(columns.len()),
			expander: None,
			checkbox: None,
		};
		for (at, column) in columns.iter().enumerate() {
			let td = TableCell::new().align(column.align).mount(doc, tr);
			doc.set_attr(td, "data-column", column.id.clone());
			head::pin(doc, self, td, column);
			let boxed = element(doc, td, Tag::Div, "box");
			let mut editor = None;
			match column.helper {
				Some(Helper::Select) => {
					doc.set_attr(td, "data-helper", "select");
					let line = element(doc, boxed, Tag::Span, "line-box");
					let checkbox = Checkbox::new().mount(doc, line);
					doc.set_attr(checkbox, "aria-label", "Select row");
					doc.set_attr(checkbox, "tabindex", "-1");
					doc.set_style(checkbox, "pointer-events: none");
					Tooltip::new("Select")
						.shortcut("x")
						.side(TooltipSide::Top)
						.hoverable(false)
						.attach(doc, line);
					row.checkbox = Some(checkbox);
				},
				Some(Helper::Handle) => {
					doc.set_attr(td, "data-helper", "handle");
					if self.options.on_row_reorder.is_some() && node.depth == 0 {
						let handle = element(doc, boxed, Tag::Button, "handle");
						doc.set_attr(handle, "type", "button");
						doc.set_attr(handle, "tabindex", "-1");
						doc.set_attr(handle, "aria-label", "Drag to move row");
						doc.set_attr(handle, "aria-keyshortcuts", "Alt+ArrowUp Alt+ArrowDown");
						Glyph::Grip.mount(doc, handle);
						Tooltip::new("Drag to move")
							.shortcut("alt+arrowup+arrowdown")
							.side(TooltipSide::Top)
							.hoverable(false)
							.attach(doc, handle);
					}
				},
				Some(Helper::Actions) => {
					doc.set_attr(td, "data-helper", "actions");
					let line = element(doc, boxed, Tag::Span, "line-box");
					let menu = DropdownMenu::new()
						.on_open_change(move |doc, open| flag(doc, tr, "data-menu-open", open))
						.mount(doc, line);
					let button = Button::icon(Glyph::Dots)
						.variant(ButtonVariant::Ghost)
						.label(column.label.clone().unwrap_or_else(|| "Row actions".to_owned()))
						.mount(doc, menu);
					doc.set_attr(button, "data-part", "row-actions");
					DropdownTrigger::new().attach(doc, button);
					let render = self.row_menu(node.id.clone(), column);
					DropdownContent::new(render)
						.width(224.0)
						.align(DropdownAlign::End)
						.mount(doc, menu);
				},
				None => {
					editor = self.build_cell(doc, td, boxed, column, node, first == Some(at), &mut row);
				},
			}
			row.cells.push(CellNode { td, boxed, editor });
		}
		if columns.iter().any(|c| c.helper == Some(Helper::Actions)) {
			let (this, id) = (Rc::downgrade(self), node.id.clone());
			ContextMenuTrigger::new()
				.on_open(move |_| {
					if let Some(this) = this.upgrade() {
						*this.context_row.borrow_mut() = Some((id.clone(), tr));
					}
				})
				.attach(doc, tr);
		}
		row
	}

	/// 右键菜单内容按打开时记下的行生成。
	fn context_menu(self: &Rc<Self>, doc: &mut Document) {
		let this = Rc::downgrade(self);
		ContextMenuContent::new(move |rows: &mut Rows| {
			let Some(this) = this.upgrade() else { return };
			let Some((id, _)) = this.context_row.borrow().clone() else { return };
			let columns = this.dom.borrow().columns.clone();
			if let Some(column) = columns.iter().find(|c| c.helper == Some(Helper::Actions)) {
				this.row_menu(id, column)(rows);
			}
		})
		.width(224.0)
		.mount(doc, self.context);
	}

	/// ⋯ 与右键共用的菜单内容。
	fn row_menu(&self, id: String, column: &Column) -> impl Fn(&mut Rows) + use<> {
		let (core, actions) = (self.core.clone(), column.actions.clone());
		move |rows: &mut Rows| {
			let (Some(actions), Some(node)) = (&actions, core.node(&id)) else { return };
			for action in actions(&*node.row) {
				let select = action.on_select.clone();
				let mut item = MenuItem::new(action.label.clone())
					.destructive(action.destructive)
					.disabled(action.disabled)
					.on_select(move |doc| select(doc));
				if let Some(icon) = action.icon {
					item = item.icon(icon);
				}
				rows.add(item);
			}
		}
	}

	#[allow(clippy::too_many_arguments, reason = "一个单元格的全部上下文")]
	fn build_cell(
		self: &Rc<Self>,
		doc: &mut Document,
		td: NodeId,
		boxed: NodeId,
		column: &Column,
		node: &Node,
		first: bool,
		row: &mut RowNode,
	) -> Option<Editor> {
		if matches!(column.kind, Some(ColumnType::Number | ColumnType::Date)) {
			doc.set_attr(td, "data-numeric", "");
		}
		let mut parent = boxed;
		if first && self.core.has_sub_rows() {
			parent = element(doc, boxed, Tag::Div, "tree");
			let slot = element(doc, parent, Tag::Span, "expander-slot");
			if !node.children.is_empty() {
				let expander = element(doc, slot, Tag::Button, "expander");
				doc.set_attr(expander, "type", "button");
				doc.set_attr(expander, "tabindex", "-1");
				Glyph::ChevronRight.mount(doc, expander);
				let (core, id) = (self.core.clone(), node.id.clone());
				doc.on(expander, EventKind::Click, move |doc, ev| {
					ev.stop();
					let open = match core.expanded() {
						Expanded::All => true,
						Expanded::Ids(list) => list.contains(&id),
					};
					core.set_expanded(doc, &id, !open);
				});
				let count = node.children.len();
				Tooltip::new(format!("Expand {count}")).hoverable(false).attach(doc, expander);
				row.expander = Some(expander);
			}
		}
		let lines = self.core.lines_of(column);
		if column.editable && self.options.on_cell_edit.is_some() {
			doc.set_attr(td, "data-editable", "");
			doc.set_attr(td, "data-editor", column.kind.unwrap_or(ColumnType::Text).as_str());
			let (this, id, column_id) = (self.clone(), node.id.clone(), column.id.clone());
			let change: cells::OnChange = Rc::new(move |doc, value| {
				if let (Some(edit), Some(node)) = (&this.options.on_cell_edit, this.core.node(&id)) {
					edit(doc, &id, &node.row, &column_id, value);
				}
			});
			Some(cells::editor(doc, parent, column, &node.row, lines, change))
		} else {
			let content = element(doc, parent, Tag::Div, "cell-content");
			if let Some(lines) = lines {
				doc.set_attr(content, "data-lines", lines.as_str());
			}
			cells::display(doc, content, column, &node.row, lines);
			None
		}
	}

	/// 数据变了的行原地更新:编辑器写新值,只读内容重画。
	fn update_row(&self, doc: &mut Document, node: &Node) {
		let mut dom = self.dom.borrow_mut();
		let Dom { rows, columns, .. } = &mut *dom;
		let Some(row) = rows.get_mut(&node.id) else { return };
		if Rc::ptr_eq(&row.row, &node.row) || self.core.rows_equal(&*row.row, &*node.row) {
			row.row = node.row.clone();
			return;
		}
		row.row = node.row.clone();
		let lines: Vec<Option<Lines>> = columns.iter().map(|c| self.core.lines_of(c)).collect();
		for ((column, cell), lines) in columns.iter().zip(&row.cells).zip(lines) {
			if column.helper.is_some() {
				continue;
			}
			match &cell.editor {
				Some(editor) => (editor.update)(doc, &column.value_of(&*node.row), &node.row),
				None => {
					let content = find_part(doc, cell.boxed, "cell-content");
					if let Some(content) = content {
						for child in doc.children(content).to_vec() {
							doc.remove(child);
						}
						doc.set_text(content, "");
						cells::display(doc, content, column, &node.row, lines);
					}
				},
			}
		}
	}

	fn skeleton(&self, doc: &mut Document) {
		let columns = self.dom.borrow().columns.clone();
		let count = self.options.loading_rows.unwrap_or_else(|| self.core.page_size());
		let mut extra = Vec::with_capacity(count);
		for index in 0..count {
			let tr = TableRow::new().mount(doc, self.body);
			doc.set_attr(tr, "aria-hidden", "true");
			for (at, column) in columns.iter().enumerate() {
				let td = TableCell::new().align(column.align).mount(doc, tr);
				doc.set_attr(td, "data-column", column.id.clone());
				head::pin(doc, self, td, column);
				if let Some(helper) = column.helper {
					doc.set_attr(td, "data-helper", helper.as_str());
				}
				let boxed = element(doc, td, Tag::Div, "box");
				match column.helper {
					Some(Helper::Select) => {
						let bone = element(doc, boxed, Tag::Span, "skeleton");
						doc.set_attr(bone, "data-box", "");
					},
					Some(_) => {},
					None => {
						let bone = element(doc, boxed, Tag::Span, "skeleton");
						let width = SKELETON_WIDTHS[(index * 3 + at) % SKELETON_WIDTHS.len()];
						doc.set_style(bone, &format!("width: {width}%"));
					},
				}
			}
			extra.push(tr);
		}
		self.dom.borrow_mut().extra = extra;
	}

	fn empty_state(&self, doc: &mut Document) {
		let empty = &self.options.empty;
		let columns = self.dom.borrow().columns.len();
		let rows = self.core.page_size().min(self.core.total_unfiltered()).max(1);
		let filters = self.core.filters().len();
		let mut state = TableEmpty::new(columns)
			.rows(rows)
			.title(empty.title.clone().unwrap_or_else(|| "No results".to_owned()));
		let fallback = filters > 0 && empty.description.is_none() && empty.action.is_none();
		if let Some(description) = empty.description.clone() {
			state = state.description(description);
		} else if fallback {
			state = state.description("Remove a filter to see more.");
		}
		if let Some(action) = empty.action.clone() {
			state = state.action(move |doc, slot| action(doc, slot));
		} else if fallback {
			let core = self.core.clone();
			state = state.action(move |doc, slot| {
				let core = core.clone();
				Button::new(if filters == 1 { "Clear filter" } else { "Clear filters" })
					.variant(ButtonVariant::Ghost)
					.size(crate::button::ButtonSize::Compact)
					.on_click(move |doc| core.set_column_filters(doc, Vec::new()))
					.mount(doc, slot);
			});
		}
		let node = state.mount(doc, self.body);
		self.dom.borrow_mut().extra = vec![node];
	}

	fn schedule_layout(self: &Rc<Self>, doc: &mut Document) {
		let this = self.clone();
		doc.after_layout(self.root, move |doc| super::layout::run(doc, &this));
	}

	/* ── 行 ── */

	fn row_node(&self, id: &str) -> Option<NodeId> {
		self.dom.borrow().rows.get(id).map(|row| row.node)
	}

	fn active_row(&self) -> Option<NodeId> {
		let dom = self.dom.borrow();
		dom.active.as_ref().and_then(|id| dom.rows.get(id)).map(|row| row.node)
	}

	/// 节点所在的行 id。
	fn row_of(&self, doc: &Document, node: NodeId) -> Option<String> {
		let dom = self.dom.borrow();
		doc.inclusive_ancestors(node).find_map(|n| {
			dom.rows.iter().find(|(_, row)| row.node == n).map(|(id, _)| id.clone())
		})
	}

	/// 纵坐标 `y` 所在的行。
	fn row_at(&self, doc: &mut Document, y: f32) -> Option<String> {
		let order = self.dom.borrow().order.clone();
		order.into_iter().find(|id| {
			self.row_node(id).is_some_and(|row| {
				let rect = doc.rect(row).raw();
				y >= rect.y && y < rect.y + rect.h
			})
		})
	}

	fn set_active(&self, doc: &mut Document, id: &str) {
		if !self.focusable() {
			return;
		}
		let previous = self.dom.borrow_mut().active.replace(id.to_owned());
		if let Some(row) = previous.filter(|p| p != id).and_then(|p| self.row_node(&p)) {
			doc.set_attr(row, "tabindex", "-1");
		}
		if let Some(row) = self.row_node(id) {
			doc.set_attr(row, "tabindex", "0");
		}
	}

	fn focus_row(&self, doc: &mut Document, id: &str) {
		let Some(row) = self.row_node(id) else { return };
		self.set_active(doc, id);
		doc.focus(row);
		table::highlight_row(doc, self.table, row);
		doc.scroll_into_view(row, brayer::ui::ScrollBlock::Nearest);
	}

	/// 切换一行;按着 Shift 且锚点在本页时,把锚点到本行之间设成同一状态。
	fn toggle(&self, doc: &mut Document, id: &str, range: bool) {
		if !self.selectable() {
			return;
		}
		let selected = self.core.view(|v| v.selection.contains(id));
		let order = self.dom.borrow().order.clone();
		let anchor = self.dom.borrow().anchor.clone();
		let span = anchor.filter(|a| range && a != id).and_then(|a| {
			let from = order.iter().position(|each| *each == a)?;
			let to = order.iter().position(|each| each == id)?;
			Some(order[from.min(to)..=from.max(to)].to_vec())
		});
		let ids = span.unwrap_or_else(|| vec![id.to_owned()]);
		self.dom.borrow_mut().anchor = Some(id.to_owned());
		self.core.select(doc, &ids, !selected, None);
	}

	/// `Shift + ↑/↓`:以锚点为一端扩大或缩小范围。
	fn extend(&self, doc: &mut Document, from: &str, to: &str) {
		let order = self.dom.borrow().order.clone();
		let anchor = self.dom.borrow().anchor.clone().unwrap_or_else(|| from.to_owned());
		self.dom.borrow_mut().anchor = Some(anchor.clone());
		let index = |id: &str| order.iter().position(|each| each == id);
		let (Some(a), Some(f), Some(t)) = (index(&anchor), index(from), index(to)) else { return };
		let old: BTreeSet<&String> = order[a.min(f)..=a.max(f)].iter().collect();
		let new: BTreeSet<&String> = order[a.min(t)..=a.max(t)].iter().collect();
		let removed: Vec<String> = old.difference(&new).map(|id| (*id).clone()).collect();
		let added: Vec<String> = new.iter().map(|id| (*id).clone()).collect();
		if !removed.is_empty() {
			self.core.select(doc, &removed, false, None);
		}
		self.core.select(doc, &added, true, None);
	}

	/* ── 事件 ── */

	fn listen(self: &Rc<Self>, doc: &mut Document) {
		let this = self.clone();
		doc.on(self.body, EventKind::Click, move |doc, ev| this.click(doc, ev));
		let this = self.clone();
		doc.on(self.root, EventKind::KeyDown, move |doc, ev| this.key(doc, ev, None));
		// 捕获阶段:抢在组合框之前,弹层关着时 `Esc` 只结束编辑,不清空它的值。
		let this = self.clone();
		doc.on_capture(self.body, EventKind::KeyDown, move |doc, ev| this.editor_key(doc, ev));

		let this = self.clone();
		doc.on(self.body, EventKind::FocusIn, move |doc, ev| {
			if let Some(id) = this.row_of(doc, ev.target) {
				this.set_active(doc, &id);
			}
			let Some(cell) = this.editor_of(doc, ev.target) else { return };
			// 只有编辑器冻结行序:展开按钮和链接拿到焦点时立刻放开,子行当场出现。
			let passive = doc.inclusive_ancestors(ev.target).take_while(|&n| n != cell).any(|n| {
				matches!(
					doc.attr(n, "data-part").and_then(|v| v.text()).as_deref(),
					Some("expander" | "link")
				)
			});
			if passive {
				this.unfreeze(doc);
			} else {
				this.hold(doc, cell);
			}
		});
		// 捕获阶段:先滚进可视区,编辑框再按滚后的位置决定要不要浮起。
		let this = self.clone();
		doc.on_capture(self.body, EventKind::FocusIn, move |doc, ev| {
			if let Some(cell) = this.editor_of(doc, ev.target) {
				this.reveal(doc, cell);
			}
		});
		let this = self.clone();
		doc.on(self.body, EventKind::FocusOut, move |doc, ev| {
			if this.editor_of(doc, ev.target).is_some() {
				this.release(doc);
			}
		});

		let this = self.clone();
		doc.on(self.body, EventKind::PointerDown, move |doc, ev| this.pointer_down(doc, ev));
		let this = self.clone();
		doc.on(self.body, EventKind::PointerMove, move |doc, ev| this.pointer_move(doc, ev));
		for (kind, commit) in [(EventKind::PointerUp, true), (EventKind::PointerCancel, false)] {
			let this = self.clone();
			doc.on(self.body, kind, move |doc, _| this.pointer_end(doc, commit));
		}

		for kind in [EventKind::PointerDown, EventKind::FocusIn] {
			let root = self.root;
			doc.on(root, kind, move |doc, _| doc.ext::<LastUsed>().0 = Some(root));
		}
		let this = self.clone();
		doc.on(self.root, EventKind::PointerMove, move |_, ev| {
			if ev.pointer.kind != PointerType::Touch && this.pointer.replace((ev.x, ev.y)) != (ev.x, ev.y) {
				this.pointer_moved.set(true);
			}
		});
		let this = self.clone();
		let page = doc.root();
		doc.on(page, EventKind::KeyDown, move |doc, ev| {
			if doc.contains(this.root) && !ev.is_prevented() {
				this.page_key(doc, ev, page);
			}
		});

		// 拖行或拖选途中的 `Esc` 先放回。
		let this = self.clone();
		doc.on_capture(page, EventKind::KeyDown, move |doc, ev| {
			if ev.key == Some(Key::Escape) && doc.contains(this.root) && this.cancel_drag(doc) {
				ev.prevent();
				ev.stop();
			}
		});

		let this = self.clone();
		doc.on(self.viewport, EventKind::Scroll, move |doc, _| super::layout::scrolled(doc, &this));
		let this = self.clone();
		crate::primitives::resize::watch(doc, self.root, move |doc| super::layout::run(doc, &this));

		if self.options.reorder_columns {
			let this = self.clone();
			let items = Rc::new(move |_: &mut Document| head::movable(&this));
			let this = self.clone();
			let start = Rc::new(move |doc: &mut Document, id: &str| {
				if let Some(handle) = table::handle(doc, this.table) {
					handle.set_head_hidden(doc, true);
				}
				for td in this.column_cells(id) {
					doc.set_attr(td, "data-reorder-source", "");
				}
			});
			let this = self.clone();
			let end = Rc::new(move |doc: &mut Document| {
				if let Some(handle) = table::handle(doc, this.table) {
					handle.set_head_hidden(doc, false);
				}
				for td in doc.query_all_in(this.body, "td[data-reorder-source]").unwrap_or_default() {
					doc.remove_attr(td, "data-reorder-source");
				}
			});
			let this = self.clone();
			let ghost = Rc::new(move |doc: &mut Document, id: &str, ghost: NodeId| {
				head::ghost(doc, &this, id, ghost);
			});
			let core = self.core.clone();
			reorder::attach(doc, self.viewport, Reorder {
				horizontal: true,
				handle: None,
				ignore: Some("resizer"),
				items,
				line: Some(self.drop_line),
				on_start: Some(start),
				on_end: Some(end),
				ghost: Some(ghost),
				on_move: Rc::new(move |doc, id, before| core.move_column(doc, id, before.as_deref())),
				keys: true,
			});
		}
	}

	/// 整格都是编辑器:点内边距或高行里的空白等同点控件。
	fn press_cell(&self, doc: &mut Document, target: NodeId) {
		let Some(cell) = self.editor_of(doc, target) else { return };
		// 弹层里的内容和遮挡层的点击也冒泡到这里,它们不算点单元格。
		let elsewhere = doc.inclusive_ancestors(target).take_while(|&n| n != cell).any(|n| {
			matches!(doc.node(n).tag(), Some(Tag::Button | Tag::A | Tag::Input | Tag::Textarea | Tag::Label))
				|| doc.node(n).has_class("zx-menu-shield".into())
				|| doc
					.attr(n, "role")
					.and_then(|v| v.text())
					.is_some_and(|role| matches!(&*role, "menu" | "listbox" | "dialog"))
		});
		if elsewhere {
			return;
		}
		let find = |doc: &Document, selector| {
			doc.query_all_in(cell, selector).unwrap_or_default().first().copied()
		};
		let Some(control) = find(doc, "[data-part='editor'] :is(textarea, input)")
			.or_else(|| find(doc, "[data-part='editor'] button"))
		else {
			return;
		};
		// 弹层在按下时已经打开(松开落在遮挡层上,单击就记在单元格上):再点一次会把它关掉。
		if doc.attr(control, "aria-expanded").and_then(|v| v.text()).as_deref() == Some("true") {
			return;
		}
		doc.focus(control);
		if doc.node(control).tag() == Some(Tag::Textarea) {
			let end = doc.input_value(control).len();
			doc.select_input_range(control, end, end);
		} else {
			doc.click(control);
		}
	}

	/// 编辑前把整格横向滚进可视区,避开还能滚一侧的渐隐带。
	fn reveal(&self, doc: &mut Document, cell: NodeId) {
		if doc.attr(cell, "data-pinned").is_some() {
			return;
		}
		let view = doc.rect(self.viewport).raw();
		let bounds = doc.rect(cell).raw();
		let inset = |doc: &mut Document, side: &str, fade: &str| -> f32 {
			let pinned: f32 = doc
				.query_all_in(self.root, &format!("thead [data-pinned='{side}']"))
				.unwrap_or_default()
				.into_iter()
				.map(|head| doc.box_size(head).w)
				.sum();
			pinned + if doc.attr(self.root, fade).is_some() { FADE } else { 0.0 }
		};
		let left = view.x + inset(doc, "left", "data-fade-start");
		let right = view.x + view.w - inset(doc, "right", "data-fade-end");
		let by = if bounds.x < left {
			bounds.x - left
		} else if bounds.x + bounds.w > right {
			(bounds.x + bounds.w - right).min(bounds.x - left)
		} else {
			return;
		};
		let offset = doc.scrolled_offset_in(self.table, self.viewport);
		doc.scroll_to(self.viewport, -offset.x + by, -offset.y, brayer::ui::ScrollBehavior::Instant);
	}

	fn click(self: &Rc<Self>, doc: &mut Document, ev: &mut Event) {
		self.press_cell(doc, ev.target);
		let Some(on_click) = self.options.on_row_click.clone() else { return };
		let Some(id) = self.row_of(doc, ev.target) else { return };
		let control = doc.inclusive_ancestors(ev.target).take_while(|&n| n != self.body).any(|n| {
			matches!(doc.node(n).tag(), Some(Tag::Button | Tag::A | Tag::Input | Tag::Textarea))
				|| doc.attr(n, "data-helper").is_some()
				|| doc.attr(n, "data-editable").is_some()
		});
		if !control && let Some(node) = self.core.node(&id) {
			on_click(doc, &node.row);
		}
	}

	/// 焦点所在的可编辑单元格。
	fn editor_of(&self, doc: &Document, node: NodeId) -> Option<NodeId> {
		doc.inclusive_ancestors(node)
			.take_while(|&n| n != self.body)
			.find(|&n| doc.attr(n, "data-editable").is_some())
	}

	fn hold(self: &Rc<Self>, doc: &mut Document, cell: NodeId) {
		self.releasing.set(self.releasing.get() + 1);
		// 焦点换到另一个单元格:上一次编辑已经结束,行先归位再按现在的顺序冻结。
		if self.dom.borrow().held.as_ref().is_some_and(|held| held.cell != cell) {
			self.unfreeze(doc);
		}
		let mut dom = self.dom.borrow_mut();
		if dom.held.is_none() {
			dom.held = Some(Held { cell, order: dom.order.clone() });
		}
	}

	fn release(self: &Rc<Self>, doc: &mut Document) {
		let ticket = self.releasing.get() + 1;
		self.releasing.set(ticket);
		let this = self.clone();
		doc.after_for(self.root, RELEASE_MS, move |doc| {
			if this.releasing.get() != ticket {
				return;
			}
			let busy = doc.focused().is_some_and(|f| this.editor_of(doc, f).is_some());
			if !busy {
				this.unfreeze(doc);
			}
		});
	}

	/// 放开冻结的行序,行归到排序、筛选后的位置。
	fn unfreeze(self: &Rc<Self>, doc: &mut Document) {
		if self.dom.borrow_mut().held.take().is_none() {
			return;
		}
		let tops = self.tops(doc);
		self.render(doc);
		self.flip(doc, &tops);
	}

	/// 当前各行的顶边,移动后做落位过渡。
	fn tops(&self, doc: &mut Document) -> HashMap<String, f32> {
		let rows: Vec<(String, NodeId)> =
			self.dom.borrow().rows.iter().map(|(id, row)| (id.clone(), row.node)).collect();
		rows.into_iter().map(|(id, node)| (id, doc.rect(node).raw().y)).collect()
	}

	fn flip(&self, doc: &mut Document, before: &HashMap<String, f32>) {
		let rows: Vec<(String, NodeId)> =
			self.dom.borrow().rows.iter().map(|(id, row)| (id.clone(), row.node)).collect();
		let mut moved = Vec::new();
		for (id, node) in rows {
			let Some(&old) = before.get(&id) else { continue };
			let delta = old - doc.rect(node).raw().y;
			if delta.abs() >= 0.5 {
				doc.style(node).set(Property::Translate, Transform::translate(0.0, f64::from(delta)));
				moved.push(node);
			}
		}
		if moved.is_empty() {
			return;
		}
		// 先让起点生效,下一帧再挂过渡滑回原位。
		let (owner, table) = (self.root, self.table);
		doc.after_layout(owner, move |doc| {
			doc.after_for(owner, 0.0, move |doc| {
				if let Some(handle) = table::handle(doc, table) {
					handle.follow(doc);
				}
				for &node in &moved {
					if doc.contains(node) {
						doc.set_attr(node, "data-reorder-id", "row");
						doc.set_attr(node, "data-shifting", "");
						doc.style(node).clear(Property::Translate);
					}
				}
			});
		});
	}

	/// 结束编辑:焦点回到所在行。
	fn editor_key(self: &Rc<Self>, doc: &mut Document, ev: &mut Event) {
		// 弹层开着时 `Enter` / `Esc` 归弹层。
		if self.editor_of(doc, ev.target).is_none()
			|| doc.attr(ev.target, "aria-expanded").and_then(|v| v.text()).as_deref() == Some("true")
		{
			return;
		}
		let textarea = doc.node(ev.target).tag() == Some(Tag::Textarea);
		let link = doc.attr(ev.target, "data-part").and_then(|v| v.text()).as_deref() == Some("link");
		if ev.key == Some(Key::F(2)) && link {
			ev.prevent();
			ev.stop();
			let cell = self.editor_of(doc, ev.target);
			let field = cell.and_then(|cell| find_tag(doc, cell, Tag::Textarea));
			if let Some(field) = field {
				doc.focus(field);
			}
			return;
		}
		let ends = ev.key == Some(Key::Escape)
			|| (ev.key == Some(Key::Enter) && textarea && !ev.mods.shift);
		if !ends {
			return;
		}
		ev.prevent();
		ev.stop();
		match self.row_of(doc, ev.target).filter(|_| self.focusable()) {
			Some(id) => self.focus_row(doc, &id),
			None => doc.blur(),
		}
	}

	/// 表外收到的按键:焦点在页面本体上时,撤销重做归最后用过的表,行键作用在指针下的行;
	/// `⌘A` 在指针位于表上时也生效,焦点在行、输入框、对话框、菜单里除外。
	fn page_key(self: &Rc<Self>, doc: &mut Document, ev: &mut Event, page: NodeId) {
		let Some(key) = ev.key else { return };
		let hovered = doc.hovered_within(page);
		let all = command(ev.mods)
			&& !ev.mods.alt
			&& matches!(key, Key::Char('a' | 'A'))
			&& hovered.is_some_and(|node| doc.inclusive_ancestors(node).any(|n| n == self.root));
		if let Some(focused) = doc.focused().filter(|&focused| focused != page) {
			if all && !claims_select_all(doc, focused) {
				self.select_all(doc, ev);
			}
			return;
		}
		if let Some(action) = self.history(key, ev.mods) {
			if doc.ext::<LastUsed>().0 == Some(self.root) {
				ev.prevent();
				action(doc);
			}
			return;
		}
		let row = hovered.and_then(|node| self.row_of(doc, node));
		match row {
			Some(id) if self.focusable() && row_key(key, ev.mods) => self.key(doc, ev, Some(id)),
			_ if all => self.select_all(doc, ev),
			_ => {},
		}
	}

	/// 这次按键对应的撤销或重做。
	fn history(&self, key: Key, mods: Modifiers) -> Option<OnAction> {
		let Key::Char(c) = key else { return None };
		if !command(mods) || mods.alt {
			return None;
		}
		match (c.to_ascii_lowercase(), mods.shift) {
			('z', false) => self.options.on_undo.clone(),
			('z', true) | ('y', _) => self.options.on_redo.clone(),
			_ => None,
		}
	}

	fn select_all(&self, doc: &mut Document, ev: &mut Event) {
		if self.selectable() {
			ev.prevent();
			ev.stop();
			self.core.select_all(doc);
		}
	}

	fn key(self: &Rc<Self>, doc: &mut Document, ev: &mut Event, hovered: Option<String>) {
		let Some(key) = ev.key else { return };
		let mods = ev.mods;
		let target = hovered.is_none().then_some(ev.target);
		if let Some(target) = target
			&& matches!(doc.node(target).tag(), Some(Tag::Input | Tag::Textarea))
			&& doc.attr(target, "data-part").and_then(|v| v.text()).as_deref() != Some("checkbox")
		{
			return;
		}
		if let Some(action) = self.history(key, mods) {
			ev.prevent();
			ev.stop();
			action(doc);
			return;
		}
		let moved = self.pointer_moved.replace(false);
		let select_all = command(mods) && !mods.alt && matches!(key, Key::Char('a' | 'A'));
		// 表头:↓ 进入第一行。
		if let Some(target) = target
			&& doc.inclusive_ancestors(target).any(|n| n == self.head_row)
		{
			if key == Key::Down && !mods.alt && let Some(first) = self.dom.borrow().order.first().cloned() {
				ev.prevent();
				self.focus_row(doc, &first);
			} else if key == Key::Escape && !self.core.view(|v| v.selection.is_empty()) {
				ev.prevent();
				self.core.clear_selection(doc);
			} else if select_all {
				self.select_all(doc, ev);
			}
			return;
		}
		let Some(mut id) = hovered.clone().or_else(|| self.row_of(doc, ev.target)) else { return };
		// 焦点在行上,而指针在上次按键之后移到了别的行:以指针下的行为准。
		let mut jumped = false;
		if moved
			&& target.is_some()
			&& target == self.row_node(&id)
			&& row_key(key, mods)
			&& self.focusable()
			&& let Some(over) = doc.hovered_within(self.body).and_then(|node| self.row_of(doc, node))
			&& over != id
		{
			id = over;
			jumped = true;
		}
		let order = self.dom.borrow().order.clone();
		let Some(at) = order.iter().position(|each| *each == id) else { return };
		if hovered.is_some() || jumped {
			self.focus_row(doc, &id);
		}
		let on_row = hovered.is_some() || jumped || self.row_node(&id) == Some(ev.target);
		let selectable = self.selectable();
		if select_all {
			self.select_all(doc, ev);
			return;
		}
		if command(mods) {
			return;
		}
		if mods.alt {
			if matches!(key, Key::Up | Key::Down) && self.movable_rows() {
				ev.prevent();
				ev.stop();
				self.move_by_key(doc, &id, key == Key::Down, ev.repeat);
			}
			return;
		}
		let next = match key {
			Key::Up => at.checked_sub(1),
			Key::Down => (at + 1 < order.len()).then_some(at + 1),
			Key::Home => Some(0),
			Key::End => order.len().checked_sub(1),
			_ => None,
		};
		if matches!(key, Key::Up | Key::Down | Key::Home | Key::End) {
			if !self.focusable() {
				return;
			}
			ev.prevent();
			ev.stop();
			let Some(next) = next else { return };
			let to = order[next].clone();
			if on_row {
				if mods.shift && selectable && matches!(key, Key::Up | Key::Down) {
					self.extend(doc, &id, &to);
				}
				self.focus_row(doc, &to);
			} else if let Some(control) = self.same_control(doc, ev.target, &to) {
				doc.focus(control);
			}
			return;
		}
		if key == Key::Escape {
			if !self.core.view(|v| v.selection.is_empty()) {
				ev.prevent();
				ev.stop();
				self.core.clear_selection(doc);
			}
			return;
		}
		if !on_row {
			if matches!(key, Key::Char('x' | 'X') | Key::Enter)
				&& doc.attr(ev.target, "role").and_then(|v| v.text()).as_deref() == Some("checkbox")
			{
				ev.prevent();
				ev.stop();
				self.toggle(doc, &id, false);
			}
			return;
		}
		let menu = matches!(key, Key::F(10) if mods.shift) || matches!(key, Key::Other(Code::ContextMenu));
		if menu {
			return;
		}
		let node = self.core.node(&id);
		let expandable = node.as_ref().is_some_and(|n| !n.children.is_empty());
		let open = match self.core.expanded() {
			Expanded::All => expandable,
			Expanded::Ids(list) => list.contains(&id),
		};
		match key {
			Key::Right if expandable => {
				ev.prevent();
				if open {
					if let Some(child) = order.get(at + 1).cloned() {
						self.focus_row(doc, &child);
					}
				} else {
					self.core.set_expanded(doc, &id, true);
				}
			},
			Key::Left => {
				if expandable && open {
					ev.prevent();
					self.core.set_expanded(doc, &id, false);
				} else if let Some(parent) = node.and_then(|n| n.parent) {
					ev.prevent();
					self.focus_row(doc, &parent);
				}
			},
			Key::Char('x' | 'X') if selectable => {
				ev.prevent();
				ev.stop();
				if !ev.repeat {
					self.toggle(doc, &id, false);
				}
			},
			Key::Enter | Key::Space => {
				ev.prevent();
				ev.stop();
				if ev.repeat {
					return;
				}
				if key == Key::Enter && selectable {
					self.toggle(doc, &id, false);
				} else if let Some(on_click) = self.options.on_row_click.clone() {
					if let Some(node) = node {
						on_click(doc, &node.row);
					}
				} else if selectable {
					self.toggle(doc, &id, false);
				} else if expandable {
					self.core.set_expanded(doc, &id, !open);
				}
			},
			_ => {},
		}
	}

	/// 另一行同一列的控件。
	fn same_control(&self, doc: &Document, from: NodeId, row: &str) -> Option<NodeId> {
		let dom = self.dom.borrow();
		let column = dom.rows.values().find_map(|r| {
			r.cells.iter().position(|cell| doc.inclusive_ancestors(from).any(|n| n == cell.td))
		})?;
		let cell = dom.rows.get(row)?.cells.get(column)?.td;
		[Tag::Button, Tag::A, Tag::Textarea, Tag::Input]
			.into_iter()
			.find_map(|tag| find_tag(doc, cell, tag))
	}

	/// 一列在当前页上的单元格。
	fn column_cells(&self, id: &str) -> Vec<NodeId> {
		let dom = self.dom.borrow();
		let Some(at) = dom.columns.iter().position(|column| column.id == id) else { return Vec::new() };
		dom.rows.values().filter_map(|row| row.cells.get(at).map(|cell| cell.td)).collect()
	}

	/* ── 移动行 ── */

	/// 排序中不静默清排序:先确认。
	fn commit_move(self: &Rc<Self>, doc: &mut Document, ids: Vec<String>, target: String, place: Place) {
		if !self.core.sorting().is_empty() {
			*self.pending.borrow_mut() = Some((ids, target, place));
			dialog::set_open(doc, self.dialog, true);
			return;
		}
		let Some(on_move) = self.options.on_row_reorder.clone() else { return };
		let tops = self.tops(doc);
		on_move(doc, ids, target, place);
		self.dom.borrow_mut().held = None;
		self.render(doc);
		self.flip(doc, &tops);
	}

	fn move_by_key(self: &Rc<Self>, doc: &mut Document, id: &str, down: bool, repeat: bool) {
		if !self.core.sorting().is_empty() {
			if !repeat {
				*self.pending.borrow_mut() = None;
				dialog::set_open(doc, self.dialog, true);
			}
			return;
		}
		let ids: Vec<String> = self.core.view(|v| v.page_nodes.iter().map(|n| n.id.clone()).collect());
		let selection = self.core.view(|v| v.selection.clone());
		let mut moving: Vec<String> = ids.iter().filter(|id| selection.contains(*id)).cloned().collect();
		if moving.is_empty() {
			moving.push(id.to_owned());
		}
		let Some((target, place)) = keyboard_move(&ids, &moving, down) else { return };
		self.commit_move(doc, moving, target, place);
		self.focus_row(doc, id);
	}

	fn sort_dialog(self: &Rc<Self>, doc: &mut Document) {
		let content = DialogContent::new().size(DialogSize::Sm).mount(doc, self.dialog);
		let header = DialogHeader::new().mount(doc, content);
		DialogTitle::new("Remove sorting?").mount(doc, header);
		DialogDescription::new("Rows can only be moved while the table isn’t sorted.").mount(doc, header);
		let footer = DialogFooter::new().mount(doc, content);
		let this = self.clone();
		Button::new("Cancel")
			.variant(ButtonVariant::Ghost)
			.on_click(move |doc| dialog::set_open(doc, this.dialog, false))
			.mount(doc, footer);
		let this = self.clone();
		Button::new("Remove sorting")
			.on_click(move |doc| {
				dialog::set_open(doc, this.dialog, false);
				this.core.set_sorting(doc, Vec::new());
				if let Some((ids, target, place)) = this.pending.borrow_mut().take() {
					this.commit_move(doc, ids, target, place);
				}
			})
			.mount(doc, footer);
	}

	/* ── 指针 ── */

	fn pointer_down(self: &Rc<Self>, doc: &mut Document, ev: &mut Event) {
		if ev.button != PointerButton::Primary {
			return;
		}
		let Some(id) = self.row_of(doc, ev.target) else { return };
		let helper = doc
			.inclusive_ancestors(ev.target)
			.take_while(|&n| n != self.body)
			.find_map(|n| doc.attr(n, "data-helper").and_then(|v| v.text().map(|t| t.into_owned())));
		match helper.as_deref() {
			Some("select") if !ev.mods.primary => {
				ev.prevent();
				let base = self.core.view(|v| v.selection.iter().cloned().collect());
				let value = !self.core.view(|v| v.selection.contains(&id));
				self.toggle(doc, &id, ev.mods.shift);
				self.focus_row(doc, &id);
				doc.set_pointer_capture(self.body);
				*self.select_drag.borrow_mut() =
					Some(SelectDrag { pointer: ev.pointer.id, start: id, base, value });
			},
			Some("handle") if self.movable_rows() => {
				ev.prevent();
				self.focus_row(doc, &id);
				let top: Vec<String> = self.core.view(|v| v.page_nodes.iter().map(|n| n.id.clone()).collect());
				let selection = self.core.view(|v| v.selection.clone());
				let moving = if selection.contains(&id) {
					top.into_iter().filter(|each| selection.contains(each)).collect()
				} else {
					vec![id.clone()]
				};
				*self.row_drag.borrow_mut() = Some(RowDrag {
					pointer: ev.pointer.id,
					id,
					origin: (ev.x, ev.y),
					moving,
					ghost: None,
					frame: (0.0, 0.0),
					drop: None,
				});
			},
			_ => {},
		}
	}

	fn pointer_move(self: &Rc<Self>, doc: &mut Document, ev: &mut Event) {
		if let Some(drag) = self.select_drag.borrow().as_ref()
			&& drag.pointer == ev.pointer.id
		{
			let Some(over) = self.row_at(doc, ev.y) else { return };
			let order = self.dom.borrow().order.clone();
			let index = |id: &str| order.iter().position(|each| each == id);
			let (Some(a), Some(b)) = (index(&drag.start), index(&over)) else { return };
			let mut target: BTreeSet<String> = drag.base.iter().cloned().collect();
			for id in &order[a.min(b)..=a.max(b)] {
				if drag.value {
					target.insert(id.clone());
				} else {
					target.remove(id);
				}
			}
			if let Some(handle) = table::handle(doc, self.table) {
				handle.fast_selection();
			}
			self.dom.borrow_mut().anchor = Some(over);
			self.core.replace_selection(doc, &target);
			return;
		}
		let started = {
			let drag = self.row_drag.borrow();
			let Some(drag) = drag.as_ref().filter(|d| d.pointer == ev.pointer.id) else { return };
			if drag.ghost.is_none() {
				let dx = ev.x - drag.origin.0;
				let dy = ev.y - drag.origin.1;
				if dx.hypot(dy) < DRAG_THRESHOLD {
					return;
				}
				true
			} else {
				false
			}
		};
		ev.prevent();
		if started {
			self.start_row_drag(doc);
		}
		self.drag_row(doc, ev.y);
	}

	fn start_row_drag(self: &Rc<Self>, doc: &mut Document) {
		let Some((id, moving)) = self.row_drag.borrow().as_ref().map(|d| (d.id.clone(), d.moving.clone()))
		else {
			return;
		};
		let Some(source) = self.row_node(&id) else { return };
		doc.set_pointer_capture(self.body);
		doc.deny_click();

		// 子行随父行走。
		let top: Vec<String> = self.core.view(|v| v.page_nodes.iter().map(|n| n.id.clone()).collect());
		let mut inside = false;
		let mut rows: Vec<(String, NodeId)> = Vec::new();
		for each in &self.dom.borrow().order {
			if top.contains(each) {
				inside = moving.contains(each);
			}
			if inside && let Some(node) = self.row_node(each) {
				rows.push((each.clone(), node));
			}
		}
		let held = doc.rect(source).raw();
		let total: f32 = rows.iter().map(|&(_, node)| doc.rect(node).raw().h).sum();
		let limit = held.h.max(doc.viewport.h * 0.6);
		// 超高时紧挨着排,被按住的行在最上,超出部分裁掉。
		let stacked = total > limit;
		if stacked && let Some(at) = rows.iter().position(|(each, _)| *each == id) {
			rows[..=at].rotate_right(1);
		}
		let start = if stacked {
			held.y
		} else {
			rows.first().map_or(held.y, |&(_, node)| doc.rect(node).raw().y)
		};
		let view = doc.rect(self.viewport).raw();
		let ghost = self.row_ghost(doc, &rows, stacked.then_some(limit), view.x, start);
		let height = doc.rect(ghost).raw().h;
		if stacked && moving.len() > 1 {
			let count = element(doc, ghost, Tag::Span, "ghost-count");
			doc.set_text(count, &format!("{} rows", moving.len()));
		}
		for &(_, row) in &rows {
			doc.set_attr(row, "data-dragging", "");
		}
		if let Some(drag) = self.row_drag.borrow_mut().as_mut() {
			drag.ghost = Some(ghost);
			drag.frame = (start, height);
		}
	}

	/// 拖行的副本:每个单元格按实测的位置与宽度重画一份,固定列和横向滚动位置与表一致。
	/// 与表同宽;`limit` 为 `Some` 时各行紧挨着排并裁到这个高度。
	fn row_ghost(
		&self,
		doc: &mut Document,
		rows: &[(String, NodeId)],
		limit: Option<f32>,
		left: f32,
		top: f32,
	) -> NodeId {
		let ghost = doc.create(Tag::Div);
		doc.add_class(ghost, "zx-data-table-ghost");
		doc.add_class(ghost, "zx-data-table-row-ghost");
		doc.set_attr(ghost, "aria-hidden", "true");
		doc.set_attr(ghost, "inert", true);
		let columns = self.dom.borrow().columns.clone();
		let selection = self.core.view(|v| v.selection.clone());
		let mut bottom = 0.0_f32;
		for (id, tr) in rows {
			let Some(node) = self.core.node(id) else { continue };
			let cells: Vec<(NodeId, NodeId)> = self
				.dom
				.borrow()
				.rows
				.get(id)
				.map(|row| row.cells.iter().map(|cell| (cell.td, cell.boxed)).collect())
				.unwrap_or_default();
			let line = doc.rect(*tr).raw();
			let y = if limit.is_some() { bottom } else { line.y - top };
			bottom = y + line.h;
			for (column, (td, boxed)) in columns.iter().zip(cells) {
				let outer = doc.rect(td).raw();
				let inner = doc.rect(boxed).raw();
				let cell = element(doc, ghost, Tag::Div, "ghost-cell");
				if doc.attr(td, "data-pinned").is_some() {
					doc.set_attr(cell, "data-pinned", "");
				}
				doc
					.style(cell)
					.set(Property::Left, outer.x - left)
					.set(Property::Top, y)
					.set(Property::Width, outer.w)
					.set(Property::Height, line.h);
				for name in ["data-align", "data-numeric", "data-helper"] {
					if let Some(value) = doc.attr(td, name).and_then(|v| v.text().map(|t| t.into_owned())) {
						doc.set_attr(cell, name, value);
					}
				}
				let content = element(doc, cell, Tag::Div, "box");
				doc
					.style(content)
					.set(Property::Left, inner.x - outer.x)
					.set(Property::Top, inner.y - line.y)
					.set(Property::Width, inner.w);
				self.ghost_cell(doc, content, column, &node, selection.contains(id));
			}
		}
		let height = limit.map_or(bottom, |limit| limit.min(bottom));
		let width = doc.box_size(self.viewport).w;
		doc
			.style(ghost)
			.set(Property::Left, left)
			.set(Property::Top, top)
			.set(Property::Width, width)
			.set(Property::Height, height);
		doc.append(self.root, ghost);
		ghost
	}

	fn ghost_cell(
		&self,
		doc: &mut Document,
		parent: NodeId,
		column: &Column,
		node: &Node,
		selected: bool,
	) {
		match column.helper {
			Some(Helper::Select) => {
				let line = element(doc, parent, Tag::Span, "line-box");
				Checkbox::new().default_checked(selected).mount(doc, line);
			},
			Some(Helper::Handle) => {
				if node.depth == 0 {
					let grip = element(doc, parent, Tag::Span, "ghost-grip");
					Glyph::Grip.mount(doc, grip);
				}
			},
			Some(Helper::Actions) => {
				let line = element(doc, parent, Tag::Span, "line-box");
				let button = Button::icon(Glyph::Dots).variant(ButtonVariant::Ghost).mount(doc, line);
				doc.set_attr(button, "data-part", "row-actions");
			},
			None => {
				let lines = self.core.lines_of(column);
				let content = element(doc, parent, Tag::Div, "cell-content");
				if let Some(lines) = lines {
					doc.set_attr(content, "data-lines", lines.as_str());
				}
				cells::display(doc, content, column, &node.row, lines);
			},
		}
	}

	fn drag_row(self: &Rc<Self>, doc: &mut Document, y: f32) {
		let Some((ghost, id, origin, moving, (top, tall))) = self
			.row_drag
			.borrow()
			.as_ref()
			.and_then(|d| Some((d.ghost?, d.id.clone(), d.origin, d.moving.clone(), d.frame)))
		else {
			return;
		};
		let Some(source) = self.row_node(&id) else { return };
		// 视口上下缘自动滚动(仅 `fill`)。
		if self.options.fill {
			let view = doc.rect(self.viewport).raw();
			let depth = if y < view.y + EDGE {
				-(view.y + EDGE - y)
			} else if y > view.y + view.h - EDGE {
				y - (view.y + view.h - EDGE)
			} else {
				0.0
			};
			if depth != 0.0 {
				let scroll = -doc.scrolled_offset_in(self.table, self.viewport).y;
				doc.scroll_to(
					self.viewport,
					0.0,
					scroll + depth.clamp(-EDGE, EDGE) / EDGE * 12.0,
					brayer::ui::ScrollBehavior::Instant,
				);
			}
		}
		let body = doc.rect(self.body).raw();
		let row = doc.rect(source).raw();
		let height = row.h;
		let offset = (y - origin.1).clamp(body.y - top, (body.y + body.h - tall - top).max(body.y - top));
		doc.style(ghost).set(Property::Translate, Transform::translate(0.0, f64::from(offset)));

		// 落点看原行中线的位移,不看被夹住的副本。
		let center = row.y + (y - origin.1) + height / 2.0;
		let tops: Vec<String> = self.core.view(|v| v.page_nodes.iter().map(|n| n.id.clone()).collect());
		let order = self.dom.borrow().order.clone();
		let mut groups: Vec<(String, f32, f32)> = Vec::new();
		for each in &order {
			let Some(node) = self.row_node(each) else { continue };
			let rect = doc.rect(node).raw();
			if tops.contains(each) {
				groups.push((each.clone(), rect.y, rect.y + rect.h));
			} else if let Some(last) = groups.last_mut() {
				last.2 = rect.y + rect.h;
			}
		}
		let slot = groups.iter().position(|(_, top, bottom)| (top + bottom) / 2.0 > center);
		let slot = slot.unwrap_or(groups.len());
		let rest: Vec<&String> = tops.iter().filter(|each| !moving.contains(each)).collect();
		let before = groups[slot..].iter().map(|(id, ..)| id).find(|id| !moving.contains(id));
		let drop = match before {
			Some(id) => Some((id.clone(), Place::Before)),
			None => rest.last().map(|id| ((*id).clone(), Place::After)),
		};
		let drop = drop.filter(|(target, place)| {
			move_rows(&tops, Clone::clone, &moving, target, *place) != tops
		});
		let line = drop.as_ref().and_then(|_| {
			groups.get(slot).map(|(_, top, _)| *top).or_else(|| groups.last().map(|g| g.2))
		});
		match line {
			Some(edge) => {
				let base = doc.rect(self.root).raw();
				doc.style(self.row_line).set(Property::Top, edge - base.y - 1.0);
				doc.set_attr(self.row_line, "data-shown", "");
			},
			None => doc.remove_attr(self.row_line, "data-shown"),
		}
		if let Some(drag) = self.row_drag.borrow_mut().as_mut() {
			drag.drop = drop;
		}
	}

	fn pointer_end(self: &Rc<Self>, doc: &mut Document, commit: bool) {
		if let Some(drag) = self.select_drag.borrow_mut().take() {
			if !commit {
				self.core.replace_selection(doc, &drag.base.into_iter().collect());
			}
			return;
		}
		self.finish_row_drag(doc, commit);
	}

	fn finish_row_drag(self: &Rc<Self>, doc: &mut Document, commit: bool) {
		let Some(drag) = self.row_drag.borrow_mut().take() else { return };
		let Some(ghost) = drag.ghost else { return };
		doc.remove(ghost);
		doc.remove_attr(self.row_line, "data-shown");
		for row in doc.query_all_in(self.body, "tr[data-dragging]").unwrap_or_default() {
			doc.remove_attr(row, "data-dragging");
		}
		if commit && let Some((target, place)) = drag.drop {
			self.commit_move(doc, drag.moving, target, place);
		}
	}

	/// 拖行中按 `Esc` 放回,拖选中按 `Esc` 恢复原选择。
	pub(super) fn cancel_drag(self: &Rc<Self>, doc: &mut Document) -> bool {
		if self.row_drag.borrow().as_ref().is_some_and(|d| d.ghost.is_some()) {
			self.finish_row_drag(doc, false);
			return true;
		}
		if let Some(drag) = self.select_drag.borrow_mut().take() {
			self.core.replace_selection(doc, &drag.base.into_iter().collect());
			return true;
		}
		false
	}
}

/// 把表格根节点记到状态对象上,选择栏和搜索框用它找行。
fn core_element(grid: &Grid, root: NodeId) {
	grid.core.set_element(root);
}

/// 焦点在这些地方时,`⌘A` 归它们自己:数据行、输入框、对话框、菜单。
fn claims_select_all(doc: &Document, focused: NodeId) -> bool {
	doc.inclusive_ancestors(focused).any(|node| {
		let field = match doc.node(node).tag() {
			Some(Tag::Textarea) => true,
			Some(Tag::Input) => {
				doc.attr(node, "data-part").and_then(|v| v.text()).as_deref() != Some("checkbox")
			},
			_ => false,
		};
		field
			|| doc.attr(node, "data-row-id").is_some()
			|| doc
				.attr(node, "role")
				.and_then(|v| v.text())
				.is_some_and(|role| matches!(&*role, "dialog" | "menu" | "listbox"))
	})
}

fn find_part(doc: &Document, from: NodeId, part: &str) -> Option<NodeId> {
	let matches = |n: NodeId| doc.attr(n, "data-part").and_then(|v| v.text()).as_deref() == Some(part);
	if matches(from) {
		return Some(from);
	}
	doc.children(from).iter().find_map(|&child| find_part(doc, child, part))
}

fn find_tag(doc: &Document, from: NodeId, tag: Tag) -> Option<NodeId> {
	if doc.node(from).tag() == Some(tag) {
		return Some(from);
	}
	doc.children(from).iter().find_map(|&child| find_tag(doc, child, tag))
}
