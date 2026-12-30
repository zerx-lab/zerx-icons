//! Calendar:选单日或日期范围的月历,行为见 `components/calendar/craft.md`。
//!
//! ```ignore
//! let calendar = Calendar::new()
//!     .mode(CalendarMode::Range)
//!     .number_of_months(2)
//!     .disabled(DateMatcher::Before(date::today()))
//!     .on_value_change(|_, value| println!("{value:?}"))
//!     .mount(doc, parent);
//! ```

use std::{
	cell::{Cell, RefCell},
	rc::{Rc, Weak},
};

use brayer::{
	sheet,
	ui::{
		Document, ElementState, Event, EventKind, Key, NodeId, PointerButton, PointerType, Sheet, Tag,
		TimerId, css::Property,
	},
};

use crate::{
	date::{
		self, Availability, CalendarValue, Date, DateMatchers, Locale, MoveRules, PickRules,
		add_days, add_months, month_weeks, months_between, same_month,
	},
	glyphs::Glyph,
	menu::is_rtl,
	primitives::{Highlight, Tier, place, presence, press, resize},
	theme::{self, Size},
	tooltip::{Tooltip, TooltipGroup},
};

const SHEET: Sheet = sheet!("calendar.css");

/// 实心格提交后多久内不过渡颜色(ms),避免接过高亮实心时闪一下空格。
const COMMIT_HOLD_MS: f64 = 220.0;
/// 两个月的间距。
const GAP: f32 = 24.0;
/// 焦点环比日按钮每边大出的量。
const RING: f32 = 2.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarMode {
	#[default]
	Single,
	Range,
}

/// 双月的排列方向。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarOrientation {
	/// 放得下就并排,否则上下堆叠。
	#[default]
	Auto,
	Horizontal,
	Vertical,
}

/// 日期下方附加内容的语气色。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DayTone {
	#[default]
	Muted,
	Success,
	Destructive,
}

impl DayTone {
	const fn as_str(self) -> &'static str {
		match self {
			Self::Muted => "muted",
			Self::Success => "success",
			Self::Destructive => "destructive",
		}
	}
}

/// 日期数字下的一行短内容。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayDetail {
	pub text: String,
	pub tone: DayTone,
}

impl DayDetail {
	pub fn new(text: impl Into<String>, tone: DayTone) -> Self {
		Self { text: text.into(), tone }
	}
}

pub(crate) type OnValue = Rc<dyn Fn(&mut Document, Option<CalendarValue>)>;
pub(crate) type OnMonth = Rc<dyn Fn(&mut Document, Date)>;
pub(crate) type Detail = Rc<dyn Fn(Date) -> Option<DayDetail>>;

/// 日历。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Calendar {
	mode:              CalendarMode,
	value:             Option<Option<CalendarValue>>,
	default_value:     Option<CalendarValue>,
	on_value_change:   Option<OnValue>,
	rules:             PickRules,
	availability:      Availability,
	day_detail:        Option<Detail>,
	number_of_months:  Option<u8>,
	orientation:       CalendarOrientation,
	cell_size:         Option<f32>,
	fill:              bool,
	show_week_number:  bool,
	show_outside_days: Option<bool>,
	week_starts_on:    Option<u8>,
	locale:            Locale,
	today:             Option<Date>,
	month:             Option<Date>,
	default_month:     Option<Date>,
	on_month_change:   Option<OnMonth>,
	start_month:       Option<Date>,
	end_month:         Option<Date>,
	auto_focus:        bool,
	hide_navigation:   bool,
	size:              Option<Size>,
}

impl Calendar {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn mode(mut self, mode: CalendarMode) -> Self {
		self.mode = mode;
		self
	}

	/// 受控的选中值;之后用 [`set_value`] 改。
	pub fn value(mut self, value: Option<CalendarValue>) -> Self {
		self.value = Some(value);
		self
	}

	pub fn default_value(mut self, value: impl Into<CalendarValue>) -> Self {
		self.default_value = Some(value.into());
		self
	}

	/// 每次选择都触发;范围的第一下没有 `to`。
	pub fn on_value_change(
		mut self,
		f: impl Fn(&mut Document, Option<CalendarValue>) + 'static,
	) -> Self {
		self.on_value_change = Some(Rc::new(f));
		self
	}

	/// 再次点选中日时保持选中。
	pub fn required(mut self, required: bool) -> Self {
		self.rules.required = required;
		self
	}

	/// 范围模式最少晚数。
	pub fn min(mut self, nights: u32) -> Self {
		self.rules.min = nights;
		self
	}

	/// 范围模式最多晚数。
	pub fn max(mut self, nights: u32) -> Self {
		self.rules.max = nights;
		self
	}

	pub fn booked(mut self, matchers: impl Into<DateMatchers>) -> Self {
		self.availability.booked = matchers.into();
		self
	}

	pub fn available(mut self, matchers: impl Into<DateMatchers>) -> Self {
		self.availability.available = Some(matchers.into());
		self
	}

	pub fn disabled(mut self, matchers: impl Into<DateMatchers>) -> Self {
		self.availability.disabled = matchers.into();
		self
	}

	/// 整组可用性规则。
	pub fn availability(mut self, availability: Availability) -> Self {
		self.availability = availability;
		self
	}

	/// 日期下的一行短内容;应只依赖传入的日期。需要 `cell_size` ≥ 56。
	pub fn day_detail(mut self, f: impl Fn(Date) -> Option<DayDetail> + 'static) -> Self {
		self.day_detail = Some(Rc::new(f));
		self
	}

	pub(crate) fn day_detail_shared(mut self, f: Option<Detail>) -> Self {
		self.day_detail = f;
		self
	}

	/// 1 或 2。
	pub fn number_of_months(mut self, months: u8) -> Self {
		self.number_of_months = Some(months);
		self
	}

	pub fn orientation(mut self, orientation: CalendarOrientation) -> Self {
		self.orientation = orientation;
		self
	}

	/// 日期格边长(px)。
	pub fn cell_size(mut self, px: f32) -> Self {
		self.cell_size = Some(px);
		self
	}

	pub fn fill(mut self, fill: bool) -> Self {
		self.fill = fill;
		self
	}

	pub fn show_week_number(mut self, show: bool) -> Self {
		self.show_week_number = show;
		self
	}

	pub fn show_outside_days(mut self, show: bool) -> Self {
		self.show_outside_days = Some(show);
		self
	}

	/// 0 是周日。
	pub fn week_starts_on(mut self, day: u8) -> Self {
		self.week_starts_on = Some(day % 7);
		self
	}

	/// BCP 47;内置 `en-US`、`en-GB`、`zh-CN`。
	pub fn locale(mut self, locale: &str) -> Self {
		self.locale = Locale::parse(locale);
		self
	}

	pub fn today(mut self, today: Date) -> Self {
		self.today = Some(today);
		self
	}

	/// 受控的首个显示月份(该月任意一天);之后用 [`set_month`] 改。
	pub fn month(mut self, month: Date) -> Self {
		self.month = Some(month);
		self
	}

	pub fn default_month(mut self, month: Date) -> Self {
		self.default_month = Some(month);
		self
	}

	/// 显示月份变化时触发,参数是该月 1 日。
	pub fn on_month_change(mut self, f: impl Fn(&mut Document, Date) + 'static) -> Self {
		self.on_month_change = Some(Rc::new(f));
		self
	}

	pub fn start_month(mut self, month: Date) -> Self {
		self.start_month = Some(month);
		self
	}

	pub fn end_month(mut self, month: Date) -> Self {
		self.end_month = Some(month);
		self
	}

	/// 挂载时聚焦选中日或今天。
	pub fn auto_focus(mut self, auto_focus: bool) -> Self {
		self.auto_focus = auto_focus;
		self
	}

	pub fn hide_navigation(mut self, hide: bool) -> Self {
		self.hide_navigation = hide;
		self
	}

	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 返回根元素,[`value`]、[`set_value`] 等用它指代这个日历。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		mount(self, doc, parent)
	}
}

/// 一周里的一格。
struct DayCell {
	date:    Date,
	node:    NodeId,
	band:    NodeId,
	button:  Option<NodeId>,
	/// 朗读用的完整日期,不含前后缀。
	name:    String,
	outside: bool,
}

/// 一个月的网格和它的标题;换月时整块换掉。
struct Grid {
	node:  NodeId,
	title: NodeId,
	month: Date,
	rows:  usize,
	cells: Vec<DayCell>,
}

/// 月份槽:标题行加网格。
#[derive(Clone, Copy)]
struct Slot {
	node:    NodeId,
	caption: NodeId,
	clip:    NodeId,
}

#[derive(Default)]
struct State {
	value:     Option<CalendarValue>,
	/// 首个显示月的 1 日。
	month:     Date,
	/// 只定了范围起点。
	picking:   bool,
	/// 拾取开始前的值,Escape 回到它。
	previous:  Option<CalendarValue>,
	/// 最近一次由本组件报出的值。
	emitted:   Option<Option<CalendarValue>>,
	/// 拾取中的候选终点。
	preview:   Option<Date>,
	/// 漫游 tabindex 的落点。
	focus:     Option<Date>,
	/// 焦点环是否显示(键盘操作中)。
	keyboard:  bool,
	/// 高亮上一次停在某一格上。
	entered:   bool,
	/// 正在报出 Escape 放弃拾取的值。
	restoring: bool,
	layout:    &'static str,
	enter_timer: Option<TimerId>,
}

struct Inner {
	root:          NodeId,
	months:        NodeId,
	nav:           Option<(NodeId, NodeId)>,
	slots:         Vec<Slot>,
	highlight:     Highlight,
	inner_ring:    NodeId,
	focus_ring:    NodeId,
	options:       Calendar,
	week_starts:   u8,
	show_outside:  bool,
	today:         Date,
	grids:         RefCell<Vec<Grid>>,
	state:         RefCell<State>,
	/// 换月后等布局完成再聚焦的日子。
	pending_focus: Cell<Option<Date>>,
}

/// 节点状态。
struct Handle(Rc<Inner>);

/// 日按钮上的状态。
struct Day(Date);

fn handle(doc: &Document, root: NodeId) -> Option<Rc<Inner>> {
	doc.state::<Handle>(root).map(|handle| handle.0.clone())
}

/// 当前选中值。
pub fn value(doc: &Document, root: NodeId) -> Option<CalendarValue> {
	handle(doc, root).and_then(|inner| inner.state.borrow().value)
}

/// 由外部改值(受控与非受控都可以),不触发回调。
pub fn set_value(doc: &mut Document, root: NodeId, value: Option<CalendarValue>) {
	let Some(inner) = handle(doc, root) else { return };
	let old = inner.state.borrow().value;
	if old == value {
		return;
	}
	{
		let mut state = inner.state.borrow_mut();
		// 不是本组件刚报出的值:外部接管,放弃进行中的拾取。
		if state.emitted != Some(value) {
			state.picking = matches!(value, Some(CalendarValue::Range { to: None, .. }));
			state.preview = None;
		}
		state.value = value;
	}
	inner.ghost(doc, old, value);
	inner.paint(doc);
}

/// 首个显示月份的 1 日。
pub fn month(doc: &Document, root: NodeId) -> Option<Date> {
	handle(doc, root).map(|inner| inner.state.borrow().month)
}

/// 翻到 `month` 所在月(受控与非受控都可以),不触发回调。
pub fn set_month(doc: &mut Document, root: NodeId, month: Date) {
	if let Some(inner) = handle(doc, root) {
		let month = inner.clamp_month(month);
		inner.show_month(doc, month);
	}
}

/// 是否只定了范围起点。
pub fn is_picking(doc: &Document, root: NodeId) -> bool {
	handle(doc, root).is_some_and(|inner| inner.state.borrow().picking)
}

/// 正在报出的值是否只是 Escape 放弃拾取(恢复原值)。在 `on_value_change` 里调用。
pub(crate) fn is_restoring(doc: &Document, root: NodeId) -> bool {
	handle(doc, root).is_some_and(|inner| inner.state.borrow().restoring)
}

fn element(doc: &mut Document, parent: NodeId, tag: Tag, class: &str) -> NodeId {
	let node = doc.create(tag);
	doc.add_class(node, class);
	doc.append(parent, node);
	node
}

fn text(doc: &mut Document, parent: NodeId, class: &str, content: &str) -> NodeId {
	let node = element(doc, parent, Tag::Span, class);
	doc.set_text(node, content);
	node
}

fn toggle(doc: &mut Document, node: NodeId, name: &str, on: bool) {
	if on {
		doc.set_attr(node, name, true);
	} else {
		doc.remove_attr(node, name);
	}
}

fn mount(options: Calendar, doc: &mut Document, parent: NodeId) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let months_count = options.number_of_months.unwrap_or(1).clamp(1, 2);
	let two = months_count == 2;
	let today = options.today.unwrap_or_else(date::today);
	let week_starts = options.week_starts_on.unwrap_or(if options.show_week_number {
		1
	} else {
		options.locale.week_start()
	});
	let show_outside = !two && options.show_outside_days.unwrap_or(true);

	let root = element(doc, parent, Tag::Div, "zx-calendar");
	theme::scope_size(doc, root, options.size);
	doc.set_attr(root, "data-months", u32::from(months_count).to_string());
	toggle(doc, root, "data-fill", options.fill);
	toggle(doc, root, "data-week-numbers", options.show_week_number);
	doc.set_attr(root, "data-layout", if two { "horizontal" } else { "single" });
	if let Some(cell) = options.cell_size {
		let week = (cell * 0.8).floor();
		doc.style(root)
			.var("--zx-calendar-cell", &format!("{cell}px"))
			.var("--zx-calendar-week-custom", &format!("{week}px"));
	}

	let nav = (!options.hide_navigation).then(|| build_nav(doc, root));
	let months = element(doc, root, Tag::Div, "zx-cal-months");
	// 竖向堆叠时两个月共用的粘性星期行。
	if two {
		let sticky = element(doc, months, Tag::Div, "zx-cal-sticky");
		doc.set_attr(sticky, "aria-hidden", "true");
		if options.show_week_number {
			text(doc, sticky, "zx-cal-wn-head", "");
		}
		for i in 0..7 {
			let day = (week_starts + i) % 7;
			text(doc, sticky, "zx-cal-weekday", options.locale.weekday_short(day));
		}
	}
	let slots: Vec<Slot> = (0..months_count)
		.map(|_| {
			let node = element(doc, months, Tag::Div, "zx-cal-month");
			let caption = element(doc, node, Tag::Div, "zx-cal-caption");
			let clip = element(doc, node, Tag::Div, "zx-cal-clip");
			Slot { node, caption, clip }
		})
		.collect();

	let highlight = Highlight::attach(doc, months).include_selected();
	highlight.add_class(doc, "zx-cal-highlight");
	let inner_ring = element(doc, months, Tag::Div, "zx-cal-inner-ring");
	let focus_ring = element(doc, months, Tag::Div, "zx-cal-focus-ring");
	for ring in [inner_ring, focus_ring] {
		doc.set_attr(ring, "aria-hidden", "true");
		doc.set_attr(ring, "data-state", "off");
	}

	let value = options.value.unwrap_or(options.default_value);
	let mut inner = Inner {
		root,
		months,
		nav,
		slots,
		highlight,
		inner_ring,
		focus_ring,
		week_starts,
		show_outside,
		today,
		grids: RefCell::default(),
		state: RefCell::default(),
		pending_focus: Cell::new(None),
		options,
	};
	let first = inner.options.month.or(inner.options.default_month).unwrap_or(today);
	let first = inner.clamp_month(first);
	inner.state = RefCell::new(State {
		value,
		month: first,
		// 默认值只有起点时直接处于拾取中。
		picking: inner.options.mode == CalendarMode::Range
			&& matches!(value, Some(CalendarValue::Range { to: None, .. })),
		layout: if two { "horizontal" } else { "single" },
		..State::default()
	});
	let inner = Rc::new(inner);
	doc.set_state(root, Handle(inner.clone()));

	for (i, &slot) in inner.slots.iter().enumerate() {
		let grid = inner.build_grid(doc, slot, add_months(first, i as i32), None);
		inner.grids.borrow_mut().push(grid);
	}
	inner.paint(doc);
	listen(doc, &inner);

	// 布局:排列方向与铺满时的列宽,跟着容器变。
	let weak = Rc::downgrade(&inner);
	let relayout = move |doc: &mut Document| {
		if let Some(inner) = weak.upgrade().filter(|i| doc.contains(i.root)) {
			inner.layout(doc);
		}
	};
	resize::watch(doc, parent, relayout.clone());
	resize::watch(doc, months, relayout);

	if inner.options.auto_focus {
		let weak = Rc::downgrade(&inner);
		doc.after_layout(root, move |doc| {
			if let Some(day) = weak.upgrade().and_then(|i| i.button_of(i.tab_date()?)) {
				doc.focus(day);
			}
		});
	}
	root
}

fn build_nav(doc: &mut Document, root: NodeId) -> (NodeId, NodeId) {
	let nav = element(doc, root, Tag::Div, "zx-cal-nav");
	let highlight = Highlight::attach(doc, nav);
	let group = TooltipGroup::new().delay_duration(200.0).mount(doc, nav);
	let buttons = [
		("zx-cal-previous", "Go to the Previous Month", "Previous month"),
		("zx-cal-next", "Go to the Next Month", "Next month"),
	]
	.map(|(class, label, tip)| {
		let node = element(doc, group, Tag::Button, "zx-cal-nav-button");
		doc.add_class(node, class);
		doc.set_attr(node, "type", "button");
		doc.set_attr(node, "aria-label", label);
		press::attach(doc, node);
		Glyph::ChevronRight.mount(doc, node);
		highlight.add(doc, node);
		Tooltip::new(tip).attach(doc, node);
		node
	});
	(buttons[0], buttons[1])
}

fn listen(doc: &mut Document, inner: &Rc<Inner>) {
	if let Some((previous, next)) = inner.nav {
		for (button, direction) in [(previous, -1), (next, 1)] {
			let weak = Rc::downgrade(inner);
			doc.on(button, EventKind::Click, move |doc, _| {
				if let Some(inner) = weak.upgrade()
					&& doc.attr(button, "data-disabled").is_none()
				{
					inner.page(doc, direction);
				}
			});
		}
	}

	let on = |doc: &mut Document, node: NodeId, kind: EventKind, f: fn(&Rc<Inner>, &mut Document, &mut Event)| {
		let weak: Weak<Inner> = Rc::downgrade(inner);
		doc.on(node, kind, move |doc, ev| {
			if let Some(inner) = weak.upgrade() {
				f(&inner, doc, ev);
			}
		});
	};
	on(doc, inner.months, EventKind::Click, |inner, doc, ev| {
		if let Some((button, date)) = inner.day_at(doc, ev.target)
			&& doc.attr(button, "data-disabled").is_none()
		{
			inner.pick(doc, button, date);
		}
	});
	on(doc, inner.root, EventKind::KeyDown, Inner::key);
	on(doc, inner.months, EventKind::PointerDown, |inner, doc, ev| {
		inner.hide_focus_ring(doc);
		// 不可用的日子指针点不出焦点。
		if ev.button == PointerButton::Primary
			&& inner
				.day_at(doc, ev.target)
				.is_some_and(|(button, _)| doc.attr(button, "data-disabled").is_some())
		{
			ev.prevent();
		}
	});
	on(doc, inner.months, EventKind::PointerMove, |inner, doc, ev| {
		if ev.pointer.kind == PointerType::Touch {
			return;
		}
		if inner.state.borrow().keyboard {
			inner.hide_focus_ring(doc);
		}
		inner.enter(doc);
		inner.sync(doc);
	});
	on(doc, inner.months, EventKind::PointerLeave, |inner, doc, ev| {
		if ev.target != inner.months {
			return;
		}
		let timer = inner.state.borrow_mut().enter_timer.take();
		if let Some(timer) = timer {
			doc.cancel_timer_for(inner.months, timer);
		}
		inner.sync(doc);
	});
	on(doc, inner.months, EventKind::Scroll, |inner, doc, _| inner.sync(doc));
	on(doc, inner.months, EventKind::FocusIn, |inner, doc, ev| {
		let Some((button, date)) = inner.day_at(doc, ev.target) else { return };
		let inert = ["data-disabled", "data-outside"]
			.into_iter()
			.any(|name| doc.attr(button, name).is_some());
		if !inert {
			inner.state.borrow_mut().focus = Some(date);
			inner.paint(doc);
		}
		if doc.node(button).element_state.contains(ElementState::FOCUS_VISIBLE) {
			inner.state.borrow_mut().keyboard = true;
		}
		inner.place_focus_ring(doc);
		inner.sync(doc);
	});
	on(doc, inner.months, EventKind::FocusOut, |inner, doc, _| {
		let within = doc
			.focused()
			.is_some_and(|f| doc.inclusive_ancestors(f).any(|n| n == inner.months));
		if !within && inner.pending_focus.get().is_none() {
			inner.hide_focus_ring(doc);
			inner.sync(doc);
		}
	});
}

impl Inner {
	fn months_count(&self) -> i32 {
		self.slots.len() as i32
	}

	/// 首个显示月:夹在 `start_month`/`end_month` 内。
	fn clamp_month(&self, month: Date) -> Date {
		let mut month = month.first_of_month();
		if let Some(end) = self.options.end_month {
			month = month.min(add_months(end.first_of_month(), 1 - self.months_count()));
		}
		if let Some(start) = self.options.start_month {
			month = month.max(start.first_of_month());
		}
		month
	}

	fn range_mode(&self) -> bool {
		self.options.mode == CalendarMode::Range
	}

	fn in_view(&self, date: Date) -> bool {
		self.grids.borrow().iter().any(|grid| same_month(grid.month, date))
	}

	fn focusable(&self, date: Date) -> bool {
		self.in_view(date) && !self.options.availability.is_unavailable(date)
	}

	/// 漫游 tabindex:焦点日 > 选中日 > 今天 > 第一个可用日。
	fn tab_date(&self) -> Option<Date> {
		let (focus, value) = {
			let state = self.state.borrow();
			(state.focus, state.value)
		};
		[focus, value.map(CalendarValue::start), Some(self.today)]
			.into_iter()
			.flatten()
			.find(|&d| self.focusable(d))
			.or_else(|| {
				self.grids
					.borrow()
					.iter()
					.flat_map(|grid| grid.cells.iter().map(|cell| cell.date))
					.find(|&d| self.focusable(d))
			})
	}

	/// 本月那一格(不是邻月灰格)的按钮。
	fn button_of(&self, date: Date) -> Option<NodeId> {
		self.grids
			.borrow()
			.iter()
			.flat_map(|grid| &grid.cells)
			.find(|cell| cell.date == date && !cell.outside)
			.and_then(|cell| cell.button)
	}

	fn day_at(&self, doc: &Document, target: NodeId) -> Option<(NodeId, Date)> {
		doc.inclusive_ancestors(target)
			.take_while(|&n| n != self.months)
			.find_map(|n| doc.state::<Day>(n).map(|day| (n, day.0)))
	}

	/* ── 构建 ── */

	/// 建一个月的标题与网格。`slide` 是换月时进场的起点 `(位移, 透明度)`。
	fn build_grid(&self, doc: &mut Document, slot: Slot, month: Date, slide: Option<(&str, f32)>) -> Grid {
		let locale = self.options.locale;
		let title_text = locale.month_title(month);
		let title = text(doc, slot.caption, "zx-cal-title", &title_text);
		doc.set_attr(title, "role", "status");
		doc.set_attr(title, "aria-live", "polite");

		let node = doc.create(Tag::Div);
		doc.add_class(node, "zx-cal-weeks");
		doc.set_attr(node, "role", "grid");
		doc.set_attr(node, "aria-label", title_text);
		if self.range_mode() {
			doc.set_attr(node, "aria-multiselectable", "true");
		}
		for part in [node, title] {
			doc.set_attr(part, "data-zx-tier", "moderate");
			if let Some((shift, fade)) = slide {
				doc.style(part)
					.var("--zx-cal-shift", shift)
					.var("--zx-cal-fade", &fade.to_string());
				doc.set_attr(part, "data-slide", true);
			}
		}

		let head = element(doc, node, Tag::Div, "zx-cal-weekdays");
		doc.set_attr(head, "role", "row");
		if self.options.show_week_number {
			let corner = text(doc, head, "zx-cal-wn-head", "");
			doc.set_attr(corner, "role", "columnheader");
			doc.set_attr(corner, "aria-label", "Week Number");
		}
		for i in 0..7 {
			let day = (self.week_starts + i) % 7;
			let cell = text(doc, head, "zx-cal-weekday", locale.weekday_short(day));
			doc.set_attr(cell, "role", "columnheader");
			doc.set_attr(cell, "aria-label", locale.weekday_long(day));
		}

		let weeks = month_weeks(month, self.week_starts);
		let mut cells = Vec::with_capacity(weeks.len() * 7);
		let mut added = Vec::with_capacity(31);
		for week in &weeks {
			let row = element(doc, node, Tag::Div, "zx-cal-week");
			doc.set_attr(row, "role", "row");
			if self.options.show_week_number {
				let number = locale.week_number(week[0], self.week_starts).to_string();
				let cell = text(doc, row, "zx-cal-week-number", &number);
				doc.set_attr(cell, "role", "rowheader");
			}
			for &date in week {
				let outside = !same_month(date, month);
				let cell = element(doc, row, Tag::Div, "zx-cal-cell");
				doc.set_attr(cell, "role", "gridcell");
				let band = element(doc, cell, Tag::Span, "zx-cal-band");
				doc.set_attr(band, "hidden", true);
				let button = (!outside || self.show_outside).then(|| {
					let button = element(doc, cell, Tag::Button, "zx-cal-day");
					doc.set_attr(button, "type", "button");
					doc.set_state(button, Day(date));
					press::attach(doc, button);
					text(doc, button, "zx-cal-number", &date.day().to_string());
					let detail = self
						.options
						.day_detail
						.as_ref()
						.filter(|_| !outside)
						.and_then(|f| f(date));
					if let Some(detail) = detail {
						let line = text(doc, button, "zx-cal-detail", &detail.text);
						doc.set_attr(line, "data-tone", detail.tone.as_str());
						let id = crate::input::unique_id(doc);
						doc.set_attr(line, "id", id.clone());
						doc.set_attr(button, "aria-describedby", id);
						doc.set_attr(button, "data-has-detail", true);
					}
					// 只有本月可用的日子参与悬停高亮。
					if !outside && !self.options.availability.is_unavailable(date) {
						added.push(button);
					}
					button
				});
				if button.is_none() {
					doc.set_attr(cell, "data-hidden", true);
				}
				let name = if button.is_some() { locale.full_date_name(date) } else { String::new() };
				cells.push(DayCell { date, node: cell, band, button, name, outside });
			}
		}
		doc.append(slot.clip, node);
		for button in added {
			self.highlight.add(doc, button);
		}
		Grid { node, title, month, rows: weeks.len(), cells }
	}

	/* ── 绘制状态 ── */

	/// 要画范围带的区间;拾取中跟随候选终点,跨过不可用日时不画。
	fn band_span(&self) -> Option<(Date, Date)> {
		if !self.range_mode() {
			return None;
		}
		let state = self.state.borrow();
		let (from, to) = state.value?.range();
		if !state.picking {
			return to.filter(|&to| to != from).map(|to| (from, to));
		}
		let end = state.preview.filter(|&end| end != from)?;
		let (from, to) = if end < from { (end, from) } else { (from, end) };
		(!self.options.availability.range_has_unavailable(from, to)).then_some((from, to))
	}

	fn paint(&self, doc: &mut Document) {
		let span = self.band_span();
		let tab = self.tab_date();
		let (value, picking, preview) = {
			let state = self.state.borrow();
			(state.value, state.picking, state.preview)
		};
		let range = value.filter(|_| self.range_mode()).map(CalendarValue::range);
		let availability = &self.options.availability;
		toggle(doc, self.root, "data-picking", picking);
		let grids = self.grids.borrow();
		let mut rows = 0;
		for grid in grids.iter() {
			rows = rows.max(grid.rows);
			for (i, cell) in grid.cells.iter().enumerate() {
				match span.and_then(|span| self.band(grid, i, span)) {
					Some(band) => {
						doc.remove_attr(cell.band, "hidden");
						band.apply(doc, cell.band);
					},
					None => doc.set_attr(cell.band, "hidden", true),
				}
				let Some(button) = cell.button else { continue };
				let date = cell.date;
				let booked = availability.booked.matches(date);
				let unavailable = availability.is_unavailable(date);
				let is_start = range.is_some_and(|(from, _)| from == date);
				let is_end = !picking && range.is_some_and(|(_, to)| to == Some(date));
				let single = !self.range_mode() && value == Some(CalendarValue::Single(date));
				let selected = is_start || is_end || single;
				let in_range = span.is_some_and(|(from, to)| date > from && date < to);
				let today = date == self.today;
				toggle(doc, button, "data-selected", selected);
				toggle(doc, button, "data-candidate", picking && span.is_some() && preview == Some(date));
				toggle(doc, button, "data-picking-from", picking && is_start);
				toggle(doc, button, "data-outside", cell.outside);
				toggle(doc, button, "data-disabled", unavailable);
				toggle(doc, button, "data-booked", booked);
				toggle(doc, button, "data-today", today);
				if unavailable {
					doc.set_attr(button, "aria-disabled", "true");
				} else {
					doc.remove_attr(button, "aria-disabled");
				}
				let stop = tab == Some(date) && !cell.outside;
				doc.set_attr(button, "tabindex", if stop { "0" } else { "-1" });
				let aria_selected = selected || (in_range && !picking);
				doc.set_attr(cell.node, "aria-selected", if aria_selected { "true" } else { "false" });
				let mut name = String::with_capacity(cell.name.len() + 24);
				if today {
					name.push_str("Today, ");
				}
				name.push_str(&cell.name);
				if aria_selected {
					name.push_str(", selected");
				}
				if booked {
					name.push_str(", booked");
				}
				doc.set_attr(button, "aria-label", name);
			}
		}
		drop(grids);
		// 并排的两个月按周数多的那个定高。
		doc.style(self.root).var("--zx-calendar-rows", &rows.to_string());
		if let Some((previous, next)) = self.nav {
			let first = self.state.borrow().month;
			let last = add_months(first, self.months_count() - 1);
			let at_start = self.options.start_month.is_some_and(|m| first <= m.first_of_month());
			let at_end = self.options.end_month.is_some_and(|m| last >= m.first_of_month());
			for (button, off) in [(previous, at_start), (next, at_end)] {
				toggle(doc, button, "data-disabled", off);
				if off {
					doc.set_attr(button, "aria-disabled", "true");
				} else {
					doc.remove_attr(button, "aria-disabled");
				}
			}
		}
	}

	/// 一格的范围带:起侧、止侧贴边还是到中线,以及换行处的 2px 圆角(按逻辑方向)。
	fn band(&self, grid: &Grid, index: usize, (from, to): (Date, Date)) -> Option<Band> {
		let date = grid.cells[index].date;
		if date < from || date > to {
			return None;
		}
		let column = index % 7;
		let visible = |d: Date| {
			(self.show_outside || same_month(d, grid.month))
				&& grid.cells.first().is_some_and(|c| d >= c.date)
				&& grid.cells.last().is_some_and(|c| d <= c.date)
		};
		if !visible(date) {
			return None;
		}
		let start_edge = date > from;
		let end_edge = date < to;
		let cut_start = start_edge && (column == 0 || !visible(add_days(date, -1)));
		let cut_end = end_edge && (column == 6 || !visible(add_days(date, 1)));
		let above = add_days(date, -7);
		let below = add_days(date, 7);
		let touches_start = |d: Date| visible(d) && d > from && d <= to;
		let touches_end = |d: Date| visible(d) && d >= from && d < to;
		Some(Band {
			start_edge,
			end_edge,
			top_start: cut_start && !touches_start(above),
			bottom_start: cut_start && !touches_start(below),
			top_end: cut_end && !touches_end(above),
			bottom_end: cut_end && !touches_end(below),
		})
	}

	/// 完整的范围被新一次拾取替换(或清空)时,旧的带和两端实心块一起淡出。
	fn ghost(&self, doc: &mut Document, old: Option<CalendarValue>, new: Option<CalendarValue>) {
		if !self.range_mode() || self.state.borrow().restoring {
			return;
		}
		let Some((from, Some(to))) = old.map(CalendarValue::range) else { return };
		if matches!(new.map(CalendarValue::range), Some((_, Some(_)))) {
			return;
		}
		let grids = self.grids.borrow();
		for grid in grids.iter() {
			for (i, cell) in grid.cells.iter().enumerate() {
				let Some(band) = self.band(grid, i, (from, to)) else { continue };
				let ghost = doc.create(Tag::Span);
				doc.add_class(ghost, "zx-cal-ghost");
				doc.set_attr(ghost, "aria-hidden", "true");
				if from != to {
					band.apply(doc, ghost);
					element(doc, ghost, Tag::Span, "zx-cal-ghost-fill");
				}
				if cell.date == from || cell.date == to {
					doc.set_attr(ghost, "data-solid", true);
				}
				doc.insert_before(cell.node, ghost, Some(cell.band));
				let ms = Tier::Moderate.exit().as_secs_f64() * 1000.0;
				doc.after_for(ghost, ms, move |doc| doc.remove(ghost));
			}
		}
	}

	/* ── 高亮与两个环 ── */

	/// 指针重新进入且在拾取中:实心块先在起点原位出现,下一帧滑到指针下。
	fn enter(self: &Rc<Self>, doc: &mut Document) {
		let (picking, entered, pending) = {
			let state = self.state.borrow();
			(state.picking, state.entered, state.enter_timer.is_some())
		};
		let Some(target) = self.highlight.active() else { return };
		if !picking || entered || pending {
			return;
		}
		let start = self
			.state
			.borrow()
			.value
			.and_then(|v| self.button_of(v.start()));
		let Some(start) = start.filter(|&s| s != target) else { return };
		self.highlight.hover(doc, Some(start));
		let weak = Rc::downgrade(self);
		let timer = doc.after_for(self.months, 16.0, move |doc| {
			if let Some(inner) = weak.upgrade() {
				inner.state.borrow_mut().enter_timer = None;
				inner.highlight.hover(doc, Some(target));
				inner.sync(doc);
			}
		});
		self.state.borrow_mut().enter_timer = Some(timer);
	}

	/// 高亮项变化之后:范围预览、实心状态、内描边与焦点环。
	fn sync(&self, doc: &mut Document) {
		let active = self.highlight.active().filter(|&n| doc.contains(n));
		let day = active.and_then(|n| doc.state::<Day>(n).map(|day| day.0));
		let (picking, preview, value, entered) = {
			let state = self.state.borrow();
			(state.picking, state.preview, state.value, state.entered)
		};
		let next = day.filter(|_| picking);
		if next != preview {
			self.state.borrow_mut().preview = next;
			self.paint(doc);
		}
		let start = value.map(CalendarValue::start);
		let candidate = next.zip(start).is_some_and(|(end, from)| {
			end != from
				&& !self
					.options
					.availability
					.range_has_unavailable(end.min(from), end.max(from))
		});
		toggle(doc, self.months, "data-solid", candidate);
		let shown = active.is_some_and(|n| candidate || doc.attr(n, "data-selected").is_some());
		if let Some(active) = active {
			if !entered {
				// 重新进入时内描边和高亮一起原地出现。
				place_over(doc, self.inner_ring, active, self.months, 0.0, true);
			} else {
				place_over(doc, self.inner_ring, active, self.months, 0.0, false);
			}
		}
		doc.set_attr(self.inner_ring, "data-state", if shown { "on" } else { "off" });
		self.state.borrow_mut().entered = active.is_some();
	}

	fn place_focus_ring(&self, doc: &mut Document) {
		if !self.state.borrow().keyboard {
			return;
		}
		let Some(button) = doc.focused().filter(|&f| doc.state::<Day>(f).is_some()) else { return };
		let fresh = doc
			.attr(self.focus_ring, "data-state")
			.and_then(|v| v.text().map(|v| v != "on"))
			.unwrap_or(true);
		place_over(doc, self.focus_ring, button, self.months, RING, fresh);
		doc.set_attr(self.focus_ring, "data-state", "on");
	}

	fn hide_focus_ring(&self, doc: &mut Document) {
		self.state.borrow_mut().keyboard = false;
		doc.set_attr(self.focus_ring, "data-state", "off");
	}

	/* ── 选择 ── */

	fn pick(self: &Rc<Self>, doc: &mut Document, button: NodeId, date: Date) {
		let (value, picking) = {
			let state = self.state.borrow();
			(state.value, state.picking)
		};
		let next = match self.options.mode {
			CalendarMode::Single => date::pick_single(value, date, self.options.rules.required),
			CalendarMode::Range => {
				let (next, still) = date::pick_range(
					value,
					picking,
					date,
					self.options.rules,
					&self.options.availability,
				);
				{
					let mut state = self.state.borrow_mut();
					if still && !picking {
						state.previous = value;
					}
					state.picking = still;
					state.preview = None;
				}
				if !still && picking && next.is_some() {
					doc.set_attr(button, "data-commit", true);
					doc.after_for(button, COMMIT_HOLD_MS, move |doc| {
						doc.remove_attr(button, "data-commit");
					});
				}
				next
			},
		};
		self.report(doc, next);
	}

	/// 使用者改了值:非受控时自己记下,然后通知。
	fn report(self: &Rc<Self>, doc: &mut Document, next: Option<CalendarValue>) {
		let old = self.state.borrow().value;
		self.state.borrow_mut().emitted = Some(next);
		if self.options.value.is_none() {
			self.state.borrow_mut().value = next;
			if old != next {
				self.ghost(doc, old, next);
			}
		}
		self.paint(doc);
		if let Some(on_change) = self.options.on_value_change.clone() {
			on_change(doc, next);
		}
		if doc.contains(self.root) {
			self.sync(doc);
		}
	}

	/* ── 键盘 ── */

	fn key(self: &Rc<Self>, doc: &mut Document, ev: &mut Event) {
		let Some(key) = ev.key else { return };
		if key == Key::Escape && self.state.borrow().picking {
			ev.prevent();
			ev.stop();
			let previous = {
				let mut state = self.state.borrow_mut();
				state.restoring = true;
				state.picking = false;
				state.preview = None;
				state.previous
			};
			self.report(doc, previous);
			self.state.borrow_mut().restoring = false;
			return;
		}
		let Some((_, date)) = self.day_at(doc, ev.target) else { return };
		if ev.mods.alt || ev.mods.primary || ev.mods.secondary {
			return;
		}
		let target = date::move_date(date, key, &MoveRules {
			week_starts_on: self.week_starts,
			shift:          ev.mods.shift,
			rtl:            is_rtl(doc, self.root),
			start_month:    self.options.start_month,
			end_month:      self.options.end_month,
			availability:   &self.options.availability,
		});
		let Some(target) = target else { return };
		ev.prevent();
		ev.stop();
		self.state.borrow_mut().keyboard = true;
		if target == date {
			self.place_focus_ring(doc);
			return;
		}
		self.state.borrow_mut().focus = Some(target);
		if let Some(button) = self.button_of(target) {
			self.paint(doc);
			doc.focus(button);
			self.place_focus_ring(doc);
			return;
		}
		// 目标不在显示中的月:翻过去,排好版后聚焦。
		self.pending_focus.set(Some(target));
		self.change_month(doc, self.clamp_month(target));
		let weak = Rc::downgrade(self);
		doc.after_layout(self.months, move |doc| {
			let Some(inner) = weak.upgrade() else { return };
			let Some(target) = inner.pending_focus.take() else { return };
			if let Some(button) = inner.button_of(target) {
				inner.state.borrow_mut().keyboard = true;
				doc.focus(button);
				inner.place_focus_ring(doc);
			}
		});
	}

	/* ── 换月 ── */

	fn page(self: &Rc<Self>, doc: &mut Document, direction: i32) {
		let month = self.state.borrow().month;
		let next = self.clamp_month(add_months(month, direction));
		if next != month {
			self.change_month(doc, next);
		}
	}

	/// 使用者翻月:非受控时自己换,然后通知。
	fn change_month(self: &Rc<Self>, doc: &mut Document, month: Date) {
		if self.options.month.is_none() {
			self.show_month(doc, month);
		}
		if let Some(on_change) = self.options.on_month_change.clone() {
			on_change(doc, month);
		}
	}

	/// 换网格并滑动:新旧同时进行。
	fn show_month(&self, doc: &mut Document, month: Date) {
		let old_month = self.state.borrow().month;
		if old_month == month {
			return;
		}
		self.state.borrow_mut().month = month;
		let vertical = self.state.borrow().layout == "vertical";
		let two = self.slots.len() == 2;
		let sign: f32 = if months_between(old_month, month) > 0 { 1.0 } else { -1.0 };
		let forward = if vertical || !is_rtl(doc, self.root) { sign } else { -sign };
		let width = doc.box_size(self.slots[0].node).w;
		let pitch = self.slots.get(1).map_or(0.0, |second| {
			doc.offset_in(second.node, self.months).y - doc.offset_in(self.slots[0].node, self.months).y
		});
		let distance = if vertical {
			if pitch > 0.0 { pitch } else { width }
		} else if two {
			width + GAP
		} else {
			(width + GAP) / 3.0
		};
		let shift = |d: f32| if vertical { format!("0px {d}px") } else { format!("{d}px 0px") };
		// 单月时新旧交叉淡化,双月时恒为不透明。
		let fade = if two { 1.0 } else { 0.0 };

		// 连续翻页时从当前位置接着走。
		let carried = self.grids.borrow().first().map_or(0.0, |grid| {
			let clip = self.slots[0].clip;
			let painted = doc.rect_now(grid.node).raw();
			let base = doc.rect_now(clip).raw();
			let laid = doc.offset_in(grid.node, clip);
			if vertical { painted.y - base.y - laid.y } else { painted.x - base.x - laid.x }
		});

		let heights: Vec<f32> = self.slots.iter().map(|s| doc.box_size(s.clip).h).collect();
		let old: Vec<Grid> = self.grids.borrow_mut().drain(..).collect();
		self.highlight.clear(doc);
		self.state.borrow_mut().entered = false;
		doc.set_attr(self.inner_ring, "data-state", "off");
		doc.set_attr(self.focus_ring, "data-state", "off");
		let moving = width > 0.0;
		if moving {
			doc.set_attr(self.root, "data-sliding", true);
		}

		let enter = shift(forward * distance + carried);
		for (i, &slot) in self.slots.iter().enumerate() {
			let grid = self.build_grid(
				doc,
				slot,
				add_months(month, i as i32),
				moving.then_some((enter.as_str(), fade)),
			);
			self.grids.borrow_mut().push(grid);
		}
		let exit = shift(-forward * distance);
		let root = self.root;
		for (i, grid) in old.into_iter().enumerate() {
			// 仍在屏幕上的那个月,退场副本整个隐藏(半透明范围带叠两层会闪深一下)。
			let stays = self.grids.borrow().iter().any(|g| g.month == grid.month);
			for part in [grid.node, grid.title] {
				doc.set_attr(part, "aria-hidden", "true");
				doc.set_attr(part, "inert", true);
				if !moving || (two && stays && i < 2) {
					doc.remove(part);
					continue;
				}
				doc.remove_attr(part, "data-slide");
				doc.style(part)
					.var("--zx-cal-shift", &exit)
					.var("--zx-cal-fade", &fade.to_string());
				presence::exit(doc, part, move |doc| {
					doc.remove(part);
					doc.remove_attr(root, "data-sliding");
				});
			}
		}
		if moving && old_rows_differ(doc, &self.slots, &heights) {
			for (&slot, &from) in self.slots.iter().zip(&heights) {
				doc.style(slot.clip).set(Property::Height, from);
			}
		}
		if moving {
			self.animate_height(doc, heights);
		}
		self.paint(doc);
	}

	/// 周数在 4/5/6 之间变化时,裁剪框的高度过渡过去。
	fn animate_height(&self, doc: &mut Document, heights: Vec<f32>) {
		if self.state.borrow().layout == "vertical" {
			return;
		}
		let slots = self.slots.clone();
		let grids: Vec<NodeId> = self.grids.borrow().iter().map(|g| g.node).collect();
		doc.after_layout(self.root, move |doc| {
			for ((slot, grid), from) in slots.into_iter().zip(grids).zip(heights) {
				let to = doc.box_size(grid).h;
				if (to - from).abs() < 0.5 {
					doc.style(slot.clip).clear(Property::Height);
					continue;
				}
				doc.set_attr(slot.clip, "data-sizing", true);
				doc.style(slot.clip).set(Property::Height, to);
				let ms = Tier::Moderate.spring().duration.as_secs_f64() * 1000.0 * 2.0;
				doc.after_for(slot.clip, ms, move |doc| {
					doc.remove_attr(slot.clip, "data-sizing");
					doc.style(slot.clip).clear(Property::Height);
				});
			}
		});
	}

	/* ── 布局 ── */

	fn layout(&self, doc: &mut Document) {
		if self.slots.len() == 2 {
			let next = match self.options.orientation {
				CalendarOrientation::Horizontal => "horizontal",
				CalendarOrientation::Vertical => "vertical",
				CalendarOrientation::Auto => {
					let cell = self.options.cell_size.unwrap_or_else(|| {
						if theme::size_of(doc, self.root) == Size::Compact { 32.0 } else { 36.0 }
					});
					let columns = if self.options.show_week_number { 7.75 } else { 7.0 };
					let needed = columns * cell * 2.0 + GAP + 16.0;
					let room = doc
						.parent(self.root)
						.map_or(needed, |parent| doc.content_size(parent).w);
					if room + 0.5 >= needed { "horizontal" } else { "vertical" }
				},
			};
			if self.state.borrow().layout != next {
				self.state.borrow_mut().layout = next;
				doc.set_attr(self.root, "data-layout", next);
				self.highlight.refresh(doc);
			}
		}
		if self.options.fill {
			let column = self
				.grids
				.borrow()
				.first()
				.and_then(|grid| grid.cells.first())
				.map(|cell| doc.box_size(cell.node).w);
			if let Some(column) = column.filter(|&w| w > 0.0) {
				doc.style(self.root).var("--zx-calendar-column", &format!("{column}px"));
			}
		}
	}
}

fn old_rows_differ(doc: &Document, slots: &[Slot], heights: &[f32]) -> bool {
	slots
		.iter()
		.zip(heights)
		.any(|(slot, &h)| (doc.box_size(slot.clip).h - h).abs() > 0.5)
}

/// 把环摆到 `item` 上,每边外扩 `grow`。
fn place_over(doc: &mut Document, ring: NodeId, item: NodeId, container: NodeId, grow: f32, snap: bool) {
	if let Some(mut area) = place::measure(doc, ring, item, container) {
		area.x -= grow;
		area.y -= grow;
		area.w += grow * 2.0;
		area.h += grow * 2.0;
		place::put(doc, ring, area, snap);
	}
}

/// 一格范围带的形状。
struct Band {
	start_edge:   bool,
	end_edge:     bool,
	top_start:    bool,
	bottom_start: bool,
	top_end:      bool,
	bottom_end:   bool,
}

impl Band {
	fn apply(&self, doc: &mut Document, node: NodeId) {
		doc.set_attr(node, "data-start", if self.start_edge { "edge" } else { "center" });
		doc.set_attr(node, "data-end", if self.end_edge { "edge" } else { "center" });
		toggle(doc, node, "data-round-top-start", self.top_start);
		toggle(doc, node, "data-round-bottom-start", self.bottom_start);
		toggle(doc, node, "data-round-top-end", self.top_end);
		toggle(doc, node, "data-round-bottom-end", self.bottom_end);
	}
}
