//! Tooltip:控件旁的反色小气泡。行为与数值见 `components/tooltip/craft.md`。
//!
//! 状态挂在触发器上;气泡在打开时才建,挂到 `body`,退场后移除。
//!
//! ```ignore
//! let save = Button::new("Save").mount(doc, parent);
//! Tooltip::new("Save changes").shortcut("⌘S").attach(doc, save);
//! ```

use std::rc::Rc;

use brayer::{
	sheet,
	ui::{
		Document, Event, EventKind, Key, LocalPx, NodeId, PointerType, PxRect, Sheet, Tag, TimerId,
		css::Property,
		gfx,
		placement::{Overflow, Side},
		top_layer::{Anchor, AnchorPlacement, AnchorSizing, InputTrap, LayerTier},
	},
};

use crate::{
	kbd::{self, KbdTone, Keys},
	primitives::{PresenceKind, Tier, presence},
	theme,
};

const SHEET: Sheet = sheet!("tooltip.css");

/// 悬停多久打开。
const DELAY_MS: f64 = 200.0;
/// 一个气泡关闭后多久内,邻居免延迟打开。
const SKIP_MS: f64 = 300.0;
/// 组内气泡关闭后先保持多久,指针跨过按钮间缝时不闪。
const HOLD_MS: f64 = 150.0;
/// 退场动画停摆时,兜底卸载比退场时长多留的时间。
const FALLBACK_SLACK_MS: f64 = 100.0;
/// 气泡与视口边缘的最小距离。
const MARGIN: f32 = 5.0;

const WAITING: &str = "zx-tooltip-waiting";
const STILL: &str = "zx-tooltip-still";

type OnOpenChange = Rc<dyn Fn(&mut Document, bool)>;
type Build = Rc<dyn Fn(&mut Document, NodeId)>;

/// 气泡在触发器的哪一侧(物理方向)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipSide {
	#[default]
	Top,
	Right,
	Bottom,
	Left,
}

impl TooltipSide {
	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"top" => Some(Self::Top),
			"right" => Some(Self::Right),
			"bottom" => Some(Self::Bottom),
			"left" => Some(Self::Left),
			_ => None,
		}
	}

	const fn as_str(self) -> &'static str {
		match self {
			Self::Top => "top",
			Self::Right => "right",
			Self::Bottom => "bottom",
			Self::Left => "left",
		}
	}

	const fn placement(self) -> Side {
		match self {
			Self::Top => Side::Above,
			Self::Right => Side::Right,
			Self::Bottom => Side::Below,
			Self::Left => Side::Left,
		}
	}

	const fn horizontal(self) -> bool {
		matches!(self, Self::Left | Self::Right)
	}
}

/// 气泡跟随指针的轴。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FollowCursor {
	X,
	Y,
}

impl FollowCursor {
	pub fn parse(value: &str) -> Option<Self> {
		match value {
			"x" => Some(Self::X),
			"y" => Some(Self::Y),
			_ => None,
		}
	}
}

#[derive(Clone)]
enum Content {
	Text(String),
	Build(Build),
}

/// 一个触发器的 tooltip。[`Tooltip::attach`] 把它装到唯一的触发元素上。
#[derive(Clone)]
pub struct Tooltip {
	content:        Content,
	shortcut:       Option<Keys>,
	side:           TooltipSide,
	side_offset:    f32,
	delay_duration: Option<f64>,
	follow_cursor:  Option<FollowCursor>,
	hoverable:      bool,
	open:           Option<bool>,
	on_open_change: Option<OnOpenChange>,
}

impl Tooltip {
	pub fn new(content: impl Into<String>) -> Self {
		Self::from_content(Content::Text(content.into()))
	}

	/// 富内容:每次建气泡时调用 `build` 往里装节点。
	pub fn rich(build: impl Fn(&mut Document, NodeId) + 'static) -> Self {
		Self::from_content(Content::Build(Rc::new(build)))
	}

	fn from_content(content: Content) -> Self {
		Self {
			content,
			shortcut: None,
			side: TooltipSide::Top,
			side_offset: 8.0,
			delay_duration: None,
			follow_cursor: None,
			hoverable: true,
			open: None,
			on_open_change: None,
		}
	}

	/// 标签后的快捷键键帽;键名带空格时传数组。空串视为没有。
	#[must_use]
	pub fn shortcut(mut self, keys: impl Into<Keys>) -> Self {
		self.shortcut = Some(keys.into());
		self
	}

	#[must_use]
	pub fn side(mut self, side: TooltipSide) -> Self {
		self.side = side;
		self
	}

	#[must_use]
	pub fn side_offset(mut self, offset: f32) -> Self {
		self.side_offset = offset;
		self
	}

	/// 悬停多少毫秒后打开,优先于 [`TooltipProvider`] 与 [`TooltipGroup`]。
	#[must_use]
	pub fn delay_duration(mut self, ms: f64) -> Self {
		self.delay_duration = Some(ms);
		self
	}

	#[must_use]
	pub fn follow_cursor(mut self, axis: FollowCursor) -> Self {
		self.follow_cursor = Some(axis);
		self
	}

	/// 指针能否移到气泡上并保持打开。默认 `true`;组内的气泡总是不接收指针。
	#[must_use]
	pub fn hoverable(mut self, hoverable: bool) -> Self {
		self.hoverable = hoverable;
		self
	}

	/// 强制打开或关闭;之后用 [`set_open`] 改。
	#[must_use]
	pub fn open(mut self, open: bool) -> Self {
		self.open = Some(open);
		self
	}

	/// 报告悬停与焦点想要的状态,即使被 [`Tooltip::open`] 覆盖。
	#[must_use]
	pub fn on_open_change(mut self, f: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_open_change = Some(Rc::new(f));
		self
	}

	/// 装到触发器上。触发器要能接收指针与焦点;禁用的原生按钮不会打开气泡。
	pub fn attach(self, doc: &mut Document, trigger: NodeId) {
		theme::use_sheet(doc, &SHEET);
		hook(doc);
		let caps = self
			.shortcut
			.as_ref()
			.map(|keys| kbd::group_caps(keys, kbd::is_mac(doc, trigger)))
			.unwrap_or_default();
		if !caps.is_empty() {
			doc.set_attr(trigger, "aria-keyshortcuts", kbd::aria_key_shortcuts(&caps));
		}
		let registry = doc.ext::<Registry>();
		registry.ids += 1;
		let id = registry.ids;
		let forced = self.open;
		doc.set_state(trigger, State {
			props: Rc::new(Props {
				content: self.content,
				caps,
				side: self.side,
				side_offset: self.side_offset,
				delay: self.delay_duration,
				follow: self.follow_cursor,
				hoverable: self.hoverable,
				on_open_change: self.on_open_change,
			}),
			id,
			forced,
			want: false,
			open: false,
			pressed: false,
			roaming: false,
			focused: false,
			pointer: None,
			bubble: None,
			delay: None,
			hold: None,
			fallback: None,
			described: None,
		});
		listen(doc, trigger);
		if forced == Some(true) {
			// 定位要等触发器进了文档并排好版。
			doc.after_layout(trigger, move |doc| update(doc, trigger));
		}
	}
}

/// 强制打开或关闭 `trigger` 的气泡;`None` 回到按悬停与焦点。
pub fn set_open(doc: &mut Document, trigger: NodeId, open: Option<bool>) {
	if let Some(state) = doc.state_mut::<State>(trigger) {
		state.forced = open;
		update(doc, trigger);
	}
}

/// `trigger` 的气泡是否打开(组内保持期与退场中算关闭)。
pub fn is_open(doc: &Document, trigger: NodeId) -> bool {
	doc.state::<State>(trigger).is_some_and(|state| state.open)
}

/// 应用或某个区域内 tooltip 共用的时序。
#[derive(Clone, Copy, Debug)]
pub struct TooltipProvider {
	delay_duration:      f64,
	skip_delay_duration: f64,
}

impl Default for TooltipProvider {
	fn default() -> Self {
		Self { delay_duration: DELAY_MS, skip_delay_duration: SKIP_MS }
	}
}

impl TooltipProvider {
	pub fn new() -> Self {
		Self::default()
	}

	#[must_use]
	pub fn delay_duration(mut self, ms: f64) -> Self {
		self.delay_duration = ms;
		self
	}

	#[must_use]
	pub fn skip_delay_duration(mut self, ms: f64) -> Self {
		self.skip_delay_duration = ms;
		self
	}

	/// 返回不占布局的容器,里面的 tooltip 共享这套时序。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		scope(doc, parent, self.delay_duration, self.skip_delay_duration, None)
	}
}

/// 一组触发器共用一个气泡,在它们之间滑动。
#[derive(Clone, Copy, Debug)]
pub struct TooltipGroup {
	delay_duration:      f64,
	skip_delay_duration: f64,
}

impl Default for TooltipGroup {
	fn default() -> Self {
		Self { delay_duration: DELAY_MS, skip_delay_duration: SKIP_MS }
	}
}

impl TooltipGroup {
	pub fn new() -> Self {
		Self::default()
	}

	#[must_use]
	pub fn delay_duration(mut self, ms: f64) -> Self {
		self.delay_duration = ms;
		self
	}

	#[must_use]
	pub fn skip_delay_duration(mut self, ms: f64) -> Self {
		self.skip_delay_duration = ms;
		self
	}

	/// 返回不占布局的容器,触发器挂在它下面(中间可以有任意布局)。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		scope(doc, parent, self.delay_duration, self.skip_delay_duration, Some(Group::default()))
	}
}

struct Scope {
	delay:      f64,
	skip:       f64,
	/// 这之前打开的邻居免延迟。
	warm_until: f64,
	group:      Option<Group>,
}

#[derive(Default)]
struct Group {
	/// 气泡在场(打开或保持中)的触发器。
	shown: Option<NodeId>,
	side:  Option<Placed>,
}

/// 组里气泡落在哪一侧;页面滚动或窗口尺寸变了就作废。
#[derive(Clone, Copy)]
struct Placed {
	side:     TooltipSide,
	scrolls:  u64,
	viewport: (f32, f32),
}

struct Props {
	content:        Content,
	caps:           Vec<String>,
	side:           TooltipSide,
	side_offset:    f32,
	delay:          Option<f64>,
	follow:         Option<FollowCursor>,
	hoverable:      bool,
	on_open_change: Option<OnOpenChange>,
}

/// 挂在触发器上。
struct State {
	props:     Rc<Props>,
	id:        u64,
	forced:    Option<bool>,
	/// 悬停与焦点想要的状态。
	want:      bool,
	/// 实际是否打开。
	open:      bool,
	/// 指针按下过触发器,还没移开。
	pressed:   bool,
	/// 指针已离开触发器,正越过缝隙或停在气泡上。
	roaming:   bool,
	/// 键盘焦点打开的。
	focused:   bool,
	pointer:   Option<(f32, f32)>,
	bubble:    Option<Bubble>,
	delay:     Option<TimerId>,
	hold:      Option<TimerId>,
	fallback:  Option<TimerId>,
	/// 打开前触发器原有的 `aria-describedby`。
	described: Option<Option<String>>,
}

#[derive(Clone, Copy)]
struct Bubble {
	root:     NodeId,
	follow:   NodeId,
	surface:  NodeId,
	shape:    NodeId,
	label:    NodeId,
	previous: NodeId,
	/// 定位完成后实际所在的一侧;定位前是首选侧。
	side:     TooltipSide,
	placed:   bool,
}

#[derive(Default)]
struct Registry {
	ids:     u64,
	/// 有气泡节点的触发器。
	live:    Vec<NodeId>,
	scrolls: u64,
	hooked:  bool,
}

/// 标记已经装过 Escape 监听的模态根。
struct EscapeHooked;

fn scope(doc: &mut Document, parent: NodeId, delay: f64, skip: f64, group: Option<Group>) -> NodeId {
	theme::use_sheet(doc, &SHEET);
	let node = doc.create(Tag::Div);
	doc.add_class(node, "zx-tooltip-scope");
	doc.append(parent, node);
	doc.set_state(node, Scope { delay, skip, warm_until: f64::NEG_INFINITY, group });
	node
}

fn scope_of(doc: &Document, trigger: NodeId) -> Option<NodeId> {
	doc.ancestors(trigger).find(|&n| doc.state::<Scope>(n).is_some())
}

fn group_of(doc: &Document, trigger: NodeId) -> Option<NodeId> {
	scope_of(doc, trigger)
		.filter(|&s| doc.state::<Scope>(s).is_some_and(|s| s.group.is_some()))
}

fn group_mut(doc: &mut Document, group: NodeId) -> Option<&mut Group> {
	doc.state_mut::<Scope>(group)?.group.as_mut()
}

fn shown_in(doc: &Document, group: Option<NodeId>) -> Option<NodeId> {
	let shown = doc.state::<Scope>(group?)?.group.as_ref()?.shown?;
	doc.state::<State>(shown)?.bubble.map(|_| shown)
}

fn disabled(doc: &Document, node: NodeId) -> bool {
	doc.attr(node, "disabled").is_some() || doc.attr(node, "data-disabled").is_some()
}

fn listen(doc: &mut Document, trigger: NodeId) {
	doc.on(trigger, EventKind::PointerEnter, move |doc, ev| pointer_enter(doc, trigger, ev));
	doc.on(trigger, EventKind::PointerLeave, move |doc, ev| pointer_leave(doc, trigger, ev));
	doc.on(trigger, EventKind::PointerMove, move |doc, ev| {
		let Some(state) = doc.state_mut::<State>(trigger) else { return };
		if ev.pointer.kind != PointerType::Touch {
			state.pointer = Some((ev.x, ev.y));
			follow(doc, trigger);
		}
	});
	doc.on(trigger, EventKind::PointerDown, move |doc, _| {
		if let Some(state) = doc.state_mut::<State>(trigger) {
			state.pressed = true;
		}
		press_close(doc, trigger);
	});
	// 键盘激活也算按下。
	doc.on(trigger, EventKind::Click, move |doc, ev| {
		if ev.clicks == 0 {
			press_close(doc, trigger);
		}
	});
	doc.on(trigger, EventKind::Focus, move |doc, _| {
		if disabled(doc, trigger) || !doc.matches(trigger, ":focus-visible") {
			return;
		}
		let Some(state) = doc.state_mut::<State>(trigger) else { return };
		if state.pressed {
			return;
		}
		state.focused = true;
		set_want(doc, trigger, true);
	});
	doc.on(trigger, EventKind::Blur, move |doc, _| {
		if let Some(state) = doc.state_mut::<State>(trigger) {
			state.focused = false;
			state.pressed = false;
			set_want(doc, trigger, false);
		}
	});
}

fn pointer_enter(doc: &mut Document, trigger: NodeId, ev: &Event) {
	if ev.pointer.kind == PointerType::Touch || disabled(doc, trigger) {
		return;
	}
	let now = doc.now;
	let scope = scope_of(doc, trigger);
	let group = group_of(doc, trigger);
	let neighbor = shown_in(doc, group).is_some();
	let timing = scope.and_then(|s| doc.state::<Scope>(s)).map(|s| (s.delay, now < s.warm_until));
	let Some(state) = doc.state_mut::<State>(trigger) else { return };
	state.roaming = false;
	state.pointer = Some((ev.x, ev.y));
	if state.pressed || state.want {
		return;
	}
	let delay = state.props.delay.or(timing.map(|t| t.0)).unwrap_or(DELAY_MS);
	let delay = if neighbor || timing.is_some_and(|t| t.1) { 0.0 } else { delay };
	cancel_delay(doc, trigger);
	if delay <= 0.0 {
		set_want(doc, trigger, true);
		return;
	}
	let timer = doc.after_for(trigger, delay, move |doc| set_want(doc, trigger, true));
	if let Some(state) = doc.state_mut::<State>(trigger) {
		state.delay = Some(timer);
	}
}

fn pointer_leave(doc: &mut Document, trigger: NodeId, ev: &Event) {
	cancel_delay(doc, trigger);
	let Some(state) = doc.state_mut::<State>(trigger) else { return };
	state.pressed = false;
	if !state.want {
		return;
	}
	let bubble = state.bubble;
	// 可悬停的单个气泡:指针正越过缝隙时先不关。
	if state.props.hoverable
		&& group_of(doc, trigger).is_none()
		&& let Some(bubble) = bubble
		&& in_safe_area(doc, trigger, bubble, ev.x, ev.y)
	{
		if let Some(state) = doc.state_mut::<State>(trigger) {
			state.roaming = true;
		}
		return;
	}
	set_want(doc, trigger, false);
}

/// 指针在触发器、气泡,或两者之间的缝里。
fn in_safe_area(doc: &Document, trigger: NodeId, bubble: Bubble, x: f32, y: f32) -> bool {
	let t = doc.rect_now(trigger).raw();
	let b = doc.rect_now(bubble.root).raw();
	let inside = |x0: f32, y0: f32, x1: f32, y1: f32| x >= x0 && x <= x1 && y >= y0 && y <= y1;
	if inside(t.x, t.y, t.x + t.w, t.y + t.h) || inside(b.x, b.y, b.x + b.w, b.y + b.h) {
		return true;
	}
	let (left, right) = (t.x.min(b.x), (t.x + t.w).max(b.x + b.w));
	let (top, bottom) = (t.y.min(b.y), (t.y + t.h).max(b.y + b.h));
	match bubble.side {
		TooltipSide::Top => inside(left, b.y + b.h, right, t.y),
		TooltipSide::Bottom => inside(left, t.y + t.h, right, b.y),
		TooltipSide::Left => inside(b.x + b.w, top, t.x, bottom),
		TooltipSide::Right => inside(t.x + t.w, top, b.x, bottom),
	}
}

fn cancel_delay(doc: &mut Document, trigger: NodeId) {
	if let Some(timer) = doc.state_mut::<State>(trigger).and_then(|s| s.delay.take()) {
		doc.cancel_timer_for(trigger, timer);
	}
}

fn set_want(doc: &mut Document, trigger: NodeId, want: bool) {
	if !want {
		cancel_delay(doc, trigger);
	}
	let Some(state) = doc.state_mut::<State>(trigger) else { return };
	if !want {
		state.roaming = false;
	}
	if state.want == want {
		return;
	}
	state.want = want;
	let report = state.props.on_open_change.clone();
	if let Some(report) = report {
		report(doc, want);
	}
	update(doc, trigger);
}

fn update(doc: &mut Document, trigger: NodeId) {
	let Some(state) = doc.state::<State>(trigger) else { return };
	match (state.forced.unwrap_or(state.want), state.open) {
		(true, false) => show(doc, trigger),
		(false, true) => hide(doc, trigger),
		_ => {},
	}
}

/// 按下、Escape:立即关,组内也不保持。
fn press_close(doc: &mut Document, trigger: NodeId) {
	set_want(doc, trigger, false);
	if doc.state::<State>(trigger).is_some_and(|s| s.hold.is_some()) {
		fade(doc, trigger);
	}
}

fn show(doc: &mut Document, trigger: NodeId) {
	if !doc.is_attached(trigger) {
		return;
	}
	let group = group_of(doc, trigger);
	let holder = shown_in(doc, group).filter(|&h| h != trigger);
	// 任意时刻只有一个气泡;同组正在场的那个留给接力。
	for other in doc.ext::<Registry>().live.clone() {
		if other == trigger || Some(other) == holder {
			continue;
		}
		if doc.state::<State>(other).is_none_or(|s| s.forced != Some(true)) {
			press_close(doc, other);
		}
	}
	let Some(state) = doc.state_mut::<State>(trigger) else { return };
	state.open = true;
	let (hold, fallback) = (state.hold.take(), state.fallback.take());
	let mut existing = state.bubble;
	for timer in [hold, fallback].into_iter().flatten() {
		doc.cancel_timer_for(trigger, timer);
	}
	// 自己还在退场但邻居已经接手:重新来过,从邻居那里滑回来。
	if holder.is_some() && existing.is_some() {
		discard(doc, trigger);
		existing = None;
	}
	let bubble = match existing {
		Some(bubble) => bubble,
		None => create(doc, trigger),
	};
	describe(doc, trigger, bubble.root);
	presence::show(doc, bubble.surface);
	if bubble.placed {
		if let Some(node) = group
			&& let Some(group) = group_mut(doc, node)
		{
			group.shown = Some(trigger);
		}
		return;
	}
	doc.show_top_layer(bubble.root, LayerTier::Tooltip, InputTrap::None);
	// 模态对话框里按键到不了文档根,在它的根上另装一份。
	if let Some(modal) = doc.modal_root()
		&& doc.state::<EscapeHooked>(modal).is_none()
	{
		doc.set_state(modal, EscapeHooked);
		doc.on_capture(modal, EventKind::KeyDown, escape);
	}
	let preferred = group.and_then(|g| group_side(doc, g)).unwrap_or_else(|| {
		doc.state::<State>(trigger).map_or(TooltipSide::Top, |s| s.props.side)
	});
	if let Some(b) = doc.state_mut::<State>(trigger).and_then(|s| s.bubble.as_mut()) {
		b.side = preferred;
	}
	doc.set_attr(bubble.surface, "data-side", preferred.as_str());
	anchor(doc, trigger, bubble.root, preferred, None);
	doc.after_layout(bubble.root, move |doc| place(doc, trigger));
}

fn create(doc: &mut Document, trigger: NodeId) -> Bubble {
	let Some(state) = doc.state::<State>(trigger) else { unreachable!("trigger has tooltip state") };
	let (props, id) = (state.props.clone(), state.id);
	let grouped = group_of(doc, trigger).is_some();

	let root = doc.create(Tag::Div);
	doc.add_class(root, "zx-tooltip");
	doc.set_attr(root, "id", format!("zx-tooltip-{id}"));
	doc.set_attr(root, "role", "tooltip");
	doc.set_attr(root, "data-zx-radius", theme::radius_of(doc, trigger).as_str());
	// 气泡挂在 body 上,局部的主题和文字方向要自己带过去。
	let page = doc.root();
	for name in ["data-zx-theme", "dir"] {
		let scoped = doc
			.inclusive_ancestors(trigger)
			.take_while(|&n| n != page)
			.find_map(|n| doc.attr(n, name)?.text().map(|v| v.to_string()));
		if let Some(value) = scoped {
			doc.set_attr(root, name, value);
		}
	}
	if grouped || !props.hoverable {
		doc.add_class(root, "zx-tooltip-through");
	}

	let follow = div(doc, root, "zx-tooltip-follow");
	let surface = div(doc, follow, "zx-tooltip-box");
	doc.add_class(surface, WAITING);
	let shape = div(doc, surface, "zx-tooltip-shape");
	doc.set_attr(shape, "aria-hidden", "true");
	let label = div(doc, surface, "zx-tooltip-label");
	build(doc, label, &props);
	let previous = div(doc, surface, "zx-tooltip-previous");
	doc.set_attr(previous, "aria-hidden", "true");
	let body = doc.body();
	doc.append(body, root);
	presence::attach(doc, surface, PresenceKind::Fade, Tier::Fast);

	let bubble =
		Bubble { root, follow, surface, shape, label, previous, side: props.side, placed: false };
	doc.on(root, EventKind::PointerEnter, move |doc, _| {
		if let Some(state) = doc.state_mut::<State>(trigger)
			&& state.want
		{
			state.roaming = true;
		}
	});
	doc.on(root, EventKind::PointerLeave, move |doc, ev| {
		let Some(state) = doc.state::<State>(trigger) else { return };
		let Some(bubble) = state.bubble else { return };
		if state.want && !in_safe_area(doc, trigger, bubble, ev.x, ev.y) {
			set_want(doc, trigger, false);
		}
	});
	// 触发器从文档里移除时框架撤下顶层并派发 dismiss。
	doc.on_layer_dismiss(root, move |doc| doc.remove(root));
	if let Some(state) = doc.state_mut::<State>(trigger) {
		state.bubble = Some(bubble);
	}
	doc.ext::<Registry>().live.push(trigger);
	bubble
}

fn div(doc: &mut Document, parent: NodeId, class: &str) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.add_class(node, class);
	doc.append(parent, node);
	node
}

/// 气泡里的内容:标签,可选快捷键。
fn build(doc: &mut Document, parent: NodeId, props: &Props) {
	let target = if props.caps.is_empty() {
		parent
	} else {
		div(doc, parent, "zx-tooltip-row")
	};
	match &props.content {
		Content::Text(text) => {
			let node = doc.create(Tag::Span);
			doc.add_class(node, "zx-tooltip-text");
			doc.set_text(node, text);
			doc.append(target, node);
		},
		Content::Build(build) => {
			let node = div(doc, target, "zx-tooltip-rich");
			build(doc, node);
		},
	}
	if !props.caps.is_empty() {
		let group = kbd::mount_group(doc, target, &props.caps, KbdTone::Inverted);
		doc.set_attr(group, "aria-hidden", "true");
	}
}

/// 按 `side` 锚定。左右两侧框架只会顶对齐,量到气泡高度后用触发器上的一块等高矩形让它居中。
fn anchor(
	doc: &mut Document,
	trigger: NodeId,
	root: NodeId,
	side: TooltipSide,
	height: Option<f32>,
) {
	let Some(gap) = doc.state::<State>(trigger).map(|s| s.props.side_offset) else { return };
	let target = match height {
		Some(h) => {
			let size = doc.box_size(trigger);
			let rect = gfx::Rect::new(0.0, (size.h - h) / 2.0, size.w, h);
			Anchor::Local {
				node:   trigger,
				rect:   PxRect::<LocalPx>::new(rect),
				offset: gfx::Vec2::ZERO,
			}
		},
		None => Anchor::Node(trigger),
	};
	let sizing = if side.horizontal() {
		AnchorSizing::Fixed(Overflow::Prefer)
	} else {
		AnchorSizing::Centered(Overflow::Prefer)
	};
	let placement = AnchorPlacement { anchor: target, prefer: side.placement(), gap, margin: MARGIN };
	doc.set_layer_anchor_sizing(root, Some(placement), sizing);
}

/// 排版完成后:确定实际所在侧,决定自己进场还是从邻居滑过来。
fn place(doc: &mut Document, trigger: NodeId) {
	let Some(state) = doc.state::<State>(trigger) else { return };
	let Some(bubble) = state.bubble else { return };
	if !state.open || bubble.placed {
		return;
	}
	if bubble.side.horizontal() {
		let height = doc.box_size(bubble.root).h;
		anchor(doc, trigger, bubble.root, bubble.side, Some(height));
	}
	let t = doc.rect(trigger).raw();
	let b = doc.rect(bubble.root).raw();
	let side = if b.y + b.h <= t.y {
		TooltipSide::Top
	} else if b.y >= t.y + t.h {
		TooltipSide::Bottom
	} else if b.x + b.w <= t.x {
		TooltipSide::Left
	} else if b.x >= t.x + t.w {
		TooltipSide::Right
	} else {
		bubble.side
	};
	doc.set_attr(bubble.surface, "data-side", side.as_str());
	if let Some(b) = doc.state_mut::<State>(trigger).and_then(|s| s.bubble.as_mut()) {
		b.side = side;
		b.placed = true;
	}
	follow(doc, trigger);

	let group = group_of(doc, trigger);
	let holder = shown_in(doc, group).filter(|&h| h != trigger);
	if let Some(node) = group {
		let placed = Placed { side, scrolls: doc.ext::<Registry>().scrolls, viewport: viewport(doc) };
		if let Some(group) = group_mut(doc, node) {
			group.side = Some(placed);
			group.shown = Some(trigger);
		}
	}
	if let Some(holder) = holder {
		let from = doc.state::<State>(holder).and_then(|s| Some((s.bubble?, s.props.clone())));
		if let Some((from, props)) = from {
			if from.placed && from.side == side {
				glide(doc, trigger, holder, from, &props);
				return;
			}
			// 翻到另一侧时不能跨着按钮滑过去:旧的淡出,新的自己进场。
			press_close(doc, holder);
			if doc.state::<State>(holder).is_some_and(|s| s.bubble.is_some()) {
				fade(doc, holder);
			}
		}
	}
	// 翻面后起始偏移变了,让它先生效再过渡。
	doc.rect(bubble.surface);
	doc.remove_class(bubble.surface, WAITING);
}

/// 同一个气泡从旧位置与尺寸滑到新的,标签随之移动并交叉淡化。
fn glide(doc: &mut Document, trigger: NodeId, holder: NodeId, from: Bubble, from_props: &Props) {
	let Some(to) = doc.state::<State>(trigger).and_then(|s| s.bubble) else { return };
	// 起点取旧气泡此刻实际画出的矩形,滑到一半也连续。
	let a = doc.rect(from.shape).raw();
	if let Some(state) = doc.state_mut::<State>(holder) {
		state.want = false;
		state.open = false;
	}
	undescribe(doc, holder);
	discard(doc, holder);

	doc.add_class(to.surface, STILL);
	doc.remove_class(to.surface, WAITING);
	let b = doc.rect(to.surface).raw();
	insets(doc, to.shape, [a.x - b.x, a.y - b.y, b.x + b.w - a.x - a.w, b.y + b.h - a.y - a.h]);
	let ride = format!(
		"{}px {}px",
		a.x + a.w / 2.0 - (b.x + b.w / 2.0),
		a.y + a.h / 2.0 - (b.y + b.h / 2.0)
	);
	doc.style(to.label).text(Property::Translate, &ride).text(Property::Opacity, "0");
	build(doc, to.previous, from_props);
	doc.style(to.previous).text(Property::Translate, &ride).text(Property::Opacity, "1");
	doc.rect(to.shape);

	doc.remove_class(to.surface, STILL);
	insets(doc, to.shape, [0.0; 4]);
	doc.style(to.label).text(Property::Translate, "0px 0px").text(Property::Opacity, "1");
	doc.style(to.previous).text(Property::Translate, "0px 0px").text(Property::Opacity, "0");
	let gone = Tier::Fast.exit().as_secs_f64() * 1000.0;
	doc.after_for(to.previous, gone, move |doc| {
		for child in doc.children(to.previous).to_vec() {
			doc.remove(child);
		}
	});
}

/// 背景块相对气泡盒子的四边偏移:左、上、右、下。
fn insets(doc: &mut Document, shape: NodeId, [left, top, right, bottom]: [f32; 4]) {
	doc
		.style(shape)
		.set(Property::Left, left)
		.set(Property::Top, top)
		.set(Property::Right, right)
		.set(Property::Bottom, bottom);
}

fn group_side(doc: &mut Document, group: NodeId) -> Option<TooltipSide> {
	let scrolls = doc.ext::<Registry>().scrolls;
	let size = viewport(doc);
	let placed = doc.state::<Scope>(group)?.group.as_ref()?.side?;
	(placed.scrolls == scrolls && placed.viewport == size).then_some(placed.side)
}

fn viewport(doc: &mut Document) -> (f32, f32) {
	let root = doc.root();
	let size = doc.box_size(root);
	(size.w, size.h)
}

fn follow(doc: &mut Document, trigger: NodeId) {
	let Some(state) = doc.state::<State>(trigger) else { return };
	let (Some(axis), Some(bubble)) = (state.props.follow, state.bubble) else { return };
	// 没有指针(受控打开)时停在中心。
	let pointer = state.pointer;
	let t = doc.rect_now(trigger).raw();
	let (x, y) = match (pointer, axis) {
		(Some((x, _)), FollowCursor::X) => (x - (t.x + t.w / 2.0), 0.0),
		(Some((_, y)), FollowCursor::Y) => (0.0, y - (t.y + t.h / 2.0)),
		(None, _) => (0.0, 0.0),
	};
	doc.style(bubble.follow).text(Property::Translate, &format!("{x}px {y}px"));
}

fn hide(doc: &mut Document, trigger: NodeId) {
	cancel_delay(doc, trigger);
	let Some(state) = doc.state_mut::<State>(trigger) else { return };
	state.open = false;
	let bubble = state.bubble;
	undescribe(doc, trigger);
	let until = doc.now;
	if let Some(scope) = scope_of(doc, trigger)
		&& let Some(scope) = doc.state_mut::<Scope>(scope)
	{
		scope.warm_until = until + scope.skip;
	}
	let group = group_of(doc, trigger);
	if bubble.is_some_and(|b| b.placed) && shown_in(doc, group) == Some(trigger) {
		let timer = doc.after_for(trigger, HOLD_MS, move |doc| fade(doc, trigger));
		if let Some(state) = doc.state_mut::<State>(trigger) {
			state.hold = Some(timer);
		}
		return;
	}
	fade(doc, trigger);
}

/// 淡出后移除气泡。
fn fade(doc: &mut Document, trigger: NodeId) {
	let Some(state) = doc.state_mut::<State>(trigger) else { return };
	let (hold, fallback) = (state.hold.take(), state.fallback.take());
	let Some(bubble) = state.bubble else { return };
	for timer in [hold, fallback].into_iter().flatten() {
		doc.cancel_timer_for(trigger, timer);
	}
	if let Some(node) = group_of(doc, trigger)
		&& let Some(group) = group_mut(doc, node)
		&& group.shown == Some(trigger)
	{
		group.shown = None;
	}
	let wait = Tier::Fast.exit().as_secs_f64() * 1000.0 + FALLBACK_SLACK_MS;
	let timer = doc.after_for(trigger, wait, move |doc| discard(doc, trigger));
	if let Some(state) = doc.state_mut::<State>(trigger) {
		state.fallback = Some(timer);
	}
	presence::exit(doc, bubble.surface, move |doc| discard(doc, trigger));
}

/// 立即移除气泡。
fn discard(doc: &mut Document, trigger: NodeId) {
	let Some(state) = doc.state_mut::<State>(trigger) else { return };
	let (hold, fallback) = (state.hold.take(), state.fallback.take());
	let bubble = state.bubble.take();
	for timer in [hold, fallback].into_iter().flatten() {
		doc.cancel_timer_for(trigger, timer);
	}
	doc.ext::<Registry>().live.retain(|&n| n != trigger);
	if let Some(node) = group_of(doc, trigger)
		&& let Some(group) = group_mut(doc, node)
		&& group.shown == Some(trigger)
	{
		group.shown = None;
	}
	if let Some(bubble) = bubble {
		doc.hide_top_layer(bubble.root);
		doc.remove(bubble.root);
	}
}

fn describe(doc: &mut Document, trigger: NodeId, bubble: NodeId) {
	let before = doc.attr(trigger, "aria-describedby").and_then(|v| v.text()).map(|v| v.to_string());
	let Some(id) = doc.attr(bubble, "id").and_then(|v| v.text()).map(|v| v.to_string()) else {
		return;
	};
	let Some(state) = doc.state_mut::<State>(trigger) else { return };
	if state.described.is_some() {
		return;
	}
	let value = match &before {
		Some(other) => format!("{other} {id}"),
		None => id,
	};
	state.described = Some(before);
	doc.set_attr(trigger, "aria-describedby", value);
}

fn undescribe(doc: &mut Document, trigger: NodeId) {
	let Some(before) = doc.state_mut::<State>(trigger).and_then(|s| s.described.take()) else {
		return;
	};
	match before {
		Some(value) => doc.set_attr(trigger, "aria-describedby", value),
		None => doc.remove_attr(trigger, "aria-describedby"),
	}
}

fn escape(doc: &mut Document, ev: &mut Event) {
	if ev.key != Some(Key::Escape) || ev.is_prevented() {
		return;
	}
	let mut closed = false;
	for trigger in doc.ext::<Registry>().live.clone() {
		if doc.state::<State>(trigger).is_some_and(|s| s.open && s.forced.is_none()) {
			press_close(doc, trigger);
			closed = true;
		}
	}
	// 气泡是最上面那层:这次 Escape 不再关它下面的对话框或菜单。
	if closed {
		ev.prevent();
	}
}

/// 装一次文档级监听。
fn hook(doc: &mut Document) {
	let registry = doc.ext::<Registry>();
	if registry.hooked {
		return;
	}
	registry.hooked = true;
	let root = doc.root();
	doc.on_capture(root, EventKind::KeyDown, escape);
	doc.on_capture(root, EventKind::Scroll, |doc, _| doc.ext::<Registry>().scrolls += 1);
	doc.on_capture(root, EventKind::PointerMove, |doc, ev| {
		if doc.ext::<Registry>().live.is_empty() {
			return;
		}
		for trigger in doc.ext::<Registry>().live.clone() {
			let Some(state) = doc.state::<State>(trigger) else { continue };
			if let Some(bubble) = state.bubble
				&& state.roaming
				&& !in_safe_area(doc, trigger, bubble, ev.x, ev.y)
			{
				set_want(doc, trigger, false);
			}
		}
	});
	// 指针离开窗口:缝里或气泡上的指针不会再有移动事件。
	doc.on(root, EventKind::PointerLeave, move |doc, ev| {
		if ev.target != root {
			return;
		}
		for trigger in doc.ext::<Registry>().live.clone() {
			if doc.state::<State>(trigger).is_some_and(|s| !s.focused) {
				set_want(doc, trigger, false);
			}
		}
	});
}
