//! 轮播指示点,行为见 `components/carousel-dots/craft.md`。
//!
//! 每个点是 `brayer::base` 的 `Button`,整组共用一个横向 [`Highlight`]。自动播放按逐帧经过的时间
//! 累加进度(`Document::on_refresh`),只改当前胶囊里填充条的位移。

use std::{rc::Rc, time::Duration};

use brayer::{
	base::Button as BaseButton,
	sheet,
	ui::{Document, EventKind, NodeId, Sheet, Tag},
};

use crate::{primitives::Highlight, theme};

const SHEET: Sheet = sheet!("carousel_dots.css");

/// 两帧间隔达到它视为卡顿(后台标签页),这一帧不计时。
const STALL_MS: f64 = 100.0;

/// 自动播放。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Autoplay {
	/// 一页停留的时间,默认 3 秒。
	pub duration: Duration,
	/// 停在当前进度。
	pub paused:   bool,
	/// `false` 时最后一页填满后停住,默认 `true`。
	pub looping:  bool,
}

impl Default for Autoplay {
	fn default() -> Self {
		Self {
			// 翻页间隔,不是过渡时长。
			duration: Duration::from_secs(3),
			paused:   false,
			looping:  true,
		}
	}
}

type Change = Rc<dyn Fn(&mut Document, usize)>;
type Label = Rc<dyn Fn(usize) -> String>;

/// 轮播指示点。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct CarouselDots {
	count:           usize,
	value:           Option<usize>,
	default_value:   usize,
	autoplay:        Option<Autoplay>,
	progress:        Option<f32>,
	label:           Option<Label>,
	on_value_change: Option<Change>,
}

struct State {
	dots:       Vec<NodeId>,
	value:      usize,
	controlled: bool,
	autoplay:   Option<Autoplay>,
	progress:   Option<f32>,
	change:     Option<Change>,
	/// 当前胶囊里的填充条。
	fill:       Option<NodeId>,
	/// 本页已走过的比例。
	elapsed:    f64,
	/// 这一页已经请求过翻页,`value` 变化之前不再请求。
	advanced:   bool,
	ticking:    bool,
	last:       f64,
}

impl CarouselDots {
	pub fn new(count: usize) -> Self {
		Self { count, ..Self::default() }
	}

	/// 受控下标:点击与自动播放只回调,由 [`set_value`] 换页。超出范围时没有胶囊。
	pub fn value(mut self, value: usize) -> Self {
		self.value = Some(value);
		self
	}

	/// 非受控时的初始下标,默认 0。
	pub fn default_value(mut self, value: usize) -> Self {
		self.default_value = value;
		self
	}

	pub fn autoplay(mut self, autoplay: Autoplay) -> Self {
		self.autoplay = Some(autoplay);
		self
	}

	/// 外部驱动的 0..1,优先于自动播放。
	pub fn progress(mut self, progress: f32) -> Self {
		self.progress = Some(progress);
		self
	}

	/// 每个点的可访问名称,默认 `Go to slide N`。
	pub fn label(mut self, label: impl Fn(usize) -> String + 'static) -> Self {
		self.label = Some(Rc::new(label));
		self
	}

	/// 点击任意点(包括当前点)时传该下标;自动播放完一页时传下一页。
	pub fn on_value_change(mut self, handler: impl Fn(&mut Document, usize) + 'static) -> Self {
		self.on_value_change = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent` 下,返回根元素。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-carousel-dots");
		doc.set_attr(root, "role", "group");
		doc.set_attr(root, "aria-label", "Slides");
		doc.append(parent, root);
		let highlight = Highlight::attach(doc, root);
		highlight.add_class(doc, "zx-carousel-highlight");

		let dots = (0..self.count)
			.map(|index| {
				let label = self
					.label
					.as_ref()
					.map_or_else(|| format!("Go to slide {}", index + 1), |label| label(index));
				let dot =
					doc.mount_component::<BaseButton>(root, BaseButton::default().label(label));
				doc.set_attr(dot, "type", "button");
				doc.set_attr(dot, "data-part", "dot");
				let track = doc.create(Tag::Span);
				doc.set_attr(track, "data-part", "track");
				doc.append(dot, track);
				doc.on(dot, EventKind::Click, move |doc, _| select(doc, root, index));
				highlight.add(doc, dot);
				dot
			})
			.collect();

		doc.set_state(root, State {
			dots,
			value: self.value.unwrap_or(self.default_value),
			controlled: self.value.is_some(),
			autoplay: self.autoplay,
			progress: self.progress,
			change: self.on_value_change,
			fill: None,
			elapsed: 0.0,
			advanced: false,
			ticking: false,
			last: 0.0,
		});
		place_current(doc, root);
		sync(doc, root);
		root
	}
}

/// 换页(受控与否都可用)。下标变化时本页进度归零。
pub fn set_value(doc: &mut Document, dots: NodeId, value: usize) {
	let Some(state) = doc.state_mut::<State>(dots) else { return };
	if state.value == value {
		return;
	}
	state.value = value;
	state.elapsed = 0.0;
	state.advanced = false;
	place_current(doc, dots);
	sync(doc, dots);
}

/// 当前下标。
pub fn value(doc: &Document, dots: NodeId) -> usize {
	doc.state::<State>(dots).map_or(0, |state| state.value)
}

/// 开关或更换自动播放;从关到开时从头计时。
pub fn set_autoplay(doc: &mut Document, dots: NodeId, autoplay: Option<Autoplay>) {
	let Some(state) = doc.state_mut::<State>(dots) else { return };
	if state.autoplay.is_none() && autoplay.is_some() {
		state.elapsed = 0.0;
		state.advanced = false;
	}
	state.autoplay = autoplay;
	sync(doc, dots);
}

/// 暂停或继续自动播放;没有自动播放时无效。
pub fn set_paused(doc: &mut Document, dots: NodeId, paused: bool) {
	if let Some(autoplay) = doc.state_mut::<State>(dots).and_then(|s| s.autoplay.as_mut()) {
		autoplay.paused = paused;
		sync(doc, dots);
	}
}

/// 换外部进度;`None` 交还给自动播放。只改填充条。
pub fn set_progress(doc: &mut Document, dots: NodeId, progress: Option<f32>) {
	if let Some(state) = doc.state_mut::<State>(dots) {
		state.progress = progress;
		sync(doc, dots);
	}
}

fn select(doc: &mut Document, root: NodeId, index: usize) {
	let Some(state) = doc.state::<State>(root) else { return };
	let (controlled, change) = (state.controlled, state.change.clone());
	if !controlled {
		set_value(doc, root, index);
	}
	if let Some(change) = change {
		change(doc, index);
	}
}

/// 把 `aria-current` 与填充条挪到当前点。
fn place_current(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else { return };
	let (current, old) = (state.dots.get(state.value).copied(), state.fill);
	for index in 0..state.dots.len() {
		let Some(dot) = doc.state::<State>(root).map(|s| s.dots[index]) else { return };
		if Some(dot) == current {
			doc.set_attr(dot, "aria-current", "true");
		} else {
			doc.remove_attr(dot, "aria-current");
		}
	}
	if let Some(old) = old {
		doc.remove(old);
	}
	let fill = current.and_then(|dot| {
		let track = doc.children(dot).iter().copied().find(|&n| {
			doc.attr(n, "data-part")
				.and_then(|v| v.text())
				.is_some_and(|v| v == "track")
		})?;
		let fill = doc.create(Tag::Span);
		doc.set_attr(fill, "data-part", "fill");
		doc.set_attr(fill, "aria-hidden", "true");
		doc.append(track, fill);
		Some(fill)
	});
	if let Some(state) = doc.state_mut::<State>(root) {
		state.fill = fill;
	}
}

/// 内部计时此刻该不该走。
fn running(doc: &Document, state: &State) -> bool {
	state.autoplay.is_some_and(|autoplay| !autoplay.paused)
		&& state.progress.is_none()
		&& state.value < state.dots.len()
		&& !doc.reduced_motion
}

/// 静态时满格;自动播放按走过的比例,减少动态效果时停在起点。
fn paint(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else { return };
	let Some(fill) = state.fill else { return };
	let shown = match state.progress {
		Some(progress) => progress.clamp(0.0, 1.0),
		None if state.autoplay.is_none() => 1.0,
		None if doc.reduced_motion => 0.0,
		None => state.elapsed as f32,
	};
	doc.style(fill)
		.var("--zx-carousel-progress", shown.to_string().as_str());
}

fn sync(doc: &mut Document, root: NodeId) {
	paint(doc, root);
	let now = doc.now;
	let Some(state) = doc.state::<State>(root) else { return };
	if state.ticking || state.advanced || !running(doc, state) {
		return;
	}
	if let Some(state) = doc.state_mut::<State>(root) {
		state.ticking = true;
		state.last = now;
	}
	doc.on_refresh(move |doc| tick(doc, root));
}

/// 返回 `true` 时停止逐帧回调。
fn tick(doc: &mut Document, root: NodeId) -> bool {
	let now = doc.now;
	let Some(state) = doc.state::<State>(root) else { return true };
	if !doc.contains(root) {
		return true;
	}
	if !running(doc, state) {
		if let Some(state) = doc.state_mut::<State>(root) {
			state.ticking = false;
		}
		paint(doc, root);
		return true;
	}
	let Some(state) = doc.state_mut::<State>(root) else { return true };
	let Some(autoplay) = state.autoplay else { return true };
	let delta = now - state.last;
	state.last = now;
	if delta < STALL_MS {
		let dwell = autoplay.duration.as_secs_f64() * 1000.0;
		state.elapsed = (state.elapsed + delta / dwell).min(1.0);
	}
	let done = state.elapsed >= 1.0;
	paint(doc, root);
	if !done {
		return false;
	}
	let Some(state) = doc.state_mut::<State>(root) else { return true };
	state.ticking = false;
	let (value, count) = (state.value, state.dots.len());
	if !autoplay.looping && value + 1 == count {
		state.advanced = true;
		return true;
	}
	state.advanced = true;
	select(doc, root, (value + 1) % count);
	true
}
