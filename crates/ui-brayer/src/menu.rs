//! 弹出菜单与常驻菜单面板的共用引擎,行为见 `components/dropdown/craft.md`。
//!
//! 内容由渲染闭包给出:每次渲染列出全部行,引擎按行的身份对账,保住节点、高亮、焦点与勾的动画。
//! 过滤由调用方做,闭包只列出命中的行。`context-menu`、`select`、`combobox`、`autocomplete`、
//! `command-menu` 的差异从四处接入:焦点方式([`FocusMode`])、锚点([`set_anchor`])、渲染闭包和
//! [`Traits`]。

use std::{
	cell::{Cell, RefCell},
	collections::HashMap,
	rc::{Rc, Weak},
};

use brayer::{
	icons::{AnyIcon, IconHandle, IconSet},
	sheet,
	ui::{
		Document, ElementState, Event, EventKind, Key, LocalPx, NodeId, PointerButton, PointerType,
		PxRect, ScrollBlock, Sheet, SvgElement, Tag, TimerId,
		css::Property,
		gfx,
		placement::{Overflow, Side},
		top_layer::{Anchor, AnchorGeometry, AnchorPlacement, AnchorSizing, InputTrap, LayerTier},
	},
};

use crate::{
	Glyph, KbdGroup, Keys,
	primitives::{Highlight, Indicator, Merge, PresenceKind, Tier, presence, resize},
	theme::{self, Size},
};

const SHEET: Sheet = sheet!("menu.css");

/// 弹层的最小宽度。
const PANEL_WIDTH: f32 = 288.0;
/// 子菜单固定宽度。
const SUB_WIDTH: f32 = 224.0;
/// 两次按键间隔超过它,typeahead 重新开始。
const TYPEAHEAD_MS: f64 = 500.0;
/// 指针在子菜单触发行上静止这么久后打开。
const SUB_DELAY_MS: f64 = 100.0;
/// 在 trigger 上按下超过这么久,松手才选中指针下的行。
const DRAG_SELECT_MS: f64 = 200.0;
/// 悬停打开后这段时间内的松手不选任何行。
const PREVIEW_GUARD_MS: f64 = 200.0;
/// 安全区里指针停下这么久就关闭子菜单。
const AIM_IDLE_MS: f64 = 40.0;
/// 安全区里指针慢于它(px/ms)视为不在赶路。
const AIM_SPEED: f32 = 0.1;
/// 滚动渐隐的长度。
const FADE: f32 = 32.0;
/// 滚动条滑块离面板上下边的距离之和与最短长度。
const TRACK_INSET: f32 = 8.0;
const MIN_THUMB: f32 = 24.0;

type Render = Rc<dyn Fn(&mut Rows)>;
type Action = Rc<dyn Fn(&mut Document)>;
type Slot = Rc<dyn Fn(&mut Document, NodeId)>;
type OnQuery = Rc<dyn Fn(&mut Document, &str)>;
pub(crate) type OnOpenChange = Rc<dyn Fn(&mut Document, bool)>;

/* ---------------------------------------------------------------------------
 * 行的声明
 * ------------------------------------------------------------------------- */

/// 一次渲染列出的内容。
pub struct Rows {
	query:   String,
	entries: Vec<Entry>,
}

impl Rows {
	/// 按显示顺序追加一项。
	pub fn add(&mut self, entry: impl Into<Entry>) -> &mut Self {
		self.entries.push(entry.into());
		self
	}

	/// `list` 追加的项归为一组(`role="group"`),组由其中的标题命名。
	pub(crate) fn group(&mut self, list: impl FnOnce(&mut Self)) {
		self.entries.push(Entry::GroupStart);
		list(self);
		self.entries.push(Entry::GroupEnd);
	}

	/// 搜索框里当前的文字;没有搜索框时为空。
	pub fn query(&self) -> &str {
		&self.query
	}
}

/// [`Rows`] 里的一项。由各部件的类型转换而来。
pub enum Entry {
	Item(Box<MenuItem>),
	Label(String),
	Separator,
	Empty(String),
	Search(Box<MenuSearch>),
	Sub(Box<MenuSub>),
	#[doc(hidden)]
	GroupStart,
	#[doc(hidden)]
	GroupEnd,
}

/// 一行。传了 [`MenuItem::checked`](哪怕是 `false`)就是可选项:面板 `multiple` 时为复选行,否则单选行。
#[derive(Clone, Default)]
pub struct MenuItem {
	value:          Option<String>,
	label:          String,
	icon:           Option<AnyIcon>,
	checked:        Option<bool>,
	on_select:      Option<Action>,
	disabled:       bool,
	destructive:    bool,
	close_on_click: Option<bool>,
	leading:        Option<Slot>,
	shortcut:       Option<Keys>,
	content:        Option<Slot>,
	trailing:       Option<Slot>,
}

impl MenuItem {
	pub fn new(label: impl Into<String>) -> Self {
		Self { label: label.into(), ..Self::default() }
	}

	/// 行的稳定唯一标识,不给时用标签。
	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.value = Some(value.into());
		self
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.icon = Some(icon.any());
		self
	}

	pub fn checked(mut self, checked: bool) -> Self {
		self.checked = Some(checked);
		self
	}

	/// 行被激活时调用,之后菜单重新渲染。
	pub fn on_select(mut self, f: impl Fn(&mut Document) + 'static) -> Self {
		self.on_select = Some(Rc::new(f));
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	pub fn destructive(mut self, destructive: bool) -> Self {
		self.destructive = destructive;
		self
	}

	/// 激活后是否关闭菜单。默认关闭,复选行默认不关。
	pub fn close_on_click(mut self, close: bool) -> Self {
		self.close_on_click = Some(close);
		self
	}

	/// 图标之前的控件(如拖动手柄),它的点击不触发行。
	pub fn leading(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.leading = Some(Rc::new(build));
		self
	}

	/// 行尾的键帽,只显示,不绑定按键。
	pub fn shortcut(mut self, keys: impl Into<Keys>) -> Self {
		self.shortcut = Some(keys.into());
		self
	}

	/// 用自己的内容代替标签文字;每次渲染重建。标签仍是可访问名称。
	pub(crate) fn content(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.content = Some(Rc::new(build));
		self
	}

	/// 行尾追加的固定槽。
	pub(crate) fn trailing(mut self, build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		self.trailing = Some(Rc::new(build));
		self
	}

	fn key(&self) -> &str {
		self.value.as_deref().unwrap_or(&self.label)
	}
}

/// 分组标题。
pub struct MenuLabel(String);

impl MenuLabel {
	pub fn new(text: impl Into<String>) -> Self {
		Self(text.into())
	}
}

/// 分隔线。
pub struct MenuSeparator;

/// 无结果提示;面板保持最后一次有结果时的高度。
pub struct MenuEmpty(String);

impl MenuEmpty {
	pub fn new(text: impl Into<String>) -> Self {
		Self(text.into())
	}
}

/// 面板顶部的搜索框。过滤由使用者做:读 [`Rows::query`] 或 `on_value_change`,只列出命中的行。
#[derive(Clone)]
pub struct MenuSearch {
	value:           Option<String>,
	default_value:   String,
	on_value_change: Option<OnQuery>,
	placeholder:     String,
	auto_focus:      bool,
	clear_on_close:  bool,
}

impl Default for MenuSearch {
	fn default() -> Self {
		Self {
			value:           None,
			default_value:   String::new(),
			on_value_change: None,
			placeholder:     "Search…".to_owned(),
			auto_focus:      true,
			clear_on_close:  true,
		}
	}
}

impl MenuSearch {
	pub fn new() -> Self {
		Self::default()
	}

	/// 受控的查询。
	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.value = Some(value.into());
		self
	}

	pub fn default_value(mut self, value: impl Into<String>) -> Self {
		self.default_value = value.into();
		self
	}

	pub fn on_value_change(mut self, f: impl Fn(&mut Document, &str) + 'static) -> Self {
		self.on_value_change = Some(Rc::new(f));
		self
	}

	pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.placeholder = placeholder.into();
		self
	}

	pub fn auto_focus(mut self, auto_focus: bool) -> Self {
		self.auto_focus = auto_focus;
		self
	}

	pub fn clear_on_close(mut self, clear: bool) -> Self {
		self.clear_on_close = clear;
		self
	}
}

/// 子菜单的触发行。
#[derive(Clone)]
pub struct MenuSubTrigger {
	item: MenuItem,
}

impl MenuSubTrigger {
	pub fn new(label: impl Into<String>) -> Self {
		Self { item: MenuItem::new(label) }
	}

	pub fn value(mut self, value: impl Into<String>) -> Self {
		self.item.value = Some(value.into());
		self
	}

	pub fn icon(mut self, icon: impl IconSet) -> Self {
		self.item.icon = Some(icon.any());
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.item.disabled = disabled;
		self
	}
}

/// 子菜单的内容。
#[derive(Clone)]
pub struct MenuSubContent {
	render:       Render,
	multiple:     bool,
	side_offset:  f32,
	align_offset: f32,
	width:        f32,
}

impl MenuSubContent {
	pub fn new(render: impl Fn(&mut Rows) + 'static) -> Self {
		Self {
			render:       Rc::new(render),
			multiple:     false,
			side_offset:  6.0,
			align_offset: -4.0,
			width:        SUB_WIDTH,
		}
	}

	pub fn multiple(mut self, multiple: bool) -> Self {
		self.multiple = multiple;
		self
	}

	/// 从触发行量起的间距;6 时两个面板相隔 2。
	pub fn side_offset(mut self, offset: f32) -> Self {
		self.side_offset = offset;
		self
	}

	/// 纵向偏移;-4 让子菜单第一行与触发行齐平。
	pub fn align_offset(mut self, offset: f32) -> Self {
		self.align_offset = offset;
		self
	}

	pub fn width(mut self, width: f32) -> Self {
		self.width = width;
		self
	}
}

/// 子菜单。
#[derive(Clone)]
pub struct MenuSub {
	trigger:        MenuSubTrigger,
	content:        MenuSubContent,
	open:           Option<bool>,
	default_open:   bool,
	on_open_change: Option<OnOpenChange>,
}

impl MenuSub {
	pub fn new(trigger: MenuSubTrigger, content: MenuSubContent) -> Self {
		Self { trigger, content, open: None, default_open: false, on_open_change: None }
	}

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
}

impl From<MenuItem> for Entry {
	fn from(item: MenuItem) -> Self {
		Self::Item(Box::new(item))
	}
}

impl From<MenuLabel> for Entry {
	fn from(label: MenuLabel) -> Self {
		Self::Label(label.0)
	}
}

impl From<MenuSeparator> for Entry {
	fn from(_: MenuSeparator) -> Self {
		Self::Separator
	}
}

impl From<MenuEmpty> for Entry {
	fn from(empty: MenuEmpty) -> Self {
		Self::Empty(empty.0)
	}
}

impl From<MenuSearch> for Entry {
	fn from(search: MenuSearch) -> Self {
		Self::Search(Box::new(search))
	}
}

impl From<MenuSub> for Entry {
	fn from(sub: MenuSub) -> Self {
		Self::Sub(Box::new(sub))
	}
}

/* ---------------------------------------------------------------------------
 * 配置
 * ------------------------------------------------------------------------- */

/// 优先出现在锚点的哪一侧。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuSide {
	Top,
	Right,
	#[default]
	Bottom,
	Left,
}

impl MenuSide {
	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"top" => Some(Self::Top),
			"right" => Some(Self::Right),
			"bottom" => Some(Self::Bottom),
			"left" => Some(Self::Left),
			_ => None,
		}
	}

	const fn engine(self) -> Side {
		match self {
			Self::Top => Side::Above,
			Self::Right => Side::Right,
			Self::Bottom => Side::Below,
			Self::Left => Side::Left,
		}
	}
}

/// 沿该侧的对齐。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuAlign {
	#[default]
	Start,
	Center,
	End,
}

impl MenuAlign {
	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"start" => Some(Self::Start),
			"center" => Some(Self::Center),
			"end" => Some(Self::End),
			_ => None,
		}
	}
}

/// 焦点落在哪里。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FocusMode {
	/// 真实焦点在行上(roving tabindex)。
	#[default]
	Roving,
	/// 焦点留在这个输入框,行由它的 `aria-activedescendant` 指向,方向键与回车从它接收。
	/// 输入框要装在菜单根之内。
	Virtual(NodeId),
}

/// 弹层的定位参数。
#[derive(Clone, Copy, Debug)]
pub(crate) struct Placing {
	pub side:              MenuSide,
	pub align:             MenuAlign,
	pub side_offset:       f32,
	pub align_offset:      f32,
	pub collision_padding: f32,
	pub width:             Option<f32>,
}

impl Default for Placing {
	fn default() -> Self {
		Self {
			side:              MenuSide::Bottom,
			align:             MenuAlign::Start,
			side_offset:       6.0,
			align_offset:      0.0,
			collision_padding: 0.0,
			width:             None,
		}
	}
}

/// trigger 的行为参数。
#[derive(Clone, Copy, Debug)]
pub(crate) struct TriggerOptions {
	pub disabled:      bool,
	pub open_on_hover: bool,
	pub delay:         f64,
	pub close_delay:   f64,
}

/// 菜单以外的组件接入引擎时的差异,见 `components/{select,combobox,autocomplete,command-menu}/craft.md`。
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Traits {
	/// 面板与行是 `listbox` / `option`。
	pub listbox:     bool,
	/// 方向键到头以后。
	pub edge:        Edge,
	/// 打开时高亮哪一行。
	pub initial:     Initial,
	/// 选中后停这么久再关(ms),让勾画完、背景滑到位。
	pub close_delay: f64,
	/// trigger 上按住拖选的防误选阈值 `(纵向累计移动, 时长)`;已选行只认时长。`None` 只按时长。
	pub drag_guard:  Option<(f32, f64)>,
	/// 弹层至少与锚点同宽,内容更宽时随内容。
	pub fit_anchor:  bool,
	/// 弹层里用键盘操作时画焦点环。
	pub popup_ring:  bool,
	/// 遮挡层在锚点处挖空:锚点是带输入框的字段时照常可点。
	pub shield_hole: bool,
	/// 固定在指定侧,不因放不下而翻转。
	pub pinned:      bool,
	/// 指针移出列表后高亮留在原处。
	pub sticky:      bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Edge {
	/// 首尾相接;有搜索框时两端回到框内。
	#[default]
	Wrap,
	Stop,
	/// 两端熄灭高亮(停在输入框),再按从另一端进。
	Clear,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Initial {
	#[default]
	First,
	/// 选中行,没有时第一行。
	Checked,
	/// 按方向键之前不高亮。
	None,
}

/// 打开的来由,决定焦点落点。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpenBy {
	Pointer,
	First,
	Last,
	/// 悬停预览:焦点原地不动,没有遮挡层。
	Hover,
	Code,
	/// 随页面打开:焦点原地不动,没有遮挡层,也不随指针离开而关。
	Quiet,
}

/// 关闭的来由,决定焦点去向。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CloseBy {
	Select,
	Escape,
	/// 再按 trigger。
	Toggle,
	/// 点外部、焦点移出:焦点留在用户去的地方。
	Outside,
	Tab,
	Hover,
	Code,
}

/* ---------------------------------------------------------------------------
 * 状态
 * ------------------------------------------------------------------------- */

#[derive(Default)]
struct MenuState {
	trigger:        Option<NodeId>,
	anchor:         Option<Anchor>,
	options:        Option<TriggerOptions>,
	placing:        Placing,
	open:           bool,
	preview:        bool,
	opened_at:      f64,
	disabled:       bool,
	controlled:     bool,
	on_open_change: Option<OnOpenChange>,
	pending_open:   Option<OpenBy>,
	pending_close:  Option<CloseBy>,
	/// 暂不铺遮挡层。
	shieldless:     bool,
	/// 在 trigger 上按下打开后还没松手:按下的时刻。
	press:          Option<f64>,
	hover_open:     Option<TimerId>,
	/// 悬停预览的关闭定时器与指针离开 trigger 或面板的位置。
	leaving:        Option<TimerId>,
	left_from:      Option<gfx::Vec2>,
	landed:         bool,
	pointer:        Option<(gfx::Vec2, f64)>,
	/// 按住空格、等松开时激活的行。
	armed:          Option<NodeId>,
	typeahead:      Typeahead,
	/// 选中后等着关闭。
	ack:            Option<TimerId>,
	/// 按住 trigger 期间指针纵向累计移动与上一次的纵坐标。
	dragged:        (f32, f32),
	/// 弹层里用过方向键:画焦点环。
	keyboard:       bool,
	/// 关闭后焦点回到这里,优先于 trigger。
	return_focus:   Option<NodeId>,
}

/// 打字匹配:500ms 内的字符连成前缀,连着按同一个字母时在以它开头的项之间轮换。
#[derive(Default)]
pub(crate) struct Typeahead {
	typed: String,
	at:    f64,
	from:  usize,
}

impl Typeahead {
	pub fn pending(&self, now: f64) -> bool {
		!self.typed.is_empty() && now - self.at <= TYPEAHEAD_MS
	}

	/// `labels` 是小写的可选项标签,`current` 是当前项的下标;返回匹配项的下标。
	pub fn search(
		&mut self,
		now: f64,
		c: char,
		labels: &[String],
		current: Option<usize>,
	) -> Option<usize> {
		if labels.is_empty() {
			return None;
		}
		if !self.pending(now) {
			self.typed.clear();
			self.from = current.map_or(0, |i| i + 1);
		}
		self.typed.extend(c.to_lowercase());
		self.at = now;
		let first = self.typed.chars().next().unwrap_or(c);
		let (needle, from) = if self.typed.chars().all(|x| x == first) {
			(&self.typed[..first.len_utf8()], current.map_or(0, |i| i + 1))
		} else {
			(self.typed.as_str(), self.from)
		};
		(0..labels.len())
			.map(|i| (from + i) % labels.len())
			.find(|&i| labels[i].starts_with(needle))
	}
}

struct Menu {
	/// 事件都冒泡到这里:弹出菜单是包住 trigger 与各层面板的根,常驻面板就是面板本身。
	root:   NodeId,
	popup:  bool,
	focus:  Cell<FocusMode>,
	traits: Cell<Traits>,
	shield: Option<NodeId>,
	level:  RefCell<Option<Rc<Level>>>,
	state:  RefCell<MenuState>,
}

/// 元素上挂的菜单。
struct Handle(Rc<Menu>);

/// 一层面板:根菜单或某个子菜单。
struct Level {
	panel:     NodeId,
	body:      NodeId,
	list:      NodeId,
	rows:      NodeId,
	track:     NodeId,
	thumb:     NodeId,
	/// 只有常驻面板画焦点环。
	ring:      Option<NodeId>,
	highlight: Highlight,
	marks:     Marks,
	multiple:  bool,
	parent:    Option<Weak<Level>>,
	render:    RefCell<Render>,
	state:     RefCell<LevelState>,
	/// 指针在面板上:滚动条保持显示。
	hovered:   Cell<bool>,
}

enum Marks {
	Single(Indicator),
	Multiple(Merge),
}

#[derive(Default)]
struct LevelState {
	rows:   Vec<Row>,
	groups: Vec<NodeId>,
	search: Option<Search>,
	child:  Option<Child>,
	/// 等指针静止后打开子菜单的行。
	resting: Option<(NodeId, TimerId)>,
	fade:    Option<TimerId>,
}

struct Child {
	row:     NodeId,
	level:   Rc<Level>,
	aim:     Aim,
}

/// 安全区的跟踪状态。
#[derive(Clone, Copy, Default)]
struct Aim {
	/// 指针离开触发行瞬间的位置。
	from:    Option<gfx::Vec2>,
	/// 指针在触发行上待过。
	engaged: bool,
	landed:  bool,
	timer:   Option<TimerId>,
}

struct Search {
	band:  NodeId,
	input: NodeId,
	spec:  MenuSearch,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum RowKey {
	Item(String),
	Sub(String),
	Label(String),
	Separator(usize),
	Empty,
}

struct Row {
	key:  RowKey,
	node: NodeId,
	item: Option<Item>,
}

struct Item {
	spec: MenuItem,
	/// 标签与占宽副本;自定义内容的行没有。
	text: Option<(NodeId, NodeId)>,
	sub:  Option<SubRow>,
}

struct SubRow {
	spec:  MenuSub,
	level: Option<Rc<Level>>,
}

#[derive(Default)]
struct Ids(u32);

fn next_id(doc: &mut Document) -> u32 {
	let ids = doc.ext::<Ids>();
	ids.0 += 1;
	ids.0
}

/* ---------------------------------------------------------------------------
 * 装载与公开操作
 * ------------------------------------------------------------------------- */

/// 装一个常驻面板,返回面板元素。
pub(crate) fn mount_inline(
	doc: &mut Document,
	parent: NodeId,
	render: Rc<dyn Fn(&mut Rows)>,
	multiple: bool,
	size: Option<Size>,
	label: Option<&str>,
) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let panel = element(doc, parent, Tag::Div, "zx-menu");
	doc.set_attr(panel, "role", "group");
	if let Some(label) = label {
		doc.set_attr(panel, "aria-label", label.to_owned());
	}
	theme::scope_size(doc, panel, size);
	theme::popup_surface(doc, panel, parent);
	let menu = Rc::new(Menu {
		root:   panel,
		popup:  false,
		focus:  Cell::default(),
		traits: Cell::default(),
		shield: None,
		level:  RefCell::default(),
		state:  RefCell::default(),
	});
	doc.set_state(panel, Handle(menu.clone()));
	listen_keys(doc, &menu);
	let level = create_level(doc, &menu, panel, render, multiple, None);
	*menu.level.borrow_mut() = Some(level.clone());
	render_level(doc, &menu, &level);
	watch_pointer(doc, menu.clone());
	// 默认打开的子菜单要等面板排版后才能定位。
	doc.after_layout(panel, move |doc| open_default_child(doc, &menu, &level));
	panel
}

fn open_default_child(doc: &mut Document, menu: &Rc<Menu>, level: &Rc<Level>) {
	let row = level.state.borrow().rows.iter().find_map(|row| {
		let sub = row.item.as_ref()?.sub.as_ref()?;
		(sub.spec.default_open && sub.spec.open.is_none()).then_some(row.node)
	});
	if let Some(row) = row {
		open_child(doc, menu, level, row, false);
	}
}

/// 装一个弹出菜单的根(不占布局),trigger 与内容装到它下面。
pub(crate) fn mount_root(
	doc: &mut Document,
	parent: NodeId,
	size: Option<Size>,
	disabled: bool,
	open: Option<bool>,
	default_open: bool,
	on_open_change: Option<OnOpenChange>,
) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let root = element(doc, parent, Tag::Div, "zx-menu-root");
	theme::scope_size(doc, root, size);
	let shield = element(doc, root, Tag::Div, "zx-menu-shield");
	doc.set_attr(shield, "aria-hidden", "true");
	doc.set_attr(shield, "hidden", true);
	let state = MenuState {
		disabled,
		controlled: open.is_some(),
		on_open_change,
		// 初次打开等内容装好、布局过一次。
		pending_open: open.unwrap_or(default_open).then_some(OpenBy::Code),
		..MenuState::default()
	};
	let menu = Rc::new(Menu {
		root,
		popup: true,
		focus: Cell::default(),
		traits: Cell::default(),
		shield: Some(shield),
		level: RefCell::default(),
		state: RefCell::new(state),
	});
	doc.set_state(root, Handle(menu.clone()));
	listen_keys(doc, &menu);
	listen_shield(doc, &menu, shield);
	let this = menu.clone();
	doc.on(root, EventKind::FocusOut, move |doc, _| {
		let this = this.clone();
		doc.after_for(this.root, 0.0, move |doc| this.focus_left(doc));
	});
	watch_pointer(doc, menu);
	root
}

/// 给弹出菜单装面板。
pub(crate) fn mount_content(
	doc: &mut Document,
	root: NodeId,
	render: Rc<dyn Fn(&mut Rows)>,
	multiple: bool,
	placing: Placing,
) -> NodeId {
	let menu = menu_of(doc, root).expect("DropdownContent mounts inside a DropdownMenu");
	menu.state.borrow_mut().placing = placing;
	let panel = element(doc, menu.root, Tag::Div, "zx-menu");
	let level = create_level(doc, &menu, panel, render, multiple, None);
	*menu.level.borrow_mut() = Some(level.clone());
	render_level(doc, &menu, &level);
	let pending = menu.state.borrow_mut().pending_open.take();
	if let Some(by) = pending {
		let this = menu.clone();
		doc.after_layout(menu.root, move |doc| this.apply_open(doc, by));
	}
	panel
}

/// 让 `node` 成为它外层菜单的 trigger。
pub(crate) fn attach_trigger(doc: &mut Document, node: NodeId, options: TriggerOptions) {
	let menu = menu_of(doc, node).expect("DropdownTrigger attaches inside a DropdownMenu");
	{
		let mut state = menu.state.borrow_mut();
		state.trigger = Some(node);
		state.options = Some(options);
	}
	let popup = if menu.traits.get().listbox { "listbox" } else { "menu" };
	doc.set_attr(node, "aria-haspopup", popup);
	doc.set_attr(node, "aria-expanded", "false");
	if options.disabled {
		crate::button::set_disabled(doc, node, true);
	}
	listen_trigger(doc, &menu, node);
	let this = menu.clone();
	resize::watch(doc, node, move |doc| this.place(doc));
}

/// 打开或关闭弹出菜单(受控时由使用者调用)。
pub fn set_open(doc: &mut Document, root: NodeId, open: bool) {
	let Some(menu) = menu_of(doc, root) else {
		return;
	};
	if open {
		let by = menu.state.borrow_mut().pending_open.take().unwrap_or(OpenBy::Code);
		menu.apply_open(doc, by);
	} else {
		let by = menu.state.borrow_mut().pending_close.take().unwrap_or(CloseBy::Code);
		menu.apply_close(doc, by);
	}
}

/// 打开但不动焦点、不盖遮挡层:随页面一起展开的菜单用。
pub(crate) fn open_quietly(doc: &mut Document, root: NodeId) {
	if let Some(menu) = menu_of(doc, root) {
		menu.apply_open(doc, OpenBy::Quiet);
	}
}

/// 改变焦点方式。`combobox` 一类组件装好内容后调用。
pub fn set_focus_mode(doc: &mut Document, root: NodeId, mode: FocusMode) {
	if let Some(menu) = menu_of(doc, root) {
		menu.focus.set(mode);
	}
}

/// 弹出菜单当前是否打开。
pub fn is_open(doc: &Document, root: NodeId) -> bool {
	menu_of(doc, root).is_some_and(|menu| menu.state.borrow().open)
}

/// 禁用整个弹出菜单:trigger 不可打开。
pub fn set_disabled(doc: &mut Document, root: NodeId, disabled: bool) {
	let Some(menu) = menu_of(doc, root) else {
		return;
	};
	menu.state.borrow_mut().disabled = disabled;
	if disabled {
		menu.apply_close(doc, CloseBy::Code);
	}
}

/// 装内容之前设定组件的差异。
pub(crate) fn set_traits(doc: &mut Document, root: NodeId, traits: Traits) {
	if let Some(menu) = menu_of(doc, root) {
		menu.traits.set(traits);
	}
}

/// 打开弹层,受控时只通知使用者。
pub(crate) fn open_popup(doc: &mut Document, root: NodeId, by: OpenBy) {
	if let Some(menu) = menu_of(doc, root) {
		menu.request_open(doc, by);
	}
}

/// 关闭弹层,受控时只通知使用者。
pub(crate) fn close_popup(doc: &mut Document, root: NodeId, by: CloseBy) {
	if let Some(menu) = menu_of(doc, root) {
		menu.request_close(doc, by);
	}
}

/// 关闭后焦点回到 `node`,优先于 trigger。
pub(crate) fn set_return_focus(doc: &mut Document, root: NodeId, node: Option<NodeId>) {
	if let Some(menu) = menu_of(doc, root) {
		menu.state.borrow_mut().return_focus = node;
	}
}

/// 渲染闭包读到的数据在菜单之外变化后,重新渲染。
pub fn refresh(doc: &mut Document, root: NodeId) {
	if let Some(menu) = menu_of(doc, root) {
		menu.rerender(doc);
	}
}

/// 常驻的虚拟焦点列表:焦点在调用方的输入框上,行是 `option`。面板没有表面,由外层给。
/// 返回面板;输入行、页脚等装到面板里,[`parts`] 给出列表节点。
pub(crate) fn mount_list(
	doc: &mut Document,
	parent: NodeId,
	render: Rc<dyn Fn(&mut Rows)>,
	size: Option<Size>,
	traits: Traits,
) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let panel = element(doc, parent, Tag::Div, "zx-menu");
	theme::scope_size(doc, panel, size);
	let menu = Rc::new(Menu {
		root:   panel,
		popup:  false,
		focus:  Cell::default(),
		traits: Cell::new(traits),
		shield: None,
		level:  RefCell::default(),
		state:  RefCell::default(),
	});
	doc.set_state(panel, Handle(menu.clone()));
	let level = create_level(doc, &menu, panel, render, false, None);
	*menu.level.borrow_mut() = Some(level.clone());
	render_level(doc, &menu, &level);
	panel
}

/// 根菜单的节点:面板与滚动容器。
#[derive(Clone, Copy)]
pub(crate) struct Parts {
	pub panel: NodeId,
	pub list:  NodeId,
}

pub(crate) fn parts(doc: &Document, root: NodeId) -> Option<Parts> {
	let level = menu_of(doc, root)?.root_level()?;
	Some(Parts { panel: level.panel, list: level.list })
}

/// 可用的行,按显示顺序。
pub(crate) fn enabled_rows(doc: &Document, root: NodeId) -> Vec<NodeId> {
	menu_of(doc, root)
		.and_then(|menu| menu.root_level())
		.map_or_else(Vec::new, |level| enabled(&level))
}

/// 当前高亮的行。
pub(crate) fn active_row(doc: &Document, root: NodeId) -> Option<NodeId> {
	let level = menu_of(doc, root)?.root_level()?;
	let row = level.highlight.active()?;
	row_of(doc, &level, row)
}

/// 键盘式地点亮 `row`(写 `aria-activedescendant`);`None` 熄灭。不滚动。
pub(crate) fn set_active(doc: &mut Document, root: NodeId, row: Option<NodeId>) {
	let Some(menu) = menu_of(doc, root) else {
		return;
	};
	let Some(level) = menu.root_level() else {
		return;
	};
	match row {
		Some(row) => menu.focus_row(doc, &level, row),
		None => {
			level.highlight.clear(doc);
			if let FocusMode::Virtual(input) = menu.focus.get() {
				doc.remove_attr(input, "aria-activedescendant");
			}
		},
	}
}

/// 方向键移一行(到头按 [`Edge`]),目标行就近滚入视野。
pub(crate) fn step_active(doc: &mut Document, root: NodeId, forward: bool) {
	if let Some(menu) = menu_of(doc, root)
		&& let Some(level) = menu.root_level()
	{
		menu.step(doc, &level, forward);
	}
}

/// 激活高亮的行;没有高亮时什么也不做并返回 `false`。
pub(crate) fn activate_active(doc: &mut Document, root: NodeId) -> bool {
	let Some(menu) = menu_of(doc, root) else {
		return false;
	};
	let Some(level) = menu.root_level() else {
		return false;
	};
	let Some(row) = active_row(doc, root) else {
		return false;
	};
	menu.activate(doc, &level, row, true);
	true
}

/// 是否铺遮挡层(字段没有焦点的常开弹层不铺)。
pub(crate) fn set_shielded(doc: &mut Document, root: NodeId, on: bool) {
	let Some(menu) = menu_of(doc, root) else {
		return;
	};
	if std::mem::replace(&mut menu.state.borrow_mut().shieldless, !on) != on {
		return;
	}
	if !menu.state.borrow().open {
		return;
	}
	if on {
		menu.show_shield(doc);
		menu.cut_shield(doc);
		// 面板要盖在遮挡层之上。
		if let Some(level) = menu.root_level() {
			doc.hide_top_layer(level.panel);
			doc.show_top_layer(level.panel, LayerTier::Menu, InputTrap::None);
			menu.place(doc);
		}
	} else if let Some(shield) = menu.shield {
		doc.hide_top_layer(shield);
		doc.set_attr(shield, "hidden", true);
	}
}

/// 把弹层锚到一个点或别的元素上;`None` 用 trigger。
pub fn set_anchor(doc: &mut Document, root: NodeId, anchor: Option<Anchor>) {
	if let Some(menu) = menu_of(doc, root) {
		menu.state.borrow_mut().anchor = anchor;
		menu.place(doc);
	}
}

fn menu_of(doc: &Document, node: NodeId) -> Option<Rc<Menu>> {
	doc.inclusive_ancestors(node)
		.find_map(|n| doc.state::<Handle>(n))
		.map(|handle| handle.0.clone())
}

/* ---------------------------------------------------------------------------
 * 面板与行
 * ------------------------------------------------------------------------- */

fn element(doc: &mut Document, parent: NodeId, tag: Tag, class: &str) -> NodeId {
	let node = doc.create(tag);
	doc.add_class(node, class);
	doc.append(parent, node);
	node
}

fn inside(doc: &Document, ancestor: NodeId, node: NodeId) -> bool {
	doc.inclusive_ancestors(node).any(|n| n == ancestor)
}

fn has_attr(doc: &Document, node: NodeId, name: &str) -> bool {
	doc.attr(node, name).is_some_and(|v| v.text().is_some())
}

pub(crate) fn is_rtl(doc: &Document, node: NodeId) -> bool {
	doc.inclusive_ancestors(node)
		.find_map(|n| doc.attr(n, "dir")?.text().map(|v| v == "rtl"))
		.unwrap_or(false)
}

fn create_level(
	doc: &mut Document,
	menu: &Rc<Menu>,
	panel: NodeId,
	render: Render,
	multiple: bool,
	parent: Option<Weak<Level>>,
) -> Rc<Level> {
	let body = element(doc, panel, Tag::Div, "zx-menu-body");
	let list = element(doc, body, Tag::Div, "zx-menu-list");
	let rows = element(doc, list, Tag::Div, "zx-menu-rows");
	let track = element(doc, body, Tag::Div, "zx-menu-track");
	doc.set_attr(track, "aria-hidden", "true");
	let thumb = element(doc, track, Tag::Div, "zx-menu-thumb");
	let traits = menu.traits.get();
	let mut highlight = Highlight::attach(doc, list).include_selected();
	if traits.sticky {
		highlight = highlight.sticky();
	}
	// 后装的画在高亮下面。
	let marks = if multiple {
		Marks::Multiple(Merge::attach(doc, list))
	} else {
		Marks::Single(Indicator::attach(doc, list))
	};
	// 常驻的 listbox 面板焦点在输入框,行不进 Tab 顺序。
	let roving = !menu.popup && parent.is_none() && !traits.listbox;
	let ring = (roving || (traits.popup_ring && parent.is_none())).then(|| {
		let ring = element(doc, list, Tag::Div, "zx-menu-ring");
		doc.set_attr(ring, "aria-hidden", "true");
		ring
	});
	let level = Rc::new(Level {
		panel,
		body,
		list,
		rows,
		track,
		thumb,
		ring,
		highlight,
		marks,
		multiple,
		parent,
		render: RefCell::new(render),
		state: RefCell::default(),
		hovered: Cell::new(false),
	});

	// 子菜单即使挂在常驻面板上也是弹层。
	if menu.popup || level.parent.is_some() {
		doc.add_class(panel, "zx-menu-popup");
		if traits.listbox {
			doc.set_attr(panel, "role", "listbox");
			if multiple {
				doc.set_attr(panel, "aria-multiselectable", "true");
			}
		} else {
			doc.set_attr(panel, "role", "menu");
		}
		doc.set_attr(panel, "tabindex", "-1");
		doc.set_attr(panel, "hidden", true);
		let id = next_id(doc);
		doc.set_attr(panel, "id", format!("zx-menu-{id}"));
		presence::attach(doc, panel, PresenceKind::Popup, Tier::Fast);
		let (this, weak) = (menu.clone(), Rc::downgrade(&level));
		doc.on_layer_dismiss(panel, move |doc| {
			if let Some(level) = weak.upgrade() {
				this.escape(doc, &level);
			}
		});
	}

	let (this, weak) = (menu.clone(), Rc::downgrade(&level));
	doc.on(list, EventKind::PointerMove, move |doc, ev| {
		if ev.pointer.kind != PointerType::Touch
			&& let Some(level) = weak.upgrade()
		{
			this.settle(doc, &level);
		}
	});
	let (this, weak) = (menu.clone(), Rc::downgrade(&level));
	doc.on(list, EventKind::PointerLeave, move |doc, ev| {
		if ev.pointer.kind != PointerType::Touch
			&& ev.target == list
			&& let Some(level) = weak.upgrade()
		{
			this.settle(doc, &level);
		}
	});
	let weak = Rc::downgrade(&level);
	doc.on(list, EventKind::Scroll, move |doc, _| {
		if let Some(level) = weak.upgrade() {
			sync_scroll(doc, &level);
			show_bar(doc, &level);
			rest_bar(doc, &level);
		}
	});
	for node in [list, rows] {
		let weak = Rc::downgrade(&level);
		resize::watch(doc, node, move |doc| {
			if let Some(level) = weak.upgrade() {
				sync_scroll(doc, &level);
			}
		});
	}

	let weak = Rc::downgrade(&level);
	doc.on(panel, EventKind::PointerEnter, move |doc, ev| {
		if ev.pointer.kind != PointerType::Touch
			&& let Some(level) = weak.upgrade()
		{
			level.hovered.set(true);
			show_bar(doc, &level);
		}
	});
	let weak = Rc::downgrade(&level);
	doc.on(panel, EventKind::PointerLeave, move |doc, ev| {
		if ev.pointer.kind != PointerType::Touch
			&& let Some(level) = weak.upgrade()
		{
			level.hovered.set(false);
			rest_bar(doc, &level);
		}
	});
	// 按在面板的空白、标题、行上都不让焦点跑掉;输入框照常。触屏要留给滚动。
	let (this, weak) = (menu.clone(), Rc::downgrade(&level));
	doc.on(panel, EventKind::PointerDown, move |_, ev| {
		if ev.pointer.kind == PointerType::Touch {
			return;
		}
		let input = weak
			.upgrade()
			.and_then(|level| level.state.borrow().search.as_ref().map(|s| s.input));
		if input != Some(ev.target) && this.focus.get() != FocusMode::Virtual(ev.target) {
			ev.prevent();
		}
	});
	listen_thumb(doc, &level);
	if roving {
		listen_roving(doc, &level);
	}
	if traits.popup_ring && level.parent.is_none() {
		listen_popup_ring(doc, menu, &level);
	}
	level
}

/// 弹层的焦点环只跟键盘;指针移进列表就撤掉。
fn listen_popup_ring(doc: &mut Document, menu: &Rc<Menu>, level: &Rc<Level>) {
	let (this, weak) = (menu.clone(), Rc::downgrade(level));
	doc.on(level.list, EventKind::FocusIn, move |doc, ev| {
		let Some(level) = weak.upgrade() else {
			return;
		};
		let row = row_of(doc, &level, ev.target);
		this.ring(doc, &level, row);
	});
	let (this, weak) = (menu.clone(), Rc::downgrade(level));
	doc.on(level.list, EventKind::PointerMove, move |doc, ev| {
		if ev.pointer.kind != PointerType::Touch
			&& let Some(level) = weak.upgrade()
			&& std::mem::take(&mut this.state.borrow_mut().keyboard)
		{
			place_ring(doc, &level, None);
		}
	});
	// 指针进入列表时高亮在指针下的行原地淡入,不从打开时预选的行滑过来。
	let weak = Rc::downgrade(level);
	doc.on(level.list, EventKind::PointerEnter, move |doc, ev| {
		if ev.pointer.kind != PointerType::Touch
			&& let Some(level) = weak.upgrade()
		{
			level.highlight.clear(doc);
		}
	});
}

/// 渲染一层(连同打开着的子菜单)。
fn render_level(doc: &mut Document, menu: &Rc<Menu>, level: &Rc<Level>) {
	let render = level.render.borrow().clone();
	let run = |doc: &Document| {
		let mut rows = Rows { query: query_of(doc, level), entries: Vec::new() };
		render(&mut rows);
		let search = rows.entries.iter().position(|e| matches!(e, Entry::Search(_)));
		let search = search.map(|i| match rows.entries.remove(i) {
			Entry::Search(spec) => *spec,
			_ => unreachable!("the position is of a search entry"),
		});
		(search, rows.entries)
	};
	let (search, mut entries) = run(doc);
	if sync_search(doc, menu, level, search) {
		// 搜索框给出的初值或受控值和渲染时读到的不同,按新查询再渲染一次。
		let (search, again) = run(doc);
		sync_search(doc, menu, level, search);
		entries = again;
	}
	reconcile(doc, menu, level, entries);
}

fn query_of(doc: &Document, level: &Level) -> String {
	let input = level.state.borrow().search.as_ref().map(|s| s.input);
	input.map_or_else(String::new, |input| doc.input_value(input).to_owned())
}

/// 返回查询是否因此改变。
fn sync_search(
	doc: &mut Document,
	menu: &Rc<Menu>,
	level: &Rc<Level>,
	spec: Option<MenuSearch>,
) -> bool {
	let existing = level.state.borrow().search.as_ref().map(|s| (s.band, s.input));
	let Some(spec) = spec else {
		if let Some((band, _)) = existing {
			level.state.borrow_mut().search = None;
			doc.remove(band);
		}
		return false;
	};
	let (changed, band, input) = match existing {
		Some((band, input)) => {
			let value = spec.value.as_deref().filter(|&v| doc.input_value(input) != v);
			if let Some(value) = value {
				doc.set_input_value(input, value);
			}
			(value.is_some(), band, input)
		},
		None => {
			let (band, input) = build_search(doc, menu, level);
			let value = spec.value.as_deref().unwrap_or(&spec.default_value);
			doc.set_input_value(input, value);
			(!value.is_empty(), band, input)
		},
	};
	doc.set_attr(input, "placeholder", spec.placeholder.clone());
	doc.set_attr(input, "aria-label", spec.placeholder.clone());
	level.state.borrow_mut().search = Some(Search { band, input, spec });
	changed
}

fn build_search(doc: &mut Document, menu: &Rc<Menu>, level: &Rc<Level>) -> (NodeId, NodeId) {
	let band = doc.create(Tag::Div);
	doc.add_class(band, "zx-menu-search");
	doc.insert_before(level.panel, band, Some(level.body));
	let field = element(doc, band, Tag::Div, "zx-menu-search-field");
	let icon = element(doc, field, Tag::Span, "zx-menu-search-icon");
	Glyph::Search.mount(doc, icon);
	let input = element(doc, field, Tag::Input, "zx-menu-search-input");
	doc.set_attr(input, "role", "searchbox");
	doc.set_attr(input, "autocomplete", "off");
	doc.set_attr(input, "autocorrect", "off");
	doc.set_attr(input, "spellcheck", "false");

	let (this, weak) = (menu.clone(), Rc::downgrade(level));
	doc.on(input, EventKind::Input, move |doc, _| {
		if !composing(doc, input)
			&& let Some(level) = weak.upgrade()
		{
			query_changed(doc, &this, &level);
		}
	});
	let weak = Rc::downgrade(level);
	// 焦点在框内时没有任何行高亮,回车选不中没走到过的行。
	doc.on(input, EventKind::FocusIn, move |doc, _| {
		if let Some(level) = weak.upgrade() {
			level.highlight.clear(doc);
		}
	});
	// 整条带子都是输入框的热区。
	doc.on(band, EventKind::PointerDown, move |doc, ev| {
		if ev.target != input {
			ev.prevent();
			doc.focus(input);
		}
	});
	(band, input)
}

/// 输入法还在组字:框里的内容不算数,不过滤。上屏时会再来一次 `input`。
pub(crate) fn composing(doc: &Document, input: NodeId) -> bool {
	doc.node(input).input().preedit().is_some()
}

fn query_changed(doc: &mut Document, menu: &Rc<Menu>, level: &Rc<Level>) {
	let found = level
		.state
		.borrow()
		.search
		.as_ref()
		.map(|s| (s.input, s.spec.on_value_change.clone()));
	let Some((input, on_change)) = found else {
		return;
	};
	if let Some(on_change) = on_change {
		let value = doc.input_value(input).to_owned();
		on_change(doc, &value);
	}
	if doc.contains(level.panel) {
		render_level(doc, menu, level);
	}
}

/// 清掉查询(打开和关闭时)。
fn clear_query(doc: &mut Document, menu: &Rc<Menu>, level: &Rc<Level>) {
	let input = level
		.state
		.borrow()
		.search
		.as_ref()
		.filter(|s| s.spec.clear_on_close)
		.map(|s| s.input);
	if let Some(input) = input
		&& !doc.input_value(input).is_empty()
	{
		doc.set_input_value(input, "");
		query_changed(doc, menu, level);
	}
}

fn reconcile(doc: &mut Document, menu: &Rc<Menu>, level: &Rc<Level>, entries: Vec<Entry>) {
	let old = std::mem::take(&mut level.state.borrow_mut().rows);
	let mut old_groups = std::mem::take(&mut level.state.borrow_mut().groups).into_iter();
	let mut groups = Vec::new();
	let mut container = level.rows;
	let mut order = Vec::with_capacity(entries.len());
	let focused = doc.focused();
	let had_focus = old.iter().any(|row| Some(row.node) == focused);
	let before: Vec<NodeId> = old.iter().map(|row| row.node).collect();

	// 无结果时面板保持上一次有结果时的高度。
	if entries.iter().any(|e| matches!(e, Entry::Empty(_))) {
		let height = doc.box_size(level.list).h;
		if height > 0.0 && old.iter().any(|row| row.item.is_some()) {
			doc.style(level.list).var("--zx-menu-keep", &format!("{height}px"));
		}
	} else {
		doc.style(level.list).clear_var("--zx-menu-keep");
	}

	let mut kept: HashMap<RowKey, Row> = HashMap::with_capacity(old.len());
	for row in old {
		if let Some(duplicate) = kept.insert(row.key.clone(), row) {
			remove_row(doc, level, duplicate);
		}
	}
	let mut separators = 0;
	let mut next = Vec::with_capacity(entries.len());
	for entry in entries {
		let row = match entry {
			Entry::Item(spec) => {
				let key = RowKey::Item(spec.key().to_owned());
				let existing = kept.remove(&key);
				item_row(doc, menu, level, key, existing, *spec, None)
			},
			Entry::Sub(sub) => {
				let key = RowKey::Sub(sub.trigger.item.key().to_owned());
				let existing = kept.remove(&key);
				let spec = sub.trigger.item.clone();
				item_row(doc, menu, level, key, existing, spec, Some(*sub))
			},
			Entry::Label(text) => {
				let key = RowKey::Label(text.clone());
				let existing = kept.remove(&key);
				text_row(doc, level, key, existing, "zx-menu-label", &text)
			},
			Entry::Separator => {
				separators += 1;
				let key = RowKey::Separator(separators);
				let existing = kept.remove(&key);
				let row = text_row(doc, level, key, existing, "zx-menu-separator", "");
				doc.set_attr(row.node, "role", "separator");
				row
			},
			Entry::Empty(text) => {
				let existing = kept.remove(&RowKey::Empty);
				let row = text_row(doc, level, RowKey::Empty, existing, "zx-menu-empty", &text);
				doc.set_attr(row.node, "role", "status");
				doc.set_attr(row.node, "aria-live", "polite");
				row
			},
			Entry::Search(_) => continue,
			Entry::GroupStart => {
				let group = old_groups.next().unwrap_or_else(|| {
					let group = element(doc, level.rows, Tag::Div, "zx-menu-group");
					doc.set_attr(group, "role", "group");
					group
				});
				doc.remove_attr(group, "aria-labelledby");
				groups.push(group);
				order.push((level.rows, group));
				container = group;
				continue;
			},
			Entry::GroupEnd => {
				container = level.rows;
				continue;
			},
		};
		if container != level.rows && matches!(row.key, RowKey::Label(_)) {
			if !has_attr(doc, row.node, "id") {
				let id = next_id(doc);
				doc.set_attr(row.node, "id", format!("zx-menu-label-{id}"));
			}
			if let Some(id) = doc.attr(row.node, "id").and_then(|v| v.text().map(|t| t.into_owned())) {
				doc.set_attr(container, "aria-labelledby", id);
			}
		}
		order.push((container, row.node));
		next.push(row);
	}
	for (_, row) in kept {
		remove_row(doc, level, row);
	}
	// 每个容器各自从头排;排好的在前,同一容器的下一个放在游标处。
	let mut cursors: HashMap<NodeId, usize> = HashMap::new();
	for (parent, node) in order {
		let cursor = cursors.entry(parent).or_default();
		let at = doc.children(parent).get(*cursor).copied();
		if at != Some(node) {
			doc.insert_before(parent, node, at);
		}
		*cursor += 1;
	}
	for group in old_groups {
		doc.remove(group);
	}
	level.state.borrow_mut().groups = groups;

	let nodes: Vec<NodeId> = next.iter().map(|row| row.node).collect();
	let checked = next
		.iter()
		.find(|row| row.item.as_ref().is_some_and(|i| i.spec.checked == Some(true)))
		.map(|row| row.node);
	level.state.borrow_mut().rows = next;

	if level.highlight.active().is_some_and(|n| !nodes.contains(&n)) {
		level.highlight.clear(doc);
	}
	match &level.marks {
		Marks::Single(indicator) => indicator.select(doc, checked),
		Marks::Multiple(merge) => {
			let state = level.state.borrow();
			for row in &state.rows {
				if row.item.as_ref().is_some_and(|i| i.spec.checked == Some(true)) {
					doc.set_attr(row.node, "data-selected", true);
				} else {
					doc.remove_attr(row.node, "data-selected");
				}
			}
			drop(state);
			merge.update(doc, &nodes);
		},
	}
	// 增删或换序是布局变化:高亮与背景直接到位。
	if before != nodes {
		refresh_marks(doc, level);
	}
	if had_focus && focused.is_some_and(|f| !doc.contains(f)) {
		let target = level.state.borrow().search.as_ref().map_or(level.panel, |s| s.input);
		doc.focus(target);
	}
	if level.ring.is_some() && !menu.popup {
		rove(doc, level);
	}
	sync_children(doc, menu, level);
}

fn refresh_marks(doc: &mut Document, level: &Level) {
	level.highlight.refresh(doc);
	match &level.marks {
		Marks::Single(indicator) => indicator.refresh(doc),
		Marks::Multiple(merge) => merge.refresh(doc),
	}
}

/// 打开着的子菜单跟着重新渲染;受控的子菜单对齐到使用者给的值。
fn sync_children(doc: &mut Document, menu: &Rc<Menu>, level: &Rc<Level>) {
	let child = level
		.state
		.borrow()
		.child
		.as_ref()
		.map(|c| (c.row, c.level.clone()));
	if let Some((row, child)) = child {
		match sub_of(level, row) {
			Some(sub) if sub.open != Some(false) && !sub.trigger.item.disabled => {
				*child.render.borrow_mut() = sub.content.render.clone();
				render_level(doc, menu, &child);
			},
			_ => close_child(doc, level),
		}
	}
	if menu.popup && !menu.state.borrow().open {
		return;
	}
	let wanted = level.state.borrow().rows.iter().find_map(|row| {
		let sub = row.item.as_ref()?.sub.as_ref()?;
		(sub.spec.open == Some(true)).then_some(row.node)
	});
	if let Some(row) = wanted {
		open_child(doc, menu, level, row, false);
	}
}

fn text_row(
	doc: &mut Document,
	level: &Level,
	key: RowKey,
	existing: Option<Row>,
	class: &str,
	text: &str,
) -> Row {
	let node = existing.map_or_else(
		|| element(doc, level.rows, Tag::Div, class),
		|row| row.node,
	);
	if !text.is_empty() {
		doc.set_text(node, text);
	}
	Row { key, node, item: None }
}

fn item_row(
	doc: &mut Document,
	menu: &Rc<Menu>,
	level: &Rc<Level>,
	key: RowKey,
	existing: Option<Row>,
	spec: MenuItem,
	sub: Option<MenuSub>,
) -> Row {
	let (node, old) = match existing {
		Some(row) => (row.node, row.item),
		None => {
			let node = element(doc, level.rows, Tag::Div, "zx-menu-item");
			doc.set_attr(node, "tabindex", "-1");
			let id = next_id(doc);
			doc.set_attr(node, "id", format!("zx-menu-row-{id}"));
			let (this, weak) = (menu.clone(), Rc::downgrade(level));
			doc.on(node, EventKind::Click, move |doc, ev| {
				if let Some(level) = weak.upgrade() {
					this.clicked(doc, &level, node, ev);
				}
			});
			level.highlight.add(doc, node);
			(node, None)
		},
	};
	let same_shape = old.as_ref().is_some_and(|old| {
		spec.content.is_none()
			&& old.spec.content.is_none()
			&& old.spec.trailing.is_some() == spec.trailing.is_some()
			&& old.spec.icon == spec.icon
			&& old.spec.checked.is_some() == spec.checked.is_some()
			&& old.spec.shortcut == spec.shortcut
			&& old.spec.leading.is_some() == spec.leading.is_some()
	});
	let sub_level = old
		.as_ref()
		.and_then(|old| old.sub.as_ref())
		.and_then(|sub| sub.level.clone());
	let text = match old {
		Some(old) if same_shape => old.text,
		_ => {
			for child in doc.children(node).to_vec() {
				doc.remove(child);
			}
			build_item(doc, node, &spec, sub.is_some())
		},
	};

	doc.set_attr(node, "aria-label", spec.label.clone());
	let traits = menu.traits.get();
	if traits.listbox {
		doc.set_attr(node, "role", "option");
		let selected = spec.checked == Some(true);
		doc.set_attr(node, "aria-selected", if selected { "true" } else { "false" });
	} else {
		let role = match spec.checked {
			Some(_) if level.multiple => "menuitemcheckbox",
			Some(_) => "menuitemradio",
			None => "menuitem",
		};
		doc.set_attr(node, "role", role);
		match spec.checked {
			Some(checked) => {
				doc.set_attr(node, "aria-checked", if checked { "true" } else { "false" });
			},
			None => doc.remove_attr(node, "aria-checked"),
		}
	}
	set_flag(doc, node, "data-checked", spec.checked == Some(true));
	set_flag(doc, node, "data-destructive", spec.destructive);
	set_flag(doc, node, "data-disabled", spec.disabled);
	if spec.disabled {
		doc.set_attr(node, "aria-disabled", "true");
	} else {
		doc.remove_attr(node, "aria-disabled");
	}
	if let Some((label, sizer)) = text {
		doc.set_text(label, &spec.label);
		doc.set_text(sizer, &spec.label);
	}
	if sub.is_some() {
		doc.set_attr(node, "aria-haspopup", "menu");
		if !has_attr(doc, node, "aria-expanded") {
			doc.set_attr(node, "aria-expanded", "false");
		}
	}
	let sub = sub.map(|spec| SubRow { spec, level: sub_level });
	Row { key, node, item: Some(Item { spec, text, sub }) }
}

fn set_flag(doc: &mut Document, node: NodeId, name: &str, on: bool) {
	if on {
		doc.set_attr(node, name, true);
	} else {
		doc.remove_attr(node, name);
	}
}

/// 按行的组成建内容,返回标签和占宽副本(自定义内容的行没有)。
fn build_item(
	doc: &mut Document,
	node: NodeId,
	spec: &MenuItem,
	sub: bool,
) -> Option<(NodeId, NodeId)> {
	if let Some(leading) = &spec.leading {
		let slot = element(doc, node, Tag::Span, "zx-menu-leading");
		leading(doc, slot);
	}
	if let Some(icon) = spec.icon {
		let slot = element(doc, node, Tag::Span, "zx-menu-icon");
		doc.set_attr(slot, "aria-hidden", "true");
		IconHandle::mount(icon, doc, slot);
	}
	let parts = if let Some(content) = &spec.content {
		let slot = element(doc, node, Tag::Span, "zx-menu-content");
		content(doc, slot);
		None
	} else {
		let text = element(doc, node, Tag::Span, "zx-menu-text");
		let label = element(doc, text, Tag::Span, "zx-menu-label-text");
		// 选中时变粗,这份不可见的粗体副本先把宽度占住。
		let sizer = element(doc, text, Tag::Span, "zx-menu-sizer");
		doc.set_attr(sizer, "aria-hidden", "true");
		Some((label, sizer))
	};
	if spec.checked.is_some() {
		let svg = element(doc, node, Tag::Svg, "zx-menu-check");
		doc.set_attr(svg, "viewBox", "0 0 24 24");
		doc.set_attr(svg, "aria-hidden", "true");
		let path = doc.create(Tag::SvgElement(SvgElement::Path));
		doc.set_attr(path, "d", "M4 12L9 17L20 6");
		doc.set_attr(path, "pathLength", "1");
		doc.append(svg, path);
	}
	if let Some(keys) = &spec.shortcut {
		let slot = element(doc, node, Tag::Span, "zx-menu-shortcut");
		doc.set_attr(slot, "aria-hidden", "true");
		KbdGroup::new(keys.clone()).mount(doc, slot);
	}
	if sub {
		let arrow = element(doc, node, Tag::Span, "zx-menu-arrow");
		doc.set_attr(arrow, "aria-hidden", "true");
		Glyph::ChevronRight.mount(doc, arrow);
	}
	if let Some(trailing) = &spec.trailing {
		let slot = element(doc, node, Tag::Span, "zx-menu-trailing");
		trailing(doc, slot);
	}
	parts
}

fn remove_row(doc: &mut Document, level: &Level, row: Row) {
	if level.state.borrow().child.as_ref().is_some_and(|c| c.row == row.node) {
		close_child(doc, level);
	}
	if let Some(sub) = row.item.and_then(|i| i.sub).and_then(|s| s.level) {
		doc.hide_top_layer(sub.panel);
		doc.remove(sub.panel);
	}
	doc.remove(row.node);
}

fn sub_of(level: &Level, row: NodeId) -> Option<MenuSub> {
	level
		.state
		.borrow()
		.rows
		.iter()
		.find(|r| r.node == row)
		.and_then(|r| r.item.as_ref()?.sub.as_ref())
		.map(|sub| sub.spec.clone())
}

/// 可用的行,按显示顺序。
fn enabled(level: &Level) -> Vec<NodeId> {
	level
		.state
		.borrow()
		.rows
		.iter()
		.filter(|row| row.item.as_ref().is_some_and(|i| !i.spec.disabled))
		.map(|row| row.node)
		.collect()
}

/// `node` 所在的可用行。
fn row_of(doc: &Document, level: &Level, node: NodeId) -> Option<NodeId> {
	let state = level.state.borrow();
	doc.inclusive_ancestors(node)
		.take_while(|&n| n != level.rows)
		.find(|&n| {
			state
				.rows
				.iter()
				.any(|row| row.node == n && row.item.as_ref().is_some_and(|i| !i.spec.disabled))
		})
}

fn focused_row(doc: &Document, level: &Level) -> Option<NodeId> {
	doc.focused().and_then(|f| row_of(doc, level, f))
}

/// 键盘操作的当前行。
fn current(doc: &Document, level: &Level) -> Option<NodeId> {
	level
		.highlight
		.active()
		.and_then(|n| row_of(doc, level, n))
		.or_else(|| focused_row(doc, level))
}

/* ---------------------------------------------------------------------------
 * 开合
 * ------------------------------------------------------------------------- */

impl Menu {
	fn root_level(&self) -> Option<Rc<Level>> {
		self.level.borrow().clone()
	}

	/// 打开着的各层,根在前。
	fn chain(&self) -> Vec<Rc<Level>> {
		let mut chain = Vec::new();
		let mut next = self.root_level();
		while let Some(level) = next {
			next = level.state.borrow().child.as_ref().map(|c| c.level.clone());
			chain.push(level);
		}
		chain
	}

	fn level_at(&self, doc: &Document, node: NodeId) -> Option<Rc<Level>> {
		self.chain().into_iter().rev().find(|l| inside(doc, l.panel, node))
	}

	fn row_at(&self, doc: &Document, point: gfx::Vec2) -> Option<(Rc<Level>, NodeId)> {
		let hit = doc.hit_test(point.x, point.y)?;
		let level = self.level_at(doc, hit)?;
		let row = row_of(doc, &level, hit)?;
		Some((level, row))
	}

	fn rerender(self: &Rc<Self>, doc: &mut Document) {
		// 关着的弹层下次打开时重新渲染;退场中的内容保持原样。
		if self.popup && !self.state.borrow().open {
			return;
		}
		if let Some(level) = self.root_level()
			&& doc.contains(level.panel)
		{
			render_level(doc, self, &level);
		}
	}

	fn request_open(self: &Rc<Self>, doc: &mut Document, by: OpenBy) {
		let (open, preview, controlled, on_change) = {
			let state = self.state.borrow();
			if state.disabled || state.options.is_some_and(|o| o.disabled) {
				return;
			}
			(state.open, state.preview, state.controlled, state.on_open_change.clone())
		};
		if open {
			// 点击把悬停预览固定成普通打开。
			if preview && by != OpenBy::Hover {
				self.apply_open(doc, by);
			}
			return;
		}
		if controlled {
			self.state.borrow_mut().pending_open = Some(by);
		} else {
			self.apply_open(doc, by);
		}
		if let Some(on_change) = on_change {
			on_change(doc, true);
		}
	}

	/// 弹层里键盘操作时把焦点环摆到 `row`。
	fn ring(self: &Rc<Self>, doc: &mut Document, level: &Rc<Level>, row: Option<NodeId>) {
		let weak = Rc::downgrade(level);
		let visible = self.state.borrow().keyboard;
		doc.after_layout(level.panel, move |doc| {
			if let Some(level) = weak.upgrade() {
				place_ring(doc, &level, row.filter(|&row| visible && doc.contains(row)));
			}
		});
	}

	fn cancel_ack(&self, doc: &mut Document) {
		let ack = self.state.borrow_mut().ack.take();
		if let Some(timer) = ack {
			doc.cancel_timer_for(self.root, timer);
		}
	}

	/// 选中引起的关闭:按组件要求停一会儿,期间再选重新计时。
	fn select_close(self: &Rc<Self>, doc: &mut Document) {
		self.cancel_ack(doc);
		let delay = self.traits.get().close_delay;
		if delay <= 0.0 {
			self.request_close(doc, CloseBy::Select);
			return;
		}
		let this = self.clone();
		let timer = doc.after_for(self.root, delay, move |doc| {
			this.state.borrow_mut().ack = None;
			this.request_close(doc, CloseBy::Select);
		});
		self.state.borrow_mut().ack = Some(timer);
	}

	fn request_close(self: &Rc<Self>, doc: &mut Document, by: CloseBy) {
		self.cancel_ack(doc);
		let (open, controlled, on_change) = {
			let state = self.state.borrow();
			(state.open, state.controlled, state.on_open_change.clone())
		};
		if !open {
			return;
		}
		if controlled {
			self.state.borrow_mut().pending_close = Some(by);
		} else {
			self.apply_close(doc, by);
		}
		if let Some(on_change) = on_change {
			on_change(doc, false);
		}
	}

	fn apply_open(self: &Rc<Self>, doc: &mut Document, by: OpenBy) {
		let Some(level) = self.root_level() else {
			self.state.borrow_mut().pending_open = Some(by);
			return;
		};
		let (trigger, open, preview, width) = {
			let state = self.state.borrow();
			(state.trigger, state.open, state.preview, state.placing.width)
		};
		if open {
			if preview && by != OpenBy::Hover {
				self.state.borrow_mut().preview = false;
				self.show_shield(doc);
				// 遮挡层要在面板下面,面板重新排到它上面。
				doc.hide_top_layer(level.panel);
				doc.show_top_layer(level.panel, LayerTier::Menu, InputTrap::None);
				self.place(doc);
				self.focus_on_open(doc, &level, by);
			}
			return;
		}
		{
			let mut state = self.state.borrow_mut();
			state.open = true;
			state.preview = by == OpenBy::Hover;
			state.opened_at = doc.now;
			state.typeahead = Typeahead::default();
			state.left_from = None;
			state.landed = false;
			state.keyboard = trigger.is_some_and(|t| {
				doc.node(t).element_state.contains(ElementState::FOCUS_VISIBLE)
			});
		}
		self.cancel_ack(doc);
		presence::cancel(doc, level.panel);
		doc.remove_attr(level.panel, "inert");
		level.highlight.set_held(false);
		level.highlight.clear(doc);
		clear_query(doc, self, &level);
		render_level(doc, self, &level);

		let anchor = match self.state.borrow().anchor {
			Some(Anchor::Node(node)) => Some(node),
			_ => trigger,
		};
		let substrate = anchor.unwrap_or(self.root);
		theme::popup_surface(doc, level.panel, substrate);
		if !self.traits.get().fit_anchor {
			let width = width.unwrap_or_else(|| {
				trigger.map_or(PANEL_WIDTH, |t| doc.box_size(t).w.max(PANEL_WIDTH))
			});
			doc.style(level.panel).set(Property::Width, width);
		}
		doc.set_attr(level.panel, "data-state", "open");
		if !matches!(by, OpenBy::Hover | OpenBy::Quiet) {
			self.show_shield(doc);
		}
		doc.show_top_layer(level.panel, LayerTier::Menu, InputTrap::None);
		doc.set_layer_return_focus(level.panel, None);
		presence::show(doc, level.panel);
		self.place(doc);
		ensure_side(doc, level.panel);
		doc.set_scroll(level.list, 0.0, 0.0);
		refresh_marks(doc, &level);

		if let Some(trigger) = trigger {
			if !has_attr(doc, trigger, "id") {
				let id = next_id(doc);
				doc.set_attr(trigger, "id", format!("zx-menu-trigger-{id}"));
			}
			let id = doc.attr(trigger, "id").and_then(|v| v.text().map(|t| t.into_owned()));
			if let Some(id) = id {
				doc.set_attr(level.panel, "aria-labelledby", id);
			}
			let panel = doc.attr(level.panel, "id").and_then(|v| v.text().map(|t| t.into_owned()));
			if let Some(panel) = panel {
				doc.set_attr(trigger, "aria-controls", panel);
			}
			doc.set_attr(trigger, "aria-expanded", "true");
		}
		if !matches!(by, OpenBy::Hover | OpenBy::Quiet) {
			self.focus_on_open(doc, &level, by);
		}

		open_default_child(doc, self, &level);
		sync_children(doc, self, &level);
	}

	/// 遮挡层挖掉锚点所在的矩形。
	fn cut_shield(&self, doc: &mut Document) {
		if !self.traits.get().shield_hole {
			return;
		}
		let Some(shield) = self.shield else {
			return;
		};
		let Some(Anchor::Node(node)) = self.state.borrow().anchor else {
			return;
		};
		let r = doc.rect(node).raw();
		let (left, top, right, bottom) = (r.x, r.y, r.x + r.w, r.y + r.h);
		doc.style(shield).text(
			Property::ClipPath,
			&format!(
				"polygon(evenodd, 0 0, 100% 0, 100% 100%, 0 100%, 0 0, {left}px {top}px, {left}px \
				 {bottom}px, {right}px {bottom}px, {right}px {top}px, {left}px {top}px)"
			),
		);
	}

	fn show_shield(&self, doc: &mut Document) {
		if self.state.borrow().shieldless {
			return;
		}
		if let Some(shield) = self.shield {
			doc.remove_attr(shield, "hidden");
			doc.show_top_layer(shield, LayerTier::Menu, InputTrap::None);
		}
	}

	fn focus_on_open(&self, doc: &mut Document, level: &Level, by: OpenBy) {
		let input = level
			.state
			.borrow()
			.search
			.as_ref()
			.filter(|s| s.spec.auto_focus)
			.map(|s| s.input);
		if let Some(input) = input {
			level.highlight.clear(doc);
			doc.focus(input);
			return;
		}
		let rows = enabled(level);
		if self.traits.get().initial == Initial::None {
			level.highlight.clear(doc);
			return;
		}
		let checked = (self.traits.get().initial == Initial::Checked)
			.then(|| {
				level
					.state
					.borrow()
					.rows
					.iter()
					.find(|r| r.item.as_ref().is_some_and(|i| i.spec.checked == Some(true)))
					.map(|r| r.node)
					.filter(|node| rows.contains(node))
			})
			.flatten();
		let row = if by == OpenBy::Last { rows.last() } else { rows.first() };
		match checked.or(row.copied()) {
			Some(row) => {
				self.focus_row(doc, level, row);
				if by == OpenBy::Last || checked.is_some() {
					doc.scroll_into_view_within(row, level.list, ScrollBlock::Nearest);
				}
			},
			None if self.focus.get() == FocusMode::Roving => doc.focus(level.panel),
			None => {},
		}
	}

	fn apply_close(self: &Rc<Self>, doc: &mut Document, by: CloseBy) {
		let Some(level) = self.root_level() else {
			return;
		};
		self.cancel_ack(doc);
		let (trigger, return_focus, was_preview, timers) = {
			let mut state = self.state.borrow_mut();
			if !state.open {
				return;
			}
			state.open = false;
			state.press = None;
			state.armed = None;
			let preview = std::mem::replace(&mut state.preview, false);
			let timers = [state.hover_open.take(), state.leaving.take()];
			(state.trigger, state.return_focus, preview, timers)
		};
		if let Some(trigger) = trigger {
			for timer in timers.into_iter().flatten() {
				doc.cancel_timer_for(trigger, timer);
			}
		}
		let focus_inside = doc.focused().is_some_and(|f| {
			self.chain().iter().any(|l| inside(doc, l.panel, f))
		});
		cancel_rest(doc, &level);
		close_child(doc, &level);
		// 整棵菜单一起关:高亮留在原处随面板淡出。
		level.highlight.set_held(true);
		if let Some(shield) = self.shield {
			doc.hide_top_layer(shield);
			doc.set_attr(shield, "hidden", true);
		}
		match by {
			CloseBy::Outside => {
				if focus_inside {
					doc.blur();
				}
			},
			_ if was_preview && !focus_inside => {},
			CloseBy::Code | CloseBy::Hover if !focus_inside => {},
			_ => {
				if let Some(target) = return_focus.filter(|&n| doc.is_attached(n)).or(trigger) {
					doc.focus(target);
				}
			},
		}
		doc.retire_top_layer(level.panel);
		doc.set_attr(level.panel, "data-state", "closed");
		// 退场中的面板不再收指针和焦点,否则指针一动,焦点就被抢回即将隐藏的行上。
		doc.set_attr(level.panel, "inert", true);
		let (this, weak) = (self.clone(), Rc::downgrade(&level));
		let panel = level.panel;
		presence::exit(doc, panel, move |doc| {
			doc.hide_top_layer(panel);
			doc.set_attr(panel, "hidden", true);
			if let Some(level) = weak.upgrade() {
				clear_query(doc, &this, &level);
			}
		});
		if let Some(trigger) = trigger {
			doc.set_attr(trigger, "aria-expanded", "false");
			doc.remove_attr(trigger, "aria-controls");
		}
		if let FocusMode::Virtual(input) = self.focus.get() {
			doc.remove_attr(input, "aria-activedescendant");
		}
	}

	/// 焦点移到菜单和 trigger 之外就关闭。
	fn focus_left(self: &Rc<Self>, doc: &mut Document) {
		let state = self.state.borrow();
		if !state.open || state.preview {
			return;
		}
		drop(state);
		if doc.focused().is_some_and(|f| !inside(doc, self.root, f)) {
			self.request_close(doc, CloseBy::Outside);
		}
	}

	/// 按锚点摆弹层。
	fn place(&self, doc: &mut Document) {
		let Some(level) = self.root_level() else {
			return;
		};
		let (open, trigger, anchor, placing) = {
			let state = self.state.borrow();
			(state.open, state.trigger, state.anchor, state.placing)
		};
		if !open {
			return;
		}
		let Some(anchor) = anchor.or(trigger.map(Anchor::Node)) else {
			return;
		};
		if self.traits.get().fit_anchor
			&& let Anchor::Node(node) = anchor
		{
			let min = doc.box_size(node).w;
			doc.style(level.panel)
				.set(Property::MinWidth, min)
				.text(Property::Width, "max-content");
		}
		// 读一次矩形让面板先排版,量到它的高度。
		doc.rect(level.panel);
		let side = placing.side.engine();
		let anchor = match anchor {
			Anchor::Node(node) => {
				let (a, p) = (doc.box_size(node), doc.box_size(level.panel));
				let rtl = is_rtl(doc, node);
				let shift = |free: f32, align: MenuAlign| match align {
					MenuAlign::Start => 0.0,
					MenuAlign::Center => free / 2.0,
					MenuAlign::End => free,
				};
				let offset = if side.is_horizontal() {
					gfx::Vec2::new(0.0, shift(a.h - p.h, placing.align) + placing.align_offset)
				} else {
					// 阅读方向从右到左时,start 对齐右边。
					let align = match (rtl, placing.align) {
						(true, MenuAlign::Start) => MenuAlign::End,
						(true, MenuAlign::End) => MenuAlign::Start,
						(_, align) => align,
					};
					let extra = if rtl { -placing.align_offset } else { placing.align_offset };
					gfx::Vec2::new(shift(a.w - p.w, align) + extra, 0.0)
				};
				if offset == gfx::Vec2::ZERO {
					Anchor::Node(node)
				} else {
					let rect = PxRect::<LocalPx>::new(gfx::Rect::new(0.0, 0.0, a.w, a.h));
					Anchor::Local { node, rect, offset }
				}
			},
			// 点锚在从右到左时向指针左侧展开。
			Anchor::Point(point)
				if placing.align == MenuAlign::Start
					&& !side.is_horizontal()
					&& is_rtl(doc, self.root) =>
			{
				Anchor::Point(point - gfx::Vec2::new(doc.box_size(level.panel).w, 0.0))
			},
			other => other,
		};
		doc.observe_layer_anchor(level.panel, mark_side);
		let placement = AnchorPlacement {
			anchor,
			prefer: side,
			gap: placing.side_offset,
			margin: placing.collision_padding,
		};
		let sizing = if self.traits.get().pinned {
			AnchorSizing::Fixed(Overflow::Prefer)
		} else {
			AnchorSizing::Fit
		};
		doc.set_layer_anchor_sizing(level.panel, Some(placement), sizing);
		self.cut_shield(doc);
	}

	/// `Escape` 与框架的关闭请求:每次只关一层。
	fn escape(self: &Rc<Self>, doc: &mut Document, level: &Rc<Level>) {
		match level.parent.as_ref().and_then(Weak::upgrade) {
			Some(parent) => self.leave_child(doc, &parent),
			None => self.request_close(doc, CloseBy::Escape),
		}
	}

	/// 键盘关掉子菜单:焦点与高亮回到触发行。
	fn leave_child(&self, doc: &mut Document, parent: &Rc<Level>) {
		let row = parent.state.borrow().child.as_ref().map(|c| c.row);
		if let Some(row) = row {
			request_close_child(doc, parent);
			if parent.state.borrow().child.is_none() {
				self.focus_row(doc, parent, row);
			}
		}
	}

	fn focus_row(&self, doc: &mut Document, level: &Level, row: NodeId) {
		match self.focus.get() {
			FocusMode::Roving => doc.focus(row),
			FocusMode::Virtual(input) => {
				if let Some(id) = doc.attr(row, "id").and_then(|v| v.text().map(|t| t.into_owned())) {
					doc.set_attr(input, "aria-activedescendant", id);
				}
			},
		}
		level.highlight.set_active(doc, Some(row));
	}

	/// 键盘移动到 `row`。
	fn move_to(&self, doc: &mut Document, level: &Level, row: NodeId) {
		if level.state.borrow().child.as_ref().is_some_and(|c| c.row != row) {
			close_child(doc, level);
		}
		self.focus_row(doc, level, row);
		doc.scroll_into_view_within(row, level.list, ScrollBlock::Nearest);
	}

	/// 指针换了行之后:焦点跟过去,子菜单触发行开始计时。
	fn settle(self: &Rc<Self>, doc: &mut Document, level: &Rc<Level>) {
		// 子菜单开着时父菜单的高亮锁在触发行上,由安全区决定何时换行。
		if level.state.borrow().child.is_some() {
			cancel_rest(doc, level);
			return;
		}
		// 退场中的面板设了 `inert`,随之而来的 PointerLeave 不能把焦点拉回里面。
		if doc.attr(level.panel, "inert").is_some() {
			return;
		}
		let preview = self.state.borrow().preview;
		let Some(row) = level.highlight.active() else {
			cancel_rest(doc, level);
			if self.popup && !preview && focused_row(doc, level).is_some() {
				doc.focus(level.panel);
			}
			return;
		};
		if self.popup && !preview && doc.focused() != Some(row) {
			if self.focus.get() == FocusMode::Roving {
				doc.focus(row);
			}
			// 重新按指针点亮:焦点事件不能把高亮变成键盘点亮的。
			level.highlight.hover(doc, Some(row));
		}
		cancel_rest(doc, level);
		if sub_of(level, row).is_some() {
			let (this, weak) = (self.clone(), Rc::downgrade(level));
			let timer = doc.after_for(row, SUB_DELAY_MS, move |doc| {
				if let Some(level) = weak.upgrade() {
					level.state.borrow_mut().resting = None;
					open_child(doc, &this, &level, row, false);
				}
			});
			level.state.borrow_mut().resting = Some((row, timer));
		}
	}

	fn clicked(self: &Rc<Self>, doc: &mut Document, level: &Rc<Level>, row: NodeId, ev: &Event) {
		let in_leading = doc
			.inclusive_ancestors(ev.target)
			.take_while(|&n| n != row)
			.any(|n| doc.node(n).has_class("zx-menu-leading".into()));
		if in_leading {
			return;
		}
		let state = self.state.borrow();
		if ev.clicks > 0 && state.preview && doc.now - state.opened_at < PREVIEW_GUARD_MS {
			return;
		}
		drop(state);
		self.activate(doc, level, row, false);
	}

	fn activate(self: &Rc<Self>, doc: &mut Document, level: &Rc<Level>, row: NodeId, by_key: bool) {
		let found = level
			.state
			.borrow()
			.rows
			.iter()
			.find(|r| r.node == row)
			.and_then(|r| r.item.as_ref())
			.map(|item| {
				let spec = &item.spec;
				let close = spec
					.close_on_click
					.unwrap_or(!(level.multiple && spec.checked.is_some()));
				(spec.disabled, item.sub.is_some(), spec.on_select.clone(), close)
			});
		let Some((disabled, sub, on_select, close)) = found else {
			return;
		};
		if disabled {
			return;
		}
		if sub {
			open_child(doc, self, level, row, by_key);
			return;
		}
		if let Some(on_select) = on_select {
			on_select(doc);
		}
		if !doc.contains(self.root) {
			return;
		}
		self.rerender(doc);
		if !close {
			return;
		}
		if self.popup {
			self.select_close(doc);
		} else if let Some(parent) = level.parent.as_ref().and_then(Weak::upgrade) {
			// 常驻面板的子菜单:选完收起。
			self.leave_child(doc, &parent);
		}
	}
}

/// `data-side` 按翻转后实际落在的一侧写。
pub(crate) fn mark_side(doc: &mut Document, surface: NodeId, geometry: AnchorGeometry) {
	let side = match geometry.side {
		Side::Above => "top",
		Side::Below => "bottom",
		Side::Left => "left",
		Side::Right => "right",
	};
	doc.set_attr(surface, "data-side", side);
}

/// 进场起点取决于实际侧,而它排版后才知道:翻转了就让面板重新进一次场。
pub(crate) fn ensure_side(doc: &mut Document, panel: NodeId) {
	let read = |doc: &Document| {
		doc.attr(panel, "data-side")
			.and_then(|v| v.text().map(|t| t.into_owned()))
	};
	let before = read(doc);
	doc.rect(panel);
	if read(doc) != before {
		doc.set_attr(panel, "hidden", true);
		doc.rect(panel);
		doc.remove_attr(panel, "hidden");
		doc.rect(panel);
	}
}

/* ---------------------------------------------------------------------------
 * 子菜单
 * ------------------------------------------------------------------------- */

/// 请求打开 `row` 的子菜单;受控的子菜单只通知使用者。
fn open_child(
	doc: &mut Document,
	menu: &Rc<Menu>,
	level: &Rc<Level>,
	row: NodeId,
	focus: bool,
) {
	let open = level
		.state
		.borrow()
		.child
		.as_ref()
		.filter(|c| c.row == row)
		.map(|c| c.level.clone());
	if let Some(child) = open {
		if focus && let Some(&first) = enabled(&child).first() {
			menu.focus_row(doc, &child, first);
		}
		return;
	}
	let Some(sub) = sub_of(level, row) else {
		return;
	};
	if sub.trigger.item.disabled {
		return;
	}
	if sub.open == Some(false) {
		if let Some(on_change) = sub.on_open_change {
			on_change(doc, true);
		}
		return;
	}
	cancel_rest(doc, level);
	close_child(doc, level);

	let existing = level
		.state
		.borrow()
		.rows
		.iter()
		.find(|r| r.node == row)
		.and_then(|r| r.item.as_ref()?.sub.as_ref()?.level.clone());
	let child = existing.unwrap_or_else(|| {
		let panel = element(doc, menu.root, Tag::Div, "zx-menu");
		let child = create_level(
			doc,
			menu,
			panel,
			sub.content.render.clone(),
			sub.content.multiple,
			Some(Rc::downgrade(level)),
		);
		let mut state = level.state.borrow_mut();
		let slot = state
			.rows
			.iter_mut()
			.find(|r| r.node == row)
			.and_then(|r| r.item.as_mut()?.sub.as_mut());
		if let Some(slot) = slot {
			slot.level = Some(child.clone());
		}
		child
	});
	*child.render.borrow_mut() = sub.content.render.clone();
	presence::cancel(doc, child.panel);
	doc.remove_attr(child.panel, "inert");
	child.highlight.set_held(false);
	child.highlight.clear(doc);
	render_level(doc, menu, &child);

	theme::popup_surface(doc, child.panel, level.panel);
	doc.style(child.panel).set(Property::Width, sub.content.width);
	doc.set_attr(child.panel, "data-state", "open");
	if let Some(label) = doc.attr(row, "id").and_then(|v| v.text().map(|t| t.into_owned())) {
		doc.set_attr(child.panel, "aria-labelledby", label);
	}
	doc.show_top_layer(child.panel, LayerTier::Menu, InputTrap::None);
	doc.set_layer_return_focus(child.panel, None);
	presence::show(doc, child.panel);
	let size = doc.rect(row).raw();
	let prefer = if is_rtl(doc, row) { Side::Left } else { Side::Right };
	let placement = AnchorPlacement {
		anchor: Anchor::Local {
			node:   row,
			rect:   PxRect::<LocalPx>::new(gfx::Rect::new(0.0, 0.0, size.w, size.h)),
			offset: gfx::Vec2::new(0.0, sub.content.align_offset),
		},
		prefer,
		gap: sub.content.side_offset,
		margin: 0.0,
	};
	doc.observe_layer_anchor(child.panel, mark_side);
	doc.set_layer_anchor_sizing(child.panel, Some(placement), AnchorSizing::Fit);
	ensure_side(doc, child.panel);
	doc.set_scroll(child.list, 0.0, 0.0);
	refresh_marks(doc, &child);

	doc.set_attr(row, "aria-expanded", "true");
	doc.set_attr(row, "data-state", "open");
	level.highlight.set_active(doc, Some(row));
	level.highlight.set_held(true);
	let pointer_on_row = menu
		.state
		.borrow()
		.pointer
		.is_some_and(|(p, _)| contains(doc.rect_now(row).raw(), p));
	level.state.borrow_mut().child = Some(Child {
		row,
		level: child.clone(),
		aim: Aim { engaged: pointer_on_row, ..Aim::default() },
	});
	if focus && let Some(&first) = enabled(&child).first() {
		menu.focus_row(doc, &child, first);
	}
	if let Some(on_change) = sub.on_open_change {
		on_change(doc, true);
	}
}

fn request_close_child(doc: &mut Document, level: &Level) {
	let row = level.state.borrow().child.as_ref().map(|c| c.row);
	let Some(sub) = row.and_then(|row| sub_of(level, row)) else {
		close_child(doc, level);
		return;
	};
	if sub.open == Some(true) {
		if let Some(on_change) = sub.on_open_change {
			on_change(doc, false);
		}
		return;
	}
	close_child(doc, level);
}

/// 关掉 `level` 打开着的子菜单(连同更深的层)。不移动焦点与高亮。
fn close_child(doc: &mut Document, level: &Level) {
	let Some(child) = level.state.borrow_mut().child.take() else {
		return;
	};
	if let Some(timer) = child.aim.timer {
		doc.cancel_timer_for(child.level.panel, timer);
	}
	cancel_rest(doc, &child.level);
	close_child(doc, &child.level);
	child.level.highlight.set_held(true);
	let panel = child.level.panel;
	doc.retire_top_layer(panel);
	doc.set_attr(panel, "data-state", "closed");
	doc.set_attr(panel, "inert", true);
	presence::exit(doc, panel, move |doc| {
		doc.hide_top_layer(panel);
		doc.set_attr(panel, "hidden", true);
	});
	let sub = sub_of(level, child.row);
	if doc.contains(child.row) {
		doc.set_attr(child.row, "aria-expanded", "false");
		doc.remove_attr(child.row, "data-state");
	}
	level.highlight.set_held(false);
	if let Some(on_change) = sub.and_then(|s| s.on_open_change) {
		on_change(doc, false);
	}
}

fn cancel_rest(doc: &mut Document, level: &Level) {
	let resting = level.state.borrow_mut().resting.take();
	if let Some((row, timer)) = resting {
		doc.cancel_timer_for(row, timer);
	}
}

/* ---------------------------------------------------------------------------
 * 安全区
 * ------------------------------------------------------------------------- */

/// 换算到"面板在右侧"的坐标里的矩形。
#[derive(Clone, Copy)]
struct Area {
	left:   f32,
	top:    f32,
	right:  f32,
	bottom: f32,
}

impl Area {
	fn of(side: Side, r: gfx::Rect) -> Self {
		let (left, top, right, bottom) = match side {
			Side::Right => (r.x, r.y, r.x + r.w, r.y + r.h),
			Side::Left => (-(r.x + r.w), r.y, -r.x, r.y + r.h),
			Side::Below => (r.y, r.x, r.y + r.h, r.x + r.w),
			Side::Above => (-(r.y + r.h), r.x, -r.y, r.x + r.w),
		};
		Self { left, top, right, bottom }
	}

	fn height(self) -> f32 {
		self.bottom - self.top
	}
}

fn turn(side: Side, p: gfx::Vec2) -> gfx::Vec2 {
	match side {
		Side::Right => p,
		Side::Left => gfx::Vec2::new(-p.x, p.y),
		Side::Below => gfx::Vec2::new(p.y, p.x),
		Side::Above => gfx::Vec2::new(-p.y, p.x),
	}
}

fn contains(r: gfx::Rect, p: gfx::Vec2) -> bool {
	p.x >= r.x && p.x < r.x + r.w && p.y >= r.y && p.y < r.y + r.h
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
	Keep,
	/// 暂时保持,指针停下就关。
	Wait,
	Close,
}

/// 指针在触发处与面板之外时怎么办(规范 D23)。
fn judge(
	side: Side,
	trigger: gfx::Rect,
	panel: gfx::Rect,
	from: gfx::Vec2,
	point: gfx::Vec2,
	speed: f32,
	landed: bool,
) -> Verdict {
	let (t, s) = (Area::of(side, trigger), Area::of(side, panel));
	let (a, p) = (turn(side, from), turn(side, point));
	if a.x <= t.left + 1.0 {
		return Verdict::Close;
	}
	let short = if s.height() < t.height() { s } else { t };
	if p.x >= t.right - 1.0 && p.x <= s.left + 1.0 && p.y >= short.top && p.y <= short.bottom {
		return Verdict::Keep;
	}
	if landed || speed < AIM_SPEED {
		return Verdict::Close;
	}
	let taller = s.height() > t.height();
	let below = a.y > s.bottom - s.height() / 2.0;
	let (first, second) = if taller {
		(a.y + 0.25, a.y - 0.25)
	} else {
		let y = if below { a.y + 2.0 } else { a.y - 2.0 };
		(y, y)
	};
	let near = s.left + 0.5;
	let top_x = if !taller && !below { s.right } else { near };
	let bottom_x = if !taller && below { s.right } else { near };
	let quad = [
		gfx::Vec2::new(a.x - 0.5, second),
		gfx::Vec2::new(top_x, s.top),
		gfx::Vec2::new(bottom_x, s.bottom),
		gfx::Vec2::new(a.x - 0.5, first),
	];
	let mut within = false;
	let mut last = quad[3];
	for corner in quad {
		if (corner.y > p.y) != (last.y > p.y)
			&& p.x < (last.x - corner.x) * (p.y - corner.y) / (last.y - corner.y) + corner.x
		{
			within = !within;
		}
		last = corner;
	}
	if within { Verdict::Wait } else { Verdict::Close }
}

#[derive(Default)]
struct Watched {
	installed: bool,
	menus:     Vec<Rc<Menu>>,
}

/// 安全区要看整页的指针移动,遮挡层和各层面板之外的也算。
fn watch_pointer(doc: &mut Document, menu: Rc<Menu>) {
	let mut menus = std::mem::take(&mut doc.ext::<Watched>().menus);
	menus.retain(|m| doc.contains(m.root));
	menus.push(menu);
	let watched = doc.ext::<Watched>();
	watched.menus = menus;
	if std::mem::replace(&mut watched.installed, true) {
		return;
	}
	let root = doc.root();
	doc.on_capture(root, EventKind::PointerMove, |doc, ev| {
		if ev.pointer.kind == PointerType::Touch {
			return;
		}
		// 没有菜单打开时这里是空表,不分配。
		let open: Vec<Rc<Menu>> = doc
			.ext::<Watched>()
			.menus
			.iter()
			.filter(|m| m.watches())
			.cloned()
			.collect();
		for menu in open {
			if doc.contains(menu.root) {
				menu.track(doc, gfx::Vec2::new(ev.x, ev.y));
			}
		}
	});
}

impl Menu {
	/// 打开着的弹出菜单,以及带子菜单的常驻面板。
	fn watches(&self) -> bool {
		if self.popup {
			return self.state.borrow().open;
		}
		self.root_level().is_some_and(|level| {
			let state = level.state.borrow();
			state.rows.iter().any(|row| row.item.as_ref().is_some_and(|i| i.sub.is_some()))
		})
	}

	fn track(self: &Rc<Self>, doc: &mut Document, p: gfx::Vec2) {
		let now = doc.now;
		let (speed, preview) = {
			let mut state = self.state.borrow_mut();
			let speed = state.pointer.map_or(f32::MAX, |(q, at)| {
				p.distance(q) / (now - at).max(1.0) as f32
			});
			state.pointer = Some((p, now));
			(speed, state.preview)
		};
		if preview {
			self.track_preview(doc, p, speed);
		}
		let mut level = self.root_level();
		while let Some(parent) = level.take() {
			let Some((row, child, mut aim)) = parent
				.state
				.borrow()
				.child
				.as_ref()
				.map(|c| (c.row, c.level.clone(), c.aim))
			else {
				break;
			};
			if let Some(timer) = aim.timer.take() {
				doc.cancel_timer_for(child.panel, timer);
			}
			let trigger = doc.rect_now(row).raw();
			let panel = doc.rect_now(child.panel).raw();
			let mut close = false;
			if contains(panel, p) {
				aim = Aim { landed: true, ..Aim::default() };
				level = Some(child.clone());
			} else if contains(trigger, p) {
				aim = Aim { engaged: true, ..Aim::default() };
			} else if child.state.borrow().child.is_some() {
				// 子菜单自己还开着下一级。
			} else if !aim.engaged && !aim.landed {
				// 键盘打开、指针从没碰过:指到父菜单别的行上才关。
				close = self
					.row_at(doc, p)
					.is_some_and(|(l, _)| Rc::ptr_eq(&l, &parent));
			} else {
				let from = *aim.from.get_or_insert(p);
				let side = if is_rtl(doc, row) || panel.x < trigger.x {
					Side::Left
				} else {
					Side::Right
				};
				match judge(side, trigger, panel, from, p, speed, aim.landed) {
					Verdict::Keep => {},
					Verdict::Close => close = true,
					Verdict::Wait => {
						let (this, weak) = (self.clone(), Rc::downgrade(&parent));
						aim.timer = Some(doc.after_for(child.panel, AIM_IDLE_MS, move |doc| {
							if let Some(parent) = weak.upgrade() {
								this.abandon_child(doc, &parent);
							}
						}));
					},
				}
			}
			if let Some(open) = &mut parent.state.borrow_mut().child {
				open.aim = aim;
			}
			if close {
				// 指针下的行由它自己的 PointerMove 点亮;停在别处时高亮回到聚焦的行。
				self.abandon_child(doc, &parent);
			}
		}
	}

	/// 指针离开了安全区:关子菜单,高亮交给指针下的行,没有则聚焦的行。
	fn abandon_child(self: &Rc<Self>, doc: &mut Document, parent: &Rc<Level>) {
		request_close_child(doc, parent);
		if parent.state.borrow().child.is_some() {
			return;
		}
		let pointer = self.state.borrow().pointer.map(|(p, _)| p);
		match pointer.and_then(|p| self.row_at(doc, p)) {
			Some((level, row)) if Rc::ptr_eq(&level, parent) => {
				parent.highlight.hover(doc, Some(row));
				self.settle(doc, parent);
			},
			_ => match focused_row(doc, parent) {
				Some(row) => parent.highlight.set_active(doc, Some(row)),
				None => parent.highlight.clear(doc),
			},
		}
	}

	/// 悬停预览:指针离开 trigger 与菜单后关闭,斜着移向面板时靠安全区保护。
	fn track_preview(self: &Rc<Self>, doc: &mut Document, p: gfx::Vec2, speed: f32) {
		let (trigger, timer, from, landed, close_delay) = {
			let mut state = self.state.borrow_mut();
			let Some(trigger) = state.trigger else {
				return;
			};
			let delay = state.options.map_or(0.0, |o| o.close_delay);
			(trigger, state.leaving.take(), state.left_from, state.landed, delay)
		};
		if let Some(timer) = timer {
			doc.cancel_timer_for(trigger, timer);
		}
		let chain = self.chain();
		let on_panel = chain.iter().any(|l| contains(doc.rect_now(l.panel).raw(), p));
		if on_panel || contains(doc.rect_now(trigger).raw(), p) {
			let mut state = self.state.borrow_mut();
			state.left_from = None;
			state.landed = on_panel;
			return;
		}
		let Some(root) = chain.first() else {
			return;
		};
		let from = from.unwrap_or(p);
		self.state.borrow_mut().left_from = Some(from);
		let side = match doc.attr(root.panel, "data-side").and_then(|v| v.text()).as_deref() {
			Some("top") => Side::Above,
			Some("left") => Side::Left,
			Some("right") => Side::Right,
			_ => Side::Below,
		};
		let anchor = doc.rect_now(trigger).raw();
		let panel = doc.rect_now(root.panel).raw();
		let wait = match judge(side, anchor, panel, from, p, speed, landed) {
			Verdict::Keep => return,
			Verdict::Wait => AIM_IDLE_MS + close_delay,
			Verdict::Close => close_delay,
		};
		if wait <= 0.0 {
			self.request_close(doc, CloseBy::Hover);
			return;
		}
		let this = self.clone();
		let timer = doc.after_for(trigger, wait, move |doc| {
			this.state.borrow_mut().leaving = None;
			this.request_close(doc, CloseBy::Hover);
		});
		self.state.borrow_mut().leaving = Some(timer);
	}
}

/* ---------------------------------------------------------------------------
 * trigger 与遮挡层
 * ------------------------------------------------------------------------- */

fn listen_trigger(doc: &mut Document, menu: &Rc<Menu>, node: NodeId) {
	let this = menu.clone();
	doc.on(node, EventKind::PointerDown, move |doc, ev| {
		this.state.borrow_mut().dragged = (0.0, ev.y);
		if ev.button != PointerButton::Primary || ev.pointer.kind == PointerType::Touch {
			return;
		}
		let (open, preview, disabled) = {
			let state = this.state.borrow();
			let disabled = state.disabled || state.options.is_some_and(|o| o.disabled);
			(state.open, state.preview, disabled)
		};
		if disabled {
			return;
		}
		// 焦点由菜单接管,不让默认行为把它放到 trigger 上。
		ev.prevent();
		if open && !preview {
			this.request_close(doc, CloseBy::Toggle);
			return;
		}
		cancel_hover_open(doc, &this);
		this.state.borrow_mut().press = Some(doc.now);
		this.request_open(doc, OpenBy::Pointer);
	});

	let this = menu.clone();
	doc.on(node, EventKind::PointerMove, move |doc, ev| {
		let (dragging, waiting) = {
			let state = this.state.borrow();
			(state.press.is_some() && ev.pointer.pressure > 0.0, state.hover_open.is_some())
		};
		if dragging {
			{
				let mut state = this.state.borrow_mut();
				state.dragged = (state.dragged.0 + (ev.y - state.dragged.1).abs(), ev.y);
			}
			this.drag_over(doc, gfx::Vec2::new(ev.x, ev.y));
		} else if waiting {
			// 指针还在动:重新计静止时间。
			start_hover_open(doc, &this, node);
		}
	});

	let this = menu.clone();
	doc.on(node, EventKind::PointerUp, move |doc, ev| {
		let Some(pressed_at) = this.state.borrow_mut().press.take() else {
			return;
		};
		let point = gfx::Vec2::new(ev.x, ev.y);
		if let Some((level, row)) = this.row_at(doc, point) {
			let held = doc.now - pressed_at;
			let picks = match this.traits.get().drag_guard {
				None => held >= DRAG_SELECT_MS,
				Some((distance, guard)) => {
					let checked = level.state.borrow().rows.iter().any(|r| {
						r.node == row && r.item.as_ref().is_some_and(|i| i.spec.checked == Some(true))
					});
					held > guard || (!checked && this.state.borrow().dragged.0 >= distance)
				},
			};
			if picks {
				doc.click(row);
			}
			return;
		}
		let outside = !contains(doc.rect_now(node).raw(), point)
			&& !this
				.chain()
				.iter()
				.any(|l| contains(doc.rect_now(l.panel).raw(), point));
		if outside {
			this.request_close(doc, CloseBy::Toggle);
		}
	});

	let this = menu.clone();
	doc.on(node, EventKind::PointerCancel, move |_, _| {
		this.state.borrow_mut().press = None;
	});

	let this = menu.clone();
	doc.on(node, EventKind::Click, move |doc, ev| {
		// 鼠标在按下时已经打开;这里只管触屏轻点和程序、辅助技术的激活。
		let touch = ev.pointer.kind == PointerType::Touch;
		if ev.clicks > 0 && !touch {
			return;
		}
		let (open, preview) = {
			let state = this.state.borrow();
			(state.open, state.preview)
		};
		if open && !preview {
			this.request_close(doc, CloseBy::Toggle);
		} else {
			this.request_open(doc, if touch { OpenBy::Pointer } else { OpenBy::First });
		}
	});

	let this = menu.clone();
	doc.on(node, EventKind::PointerEnter, move |doc, ev| {
		let wanted = {
			let state = this.state.borrow();
			!state.open
				&& !state.disabled
				&& state.options.is_some_and(|o| o.open_on_hover && !o.disabled)
		};
		if wanted && ev.pointer.kind == PointerType::Mouse {
			start_hover_open(doc, &this, node);
		}
	});
	let this = menu.clone();
	doc.on(node, EventKind::PointerLeave, move |doc, _| cancel_hover_open(doc, &this));
}

fn start_hover_open(doc: &mut Document, menu: &Rc<Menu>, trigger: NodeId) {
	cancel_hover_open(doc, menu);
	let delay = menu.state.borrow().options.map_or(0.0, |o| o.delay);
	let this = menu.clone();
	let timer = doc.after_for(trigger, delay, move |doc| {
		this.state.borrow_mut().hover_open = None;
		this.request_open(doc, OpenBy::Hover);
	});
	menu.state.borrow_mut().hover_open = Some(timer);
}

fn cancel_hover_open(doc: &mut Document, menu: &Menu) {
	let (trigger, timer) = {
		let mut state = menu.state.borrow_mut();
		(state.trigger, state.hover_open.take())
	};
	if let (Some(trigger), Some(timer)) = (trigger, timer) {
		doc.cancel_timer_for(trigger, timer);
	}
}

impl Menu {
	/// 在 trigger 上按住拖进菜单:事件还发给 trigger,按坐标找行。
	fn drag_over(self: &Rc<Self>, doc: &mut Document, point: gfx::Vec2) {
		let target = self.row_at(doc, point);
		for level in self.chain() {
			if level.state.borrow().child.is_some() {
				continue;
			}
			let row = target
				.as_ref()
				.filter(|(l, _)| Rc::ptr_eq(l, &level))
				.map(|&(_, row)| row);
			if level.highlight.active() != row {
				level.highlight.hover(doc, row);
				self.settle(doc, &level);
			}
		}
	}
}

fn listen_shield(doc: &mut Document, menu: &Rc<Menu>, shield: NodeId) {
	let this = menu.clone();
	doc.on(shield, EventKind::PointerDown, move |doc, ev| {
		// 这次按压不传给底下的元素。
		ev.prevent();
		ev.stop();
		let over_trigger = this.state.borrow().trigger.is_some_and(|t| {
			contains(doc.rect_now(t).raw(), gfx::Vec2::new(ev.x, ev.y))
		});
		this.request_close(doc, if over_trigger { CloseBy::Toggle } else { CloseBy::Outside });
	});
	let this = menu.clone();
	doc.on(shield, EventKind::Wheel, move |doc, ev| {
		ev.prevent();
		ev.stop();
		forward_wheel(doc, shield, ev);
		this.cut_shield(doc);
	});
}

/// 把遮挡层上的滚轮交给底下本来会滚的容器。
pub(crate) fn forward_wheel(doc: &mut Document, shield: NodeId, ev: &Event) {
	doc.add_class(shield, "zx-menu-shield-pass");
	doc.rect(shield);
	let under = doc.hit_test(ev.x, ev.y);
	doc.remove_class(shield, "zx-menu-shield-pass");
	let Some(under) = under else {
		return;
	};
	let chain: Vec<NodeId> = doc.inclusive_ancestors(under).collect();
	for node in chain {
		let can = doc.user_scrollable(node);
		if !can[0] && !can[1] {
			continue;
		}
		let (from, max) = (doc.node(node).scroll, doc.max_scroll(node));
		let x = if can[0] { (from.x + ev.delta.x).clamp(0.0, max.x) } else { from.x };
		let y = if can[1] { (from.y + ev.delta.y).clamp(0.0, max.y) } else { from.y };
		if x != from.x || y != from.y {
			doc.set_scroll(node, x, y);
			return;
		}
	}
}

/* ---------------------------------------------------------------------------
 * 键盘
 * ------------------------------------------------------------------------- */

fn listen_keys(doc: &mut Document, menu: &Rc<Menu>) {
	let this = menu.clone();
	doc.on(menu.root, EventKind::KeyDown, move |doc, ev| {
		let Some(key) = ev.key else {
			return;
		};
		if ev.mods.primary || ev.mods.secondary || ev.mods.alt {
			return;
		}
		if this.key_down(doc, key, ev.target, ev.repeat) {
			ev.prevent();
			ev.stop();
		}
	});
	let this = menu.clone();
	doc.on(menu.root, EventKind::KeyUp, move |doc, ev| {
		if ev.key != Some(Key::Space) {
			return;
		}
		let armed = this.state.borrow_mut().armed.take();
		let Some(row) = armed else {
			return;
		};
		if let Some(level) = this.level_at(doc, row) {
			ev.prevent();
			ev.stop();
			this.activate(doc, &level, row, true);
		}
	});
}

impl Menu {
	fn key_down(self: &Rc<Self>, doc: &mut Document, key: Key, target: NodeId, repeat: bool) -> bool {
		let (trigger, open, preview) = {
			let state = self.state.borrow();
			(state.trigger, state.open, state.preview)
		};
		if self.focus.get() == FocusMode::Virtual(target) && (open || !self.popup) {
			return self.virtual_key(doc, key);
		}
		if open
			&& self.traits.get().popup_ring
			&& matches!(
				key,
				Key::Up | Key::Down | Key::Home | Key::End | Key::PageUp | Key::PageDown | Key::Tab
			) {
			self.state.borrow_mut().keyboard = true;
			// 首末行再按方向键焦点不动,也要把环补上。
			if let Some(level) = self.root_level() {
				let row = focused_row(doc, &level);
				self.ring(doc, &level, row);
			}
		}
		if trigger.is_some_and(|t| inside(doc, t, target)) {
			return match key {
				Key::Enter | Key::Space | Key::Down | Key::Up => {
					if !repeat {
						if open && !preview {
							self.request_close(doc, CloseBy::Toggle);
						} else {
							let by = if key == Key::Up { OpenBy::Last } else { OpenBy::First };
							self.request_open(doc, by);
						}
					}
					true
				},
				Key::Escape if open => {
					self.request_close(doc, CloseBy::Escape);
					true
				},
				_ => false,
			};
		}
		if self.popup && !open {
			return false;
		}
		let Some(level) = self.level_at(doc, target) else {
			return false;
		};
		let input = level.state.borrow().search.as_ref().map(|s| s.input);
		if input == Some(target) {
			return match key {
				Key::Down | Key::Up => {
					let rows = enabled(&level);
					let row = if key == Key::Down { rows.first() } else { rows.last() };
					if let Some(&row) = row {
						self.move_to(doc, &level, row);
					}
					true
				},
				// 什么也不选,也不让表单提交。
				Key::Enter => true,
				Key::Escape => {
					self.escape(doc, &level);
					true
				},
				Key::Tab => {
					self.request_close(doc, CloseBy::Tab);
					false
				},
				_ => false,
			};
		}
		let rtl = is_rtl(doc, level.panel);
		let (forward, back) = if rtl { (Key::Left, Key::Right) } else { (Key::Right, Key::Left) };
		if !self.popup && level.parent.is_none() {
			return match key {
				Key::Down => self.step(doc, &level, true),
				Key::Up => self.step(doc, &level, false),
				k if k == forward => {
					if let Some(row) = focused_row(doc, &level)
						&& sub_of(&level, row).is_some()
					{
						open_child(doc, self, &level, row, true);
						return true;
					}
					self.step(doc, &level, true)
				},
				k if k == back => self.step(doc, &level, false),
				Key::Home | Key::PageUp => self.jump(doc, &level, false),
				Key::End | Key::PageDown => self.jump(doc, &level, true),
				Key::Enter => {
					if !repeat && let Some(row) = focused_row(doc, &level) {
						self.activate(doc, &level, row, true);
					}
					true
				},
				Key::Space => {
					self.state.borrow_mut().armed = focused_row(doc, &level);
					true
				},
				_ => false,
			};
		}
		match key {
			Key::Escape => {
				self.escape(doc, &level);
				true
			},
			Key::Tab => {
				// 焦点先回 trigger(常驻面板回触发行),框架再按页面顺序从那里走一步。
				if self.popup {
					self.request_close(doc, CloseBy::Tab);
				} else if let Some(parent) = level.parent.as_ref().and_then(Weak::upgrade) {
					self.leave_child(doc, &parent);
				}
				false
			},
			Key::Down => self.step(doc, &level, true),
			Key::Up => self.step(doc, &level, false),
			Key::Home | Key::PageUp => self.jump(doc, &level, false),
			Key::End | Key::PageDown => self.jump(doc, &level, true),
			k if k == forward => {
				if let Some(row) = current(doc, &level)
					&& sub_of(&level, row).is_some()
				{
					open_child(doc, self, &level, row, true);
				}
				true
			},
			k if k == back => {
				if let Some(parent) = level.parent.as_ref().and_then(Weak::upgrade) {
					self.leave_child(doc, &parent);
				}
				true
			},
			Key::Enter => {
				if !repeat && let Some(row) = current(doc, &level) {
					self.activate(doc, &level, row, true);
				}
				true
			},
			Key::Space => {
				if self.state.borrow().typeahead.pending(doc.now) && input.is_none() {
					self.typeahead(doc, &level, ' ');
				} else if !repeat {
					self.state.borrow_mut().armed = current(doc, &level);
				}
				true
			},
			Key::Char(c) => {
				match input {
					// 打字跳回搜索框并接在末尾。
					Some(input) => {
						let value = format!("{}{c}", doc.input_value(input));
						doc.focus(input);
						doc.set_input_value(input, &value);
						query_changed(doc, self, &level);
					},
					None => self.typeahead(doc, &level, c),
				}
				true
			},
			Key::Backspace => match input {
				Some(input) => {
					let mut value = doc.input_value(input).to_owned();
					value.pop();
					doc.focus(input);
					doc.set_input_value(input, &value);
					query_changed(doc, self, &level);
					true
				},
				None => false,
			},
			_ => false,
		}
	}

	/// 虚拟焦点下的按键。其余留给输入框编辑文字。
	fn virtual_key(self: &Rc<Self>, doc: &mut Document, key: Key) -> bool {
		let Some(level) = self.chain().pop() else {
			return false;
		};
		match key {
			Key::Down => self.step(doc, &level, true),
			Key::Up => self.step(doc, &level, false),
			Key::PageUp => self.jump(doc, &level, false),
			Key::PageDown => self.jump(doc, &level, true),
			Key::Enter => {
				if let Some(row) = level.highlight.active() {
					self.activate(doc, &level, row, true);
				}
				true
			},
			Key::Escape => {
				self.escape(doc, &level);
				true
			},
			_ => false,
		}
	}

	/// 上下一行,到头以后按 [`Edge`]。
	fn step(&self, doc: &mut Document, level: &Level, forward: bool) -> bool {
		let rows = enabled(level);
		let Some(last) = rows.len().checked_sub(1) else {
			return true;
		};
		let from = if self.popup || matches!(self.focus.get(), FocusMode::Virtual(_)) {
			current(doc, level)
		} else {
			focused_row(doc, level)
		};
		let at = from.and_then(|row| rows.iter().position(|&r| r == row));
		let at_end = at == Some(if forward { last } else { 0 });
		let input = level.state.borrow().search.as_ref().map(|s| s.input);
		if let Some(input) = input
			&& at_end
		{
			close_child(doc, level);
			level.highlight.clear(doc);
			doc.focus(input);
			doc.set_scroll(level.list, 0.0, 0.0);
			return true;
		}
		if at_end && self.traits.get().edge == Edge::Clear {
			level.highlight.clear(doc);
			if let FocusMode::Virtual(input) = self.focus.get() {
				doc.remove_attr(input, "aria-activedescendant");
			}
			return true;
		}
		if at_end && self.traits.get().edge == Edge::Stop {
			return true;
		}
		let next = match (at, forward) {
			(None, true) => 0,
			(None, false) => last,
			(Some(i), true) => (i + 1) % rows.len(),
			(Some(i), false) => i.checked_sub(1).unwrap_or(last),
		};
		self.move_to(doc, level, rows[next]);
		true
	}

	fn jump(&self, doc: &mut Document, level: &Level, end: bool) -> bool {
		let rows = enabled(level);
		if let Some(&row) = if end { rows.last() } else { rows.first() } {
			self.move_to(doc, level, row);
		}
		true
	}

	fn typeahead(&self, doc: &mut Document, level: &Level, c: char) {
		let rows: Vec<(NodeId, String)> = level
			.state
			.borrow()
			.rows
			.iter()
			.filter_map(|row| {
				let item = row.item.as_ref().filter(|i| !i.spec.disabled)?;
				Some((row.node, item.spec.label.to_lowercase()))
			})
			.collect();
		let (rows, labels): (Vec<NodeId>, Vec<String>) = rows.into_iter().unzip();
		let at = current(doc, level).and_then(|row| rows.iter().position(|&r| r == row));
		let found = self.state.borrow_mut().typeahead.search(doc.now, c, &labels, at);
		if let Some(i) = found {
			self.move_to(doc, level, rows[i]);
		}
	}
}

/* ---------------------------------------------------------------------------
 * 常驻面板:roving tabindex 与焦点环
 * ------------------------------------------------------------------------- */

/// 整组只有一个 Tab 停靠点:聚焦的行,否则第一个选中行,否则第一个可用行。
fn rove(doc: &mut Document, level: &Level) {
	let rows = enabled(level);
	let checked = level
		.state
		.borrow()
		.rows
		.iter()
		.find(|row| {
			row.item
				.as_ref()
				.is_some_and(|i| i.spec.checked == Some(true) && !i.spec.disabled)
		})
		.map(|row| row.node);
	let stop = focused_row(doc, level).or(checked).or_else(|| rows.first().copied());
	for node in rows {
		doc.set_attr(node, "tabindex", if Some(node) == stop { "0" } else { "-1" });
	}
}

fn listen_roving(doc: &mut Document, level: &Rc<Level>) {
	let weak = Rc::downgrade(level);
	doc.on(level.list, EventKind::FocusIn, move |doc, ev| {
		let Some(level) = weak.upgrade() else {
			return;
		};
		rove(doc, &level);
		// 焦点环只给键盘。
		let visible = doc
			.node(ev.target)
			.element_state
			.contains(ElementState::FOCUS_VISIBLE);
		let row = row_of(doc, &level, ev.target).filter(|_| visible);
		place_ring(doc, &level, row);
	});
	let weak = Rc::downgrade(level);
	doc.on(level.list, EventKind::FocusOut, move |doc, _| {
		if let Some(level) = weak.upgrade()
			&& doc.focused().is_none_or(|f| !inside(doc, level.list, f))
		{
			rove(doc, &level);
			place_ring(doc, &level, None);
		}
	});
	let weak = Rc::downgrade(level);
	resize::watch(doc, level.rows, move |doc| {
		if let Some(level) = weak.upgrade()
			&& let Some(row) = focused_row(doc, &level)
			&& level.ring.is_some_and(|ring| {
				doc.attr(ring, "data-state").and_then(|v| v.text()).as_deref() == Some("on")
			}) {
			place_ring(doc, &level, Some(row));
		}
	});
}

/// 焦点环比行四周各外扩 2;已经亮着时滑过去,否则原地出现。
fn place_ring(doc: &mut Document, level: &Level, row: Option<NodeId>) {
	let Some(ring) = level.ring else {
		return;
	};
	let Some(row) = row else {
		doc.set_attr(ring, "data-state", "off");
		return;
	};
	let on = doc.attr(ring, "data-state").and_then(|v| v.text()).as_deref() == Some("on");
	doc.set_attr(ring, "data-motion", if on { "glide" } else { "snap" });
	let at = doc.offset_in(row, level.list);
	let origin = doc.offset_in(ring, level.list);
	let size = doc.box_size(row);
	doc.style(ring)
		.text(
			Property::Translate,
			&format!("{}px {}px", at.x - origin.x - 2.0, at.y - origin.y - 2.0),
		)
		.set(Property::Width, size.w + 4.0)
		.set(Property::Height, size.h + 4.0);
	doc.set_attr(ring, "data-state", "on");
}

/* ---------------------------------------------------------------------------
 * 滚动渐隐与滚动条
 * ------------------------------------------------------------------------- */

fn sync_scroll(doc: &mut Document, level: &Level) {
	if !doc.is_attached(level.list) {
		return;
	}
	let view = doc.box_size(level.list).h;
	if view <= 0.0 {
		return;
	}
	let max = doc.max_scroll(level.list).y;
	let top = doc.node(level.list).scroll.y.clamp(0.0, max);
	let search = level.state.borrow().search.is_some();
	// 边缘的不透明度:那一边还有内容时,最后 32px 内从 1 过渡到 0。
	let alpha = |left: f32| 1.0 - (left / FADE).clamp(0.0, 1.0);
	let above = if search { 1.0 } else { alpha(top) };
	let below = alpha(max - top);
	let mut style = doc.style(level.list);
	if above >= 1.0 && below >= 1.0 {
		style.clear(Property::MaskImage);
	} else {
		style.text(
			Property::MaskImage,
			&format!(
				"linear-gradient(to bottom, rgb(0 0 0 / {above}), #000 {FADE}px, #000 calc(100% - \
				 {FADE}px), rgb(0 0 0 / {below}))"
			),
		);
	}
	set_flag(doc, level.track, "data-overflow", max > 0.0);
	if max <= 0.0 {
		return;
	}
	let length = (view - TRACK_INSET).max(0.0);
	let thumb = (length * view / (view + max)).max(MIN_THUMB).min(length);
	let offset = (length - thumb) * top / max;
	doc.style(level.thumb)
		.text(Property::Translate, &format!("0px {offset}px"))
		.set(Property::Height, thumb);
}

fn show_bar(doc: &mut Document, level: &Level) {
	let fade = level.state.borrow_mut().fade.take();
	if let Some(timer) = fade {
		doc.cancel_timer_for(level.track, timer);
	}
	doc.set_attr(level.track, "data-visible", true);
}

/// 指针不在面板上时,停 160ms 后淡出。
fn rest_bar(doc: &mut Document, level: &Rc<Level>) {
	if level.hovered.get() {
		return;
	}
	let fade = level.state.borrow_mut().fade.take();
	if let Some(timer) = fade {
		doc.cancel_timer_for(level.track, timer);
	}
	let track = level.track;
	let rest = Tier::Moderate.spring().duration.as_secs_f64() * 1000.0;
	let timer = doc.after_for(track, rest, move |doc| doc.remove_attr(track, "data-visible"));
	level.state.borrow_mut().fade = Some(timer);
}

fn listen_thumb(doc: &mut Document, level: &Rc<Level>) {
	// 按下点在滑块内的纵向偏移。
	let grab = Rc::new(Cell::new(None::<f32>));
	let (weak, held) = (Rc::downgrade(level), grab.clone());
	doc.on(level.track, EventKind::PointerDown, move |doc, ev| {
		let Some(level) = weak.upgrade() else {
			return;
		};
		if ev.button != PointerButton::Primary {
			return;
		}
		let thumb = doc.rect_now(level.thumb).raw();
		let inside = ev.y >= thumb.y && ev.y < thumb.y + thumb.h;
		held.set(Some(if inside { ev.y - thumb.y } else { thumb.h / 2.0 }));
		if !inside {
			drag_thumb(doc, &level, ev.y - thumb.h / 2.0);
		}
	});
	let (weak, held) = (Rc::downgrade(level), grab.clone());
	doc.on(level.track, EventKind::PointerMove, move |doc, ev| {
		if ev.pointer.pressure > 0.0
			&& let Some(offset) = held.get()
			&& let Some(level) = weak.upgrade()
		{
			drag_thumb(doc, &level, ev.y - offset);
		}
	});
	doc.on(level.track, EventKind::PointerUp, move |_, _| grab.set(None));
}

/// 把滑块上沿拖到视口坐标 `y`。
fn drag_thumb(doc: &mut Document, level: &Level, y: f32) {
	let track = doc.rect_now(level.track).raw();
	let travel = track.h - doc.rect_now(level.thumb).raw().h;
	if travel <= 0.0 {
		return;
	}
	let max = doc.max_scroll(level.list).y;
	doc.set_scroll(level.list, 0.0, ((y - track.y) / travel).clamp(0.0, 1.0) * max);
}
