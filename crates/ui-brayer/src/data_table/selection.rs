//! 选择栏:固定定位,水平居中于表格可见部分,底边距窗口底 20px;表格底边进入视口后贴着它。

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use brayer::{
	kit::motion,
	ui::{
		Document, EventKind, Key, NodeId, Tag,
		anim::{Fill, Keyframe},
		css::{Property, TimingFunction},
	},
};

use super::state::{Core, DataTableState};
use crate::{
	command_menu::{
		self, CommandMenu, CommandMenuDialog, CommandMenuFooter, CommandMenuInput,
		CommandMenuItemData, CommandMenuList,
	},
	kbd,
	button::{Button, ButtonVariant},
	glyphs::Glyph,
	primitives::{PresenceKind, Tier, presence},
	theme::{self, Size},
	tooltip::Tooltip,
};

/// 距窗口底和表格底的间距。
const INSET: f32 = 20.0;
/// 表格顶边低于「窗口高 − 这个值」时放不下选择栏。
const ROOM: f32 = 64.0;

type Actions<R> = Rc<dyn Fn(&[R]) -> Vec<CommandMenuItemData>>;

/// 打开「Actions」的默认快捷键。
const SHORTCUT: &str = "mod+k";

/// 选中行时浮在表格底部的工具条。
#[must_use = "调用 `mount` 才会显示"]
pub struct DataTableSelectionBar<R> {
	table:       DataTableState<R>,
	actions:     Option<Actions<R>>,
	shortcut:    Option<String>,
	placeholder: Option<String>,
	size:        Option<Size>,
}

/// 挂载后的选择栏。
struct Bar {
	core:        Core,
	/// 固定定位的容器。
	root:        NodeId,
	/// 选择栏与对话框的宿主,不占排版空间。
	host:        NodeId,
	/// 当前选中行上的动作。
	actions:     Option<Rc<dyn Fn() -> Vec<CommandMenuItemData>>>,
	shortcut:    Option<String>,
	placeholder: Option<String>,
	/// 正在显示或退场中的工具条。
	node:        Cell<Option<Parts>>,
	menu:        Cell<Option<ActionsMenu>>,
	/// 鼠标打开的对话框:关闭后焦点回表格当前行,不回 Actions 按钮。
	by_pointer:  Cell<bool>,
	/// 退场期间保留最后的数字。
	shown:       Cell<usize>,
	digits:      RefCell<String>,
	observed:    Cell<bool>,
}

/// 「Actions」对话框。
#[derive(Clone, Copy)]
struct ActionsMenu {
	/// `CommandMenuDialog` 的内容节点。
	body:        NodeId,
	menu:        NodeId,
	input:       NodeId,
	/// 对话框外层,移除时用。
	layer:       NodeId,
}

#[derive(Clone, Copy)]
struct Parts {
	bar:   NodeId,
	count: NodeId,
	/// 排在数字后面的 " selected";新的数字插在它前面。
	noun:  NodeId,
	live:  NodeId,
}

/// 窗口滚动和尺寸变化时要重新摆放的选择栏。
#[derive(Default)]
struct Bars {
	hooked: bool,
	roots:  Vec<NodeId>,
}

impl<R: Clone + PartialEq + 'static> DataTableSelectionBar<R> {
	pub fn new(table: &DataTableState<R>) -> Self {
		Self {
			table:       table.clone(),
			actions:     None,
			shortcut:    Some(SHORTCUT.to_owned()),
			placeholder: None,
			size:        None,
		}
	}

	/// 「Actions」对话框里的动作,按当前选中的行给出。
	pub fn actions(
		mut self,
		actions: impl Fn(&[R]) -> Vec<CommandMenuItemData> + 'static,
	) -> Self {
		self.actions = Some(Rc::new(actions));
		self
	}

	/// 打开对话框的快捷键,默认 `mod+k`;`None` 不绑定。
	pub fn shortcut(mut self, shortcut: Option<&str>) -> Self {
		self.shortcut = shortcut.map(str::to_owned);
		self
	}

	/// 对话框搜索框的占位文字,默认 `Act on N rows…`。
	pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.placeholder = Some(placeholder.into());
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &super::SHEET);
		let host = doc.create(Tag::Div);
		doc.add_class(host, "zx-data-table-selection-host");
		doc.append(parent, host);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-data-table-selection");
		theme::scope_size(doc, root, self.size);
		doc.append(host, root);
		let table = self.table;
		let core = (*table).clone();
		let actions = self.actions.map(|actions| {
			Rc::new(move || actions(&table.selected_rows()))
				as Rc<dyn Fn() -> Vec<CommandMenuItemData>>
		});
		let this = Rc::new(Bar {
			core,
			root,
			host,
			actions,
			shortcut: self.shortcut,
			placeholder: self.placeholder,
			node: Cell::new(None),
			menu: Cell::new(None),
			by_pointer: Cell::new(false),
			shown: Cell::new(0),
			digits: RefCell::default(),
			observed: Cell::new(false),
		});
		doc.set_state(root, this.clone());
		hook(doc, root);
		let subscriber = this.clone();
		this.core.subscribe(root, move |doc| {
			subscriber.update(doc);
			// 行数变化会改表格高度:排版后再摆一次。
			let this = subscriber.clone();
			doc.after_layout(this.root, move |doc| this.update(doc));
		});
		let first = this.clone();
		doc.after_layout(root, move |doc| first.update(doc));
		host
	}
}

fn find(
	doc: &Document,
	from: NodeId,
	matches: &dyn Fn(&Document, NodeId) -> bool,
) -> Option<NodeId> {
	if matches(doc, from) {
		return Some(from);
	}
	doc.children(from).iter().find_map(|&child| find(doc, child, matches))
}

fn hook(doc: &mut Document, root: NodeId) {
	let bars = doc.ext::<Bars>();
	bars.roots.push(root);
	if bars.hooked {
		return;
	}
	bars.hooked = true;
	let top = doc.root();
	doc.on_capture(top, EventKind::Scroll, |doc, _| reposition(doc));
	doc.observe_size(top, |doc, _, _| reposition(doc));
}

fn reposition(doc: &mut Document) {
	let mut roots = std::mem::take(&mut doc.ext::<Bars>().roots);
	roots.retain(|&root| doc.contains(root));
	for &root in &roots {
		if let Some(bar) = doc.state::<Rc<Bar>>(root).cloned() {
			bar.update(doc);
		}
	}
	doc.ext::<Bars>().roots.append(&mut roots);
}

impl Bar {
	/// 表格可见时摆好位置,返回是否可见。
	fn place(self: &Rc<Self>, doc: &mut Document) -> bool {
		let Some(table) = self.core.element().filter(|&table| doc.contains(table)) else {
			return false;
		};
		if !self.observed.replace(true) {
			let this = self.clone();
			doc.observe_size(table, move |doc, _, _| {
				if doc.contains(this.root) {
					this.update(doc);
				}
			});
		}
		let rect = doc.rect(table).raw();
		let top = doc.root();
		let window = doc.box_size(top);
		let bottom = rect.y + rect.h;
		if rect.h <= 0.0 || bottom <= 0.0 || rect.y >= window.h - ROOM {
			return false;
		}
		let left = rect.x.max(0.0);
		let right = (rect.x + rect.w).min(window.w);
		let offset = window.h - (window.h - INSET).min(bottom - INSET);
		doc.style(self.root)
			.text(Property::Left, &format!("{}px", (left + right) / 2.0))
			.text(Property::Bottom, &format!("{offset}px"));
		true
	}

	fn update(self: &Rc<Self>, doc: &mut Document) {
		let count = self.core.selected_top().len();
		if count > 0 {
			self.shown.set(count);
			self.sync_menu(doc);
		}
		if count == 0 && self.node.get().is_none() {
			self.remove_menu(doc);
			return;
		}
		let visible = self.place(doc);
		if count > 0 && visible {
			let parts = match self.node.get().filter(|parts| doc.contains(parts.bar)) {
				Some(parts) => {
					if presence::is_leaving(doc, parts.bar) {
						presence::show(doc, parts.bar);
					}
					parts
				},
				None => {
					let parts = self.build(doc);
					self.node.set(Some(parts));
					parts
				},
			};
			self.roll(doc, parts);
		} else if let Some(parts) = self.node.get() {
			if !doc.contains(parts.bar) {
				self.node.set(None);
			} else if !presence::is_leaving(doc, parts.bar) {
				let this = self.clone();
				presence::exit(doc, parts.bar, move |doc| {
					doc.remove(parts.bar);
					this.node.set(None);
					if this.core.selected_top().is_empty() {
						this.remove_menu(doc);
					}
				});
			}
		}
	}

	/// 有选中行时对话框就在(快捷键在表格滚出视口后仍有效),内容跟着选择走。
	fn sync_menu(self: &Rc<Self>, doc: &mut Document) {
		let Some(actions) = &self.actions else { return };
		let count = self.shown.get();
		let noun = if count == 1 { "row" } else { "rows" };
		let description = format!("Actions for the {count} selected {noun}.");
		let placeholder =
			self.placeholder.clone().unwrap_or_else(|| format!("Act on {count} {noun}…"));
		let items = actions();
		let menu = match self.menu.get().filter(|menu| doc.contains(menu.body)) {
			Some(menu) => {
				command_menu::set_items(doc, menu.menu, items);
				menu
			},
			None => {
				let this = self.clone();
				let layer = doc.create(Tag::Div);
				doc.add_class(layer, "zx-data-table-selection-layer");
				doc.append(self.host, layer);
				let body = CommandMenuDialog::new()
					.title("Selection actions")
					.description(description.clone())
					.shortcut(self.shortcut.clone().unwrap_or_default())
					.on_open_change(move |doc, open| {
						if !open && this.by_pointer.replace(false) {
							this.focus_row(doc);
						}
					})
					.mount(doc, layer);
				let menu = CommandMenu::new(items).mount(doc, body);
				let input = CommandMenuInput::new().mount(doc, menu);
				CommandMenuList::new().empty("No action matches.").mount(doc, menu);
				CommandMenuFooter::new().mount(doc, menu);
				let menu = ActionsMenu { body, menu, input, layer };
				self.menu.set(Some(menu));
				menu
			},
		};
		if let Some(input) = find(doc, menu.input, &|doc, n| doc.node(n).tag() == Some(Tag::Input)) {
			doc.set_attr(input, "placeholder", placeholder);
		}
		if let Some(node) =
			find(doc, menu.body, &|doc, n| doc.has_class(n, "zx-dialog-description"))
		{
			doc.set_text(node, &description);
		}
	}

	fn remove_menu(&self, doc: &mut Document) {
		if let Some(menu) = self.menu.take()
			&& doc.contains(menu.layer)
		{
			doc.remove(menu.layer);
		}
	}

	/// 对话框把焦点还给按钮之后,移到表格当前行。
	fn focus_row(&self, doc: &mut Document) {
		let core = self.core.clone();
		doc.after_for(self.host, 0.0, move |doc| {
			let row = core.element().and_then(|table| {
				find(doc, table, &|doc, n| {
					doc.node(n).tag() == Some(Tag::Tr)
						&& doc.attr(n, "tabindex").and_then(|v| v.text()).as_deref() == Some("0")
				})
			});
			if let Some(row) = row {
				doc.focus(row);
			}
		});
	}

	fn build(self: &Rc<Self>, doc: &mut Document) -> Parts {
		let bar = doc.create(Tag::Div);
		doc.set_attr(bar, "data-part", "bar");
		doc.set_attr(bar, "data-side", "top");
		doc.set_attr(bar, "role", "toolbar");
		doc.set_attr(bar, "aria-label", "Selected rows");
		presence::attach(doc, bar, PresenceKind::Popup, Tier::Moderate);
		doc.append(self.root, bar);

		let count = doc.create(Tag::Span);
		doc.set_attr(count, "data-part", "count");
		doc.set_attr(count, "aria-hidden", "true");
		doc.append(bar, count);
		let noun = doc.create(Tag::Span);
		doc.set_attr(noun, "data-part", "noun");
		doc.set_text(noun, "selected");
		doc.append(count, noun);

		let live = doc.create(Tag::Span);
		doc.set_attr(live, "data-part", "sr");
		doc.set_attr(live, "aria-live", "polite");
		doc.append(bar, live);

		if self.actions.is_some() {
			let mut button = Button::new("Actions").variant(ButtonVariant::Ghost);
			if let Some(shortcut) = &self.shortcut {
				let mac = kbd::is_mac(doc, bar);
				button = button.shortcut(kbd::group_caps(&shortcut.as_str().into(), mac));
			}
			let button = button.mount(doc, bar);
			let this = self.clone();
			doc.on(button, EventKind::Click, move |doc, ev| {
				this.by_pointer.set(ev.clicks > 0);
				if let Some(menu) = this.menu.get() {
					command_menu::set_open(doc, menu.body, true);
				}
			});
		}

		let core = self.core.clone();
		let clear = Button::icon(Glyph::Close)
			.variant(ButtonVariant::Ghost)
			.label("Clear selection")
			.on_click(move |doc| core.clear_selection(doc))
			.mount(doc, bar);
		Tooltip::new("Clear selection").shortcut("escape").attach(doc, clear);

		let core = self.core.clone();
		doc.on(bar, EventKind::KeyDown, move |doc, ev| {
			if ev.key != Some(Key::Escape) {
				return;
			}
			ev.prevent();
			ev.stop();
			core.clear_selection(doc);
		});
		self.digits.borrow_mut().clear();
		Parts { bar, count, noun, live }
	}

	/// 写入数量;只有变了的位滚动。
	fn roll(&self, doc: &mut Document, parts: Parts) {
		let next = self.shown.get().to_string();
		let previous = self.digits.replace(next.clone());
		if next == previous {
			return;
		}
		doc.set_text(parts.live, &format!("{next} selected"));
		for child in doc.children(parts.count).to_vec() {
			if child != parts.noun {
				doc.remove(child);
			}
		}
		let up = next.parse::<usize>().unwrap_or(0) > previous.parse::<usize>().unwrap_or(0);
		for (index, digit) in next.char_indices() {
			let node = doc.create(Tag::Span);
			doc.set_attr(node, "data-part", "digit");
			doc.set_text(node, digit.encode_utf8(&mut [0; 4]));
			doc.insert_before(parts.count, node, Some(parts.noun));
			// 按从个位起的位置对应。
			let power = next.len() - 1 - index;
			let same = previous.len() > power
				&& previous.as_bytes()[previous.len() - 1 - power] == next.as_bytes()[index];
			if previous.is_empty() || same || doc.reduced_motion {
				continue;
			}
			let spring = Tier::Moderate.spring();
			let easing = TimingFunction::Spring {
				duration: spring.duration.as_secs_f32(),
				bounce:   spring.bounce,
			};
			let timing = motion::timing(spring.duration.as_secs_f64() * 1000.0, easing, Fill::Backwards);
			let from = Keyframe::new()
				.set(Property::Opacity, 0.0_f32)
				.text(Property::Translate, if up { "0 50%" } else { "0 -50%" })
				.text(Property::Filter, "blur(2px)");
			doc.animate(node, vec![from, Keyframe::new()], timing);
		}
	}
}
