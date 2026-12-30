//! 单元格的静止显示与各类型编辑器。编辑器就是单元格本身:值变了原地更新,不重建节点,焦点不丢。

use std::{cell::Cell, cell::RefCell, rc::Rc};

use brayer::ui::{Document, EventKind, NodeId, ScrollBlock, Tag, css::Property};

use super::model::{Column, ColumnType, Lines, RowData, Value, date_key, number_text, write_date};
use super::state::dot_color;
use crate::{
	badge::{Badge, BadgeColor, BadgeVariant},
	combobox::{
		self, Combobox, ComboboxChips, ComboboxContent, ComboboxInput, ComboboxItemData,
		ComboboxVariant,
	},
	date::{CalendarValue, Date},
	date_picker::{self, DatePicker, DatePickerVariant},
	dropdown::{DropdownAlign, DropdownContent, DropdownMenu, DropdownTrigger, MenuItem},
	measure,
};

/// 浮起编辑框的最大宽度。
const RAISED_MAX: f32 = 400.0;

pub(super) type OnChange = Rc<dyn Fn(&mut Document, Value)>;

/// 挂好的编辑器:数据变化后用 `update` 写进新值。
pub(super) struct Editor {
	pub update: Rc<dyn Fn(&mut Document, &Value, &RowData)>,
}

/// `node` 自身或祖先里 `data-part` 为 `part` 的元素。
pub(super) fn part_of(doc: &Document, node: NodeId, part: &str) -> Option<NodeId> {
	doc.inclusive_ancestors(node)
		.find(|&n| doc.attr(n, "data-part").and_then(|v| v.text()).as_deref() == Some(part))
}

/// 单行文本放不下时浮起:相对文字左移 9px,最宽 400,不越过右固定列。
fn raise(doc: &mut Document, frame: NodeId, field: NodeId) {
	lower(doc, frame);
	let Some(cell) = part_of(doc, frame, "cell") else { return };
	let Some(viewport) = part_of(doc, cell, "viewport") else { return };
	let Some(root) = doc.parent(viewport) else { return };
	let inside = doc.rect(frame).raw();
	let text = doc.input_value(field).to_owned();
	let width = measure::text_width(doc, frame, &text);
	if width <= inside.w {
		return;
	}
	let outer = doc.rect(cell).raw();
	let view = doc.rect(viewport).raw();
	let pinned: f32 = doc
		.query_all_in(root, "thead [data-pinned='right']")
		.unwrap_or_default()
		.into_iter()
		.map(|head| doc.box_size(head).w)
		.sum();
	// 8px 内边距加 1px 边线,第一行文字留在原处。
	let offset = inside.x - outer.x - 9.0;
	let limit = RAISED_MAX.min(view.x + view.w - pinned - outer.x - offset - 4.0);
	doc.set_attr(frame, "data-raised", "");
	doc.set_attr(root, "data-editing-raised", "");
	doc.style(frame).set(Property::Left, offset);
	doc.style(frame).set(Property::Width, (width.ceil() + 22.0).min(limit).max(inside.w + 18.0));
	doc.style(frame).set(Property::MinHeight, outer.h);
	reserve(doc, frame, viewport, root);
}

/// 浮起的编辑框长出表格时,在视口底部垫出同样的高度,末尾几行的文字不被裁掉。
fn reserve(doc: &mut Document, frame: NodeId, viewport: NodeId, root: NodeId) {
	if doc.attr(root, "data-fill").is_some() {
		return;
	}
	let editor = doc.rect(frame).raw();
	let view = doc.rect(viewport).raw();
	let over = editor.y + editor.h - (view.y + view.h);
	if over > 0.0 {
		doc.style(viewport).set(Property::PaddingBottom, over.ceil());
	}
}

fn lower(doc: &mut Document, frame: NodeId) {
	if doc.attr(frame, "data-raised").is_none() {
		return;
	}
	doc.remove_attr(frame, "data-raised");
	for property in [Property::Left, Property::Width, Property::MinHeight] {
		doc.style(frame).clear(property);
	}
	let Some(viewport) = part_of(doc, frame, "viewport") else { return };
	doc.style(viewport).clear(Property::PaddingBottom);
	if let Some(root) = doc.parent(viewport) {
		doc.remove_attr(root, "data-editing-raised");
	}
}

fn element(doc: &mut Document, parent: NodeId, tag: Tag, part: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", part);
	doc.append(parent, node);
	node
}

fn clear(doc: &mut Document, node: NodeId) {
	for child in doc.children(node).to_vec() {
		doc.remove(child);
	}
}

const MONTHS: [&str; 12] =
	["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// `en-US` 的 `Mar 4, 2026`。
pub(super) fn format_date(key: &str) -> String {
	let mut parts = key.split('-');
	let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
		return key.to_owned();
	};
	let month = month.parse::<usize>().ok().and_then(|m| MONTHS.get(m.checked_sub(1)?));
	match (month, day.parse::<u32>()) {
		(Some(month), Ok(day)) => format!("{month} {day}, {year}"),
		_ => key.to_owned(),
	}
}

fn has_scheme(value: &str) -> bool {
	let Some(colon) = value.find(':') else { return false };
	let scheme = &value[..colon];
	scheme.starts_with(|c: char| c.is_ascii_alphabetic())
		&& scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
}

fn encode(value: &str) -> String {
	value
		.bytes()
		.map(|byte| {
			if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
				char::from(byte).to_string()
			} else {
				format!("%{byte:02X}")
			}
		})
		.collect()
}

fn link_href(column: &Column, value: &str) -> String {
	if let Some(href) = &column.href {
		return href.replace("{value}", &encode(value));
	}
	if has_scheme(value) { value.to_owned() } else { format!("https://{value}") }
}

fn badge(doc: &mut Document, parent: NodeId, column: &Column, value: &str, ghost: bool) {
	let option = column.option(value);
	let label = option.map_or(value, |o| o.label.as_str());
	let color = option.and_then(|o| o.color);
	if ghost {
		match color {
			Some(color) => {
				Badge::new(label).variant(BadgeVariant::Ghost).color(color).mount(doc, parent);
			},
			None => doc.set_text(parent, label),
		}
	} else {
		Badge::new(label).color(color.unwrap_or(BadgeColor::Gray)).mount(doc, parent);
	}
}

/// 静止时的内容,装到空的 `parent` 里。
pub(super) fn display(
	doc: &mut Document,
	parent: NodeId,
	column: &Column,
	row: &RowData,
	lines: Option<Lines>,
) {
	if let Some(cell) = column.cell.clone() {
		cell(doc, parent, &**row);
		return;
	}
	let value = column.value_of(&**row);
	if column.kind == Some(ColumnType::Tags) {
		if let Value::List(values) = &value {
			let tags = element(doc, parent, Tag::Span, "tags");
			if let Some(lines) = lines {
				doc.set_attr(tags, "data-lines", lines.as_str());
			}
			for value in values {
				badge(doc, tags, column, value, false);
			}
		}
		return;
	}
	if value.is_empty() {
		return;
	}
	match column.kind {
		Some(ColumnType::Select) => badge(doc, parent, column, &value.text(), true),
		Some(ColumnType::Date) => {
			let text = date_key(&value).map_or_else(|| value.text(), format_date);
			doc.set_text(parent, &text);
		},
		Some(ColumnType::Link) => {
			let text = value.text();
			let href = link_href(column, &text);
			let link = element(doc, parent, Tag::A, "link");
			if href.starts_with("http:") || href.starts_with("https:") {
				doc.set_attr(link, "target", "_blank");
				doc.set_attr(link, "rel", "noreferrer");
			}
			doc.set_attr(link, "href", href);
			doc.set_text(link, &text);
		},
		_ => doc.set_text(parent, &value.text()),
	}
}

/// 可编辑列的编辑器。
pub(super) fn editor(
	doc: &mut Document,
	cell: NodeId,
	column: &Column,
	row: &RowData,
	lines: Option<Lines>,
	on_change: OnChange,
) -> Editor {
	match column.kind {
		Some(ColumnType::Select) => select_editor(doc, cell, column, row, lines, on_change),
		Some(ColumnType::Number) => number_editor(doc, cell, column, row, on_change),
		Some(ColumnType::Tags) => tags_editor(doc, cell, column, row, lines, on_change),
		Some(ColumnType::Date) => date_editor(doc, cell, column, row, on_change),
		_ => text_editor(doc, cell, column, row, lines, on_change),
	}
}

/// 列的选项里能读成数字的,加上当前值,从小到大。
fn number_items(column: &Column, value: Option<&str>) -> Vec<ComboboxItemData> {
	let mut numbers: Vec<f64> = column
		.options
		.iter()
		.flatten()
		.filter_map(|option| option.value.parse().ok())
		.chain(value.and_then(|value| value.parse().ok()))
		.collect();
	numbers.sort_by(f64::total_cmp);
	numbers.dedup();
	numbers
		.into_iter()
		.map(|number| ComboboxItemData::new(number_text(number), number_text(number)))
		.collect()
}

fn parse_number(text: &str) -> Option<f64> {
	text.trim().replace(',', ".").parse().ok().filter(|number: &f64| number.is_finite())
}

fn number_value(column: &Column, row: &RowData) -> Option<String> {
	let value = column.value_of(&**row);
	(!value.is_empty()).then(|| value.text())
}

fn number_editor(
	doc: &mut Document,
	cell: NodeId,
	column: &Column,
	row: &RowData,
	on_change: OnChange,
) -> Editor {
	let frame = frame(doc, cell, "number", None);
	let value = number_value(column, row);
	let root = Combobox::new(number_items(column, value.as_deref()))
		.value(value)
		.filter(|item, query| item.label().starts_with(query))
		.on_create(|_, query| {
			let number = number_text(parse_number(query)?);
			Some(ComboboxItemData::new(number.clone(), number))
		})
		.create_label(|query| {
			format!("Use {}", parse_number(query).map_or_else(|| query.to_owned(), number_text))
		})
		.on_value_change(move |doc, values| {
			let next = values.first().and_then(|text| parse_number(text));
			on_change(doc, next.map_or(Value::Empty, Value::Number));
		})
		.mount(doc, frame);
	ComboboxInput::new()
		.variant(ComboboxVariant::Borderless)
		.placeholder(column.placeholder.as_deref().unwrap_or("Empty"))
		.aria_label(column.label_text())
		.mount(doc, root);
	ComboboxContent::new().empty("Type a number").mount(doc, root);
	let column = column.clone();
	Editor {
		update: Rc::new(move |doc, _, row| {
			let value = number_value(&column, row);
			combobox::set_items(doc, root, number_items(&column, value.as_deref()));
			combobox::set_value(doc, root, value);
		}),
	}
}

/// 列的选项,加上值里和新建过的标签。
fn tag_items(column: &Column, value: &[String], created: &[String]) -> Vec<ComboboxItemData> {
	let mut items: Vec<ComboboxItemData> = column
		.options
		.iter()
		.flatten()
		.map(|option| {
			ComboboxItemData::new(option.value.clone(), option.label.clone())
				.color(option.color.unwrap_or(BadgeColor::Gray))
		})
		.collect();
	for extra in value.iter().chain(created) {
		if !items.iter().any(|item| item.value() == extra) {
			items.push(ComboboxItemData::new(extra.clone(), extra.clone()).color(BadgeColor::Gray));
		}
	}
	items
}

fn tags_editor(
	doc: &mut Document,
	cell: NodeId,
	column: &Column,
	row: &RowData,
	lines: Option<Lines>,
	on_change: OnChange,
) -> Editor {
	let frame = frame(doc, cell, "tags", lines);
	let value = column.value_of(&**row).as_list().to_vec();
	let created: Rc<RefCell<Vec<String>>> = Rc::default();
	let mut root = Combobox::new(tag_items(column, &value, &[]))
		.multiple(true)
		.value(value)
		.on_value_change(move |doc, values| on_change(doc, Value::List(values.to_vec())));
	if column.creatable {
		let created = created.clone();
		root = root.on_create(move |_, query| {
			created.borrow_mut().push(query.to_owned());
			Some(ComboboxItemData::new(query, query).color(BadgeColor::Gray))
		});
	}
	let root = root.mount(doc, frame);
	ComboboxChips::new()
		.variant(ComboboxVariant::Borderless)
		.placeholder(column.placeholder.as_deref().unwrap_or_default())
		.aria_label(column.label_text())
		.mount(doc, root);
	ComboboxContent::new().empty("No tags match").mount(doc, root);
	// 单行时输入框排在标签后面,引擎不会自己横向滚过去:拿到焦点和键入时滚进可视区。
	if lines != Some(Lines::Wrap)
		&& let Some(&chips) = doc.query_all_in(root, "[data-part='chips']").unwrap_or_default().first()
	{
		for kind in [EventKind::FocusIn, EventKind::Input] {
			doc.on(chips, kind, move |doc, ev| {
				let target = ev.target;
				if doc.node(target).tag() != Some(Tag::Input) {
					return;
				}
				doc.after_layout(chips, move |doc| {
					doc.scroll_into_view_within(target, chips, ScrollBlock::Nearest);
				});
			});
		}
	}
	let column = column.clone();
	Editor {
		update: Rc::new(move |doc, value, _| {
			let value = value.as_list();
			combobox::set_items(doc, root, tag_items(&column, value, &created.borrow()));
			combobox::set_value(doc, root, value.iter().cloned());
		}),
	}
}

fn calendar_value(value: &Value) -> Option<CalendarValue> {
	date_key(value)?.parse::<Date>().ok().map(CalendarValue::Single)
}

fn date_editor(
	doc: &mut Document,
	cell: NodeId,
	column: &Column,
	row: &RowData,
	on_change: OnChange,
) -> Editor {
	let frame = frame(doc, cell, "date", None);
	let current = Rc::new(RefCell::new(column.value_of(&**row)));
	let previous = current.clone();
	let root = DatePicker::new()
		.variant(DatePickerVariant::Ghost)
		.aria_label(column.label_text())
		.placeholder(column.placeholder.as_deref().unwrap_or("Pick a date"))
		.value(calendar_value(&current.borrow()))
		.on_value_change(move |doc, next| {
			let next = match next {
				Some(CalendarValue::Single(date)) => Some(date.to_string()),
				_ => None,
			};
			let value = write_date(&previous.borrow(), next.as_deref());
			on_change(doc, value);
		})
		.mount(doc, frame);
	Editor {
		update: Rc::new(move |doc, value, _| {
			current.borrow_mut().clone_from(value);
			date_picker::set_value(doc, root, calendar_value(value));
		}),
	}
}

fn frame(
	doc: &mut Document,
	cell: NodeId,
	kind: &'static str,
	lines: Option<Lines>,
) -> NodeId {
	let frame = element(doc, cell, Tag::Div, "editor");
	doc.set_attr(frame, "data-kind", kind);
	if let Some(lines) = lines {
		doc.set_attr(frame, "data-lines", lines.as_str());
	}
	frame
}

struct TextState {
	column:  Column,
	row:     RefCell<RowData>,
	frame:   NodeId,
	field:   NodeId,
	resting: Cell<Option<NodeId>>,
	editing: Cell<bool>,
	lines:   Option<Lines>,
}

impl TextState {
	fn single(&self) -> bool {
		matches!(self.lines, None | Some(Lines::One))
	}

	/// 链接与单行文本静止时显示内容本身(放不下有省略号);文本域一直在(换节点会丢焦点)。
	fn show(&self, doc: &mut Document) {
		let link = self.column.kind == Some(ColumnType::Link);
		let resting = !self.editing.get()
			&& !doc.input_value(self.field).is_empty()
			&& (link || self.single());
		if let Some(old) = self.resting.take() {
			doc.remove(old);
		}
		if resting {
			let content = doc.create(Tag::Div);
			doc.set_attr(content, "data-part", "cell-content");
			doc.insert_before(self.frame, content, Some(self.field));
			display(doc, content, &self.column, &self.row.borrow(), self.lines);
			self.resting.set(Some(content));
			doc.set_attr(self.field, "data-resting", true);
			if link {
				doc.set_attr(self.field, "tabindex", "-1");
			}
		} else {
			doc.remove_attr(self.field, "data-resting");
			doc.remove_attr(self.field, "tabindex");
		}
	}
}

fn text_editor(
	doc: &mut Document,
	cell: NodeId,
	column: &Column,
	row: &RowData,
	lines: Option<Lines>,
	on_change: OnChange,
) -> Editor {
	let link = column.kind == Some(ColumnType::Link);
	let frame = frame(doc, cell, if link { "link" } else { "text" }, lines);
	let field = doc.create(Tag::Textarea);
	let single = matches!(lines, None | Some(Lines::One));
	doc.set_attr(field, "rows", if single { "1" } else { "2" });
	if let Some(placeholder) = &column.placeholder {
		doc.set_attr(field, "placeholder", placeholder.clone());
	}
	doc.set_attr(field, "aria-label", column.label_text());
	doc.set_attr(field, "spellcheck", "false");
	doc.append(frame, field);
	doc.set_input_value(field, &column.value_of(&**row).text());
	let state = Rc::new(TextState {
		column: column.clone(),
		row: RefCell::new(row.clone()),
		frame,
		field,
		resting: Cell::new(None),
		editing: Cell::new(false),
		lines,
	});
	state.show(doc);

	let this = state.clone();
	doc.on(field, EventKind::FocusIn, move |doc, _| {
		let was_resting = doc.attr(this.field, "data-resting").is_some();
		this.editing.set(true);
		this.show(doc);
		// 从静止态进来时光标放到末尾。
		if was_resting {
			let end = doc.input_value(this.field).len();
			doc.select_input_range(this.field, end, end);
		}
		if this.single() {
			raise(doc, this.frame, this.field);
		}
	});
	let (this, change) = (state.clone(), on_change.clone());
	doc.on(field, EventKind::FocusOut, move |doc, _| {
		this.editing.set(false);
		lower(doc, this.frame);
		let value = doc.input_value(this.field).to_owned();
		// 没带协议的链接补 https://。
		if link && !value.is_empty() && !has_scheme(&value) {
			change(doc, Value::Text(format!("https://{value}")));
		}
		this.show(doc);
	});
	let this = state.clone();
	doc.on(field, EventKind::Input, move |doc, _| {
		let mut value = doc.input_value(this.field).to_owned();
		if this.single() && value.contains('\n') {
			value = value.replace('\n', " ");
			doc.set_input_value(this.field, &value);
		}
		on_change(doc, Value::Text(value));
		if this.single() && this.editing.get() {
			raise(doc, this.frame, this.field);
		}
	});

	Editor {
		update: Rc::new(move |doc, value, row| {
			*state.row.borrow_mut() = row.clone();
			let text = value.text();
			if doc.input_value(state.field) != text {
				doc.set_input_value(state.field, &text);
			}
			if !state.editing.get() {
				state.show(doc);
			}
		}),
	}
}

struct SelectState {
	column:  Column,
	row:     RefCell<RowData>,
	trigger: NodeId,
	lines:   Option<Lines>,
}

impl SelectState {
	fn value(&self) -> String {
		self.column.value_of(&**self.row.borrow()).text()
	}

	fn show(&self, doc: &mut Document) {
		let value = self.value();
		let label = format!(
			"{}: {}",
			self.column.label_text(),
			if value.is_empty() { "empty" } else { &value }
		);
		doc.set_attr(self.trigger, "aria-label", label);
		clear(doc, self.trigger);
		// 值直接放进按钮:中间套一层的话 badge 缩不下去,长标签出不了省略号。
		if value.is_empty() {
			let text = self.column.placeholder.as_deref().unwrap_or("Select");
			let placeholder = element(doc, self.trigger, Tag::Span, "placeholder");
			doc.set_text(placeholder, text);
		} else {
			display(doc, self.trigger, &self.column, &self.row.borrow(), self.lines);
		}
	}
}

fn select_editor(
	doc: &mut Document,
	cell: NodeId,
	column: &Column,
	row: &RowData,
	lines: Option<Lines>,
	on_change: OnChange,
) -> Editor {
	let frame = frame(doc, cell, "select", None);
	let menu = DropdownMenu::new().mount(doc, frame);
	let trigger = element(doc, menu, Tag::Button, "select-trigger");
	doc.set_attr(trigger, "type", "button");
	let state = Rc::new(SelectState {
		column: column.clone(),
		row: RefCell::new(row.clone()),
		trigger,
		lines,
	});
	state.show(doc);
	DropdownTrigger::new().attach(doc, trigger);
	let this = state.clone();
	DropdownContent::new(move |rows| {
		let current = this.value();
		for option in this.column.options.iter().flatten() {
			let (value, change) = (option.value.clone(), on_change.clone());
			let mut item = MenuItem::new(option.label.clone())
				.value(option.value.clone())
				.checked(option.value == current)
				.on_select(move |doc| change(doc, Value::Text(value.clone())));
			if let Some(color) = option.color {
				item = item.leading(move |doc, parent| dot(doc, parent, Some(color)));
			}
			rows.add(item);
		}
	})
	.width(224.0)
	.align(DropdownAlign::Start)
	.mount(doc, menu);

	Editor {
		update: Rc::new(move |doc, _, row| {
			*state.row.borrow_mut() = row.clone();
			state.show(doc);
		}),
	}
}

/// 选项颜色的小圆点。
pub(super) fn dot(doc: &mut Document, parent: NodeId, color: Option<BadgeColor>) {
	let dot = doc.create(Tag::Span);
	doc.add_class(dot, "zx-data-table-dot");
	doc.set_attr(dot, "aria-hidden", "true");
	doc.set_style(dot, &format!("background: {}", dot_color(color)));
	doc.append(parent, dot);
}
