//! 表头格:全选框、列菜单、排序箭头和列宽抓取条。

use std::rc::Rc;

use brayer::{
	icons::IconHandle,
	ui::{Document, EventKind, Key, NodeId, PointerButton, Tag},
};

use super::{grid::Grid, model::*};
use crate::{
	checkbox::{self, Checkbox},
	glyphs::Glyph,
	dropdown::{DropdownAlign, DropdownContent, DropdownMenu, DropdownTrigger, MenuItem},
	menu::{self, Rows},
	table::{self, TableHead},
	tooltip::{Tooltip, TooltipSide},
};

/// 抓取条拖动和键盘调宽的下限与步长。
const MIN_WIDTH: f32 = 64.0;
const KEY_STEP: f32 = 16.0;

pub(super) struct HeadNode {
	pub th:     NodeId,
	/// 设宽度的内容盒。
	pub boxed:  NodeId,
	/// 量表头内容宽用。
	pub content: Option<NodeId>,
	pub column: String,
	sort:       Option<NodeId>,
	checkbox:   Option<NodeId>,
	movable:    bool,
}

fn element(doc: &mut Document, parent: NodeId, tag: Tag, part: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", part);
	doc.append(parent, node);
	node
}

/// 固定列在单元格上标出侧别,偏移由布局写。
pub(super) fn pin(doc: &mut Document, grid: &Grid, cell: NodeId, column: &Column) {
	let pinning = grid.core.view(|v| v.pinning.clone());
	if pinning.left.contains(&column.id) {
		doc.set_attr(cell, "data-pinned", "left");
	} else if pinning.right.contains(&column.id) {
		doc.set_attr(cell, "data-pinned", "right");
	}
}

/// 可移动的数据列(不含右固定列)。
fn movable_ids(grid: &Grid) -> Vec<String> {
	let pinning = grid.core.view(|v| v.pinning.clone());
	grid.dom
		.borrow()
		.columns
		.iter()
		.filter(|c| c.is_data() && !pinning.right.contains(&c.id))
		.map(|c| c.id.clone())
		.collect()
}

pub(super) fn movable(grid: &Grid) -> Vec<(NodeId, String)> {
	grid.dom
		.borrow()
		.heads
		.iter()
		.filter(|head| head.movable)
		.map(|head| (head.th, head.column.clone()))
		.collect()
}

pub(super) fn build(doc: &mut Document, grid: &Rc<Grid>, columns: &[Column]) -> Vec<HeadNode> {
	let pinning = grid.core.view(|v| v.pinning.clone());
	columns
		.iter()
		.enumerate()
		.map(|(at, column)| {
			let label = column.label_text();
			let sortable = column.helper.is_none() && column.sortable;
			let filterable =
				column.helper.is_none() && column.filterable && grid.core.chip_rows() > 0;
			let movable = column.helper.is_none()
				&& grid.options.reorder_columns
				&& !pinning.right.contains(&column.id);
			let pinnable = column.helper.is_none()
				&& grid.core.pinning_enabled()
				&& column.pinnable
				&& !pinning.right.contains(&column.id);
			let hoverable = column.helper.is_none() && (movable || sortable || filterable || pinnable);
			let resizable =
				grid.options.resize_columns && column.helper.is_none() && column.resizable;

			let mut head = TableHead::new().align(column.align);
			if hoverable {
				head = head.hover_index(at);
			}
			let th = head.mount(doc, grid.head_row);
			doc.set_attr(th, "data-column", column.id.clone());
			pin(doc, grid, th, column);
			let boxed = element(doc, th, Tag::Div, "box");
			let mut node = HeadNode {
				th,
				boxed,
				content: None,
				column: column.id.clone(),
				sort: None,
				checkbox: None,
				movable,
			};
			if let Some(helper) = column.helper {
				doc.set_attr(th, "data-helper", helper.as_str());
				if helper == Helper::Select {
					let line = element(doc, boxed, Tag::Span, "line-box");
					let core = grid.core.clone();
					let checkbox = Checkbox::new()
						.on_change(move |doc, checked| {
							if checked {
								core.select_all(doc);
							} else {
								core.clear_selection(doc);
							}
						})
						.mount(doc, line);
					doc.set_attr(checkbox, "aria-label", "Select all rows");
					let core = grid.core.clone();
					// 文案取打开那一刻的状态。
					Tooltip::rich(move |doc, parent| {
						let ids = core.filtered_ids();
						let all = !ids.is_empty()
							&& core.view(|v| ids.iter().all(|id| v.selection.contains(id)));
						let total = core.view(|v| v.total);
						let verb = if all { "Unselect" } else { "Select" };
						doc.set_text(parent, &format!("{verb} all {total}"));
					})
					.side(TooltipSide::Top)
					.hoverable(false)
					.attach(doc, checkbox);
					node.checkbox = Some(checkbox);
				}
				return node;
			}
			if hoverable {
				doc.set_attr(th, "data-hoverable", "");
			}
			if movable {
				doc.set_attr(th, "data-movable", "");
			}
			let content = if hoverable {
				let table = grid.table;
				let menu = DropdownMenu::new()
					.on_open_change(move |doc, open| {
						if open {
							doc.set_attr(th, "data-popup-open", "");
						} else {
							doc.remove_attr(th, "data-popup-open");
						}
						// 列菜单开着时表头高亮停在这一格。
						if let Some(handle) = table::handle(doc, table) {
							handle.set_open_head(doc, open.then_some(th));
						}
					})
					.mount(doc, boxed);
				let button = element(doc, menu, Tag::Button, "head-content");
				doc.set_attr(button, "type", "button");
				doc.set_attr(button, "aria-haspopup", "menu");
				if sortable {
					multi_sort(doc, grid, th, column.id.clone());
				}
				DropdownTrigger::new().attach(doc, button);
				let render = column_menu(grid, column.clone(), sortable, filterable, movable, pinnable);
				DropdownContent::new(render)
					.width(208.0)
					.align(DropdownAlign::Start)
					.side_offset(2.0)
					.mount(doc, menu);
				// 整格都能点。
				doc.on(th, EventKind::Click, move |doc, ev| {
					if ev.target == th || ev.target == boxed {
						menu::set_open(doc, menu, true);
					}
				});
				button
			} else {
				element(doc, boxed, Tag::Span, "head-content")
			};
			node.content = Some(content);
			if let Some(icon) = &column.icon {
				let slot = element(doc, content, Tag::Span, "head-icon");
				doc.set_attr(slot, "aria-hidden", "true");
				IconHandle::mount(icon.clone(), doc, slot);
			}
			let text = element(doc, content, Tag::Span, "head-label");
			doc.set_text(text, column.header.as_deref().unwrap_or(&label));
			if sortable {
				let sort = element(doc, content, Tag::Span, "sort");
				doc.set_attr(sort, "aria-hidden", "true");
				Glyph::ArrowUp.mount(doc, sort);
				node.sort = Some(sort);
			}
			if resizable {
				resizer(doc, grid, th, column.id.clone(), &label);
			}
			node
		})
		.collect()
}

/// `Shift + 点击` / `Shift + Enter`:多列排序循环。
fn multi_sort(doc: &mut Document, grid: &Rc<Grid>, th: NodeId, id: String) {
	let cycle = {
		let core = grid.core.clone();
		Rc::new(move |doc: &mut Document| {
			let next = cycle_sort(&core.sorting(), &id);
			core.set_sorting(doc, next);
		})
	};
	doc.on_capture(th, EventKind::PointerDown, |_, ev| {
		if ev.mods.shift && ev.button == PointerButton::Primary {
			ev.stop();
		}
	});
	let sort = cycle.clone();
	doc.on_capture(th, EventKind::Click, move |doc, ev| {
		if ev.mods.shift {
			ev.prevent();
			ev.stop();
			sort(doc);
		}
	});
	doc.on_capture(th, EventKind::KeyDown, move |doc, ev| {
		if ev.mods.shift && ev.key == Some(Key::Enter) {
			ev.prevent();
			ev.stop();
			cycle(doc);
		}
	});
}

fn column_menu(
	grid: &Rc<Grid>,
	column: Column,
	sortable: bool,
	filterable: bool,
	movable: bool,
	pinnable: bool,
) -> impl Fn(&mut Rows) + use<> {
	let core = grid.core.clone();
	let weak = Rc::downgrade(grid);
	move |rows: &mut Rows| {
		let Some(grid) = weak.upgrade() else { return };
		let id = column.id.clone();
		let item = |label: &str, value: &str| MenuItem::new(label).value(value);
		if sortable {
			for (label, value, desc, icon) in [
				("Sort ascending", "asc", false, Glyph::ArrowUp),
				("Sort descending", "desc", true, Glyph::ArrowDown),
			] {
				let (core, id) = (core.clone(), id.clone());
				rows.add(item(label, value).icon(icon).on_select(move |doc| {
					core.set_sorting(doc, vec![DataTableSort { id: id.clone(), desc }]);
				}));
			}
			if core.sorting().iter().any(|s| s.id == id) {
				let (core, id) = (core.clone(), id.clone());
				rows.add(item("Clear sort", "clear").icon(Glyph::Close).on_select(move |doc| {
					let next = core.sorting().into_iter().filter(|s| s.id != id).collect();
					core.set_sorting(doc, next);
				}));
			}
		}
		if filterable {
			let (core, id) = (core.clone(), id.clone());
			rows.add(item("Filter", "filter").icon(Glyph::Filter).on_select(move |doc| {
				if core.filters().iter().any(|f| f.id == id) {
					core.set_filters_hidden(doc, false);
					core.request_filter(doc, Some(&id));
				} else {
					core.add_filter(doc, &id);
				}
			}));
		}
		if movable {
			let data = movable_ids(&grid);
			let position = data.iter().position(|each| *each == id);
			let left = position.and_then(|at| at.checked_sub(1)).map(|at| data[at].clone());
			let right = position.filter(|&at| at + 1 < data.len()).map(|at| data.get(at + 2).cloned());
			let (c, i, before) = (core.clone(), id.clone(), left.clone());
			rows.add(
				item("Move left", "left")
					.icon(Glyph::ArrowLeft)
					.shortcut("alt+arrowleft")
					.disabled(left.is_none())
					.on_select(move |doc| c.move_column(doc, &i, before.as_deref())),
			);
			let (c, i, before) = (core.clone(), id.clone(), right.clone());
			rows.add(
				item("Move right", "right")
					.icon(Glyph::ArrowRight)
					.shortcut("alt+arrowright")
					.disabled(right.is_none())
					.on_select(move |doc| {
						if let Some(before) = &before {
							c.move_column(doc, &i, before.as_deref());
						}
					}),
			);
		}
		if pinnable {
			let pinning = core.view(|v| v.pinning.clone());
			let data = movable_ids(&grid);
			let is_last =
				pinning.left.iter().filter(|p| data.contains(p)).next_back() == Some(&id);
			let core = core.clone();
			let label = if is_last { "Unfreeze columns" } else { "Freeze up to here" };
			let id = id.clone();
			rows.add(item(label, "freeze").icon(Glyph::Sidebar).on_select(move |doc| {
				let visible = grid.dom.borrow().columns.clone();
				let left = if is_last {
					visible
						.iter()
						.filter(|c| matches!(c.helper, Some(Helper::Handle | Helper::Select)))
						.map(|c| c.id.clone())
						.collect()
				} else {
					let end = visible.iter().position(|c| c.id == id).map_or(0, |at| at + 1);
					visible[..end].iter().map(|c| c.id.clone()).collect()
				};
				let right = core.view(|v| v.pinning.right.clone());
				core.set_column_pinning(doc, DataTablePinning { left, right });
			}));
		}
	}
}

/// 拖表头的副本:图标、标题和排序箭头照原样。不能取整格文字,开着的列菜单也在格里。
pub(super) fn ghost(doc: &mut Document, grid: &Grid, id: &str, ghost: NodeId) {
	let sort = grid.core.sorting().into_iter().find(|sort| sort.id == id);
	doc.set_attr(ghost, "data-head", "");
	let dom = grid.dom.borrow();
	let Some(column) = dom.columns.iter().find(|column| column.id == id) else { return };
	if let Some(icon) = &column.icon {
		let slot = element(doc, ghost, Tag::Span, "head-icon");
		IconHandle::mount(icon.clone(), doc, slot);
	}
	let text = element(doc, ghost, Tag::Span, "head-label");
	doc.set_text(text, column.header.as_deref().unwrap_or(&column.label_text()));
	if let Some(sort) = sort {
		doc.set_attr(ghost, "data-sorted", "");
		let arrow = element(doc, ghost, Tag::Span, "sort");
		doc.set_attr(arrow, "data-direction", if sort.desc { "desc" } else { "asc" });
		Glyph::ArrowUp.mount(doc, arrow);
	}
}

/// 右缘 8px 宽的抓取条:拖动、`←/→` 16px、双击复位。
fn resizer(doc: &mut Document, grid: &Rc<Grid>, th: NodeId, id: String, label: &str) {
	let handle = element(doc, th, Tag::Div, "resizer");
	doc.set_attr(handle, "role", "separator");
	doc.set_attr(handle, "tabindex", "0");
	doc.set_attr(handle, "aria-orientation", "vertical");
	doc.set_attr(handle, "aria-label", format!("Resize {label}"));
	doc.set_attr(handle, "aria-valuemin", "64");
	let set = {
		let core = grid.core.clone();
		let id = id.clone();
		Rc::new(move |doc: &mut Document, width: f32| {
			let mut sizing = core.sizing();
			sizing.insert(id.clone(), width.round());
			core.set_column_sizing(doc, sizing);
			doc.set_attr(handle, "aria-valuenow", format!("{}", width.round()));
		})
	};
	let start: Rc<std::cell::Cell<Option<(u32, f32, f32)>>> = Rc::default();
	let state = start.clone();
	let apply = set.clone();
	let weak = Rc::downgrade(grid);
	let column = id.clone();
	doc.on(handle, EventKind::PointerDown, move |doc, ev| {
		if ev.button != PointerButton::Primary {
			return;
		}
		ev.prevent();
		ev.stop();
		let width = doc.rect(th).raw().w;
		state.set(Some((ev.pointer.id, ev.x, width)));
		doc.set_pointer_capture(handle);
		doc.set_attr(handle, "data-resizing", "");
		// 余量列开始拖时先把当前渲染宽度写成它的宽度,避免跳一下。
		if let Some(grid) = weak.upgrade()
			&& !grid.core.sizing().contains_key(&column)
		{
			apply(doc, width);
		}
	});
	let state = start.clone();
	let apply = set.clone();
	doc.on(handle, EventKind::PointerMove, move |doc, ev| {
		let Some((pointer, x, width)) = state.get() else { return };
		if pointer != ev.pointer.id {
			return;
		}
		ev.prevent();
		let next = (width + ev.x - x).max(MIN_WIDTH.min(width));
		apply(doc, next);
	});
	for kind in [EventKind::PointerUp, EventKind::PointerCancel] {
		let state = start.clone();
		doc.on(handle, kind, move |doc, _| {
			state.set(None);
			doc.remove_attr(handle, "data-resizing");
		});
	}
	let apply = set;
	doc.on(handle, EventKind::KeyDown, move |doc, ev| {
		if ev.mods.alt || ev.mods.shift || ev.mods.primary || ev.mods.secondary {
			return;
		}
		let step = match ev.key {
			Some(Key::Left) => -KEY_STEP,
			Some(Key::Right) => KEY_STEP,
			_ => return,
		};
		ev.prevent();
		ev.stop();
		let width = doc.rect(th).raw().w;
		apply(doc, (width + step).max(MIN_WIDTH.min(width)));
	});
	doc.on(handle, EventKind::Click, |_, ev| ev.stop());
	let core = grid.core.clone();
	doc.on(handle, EventKind::DblClick, move |doc, ev| {
		ev.stop();
		let mut sizing = core.sizing();
		if sizing.remove(&id).is_some() {
			core.set_column_sizing(doc, sizing);
		}
	});
}

/// 排序状态。
pub(super) fn update(doc: &mut Document, grid: &Grid) {
	let sorting = grid.core.sorting();
	let dom = grid.dom.borrow();
	for head in &dom.heads {
		let sort = sorting.iter().find(|s| s.id == head.column);
		match sort {
			Some(sort) => {
				doc.set_attr(head.th, "data-sorted", "");
				doc.set_attr(head.th, "aria-sort", if sort.desc { "descending" } else { "ascending" });
			},
			None => {
				doc.remove_attr(head.th, "data-sorted");
				doc.remove_attr(head.th, "aria-sort");
			},
		}
		if let Some(icon) = head.sort {
			match sort {
				Some(sort) => doc.set_attr(icon, "data-direction", if sort.desc { "desc" } else { "asc" }),
				None => doc.remove_attr(icon, "data-direction"),
			}
		}
	}
}

/// 全选框:覆盖搜索和筛选后剩下的全部行。
pub(super) fn update_select_all(doc: &mut Document, grid: &Grid) {
	let Some(checkbox) = grid.dom.borrow().heads.iter().find_map(|h| h.checkbox) else { return };
	let ids = grid.core.filtered_ids();
	let count = grid.core.view(|v| ids.iter().filter(|id| v.selection.contains(*id)).count());
	let all = !ids.is_empty() && count == ids.len();
	checkbox::set_checked(doc, checkbox, all);
	checkbox::set_indeterminate(doc, checkbox, count > 0 && !all);
}
