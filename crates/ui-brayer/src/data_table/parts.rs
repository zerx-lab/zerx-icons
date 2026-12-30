//! 顶栏、标题、搜索、筛选(按钮与 chip 行)、Columns 菜单和分页。

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	ui::{Document, EventKind, Key, NodeId, Tag, css::Property},
};

use super::{
	cells,
	model::*,
	reorder::{self, Reorder},
	state::{Core, DataTableState, gutter},
};
use crate::{
	button::{self, Button, ButtonVariant},
	date_picker::{self, DatePicker, DatePickerVariant, DatePreset},
	glyphs::Glyph,
	dropdown::{DropdownAlign, DropdownContent, DropdownMenu, DropdownTrigger, MenuItem},
	menu::{self, MenuEmpty, MenuLabel, MenuSearch, MenuSeparator, Rows},
	select::{self, Select, SelectContent, SelectItem, SelectTrigger, SelectVariant},
	theme::{self, Size},
	tooltip::{Tooltip, TooltipGroup},
	CalendarMode, CalendarValue,
};

type Slot = Rc<dyn Fn(&mut Document, NodeId)>;

fn element(doc: &mut Document, parent: NodeId, tag: Tag, part: &'static str) -> NodeId {
	let node = doc.create(tag);
	doc.set_attr(node, "data-part", part);
	doc.append(parent, node);
	node
}

fn class(doc: &mut Document, parent: NodeId, class: &str, size: Option<Size>) -> NodeId {
	theme::use_sheet(doc, &super::SHEET);
	let node = doc.create(Tag::Div);
	doc.add_class(node, class);
	theme::scope_size(doc, node, size);
	doc.append(parent, node);
	node
}

fn clear(doc: &mut Document, node: NodeId) {
	for child in doc.children(node).to_vec() {
		doc.remove(child);
	}
}

/// 标题、按钮和搜索一行。
pub fn data_table_toolbar(doc: &mut Document, parent: NodeId) -> NodeId {
	class(doc, parent, "zx-data-table-toolbar", None)
}

/// 图标、搜索和主操作一组:靠右,展开的搜索自己变窄,不把按钮挤到下一行。
pub fn data_table_actions(doc: &mut Document, parent: NodeId) -> NodeId {
	class(doc, parent, "zx-data-table-actions", None)
}

fn indent(doc: &mut Document, node: NodeId, core: &Core) {
	let width = gutter(core);
	doc.set_style(node, &format!("--zx-dt-gutter: {width}px"));
}

/* ── 标题 ── */

/// 对齐第一个数据列的标题。
#[must_use = "调用 `mount` 才会显示"]
pub struct DataTableTitle {
	core:  Core,
	text:  String,
	level: u8,
	size:  Option<Size>,
}

impl DataTableTitle {
	pub fn new<R>(table: &DataTableState<R>, text: impl Into<String>) -> Self {
		Self { core: (**table).clone(), text: text.into(), level: 1, size: None }
	}

	/// 标题级别(Web 版的 `as`):1、2 或 3,默认 1。
	pub fn level(mut self, level: u8) -> Self {
		self.level = level;
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &super::SHEET);
		let node = doc.create(match self.level {
			2 => Tag::H2,
			3 => Tag::H3,
			_ => Tag::H1,
		});
		doc.add_class(node, "zx-data-table-title");
		theme::scope_size(doc, node, self.size);
		doc.append(parent, node);
		doc.set_text(node, &self.text);
		indent(doc, node, &self.core);
		let core = self.core.clone();
		self.core.subscribe(node, move |doc| indent(doc, node, &core));
		node
	}
}

/* ── 搜索 ── */

fn query(search: &DataTableSearchValue) -> String {
	search.query.clone()
}

/// 可收起的搜索框。
#[must_use = "调用 `mount` 才会显示"]
pub struct DataTableSearch {
	core:        Core,
	column:      Option<String>,
	placeholder: String,
	collapsible: bool,
	width:       f32,
	size:        Option<Size>,
}

impl DataTableSearch {
	pub fn new<R>(table: &DataTableState<R>) -> Self {
		Self {
			core:        (**table).clone(),
			column:      None,
			placeholder: "Search…".to_owned(),
			collapsible: true,
			width:       224.0,
			size:        None,
		}
	}

	/// 只搜这一列。
	pub fn column(mut self, column: impl Into<String>) -> Self {
		self.column = Some(column.into());
		self
	}

	pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.placeholder = placeholder.into();
		self
	}

	pub fn collapsible(mut self, collapsible: bool) -> Self {
		self.collapsible = collapsible;
		self
	}

	pub fn width(mut self, width: f32) -> Self {
		self.width = width;
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let root = class(doc, parent, "zx-data-table-search", self.size);
		let label = self.placeholder.trim_end_matches('…').to_owned();
		let field = element(doc, root, Tag::Div, "field");
		Glyph::Search.mount(doc, field);
		let input = doc.create(Tag::Input);
		doc.set_attr(input, "type", "search");
		doc.set_attr(input, "aria-label", label.clone());
		doc.set_attr(input, "placeholder", self.placeholder.clone());
		doc.append(field, input);
		doc.set_input_value(input, &query(&self.core.search()));
		let opener = self.collapsible.then(|| {
			let button = doc.create(Tag::Button);
			doc.set_attr(button, "type", "button");
			doc.set_attr(button, "aria-label", label.clone());
			doc.append(field, button);
			Tooltip::new(label.clone()).attach(doc, button);
			button
		});
		let (width, collapsible) = (self.width, self.collapsible);
		let expanded = Rc::new(Cell::new(!collapsible || !query(&self.core.search()).is_empty()));
		let show = {
			let expanded = expanded.clone();
			Rc::new(move |doc: &mut Document| {
				let open = expanded.get();
				if open {
					doc.style(field).set(Property::Width, width);
					doc.remove_attr(input, "tabindex");
				} else {
					doc.style(field).clear(Property::Width);
					doc.set_attr(input, "tabindex", "-1");
				}
				if let Some(button) = opener {
					if open {
						doc.set_attr(button, "hidden", "");
						doc.set_style(button, "display: none");
					} else {
						doc.remove_attr(button, "hidden");
						doc.set_style(button, "");
					}
				}
			})
		};
		show(doc);
		if let Some(button) = opener {
			let (expanded, show) = (expanded.clone(), show.clone());
			doc.on(button, EventKind::Click, move |doc, _| {
				expanded.set(true);
				show(doc);
				doc.focus(input);
			});
		}
		let (core, column) = (self.core.clone(), self.column.clone());
		let write = Rc::new(move |doc: &mut Document, text: String| {
			core.set_search(doc, DataTableSearchValue { column: column.clone(), query: text });
		});
		let change = write.clone();
		doc.on(input, EventKind::Input, move |doc, _| {
			let text = doc.input_value(input).to_owned();
			change(doc, text);
		});
		let (flag, apply) = (expanded.clone(), show.clone());
		doc.on(input, EventKind::FocusOut, move |doc, _| {
			if collapsible && doc.input_value(input).is_empty() {
				flag.set(false);
				apply(doc);
			}
		});
		let (flag, apply, core) = (expanded.clone(), show.clone(), self.core.clone());
		doc.on(input, EventKind::KeyDown, move |doc, ev| match ev.key {
			Some(Key::Escape) => {
				ev.prevent();
				ev.stop();
				doc.set_input_value(input, "");
				write(doc, String::new());
				if collapsible {
					flag.set(false);
					apply(doc);
					if let Some(button) = opener {
						doc.focus(button);
					}
				}
			},
			Some(Key::Down) if !ev.mods.shift && !ev.mods.alt => {
				let Some(table) = core.element() else { return };
				if let Some(row) = first_row(doc, table) {
					ev.prevent();
					ev.stop();
					doc.focus(row);
				}
			},
			_ => {},
		});
		let core = self.core.clone();
		self.core.subscribe(root, move |doc| {
			let text = query(&core.search());
			if doc.input_value(input) != text {
				doc.set_input_value(input, &text);
				expanded.set(!collapsible || !text.is_empty() || doc.focused() == Some(input));
				show(doc);
			}
		});
		root
	}
}

/// 表里当前的 tab stop 行。
pub(super) fn first_row(doc: &Document, node: NodeId) -> Option<NodeId> {
	let is = |name: &str| doc.attr(node, name).and_then(|v| v.text().map(|t| t.into_owned()));
	if is("data-row-id").is_some() && is("tabindex").as_deref() == Some("0") {
		return Some(node);
	}
	doc.children(node).iter().find_map(|&child| first_row(doc, child))
}

/* ── 筛选按钮 ── */

fn addable(core: &Core) -> Vec<Column> {
	let filters = core.filters();
	core.view(|v| {
		v.columns
			.iter()
			.filter(|c| c.is_data() && c.filterable && !filters.iter().any(|f| f.id == c.id))
			.cloned()
			.collect()
	})
}

/// 「可筛选列」菜单:Filter 按钮与 chip 行末尾的 + 共用。
fn column_picker(core: Core) -> DropdownContent {
	DropdownContent::new(move |rows: &mut Rows| {
		rows.add(MenuSearch::new().placeholder("Filter by…"));
		let query = rows.query().trim().to_lowercase();
		let mut any = false;
		for column in addable(&core) {
			if !column.label_text().to_lowercase().contains(&query) {
				continue;
			}
			any = true;
			let (core, id) = (core.clone(), column.id.clone());
			let mut item = MenuItem::new(column.label_text()).value(column.id.clone()).on_select(
				move |doc| {
					core.add_filter(doc, &id);
					core.set_page_index(doc, 0);
				},
			);
			if let Some(icon) = column.icon {
				item = item.icon(icon);
			}
			rows.add(item);
		}
		if !any {
			rows.add(MenuEmpty::new("No columns match"));
		}
	})
	.width(224.0)
}

/// Filter 按钮;有筛选且页面上有 chip 行时变成显示开关。
#[must_use = "调用 `mount` 才会显示"]
pub struct DataTableFilters {
	core: Core,
	size: Option<Size>,
}

impl DataTableFilters {
	pub fn new<R>(table: &DataTableState<R>) -> Self {
		Self { core: (**table).clone(), size: None }
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let root = class(doc, parent, "zx-data-table-filters", self.size);
		doc.set_style(root, "display: flex");
		let shown: Rc<RefCell<String>> = Rc::default();
		let core = self.core.clone();
		let render = Rc::new(move |doc: &mut Document| {
			let count = core.filters().len();
			let toggling = count > 0 && core.chip_rows() > 0;
			let hidden = core.filters_hidden();
			let none = addable(&core).is_empty();
			let key = if toggling { format!("t{hidden}{count}") } else { format!("m{none}") };
			if *shown.borrow() == key {
				return;
			}
			let focused = doc
				.focused()
				.is_some_and(|f| doc.inclusive_ancestors(f).any(|n| n == root));
			*shown.borrow_mut() = key;
			clear(doc, root);
			let button = Button::icon(Glyph::Filter).variant(ButtonVariant::Ghost);
			let button = if toggling {
				let core = core.clone();
				let button = button
					.label("Filters")
					.active(!hidden)
					.on_click(move |doc| core.set_filters_hidden(doc, !hidden))
					.mount(doc, root);
				doc.add_class(button, "zx-data-table-filter-button");
				doc.set_attr(button, "aria-pressed", if hidden { "false" } else { "true" });
				if hidden {
					element(doc, button, Tag::Span, "dot");
				}
				let tip = if hidden {
					format!("Show {count} {}", if count == 1 { "filter" } else { "filters" })
				} else {
					"Hide filters".to_owned()
				};
				Tooltip::new(tip).attach(doc, button);
				button
			} else {
				let menu = DropdownMenu::new().mount(doc, root);
				let button = button.label("Filter").disabled(none).mount(doc, menu);
				Tooltip::new("Filter").attach(doc, button);
				DropdownTrigger::new().attach(doc, button);
				column_picker(core.clone()).align(DropdownAlign::End).mount(doc, menu);
				button
			};
			if focused {
				doc.focus(button);
			}
		});
		render(doc);
		self.core.subscribe(root, move |doc| render(doc));
		root
	}
}

/* ── chip 行 ── */

const PRESETS: [&str; 6] =
	["Today", "Last 7 days", "Last 30 days", "This month", "Last 3 months", "This year"];

fn presets() -> Vec<DatePreset> {
	use crate::date::{add_days, add_months, today};
	let today = today();
	let month = today.first_of_month();
	let year = crate::date::date(today.year(), 1, 1).unwrap_or(month);
	[
		(today, today),
		(add_days(today, -6), today),
		(add_days(today, -29), today),
		(month, today),
		(add_months(today, -3), today),
		(year, today),
	]
	.into_iter()
	.zip(PRESETS)
	.map(|((from, to), label)| DatePreset::new(label, from, to))
	.collect()
}

fn capital(word: &str) -> String {
	let mut chars = word.chars();
	chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

fn number(text: &str) -> Option<f64> {
	let text = text.trim();
	(!text.is_empty()).then(|| text.replace(',', ".").parse().ok()).flatten()
}

fn filter_of(core: &Core, id: &str) -> Option<DataTableFilterValue> {
	core.filters().into_iter().find(|f| f.id == id).map(|f| f.value)
}

/// 结构不同的 chip 要重建。
fn shape(value: &DataTableFilterValue) -> u8 {
	match value {
		DataTableFilterValue::Text { op, .. } => u8::from(!op.needs_query()),
		DataTableFilterValue::Number { .. } => 2,
		DataTableFilterValue::Date { op, .. } => 3 + u8::from(*op == DateFilterOp::Between),
		DataTableFilterValue::Options { .. } => 5,
	}
}

struct Chip {
	id:     String,
	shape:  u8,
	node:   NodeId,
	/// 随值刷新按钮文字和输入框内容。
	update: Rc<dyn Fn(&mut Document, &DataTableFilterValue)>,
	/// 打开编辑器:聚焦输入框或打开选项菜单。
	open:   Rc<dyn Fn(&mut Document)>,
}

/// 运算符词:点开选一项。
fn word_menu(
	doc: &mut Document,
	parent: NodeId,
	items: impl Fn(&mut Rows) + 'static,
) -> NodeId {
	let menu = DropdownMenu::new().mount(doc, parent);
	doc.set_style(menu, "display: flex; align-self: stretch");
	let button = element(doc, menu, Tag::Button, "word");
	doc.set_attr(button, "type", "button");
	DropdownTrigger::new().attach(doc, button);
	DropdownContent::new(items)
		.width(144.0)
		.align(DropdownAlign::Start)
		.mount(doc, menu);
	button
}

fn chip_input(doc: &mut Document, parent: NodeId, label: String, placeholder: &str) -> NodeId {
	let input = doc.create(Tag::Input);
	doc.set_attr(input, "data-part", "input");
	doc.set_attr(input, "aria-label", label);
	doc.set_attr(input, "placeholder", placeholder.to_owned());
	doc.append(parent, input);
	input
}

fn build_chip(
	doc: &mut Document,
	list: NodeId,
	before: Option<NodeId>,
	core: &Core,
	id: &str,
	value: &DataTableFilterValue,
) -> Option<Chip> {
	let column = core.defined(id)?;
	let label = column.label_text();
	let node = doc.create(Tag::Div);
	doc.add_class(node, "zx-data-table-chip");
	doc.set_attr(node, "role", "group");
	doc.set_attr(node, "aria-label", format!("{label} filter"));
	doc.insert_before(list, node, before);
	let name = element(doc, node, Tag::Span, "name");
	doc.set_text(name, &label);
	let (id, core) = (id.to_owned(), core.clone());
	let set = {
		let (core, id) = (core.clone(), id.clone());
		Rc::new(move |doc: &mut Document, value: DataTableFilterValue| {
			core.set_filter(doc, &id, Some(value));
		})
	};
	let current = {
		let (core, id) = (core.clone(), id.clone());
		Rc::new(move || filter_of(&core, &id))
	};

	let update: Rc<dyn Fn(&mut Document, &DataTableFilterValue)>;
	let open: Rc<dyn Fn(&mut Document)>;
	match value {
		DataTableFilterValue::Text { op, .. } => {
			let (set_op, now) = (set.clone(), current.clone());
			let word = word_menu(doc, node, move |rows| {
				let Some(DataTableFilterValue::Text { op, query }) = now() else { return };
				for choice in TextFilterOp::ALL {
					let (set, query) = (set_op.clone(), query.clone());
					rows.add(
						MenuItem::new(capital(choice.as_str()))
							.checked(choice == op)
							.on_select(move |doc| {
								set(doc, DataTableFilterValue::Text { query: query.clone(), op: choice });
							}),
					);
				}
			});
			let input = op.needs_query().then(|| {
				let input = chip_input(doc, node, format!("{label} filter text"), "text");
				let (set, now) = (set.clone(), current.clone());
				doc.on(input, EventKind::Input, move |doc, _| {
					let Some(DataTableFilterValue::Text { op, .. }) = now() else { return };
					let query = doc.input_value(input).to_owned();
					set(doc, DataTableFilterValue::Text { query, op });
				});
				input
			});
			update = Rc::new(move |doc, value| {
				let DataTableFilterValue::Text { op, query } = value else { return };
				doc.set_text(word, op.as_str());
				if let Some(input) = input
					&& doc.input_value(input) != query
				{
					doc.set_input_value(input, query);
				}
			});
			open = Rc::new(move |doc| {
				if let Some(input) = input {
					doc.focus(input);
				}
			});
		},
		DataTableFilterValue::Number { .. } => {
			let mut inputs = Vec::with_capacity(2);
			for (word, bound) in [("from", "min"), ("to", "max")] {
				let text = element(doc, node, Tag::Span, "word");
				doc.set_text(text, word);
				let input = chip_input(doc, node, format!("{label} {bound}"), bound);
				doc.set_attr(input, "inputmode", "decimal");
				let (set, now) = (set.clone(), current.clone());
				let low = bound == "min";
				doc.on(input, EventKind::Input, move |doc, _| {
					let Some(DataTableFilterValue::Number { mut min, mut max }) = now() else { return };
					let typed = number(doc.input_value(input));
					if low {
						min = typed;
					} else {
						max = typed;
					}
					set(doc, DataTableFilterValue::Number { min, max });
				});
				inputs.push(input);
			}
			let (first, second) = (inputs[0], inputs[1]);
			update = Rc::new(move |doc, value| {
				let DataTableFilterValue::Number { min, max } = value else { return };
				for (input, bound) in [(first, *min), (second, *max)] {
					// 保留键入中的文本(`-`、`1.`),解析结果不同才覆盖。
					if number(doc.input_value(input)) != bound {
						let text = bound.map_or_else(String::new, number_text);
						doc.set_input_value(input, &text);
					}
				}
			});
			open = Rc::new(move |doc| doc.focus(first));
		},
		DataTableFilterValue::Date { op, from, to } => {
			let (set_op, now) = (set.clone(), current.clone());
			let word = word_menu(doc, node, move |rows| {
				let Some(DataTableFilterValue::Date { op, from, to }) = now() else { return };
				for choice in [DateFilterOp::Between, DateFilterOp::Before, DateFilterOp::After] {
					let (set, from, to) = (set_op.clone(), from.clone(), to.clone());
					rows.add(
						MenuItem::new(capital(choice.as_str()))
							.checked(choice == op)
							.on_select(move |doc| {
								set(doc, DataTableFilterValue::Date {
									op:   choice,
									from: from.clone().or_else(|| to.clone()),
									to:   if choice == DateFilterOp::Between { to.clone() } else { None },
								});
							}),
					);
				}
			});
			let range = *op == DateFilterOp::Between;
			let mut picker = DatePicker::new()
				.variant(DatePickerVariant::Ghost)
				.typeable(true)
				.fit_label(true)
				.mode(if range { CalendarMode::Range } else { CalendarMode::Single })
				.placeholder("any day")
				.aria_label(format!("{label} filter date"));
			if range {
				picker = picker.presets(presets());
			}
			let initial = picker_value(from.as_deref(), to.as_deref(), range);
			if let Some(value) = initial {
				picker = picker.default_value(value);
			}
			let (set, now) = (set.clone(), current.clone());
			let picker = picker
				.on_value_change(move |doc, value| {
					let Some(DataTableFilterValue::Date { op, .. }) = now() else { return };
					let (from, to) = match value {
						None => (None, None),
						Some(CalendarValue::Single(day)) => (Some(day.to_string()), None),
						Some(CalendarValue::Range { from, to }) => {
							(Some(from.to_string()), to.map(|d| d.to_string()))
						},
					};
					set(doc, DataTableFilterValue::Date { op, from, to });
				})
				.mount(doc, node);
			update = Rc::new(move |doc, value| {
				let DataTableFilterValue::Date { op, from, to } = value else { return };
				doc.set_text(word, op.as_str());
				let next = picker_value(from.as_deref(), to.as_deref(), range);
				if date_picker::value(doc, picker) != next {
					date_picker::set_value(doc, picker, next);
				}
			});
			open = Rc::new(|_| {});
		},
		DataTableFilterValue::Options { .. } => {
			let (set_op, now) = (set.clone(), current.clone());
			let word = word_menu(doc, node, move |rows| {
				let Some(DataTableFilterValue::Options { values, op }) = now() else { return };
				for choice in [OptionsFilterOp::Is, OptionsFilterOp::IsNot] {
					let (set, values) = (set_op.clone(), values.clone());
					rows.add(
						MenuItem::new(capital(choice.as_str()))
							.checked(choice == op)
							.on_select(move |doc| {
								set(doc, DataTableFilterValue::Options { values: values.clone(), op: choice });
							}),
					);
				}
			});
			let menu = DropdownMenu::new().mount(doc, node);
			doc.set_style(menu, "display: flex; align-self: stretch");
			let button = element(doc, menu, Tag::Button, "value");
			doc.set_attr(button, "type", "button");
			DropdownTrigger::new().attach(doc, button);
			let options = {
				let (core, column) = (core.clone(), column.clone());
				Rc::new(move || filter_options(&column, &core.data()))
			};
			let (list, set, now) = (options.clone(), set.clone(), current.clone());
			DropdownContent::new(move |rows| {
				let Some(DataTableFilterValue::Options { values, op }) = now() else { return };
				for option in list() {
					let checked = values.contains(&option.value);
					let (set, values, value) = (set.clone(), values.clone(), option.value.clone());
					let mut item = MenuItem::new(option.label.clone())
						.value(option.value.clone())
						.checked(checked)
						.close_on_click(false)
						.on_select(move |doc| {
							let mut next = values.clone();
							match next.iter().position(|v| *v == value) {
								Some(at) => {
									next.remove(at);
								},
								None => next.push(value.clone()),
							}
							set(doc, DataTableFilterValue::Options { values: next, op });
						});
					if let Some(color) = option.color {
						item = item.leading(move |doc, parent| cells::dot(doc, parent, Some(color)));
					}
					rows.add(item);
				}
			})
			.multiple(true)
			.width(192.0)
			.align(DropdownAlign::Start)
			.mount(doc, menu);
			update = Rc::new(move |doc, value| {
				let DataTableFilterValue::Options { values, op } = value else { return };
				let picked: Vec<DataTableOption> =
					options().into_iter().filter(|o| values.contains(&o.value)).collect();
				let many = picked.len() > 1;
				let verb = match (op, many) {
					(OptionsFilterOp::IsNot, true) => "is none of",
					(OptionsFilterOp::IsNot, false) => "is not",
					(OptionsFilterOp::Is, true) => "is any of",
					(OptionsFilterOp::Is, false) => "is",
				};
				doc.set_text(word, verb);
				clear(doc, button);
				if picked.is_empty() {
					doc.set_attr(button, "data-empty", "");
					let any = element(doc, button, Tag::Span, "any");
					doc.set_text(any, "any");
				} else {
					doc.remove_attr(button, "data-empty");
					let dots = element(doc, button, Tag::Span, "dots");
					doc.set_attr(dots, "aria-hidden", "true");
					for option in picked.iter().filter(|o| o.color.is_some()).take(4) {
						cells::dot(doc, dots, option.color);
					}
					let text = element(doc, button, Tag::Span, "summary");
					if many {
						doc.set_text(text, &format!("{} items", picked.len()));
					} else {
						doc.set_text(text, &picked[0].label);
					}
				}
				menu::refresh(doc, menu);
			});
			open = Rc::new(move |doc| menu::set_open(doc, menu, true));
		},
	}
	let remove = element(doc, node, Tag::Button, "remove");
	doc.set_attr(remove, "type", "button");
	doc.set_attr(remove, "aria-label", format!("Remove the {label} filter"));
	Glyph::Close.mount(doc, remove);
	Tooltip::new("Remove filter").attach(doc, remove);
	{
		let (core, id) = (core.clone(), id.clone());
		doc.on(remove, EventKind::Click, move |doc, _| core.set_filter(doc, &id, None));
	}
	update(doc, value);
	Some(Chip { id, shape: shape(value), node, update, open })
}

fn picker_value(from: Option<&str>, to: Option<&str>, range: bool) -> Option<CalendarValue> {
	let parse = |text: &str| {
		let mut parts = text.split('-');
		crate::date::date(
			parts.next()?.parse().ok()?,
			parts.next()?.parse().ok()?,
			parts.next()?.get(..2)?.parse().ok()?,
		)
	};
	let from = from.and_then(parse)?;
	Some(if range {
		CalendarValue::Range { from, to: to.and_then(parse) }
	} else {
		CalendarValue::Single(from)
	})
}

/// 筛选 chip 行:只在有筛选且未隐藏时存在,末尾是 + 和使用方的操作。
#[must_use = "调用 `mount` 才会显示"]
pub struct DataTableFilterChips {
	core:    Core,
	actions: Option<Slot>,
	size:    Option<Size>,
}

impl DataTableFilterChips {
	pub fn new<R>(table: &DataTableState<R>) -> Self {
		Self { core: (**table).clone(), actions: None, size: None }
	}

	/// 跟在 + 后面的操作(如 Save view)。
	pub fn actions(mut self, actions: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.actions = Some(Rc::new(actions));
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let root = class(doc, parent, "zx-data-table-chips", self.size);
		let adder = doc.create(Tag::Div);
		doc.append(root, adder);
		let menu = DropdownMenu::new().mount(doc, adder);
		let button = Button::icon(Glyph::Plus)
			.variant(ButtonVariant::Ghost)
			.label("Add filter")
			.mount(doc, menu);
		Tooltip::new("Add filter").attach(doc, button);
		DropdownTrigger::new().attach(doc, button);
		column_picker(self.core.clone()).align(DropdownAlign::Start).mount(doc, menu);
		if let Some(actions) = &self.actions {
			let slot = element(doc, root, Tag::Div, "actions");
			doc.set_style(slot, "display: contents");
			actions(doc, slot);
		}
		let chips: Rc<RefCell<Vec<Chip>>> = Rc::default();
		let core = self.core.clone();
		let render = Rc::new(move |doc: &mut Document| {
			let filters = core.filters();
			let open = !filters.is_empty() && !core.filters_hidden();
			if open {
				doc.remove_attr(root, "hidden");
			} else {
				doc.set_attr(root, "hidden", "");
			}
			indent(doc, root, &core);
			let mut old = std::mem::take(&mut *chips.borrow_mut());
			let mut next = Vec::with_capacity(filters.len());
			if open {
				for filter in &filters {
					let kept = old
						.iter()
						.position(|c| c.id == filter.id && c.shape == shape(&filter.value));
					match kept {
						Some(at) => {
							let chip = old.remove(at);
							(chip.update)(doc, &filter.value);
							next.push(chip);
						},
						None => {
							if let Some(at) = old.iter().position(|c| c.id == filter.id) {
								let stale = old.remove(at);
								doc.remove(stale.node);
							}
							if let Some(chip) =
								build_chip(doc, root, Some(adder), &core, &filter.id, &filter.value)
							{
								next.push(chip);
							}
						},
					}
				}
			}
			for stale in old {
				doc.remove(stale.node);
			}
			if addable(&core).is_empty() {
				doc.set_style(adder, "display: none");
			} else {
				doc.set_style(adder, "");
			}
			// 一次请求只打开一次编辑器。
			if let Some(id) = core.requested_filter()
				&& let Some(chip) = next.iter().find(|c| c.id == id)
			{
				core.request_filter(doc, None);
				let (opener, node) = (chip.open.clone(), chip.node);
				doc.after_for(node, 150.0, move |doc| opener(doc));
			}
			*chips.borrow_mut() = next;
		});
		self.core.register_chip_row(doc);
		render(doc);
		self.core.subscribe(root, move |doc| render(doc));
		root
	}
}

/* ── Columns 菜单 ── */

/// Columns 菜单:换行开关、显隐和拖动排序。
#[must_use = "调用 `mount` 才会显示"]
pub struct DataTableViewOptions {
	core:  Core,
	label: String,
	size:  Option<Size>,
}

impl DataTableViewOptions {
	pub fn new<R>(table: &DataTableState<R>) -> Self {
		Self { core: (**table).clone(), label: "Columns".to_owned(), size: None }
	}

	pub fn label(mut self, label: impl Into<String>) -> Self {
		self.label = label.into();
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &super::SHEET);
		let mut menu = DropdownMenu::new();
		if let Some(size) = self.size {
			menu = menu.size(size);
		}
		let menu = menu.mount(doc, parent);
		let button = Button::icon(Glyph::Sliders)
			.variant(ButtonVariant::Ghost)
			.label(self.label.clone())
			.mount(doc, menu);
		Tooltip::new(self.label.clone()).attach(doc, button);
		DropdownTrigger::new().attach(doc, button);
		let (core, label) = (self.core.clone(), self.label.clone());
		let content = DropdownContent::new(move |rows: &mut Rows| {
			let columns: Vec<Column> =
				core.view(|v| v.columns.iter().filter(|c| c.is_data()).cloned().collect());
			let wrappable: Vec<Column> =
				columns.iter().filter(|c| c.lines.is_some()).cloned().collect();
			if !wrappable.is_empty() {
				let wrapped = wrappable.iter().all(|c| core.lines_of(c) == Some(Lines::Wrap));
				let core = core.clone();
				rows.add(
					MenuItem::new("Wrap text")
						.value("__wrap")
						.checked(wrapped)
						.close_on_click(false)
						.on_select(move |doc| {
							let mut lines = core.lines();
							for column in &wrappable {
								let next = match (wrapped, column.lines) {
									(false, _) => Lines::Wrap,
									(true, Some(Lines::Wrap) | None) => Lines::One,
									(true, Some(own)) => own,
								};
								lines.insert(column.id.clone(), next);
							}
							core.set_column_lines(doc, lines);
						}),
				);
				rows.add(MenuSeparator);
			}
			rows.add(MenuLabel::new(label.clone()));
			for column in columns.into_iter().filter(|c| c.hideable) {
				let visible = core.visibility().get(&column.id) != Some(&false);
				let (core, id, marker) = (core.clone(), column.id.clone(), column.id.clone());
				let mut item = MenuItem::new(column.label_text())
					.value(column.id.clone())
					.checked(visible)
					.close_on_click(false)
					.leading(move |doc, parent| {
						let grip = doc.create(Tag::Span);
						doc.add_class(grip, "zx-data-table-grip");
						doc.set_attr(grip, "aria-hidden", "true");
						doc.set_attr(grip, "data-column-id", marker.clone());
						Glyph::Grip.mount(doc, grip);
						doc.append(parent, grip);
					})
					.on_select(move |doc| {
						let mut visibility = core.visibility();
						visibility.insert(id.clone(), !visible);
						core.set_column_visibility(doc, visibility);
					});
				if let Some(icon) = column.icon {
					item = item.icon(icon);
				}
				rows.add(item);
			}
		})
		.multiple(true)
		.width(224.0)
		.align(DropdownAlign::End)
		.mount(doc, menu);
		let core = self.core.clone();
		reorder::attach(doc, content, Reorder {
			horizontal: false,
			handle:     Some("zx-data-table-grip"),
			ignore:     None,
			items:      Rc::new(move |doc: &mut Document| {
				let mut items = Vec::new();
				grips(doc, content, &mut items);
				items
			}),
			line:       None,
			on_start:   None,
			on_end:     None,
			on_move:    Rc::new(move |doc, id, before| core.move_column(doc, id, before.as_deref())),
			ghost: None,
			keys:       true,
		});
		let core = self.core.clone();
		self.core.subscribe(menu, move |doc| {
			if menu::is_open(doc, menu) {
				menu::refresh(doc, menu);
			}
			let _ = &core;
		});
		menu
	}
}

/// 菜单里带 grip 的项,按显示顺序。
fn grips(doc: &Document, node: NodeId, out: &mut Vec<(NodeId, String)>) {
	let role = doc.attr(node, "role").and_then(|v| v.text().map(|t| t.into_owned()));
	if role.as_deref() == Some("menuitemcheckbox") {
		if let Some(id) = column_id(doc, node) {
			out.push((node, id));
		}
		return;
	}
	for &child in doc.children(node) {
		grips(doc, child, out);
	}
}

fn column_id(doc: &Document, node: NodeId) -> Option<String> {
	if let Some(id) = doc.attr(node, "data-column-id").and_then(|v| v.text()) {
		return Some(id.into_owned());
	}
	doc.children(node).iter().find_map(|&child| column_id(doc, child))
}

/* ── 分页 ── */

/// 行数、每页行数和翻页。
#[must_use = "调用 `mount` 才会显示"]
pub struct DataTablePagination {
	core:  Core,
	sizes: Vec<usize>,
	size:  Option<Size>,
}

impl DataTablePagination {
	pub fn new<R>(table: &DataTableState<R>) -> Self {
		Self { core: (**table).clone(), sizes: vec![10, 20, 50], size: None }
	}

	/// 传空数组隐藏整个 Rows per page。
	pub fn page_sizes(mut self, sizes: impl IntoIterator<Item = usize>) -> Self {
		self.sizes = sizes.into_iter().collect();
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		let root = class(doc, parent, "zx-data-table-pagination", self.size);
		let count = element(doc, root, Tag::Div, "count");
		doc.set_attr(count, "aria-live", "polite");
		let controls = element(doc, root, Tag::Div, "controls");
		let choices = page_size_choices(&self.sizes, self.core.page_size());
		let picker = (!choices.is_empty()).then(|| {
			let group = element(doc, controls, Tag::Div, "group");
			let text = element(doc, group, Tag::Span, "label");
			doc.set_text(text, "Rows per page");
			let core = self.core.clone();
			let mut select = Select::new()
				.value(self.core.page_size().to_string())
				.on_value_change(move |doc, value| {
					if let Ok(size) = value.parse() {
						core.set_page_size(doc, size);
					}
				});
			if let Some(size) = self.size {
				select = select.size(size);
			}
			let select = select.mount(doc, group);
			SelectTrigger::new()
				.variant(SelectVariant::Borderless)
				.aria_label("Rows per page")
				.mount(doc, select);
			SelectContent::new(move |list| {
				for choice in &choices {
					list.item(SelectItem::new(choice.to_string(), choice.to_string()));
				}
			})
			.mount(doc, select);
			select
		});
		let group = element(doc, controls, Tag::Div, "group");
		let page = element(doc, group, Tag::Span, "label");
		let tooltips = TooltipGroup::new().mount(doc, group);
		doc.set_style(tooltips, "display: flex; gap: 4px");
		let [previous, next] = [
			(Glyph::ChevronLeft, "Previous page", false),
			(Glyph::ChevronRight, "Next page", true),
		]
		.map(|(icon, label, forward)| {
			let core = self.core.clone();
			let button = Button::icon(icon)
				.variant(ButtonVariant::Ghost)
				.label(label)
				.on_click(move |doc| {
					let index = core.view(|v| v.page_index);
					let index = if forward { index + 1 } else { index.saturating_sub(1) };
					core.set_page_index(doc, index);
				})
				.mount(doc, tooltips);
			Tooltip::new(label).attach(doc, button);
			button
		});
		let core = self.core.clone();
		let render = Rc::new(move |doc: &mut Document| {
			let selected = core.selected_top().len();
			let (on_page, total, pages, index) =
				core.view(|v| (v.page_nodes.len(), v.total, v.page_count, v.page_index));
			doc.set_text(count, &row_count_text(selected, on_page, total, pages));
			doc.set_text(page, &format!("Page {} of {pages}", index + 1));
			button::set_disabled(doc, previous, index == 0);
			button::set_disabled(doc, next, index + 1 >= pages);
			if let Some(picker) = picker {
				let size = core.page_size().to_string();
				if select::value(doc, picker) != size {
					select::set_value(doc, picker, &size);
				}
			}
		});
		render(doc);
		self.core.subscribe(root, move |doc| render(doc));
		root
	}
}
