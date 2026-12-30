//! 列宽:先量后定(见 [`fit_column_widths`]),再写固定列偏移和边缘渐隐。
//!
//! Brayer 的表格按内容自动分列,所以宽度写在每个单元格的内容盒上:盒子定宽且裁剪,
//! 内容再长也撑不开列。

use std::{collections::BTreeMap, rc::Rc};

use brayer::ui::{Document, NodeId, Tag, css::Property, gfx};

use super::{grid::Grid, model::*};
use crate::theme::{self, Size};

#[derive(Default)]
pub(super) struct Layout {
	measures: Vec<ColumnMeasure>,
	/// 量过时的键:变了才重量。
	key:      String,
	/// 按真实行量过时的列组成;加载期间列没变就沿用那次的宽度。
	measured: Option<String>,
	/// 开了调宽时第一次算出的宽度,之后不再随容器变。
	initial:  BTreeMap<String, f32>,
}

/// 单元格左右内边距之和。
fn padding(columns: &[Column], at: usize, compact: bool) -> f32 {
	let cell = if compact { 10.0 } else { 12.0 };
	match columns[at].helper {
		Some(Helper::Select) => 12.0,
		Some(Helper::Handle) => 4.0,
		Some(Helper::Actions) => 8.0,
		None if at > 0 && columns[at - 1].helper == Some(Helper::Select) => 8.0 + cell,
		None => cell * 2.0,
	}
}

/// 每列的表头盒和各行内容盒。
fn boxes(doc: &Document, grid: &Grid, column: usize) -> Vec<NodeId> {
	let mut out = Vec::new();
	if let Some(head) = grid.dom.borrow().heads.get(column) {
		out.push(head.boxed);
	}
	for &row in doc.children(grid.body) {
		let Some(&cell) = doc.children(row).get(column) else { continue };
		// 盒子不一定是首个子节点:子行的引导线插在它前面。
		out.extend(doc.children(cell).iter().copied().find(|&n| {
			doc.attr(n, "data-part").and_then(|v| v.text()).as_deref() == Some("box")
		}));
	}
	out
}

fn measure(doc: &mut Document, grid: &Grid, columns: &[Column]) -> Vec<ColumnMeasure> {
	doc.set_attr(grid.root, "data-measuring", "");
	for at in 0..columns.len() {
		for boxed in boxes(doc, grid, at) {
			doc.style(boxed).clear(Property::Width);
		}
	}
	let compact = theme::size_of(doc, grid.root) == Size::Compact;
	let pinning = grid.core.view(|v| v.pinning.clone());
	let heads: Vec<(NodeId, Option<NodeId>)> =
		grid.dom.borrow().heads.iter().map(|h| (h.th, h.content)).collect();
	let measures = columns
		.iter()
		.zip(heads)
		.enumerate()
		.map(|(at, (column, (th, content)))| {
			let pad = padding(columns, at, compact);
			let head = content.map_or(0.0, |node| doc.rect(node).raw().w + pad);
			let width = doc.rect(th).raw().w;
			// 设了行数的列只占分到的宽度,不按内容撑开。
			let content = if grid.core.lines_of(column).is_some() { head } else { width };
			// 日期控件不能截断,不让它缩。
			let fixed_floor = if column.editable
				&& grid.options.on_cell_edit.is_some()
				&& column.kind == Some(ColumnType::Date)
			{
				content
			} else {
				0.0
			};
			ColumnMeasure {
				head,
				content,
				floor: fixed_floor,
				width: column.width,
				min_width: column.min_width,
				resizable: column.helper.is_none() && column.resizable,
				pinned: pinning.left.contains(&column.id) || pinning.right.contains(&column.id),
			}
		})
		.collect();
	doc.remove_attr(grid.root, "data-measuring");
	measures
}

pub(super) fn run(doc: &mut Document, grid: &Rc<Grid>) {
	if !doc.contains(grid.root) {
		return;
	}
	let available = doc.rect(grid.viewport).raw().w;
	if available <= 0.0 {
		return;
	}
	let columns = grid.dom.borrow().columns.clone();
	if columns.is_empty() || grid.dom.borrow().heads.len() != columns.len() {
		return;
	}
	let shape = columns
		.iter()
		.map(|c| format!("{}:{}", c.id, grid.core.lines_of(c).map_or("", Lines::as_str)))
		.collect::<Vec<_>>()
		.join(",");
	let loading = grid.loading.get();
	let key = format!(
		"{}|{}|{shape}|{}|{}|{loading}",
		grid.core.data_len(),
		grid.core.page_size(),
		grid.has_nested_rows(),
		theme::size_of(doc, grid.root).as_str(),
	);
	let stale = {
		let layout = grid.layout.borrow();
		layout.key != key && !(loading && layout.measured.as_ref() == Some(&shape))
	};
	if stale {
		let measures = measure(doc, grid, &columns);
		let mut layout = grid.layout.borrow_mut();
		layout.measures = measures;
		layout.key = key;
		layout.measured = (!loading).then_some(shape);
		layout.initial.clear();
	}
	apply(doc, grid, &columns, available);
	pin(doc, grid, &columns);
	scrolled(doc, grid);
}

fn apply(doc: &mut Document, grid: &Grid, columns: &[Column], available: f32) {
	let resize = grid.options.resize_columns;
	let sizing = grid.core.sizing();
	let widths = {
		let mut layout = grid.layout.borrow_mut();
		if layout.measures.len() != columns.len() {
			return;
		}
		let fitted = fit_column_widths(&layout.measures, available);
		let mut widths: Vec<f32> = columns
			.iter()
			.zip(fitted)
			.map(|(column, width)| {
				if !resize {
					return width;
				}
				let first = *layout.initial.entry(column.id.clone()).or_insert(width);
				sizing.get(&column.id).copied().unwrap_or(first)
			})
			.collect();
		let total: f32 = widths.iter().sum();
		if total < available
			&& let Some(slack) = slack_column(columns, resize)
			&& !(resize && sizing.contains_key(&columns[slack].id))
		{
			widths[slack] += available - total;
		}
		widths
	};
	let compact = theme::size_of(doc, grid.root) == Size::Compact;
	for (at, &width) in widths.iter().enumerate() {
		let inner = (width - padding(columns, at, compact)).max(0.0);
		for boxed in boxes(doc, grid, at) {
			doc.style(boxed).set(Property::Width, inner);
		}
	}
}

/// 固定列的偏移按实际渲染宽度累加。
fn pin(doc: &mut Document, grid: &Grid, columns: &[Column]) {
	let pinning = grid.core.view(|v| v.pinning.clone());
	let heads: Vec<NodeId> = grid.dom.borrow().heads.iter().map(|h| h.th).collect();
	let widths: Vec<f32> = heads.iter().map(|&th| doc.rect(th).raw().w).collect();
	let mut offsets = vec![None; columns.len()];
	let mut start = 0.0;
	let mut last_left = None;
	for (at, column) in columns.iter().enumerate() {
		if pinning.left.contains(&column.id) {
			offsets[at] = Some((Property::Left, start));
			start += widths.get(at).copied().unwrap_or(0.0);
			last_left = Some(at);
		}
	}
	let mut end = 0.0;
	let mut first_right = None;
	for (at, column) in columns.iter().enumerate().rev() {
		if pinning.right.contains(&column.id) {
			offsets[at] = Some((Property::Right, end));
			end += widths.get(at).copied().unwrap_or(0.0);
			first_right = Some(at);
		}
	}
	let rows: Vec<NodeId> = doc.children(grid.body).to_vec();
	for (at, offset) in offsets.into_iter().enumerate() {
		let Some((side, value)) = offset else { continue };
		let cells = rows.iter().filter_map(|&row| doc.children(row).get(at).copied());
		let cells: Vec<NodeId> = cells.chain(heads.get(at).copied()).collect();
		for cell in cells {
			doc.style(cell).set(side.clone(), value);
			if Some(at) == last_left {
				doc.set_attr(cell, "data-pin-edge", "start");
			} else if Some(at) == first_right {
				doc.set_attr(cell, "data-pin-edge", "end");
			} else {
				doc.remove_attr(cell, "data-pin-edge");
			}
		}
	}
	let fades: Vec<NodeId> = doc.children(grid.root).to_vec();
	for node in fades {
		match doc.attr(node, "data-side").and_then(|v| v.text()).as_deref() {
			Some("start") => {
				doc.style(node).set(Property::Left, start);
			},
			Some("end") => {
				doc.style(node).set(Property::Right, end);
			},
			_ => {},
		}
	}
}

/// 渐隐带盖在内容上,会把选中和高亮底色一起洗淡:在带子里按同样的范围补一份,
/// 由样式按渐隐的比例遮罩。`fill` 是行高亮此刻的位置。
pub(super) fn tint(doc: &mut Document, root: NodeId, body: NodeId, fill: Option<gfx::Rect>) {
	let mut blocks: Vec<(gfx::Rect, &str)> = Vec::new();
	let mut run = false;
	for row in doc.children(body).to_vec() {
		let selected = doc.attr(row, "data-selected").is_some();
		if selected {
			let rect = doc.rect_now(row).raw();
			match blocks.last_mut() {
				Some((block, _)) if run => block.h = rect.y + rect.h - block.y,
				_ => blocks.push((rect, "selected")),
			}
		}
		run = selected;
	}
	let hover_off =
		doc.attr(root, "data-row-hover").and_then(|v| v.text()).as_deref() == Some("off");
	if let Some(fill) = fill.filter(|_| !hover_off) {
		blocks.push((fill, "highlight"));
	}
	for fade in doc.children(root).to_vec() {
		let flag = match doc.attr(fade, "data-side").and_then(|v| v.text()).as_deref() {
			Some("start") => "data-fade-start",
			Some("end") => "data-fade-end",
			Some("bottom") => "data-fade-bottom",
			_ => continue,
		};
		if doc.attr(root, flag).is_none() {
			continue;
		}
		let Some(&layer) = doc.children(fade).first() else { continue };
		let origin = doc.rect_now(fade).raw();
		let mut nodes = doc.children(layer).to_vec();
		for node in nodes.drain(blocks.len().min(nodes.len())..) {
			doc.remove(node);
		}
		while nodes.len() < blocks.len() {
			let node = doc.create(Tag::Div);
			doc.set_attr(node, "data-part", "tint-block");
			doc.append(layer, node);
			nodes.push(node);
		}
		for (node, &(rect, kind)) in nodes.into_iter().zip(&blocks) {
			doc.set_attr(node, "data-kind", kind);
			let translate = format!("{}px {}px", rect.x - origin.x, rect.y - origin.y);
			doc.style(node)
				.text(Property::Translate, &translate)
				.set(Property::Width, rect.w)
				.set(Property::Height, rect.h);
		}
	}
}

/// 按滚动位置开关边线和渐隐。
pub(super) fn scrolled(doc: &mut Document, grid: &Grid) {
	// 行在带子下面挪了位置,高亮与补色跟着重摆。
	if let Some(handle) = crate::table::handle(doc, grid.table) {
		handle.track(doc);
	}
	let offset = doc.scrolled_offset_in(grid.table, grid.viewport);
	let (x, y) = (-offset.x, -offset.y);
	let client = doc.client_size(grid.viewport);
	let content = doc.scroll_size(grid.viewport);
	let flags = [
		("data-fade-start", x > 0.5),
		("data-fade-end", x + client.w < content.w - 0.5),
		("data-edge-start", x > 0.5),
		("data-edge-end", x + client.w < content.w - 0.5),
		("data-scrolled-top", grid.options.fill && y > 0.5),
		("data-fade-bottom", grid.options.fill && y + client.h < content.h - 0.5),
	];
	for (name, on) in flags {
		if on {
			doc.set_attr(grid.root, name, "");
		} else {
			doc.remove_attr(grid.root, name);
		}
	}
}
