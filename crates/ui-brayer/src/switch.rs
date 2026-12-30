//! 开关,行为见 `components/switch/craft.md`。
//!
//! 整行就是控件:根是 `brayer::base` 的 `Switch`(`role="switch"`),里面是轨道和文字。滑块的位置与
//! 形状由样式按状态给出,代码只在拖动时写它的横向位置。

use std::{cell::Cell, rc::Rc};

use brayer::{
	base::{Switch as BaseSwitch, SwitchChange},
	sheet,
	ui::{
		Document, EventKind, Key, NodeId, PointerButton, PointerType, Sheet, Tag, css::Property,
	},
};

use crate::theme::{self, Size};

const SHEET: Sheet = sheet!("switch.css");

/// 滑块四周留白。
const INSET: f32 = 2.0;
/// 移动不到它仍算点击。
const DRAG_THRESHOLD: f32 = 2.0;

type Change = Rc<dyn Fn(&mut Document, bool)>;

/// 开关。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone, Default)]
pub struct Switch {
	label:           String,
	checked:         Option<bool>,
	default_checked: bool,
	disabled:        bool,
	size:            Option<Size>,
	on_change:       Option<Change>,
}

impl Switch {
	/// `label` 是开关旁的文字,同时是可访问名称。
	pub fn new(label: impl Into<String>) -> Self {
		Self { label: label.into(), ..Self::default() }
	}

	/// 受控的开关状态,与 [`Switch::on_change`] 配合。
	pub fn checked(mut self, checked: bool) -> Self {
		self.checked = Some(checked);
		self
	}

	/// 非受控时的初始状态。
	pub fn default_checked(mut self, checked: bool) -> Self {
		self.default_checked = checked;
		self
	}

	pub fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}

	/// 不设时跟随外层的尺寸档。
	pub fn size(mut self, size: Size) -> Self {
		self.size = Some(size);
		self
	}

	/// 点击、Space、Enter 或拖过中点松手时调用,参数是要切换到的值。
	pub fn on_change(mut self, handler: impl Fn(&mut Document, bool) + 'static) -> Self {
		self.on_change = Some(Rc::new(handler));
		self
	}

	/// 装到 `parent` 下,返回 `role="switch"` 的整行。
	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = doc.mount_component::<BaseSwitch>(parent, BaseSwitch::default());
		doc.add_class(root, "zx-switch");
		doc.set_attr(root, "data-gesture-drag", "x");
		if let Some(size) = self.size {
			theme::scope_size(doc, root, Some(size));
		}
		let thumb = doc.children(root)[0];
		let track = doc.create(Tag::Span);
		doc.set_attr(track, "data-part", "track");
		doc.append(root, track);
		doc.append(track, thumb);
		let label = doc.create(Tag::Span);
		doc.set_attr(label, "data-part", "label");
		doc.set_text(label, &self.label);
		doc.append(root, label);

		doc.set_state(root, State {
			checked:    self.checked.unwrap_or(self.default_checked),
			controlled: self.checked.is_some(),
			disabled:   self.disabled,
			label:      self.label,
			on_change:  self.on_change,
		});
		apply(doc, root);

		doc.on_action::<SwitchChange>(root, move |doc, change| {
			if change.target != root {
				return false;
			}
			let Some(state) = doc.state_mut::<State>(root) else {
				return false;
			};
			if !state.controlled {
				state.checked = change.checked;
			}
			let on_change = state.on_change.clone();
			apply(doc, root);
			if let Some(handler) = on_change {
				handler(doc, change.checked);
			}
			false
		});
		gestures(doc, root, track, thumb);
		root
	}
}

struct State {
	checked:    bool,
	controlled: bool,
	disabled:   bool,
	label:      String,
	on_change:  Option<Change>,
}

/// 当前是否打开。
pub fn is_checked(doc: &Document, switch: NodeId) -> bool {
	doc.state::<State>(switch).is_some_and(|state| state.checked)
}

/// 改开关状态;受控时父级用它把新值写回来。
pub fn set_checked(doc: &mut Document, switch: NodeId, checked: bool) {
	if let Some(state) = doc.state_mut::<State>(switch) {
		state.checked = checked;
		apply(doc, switch);
	}
}

pub fn set_disabled(doc: &mut Document, switch: NodeId, disabled: bool) {
	if let Some(state) = doc.state_mut::<State>(switch) {
		state.disabled = disabled;
		apply(doc, switch);
	}
}

fn apply(doc: &mut Document, root: NodeId) {
	let Some(state) = doc.state::<State>(root) else {
		return;
	};
	let disabled = state.disabled;
	let props = BaseSwitch::default()
		.checked(state.checked)
		.disabled(disabled)
		.label(state.label.clone());
	doc.patch_component::<BaseSwitch>(root, props);
	if disabled {
		doc.remove_attr(root, "data-hovered");
		doc.remove_attr(root, "data-pressed");
	}
}

fn disabled(doc: &Document, root: NodeId) -> bool {
	doc.state::<State>(root).is_none_or(|state| state.disabled)
}

/// 一次按下。长度是元素自己的 CSS px,指针坐标是视口 px。
#[derive(Clone, Copy)]
struct Press {
	pointer:  u32,
	start:    f32,
	/// 按下时滑块画出的位置,弹簧途中按下也从这里起步。
	base:     f32,
	/// 拖动中的滑块位置;还没越过死区时为 `None`。
	dragged:  Option<f32>,
}

fn gestures(doc: &mut Document, root: NodeId, track: NodeId, thumb: NodeId) {
	let press: Rc<Cell<Option<Press>>> = Rc::default();

	doc.on(root, EventKind::PointerEnter, move |doc, ev| {
		if ev.pointer.kind == PointerType::Mouse && !disabled(doc, root) {
			doc.set_attr(root, "data-hovered", true);
		}
	});
	doc.on(root, EventKind::PointerLeave, move |doc, ev| {
		if ev.target == root {
			doc.remove_attr(root, "data-hovered");
		}
	});

	let held = press.clone();
	doc.on(root, EventKind::PointerDown, move |doc, ev| {
		if ev.button != PointerButton::Primary || !ev.pointer.primary || disabled(doc, root) {
			return;
		}
		let zoom = doc.current_zoom(root);
		let base = (doc.rect(thumb).raw().x - doc.rect(track).raw().x) / zoom;
		held.set(Some(Press { pointer: ev.pointer.id, start: ev.x, base, dragged: None }));
		doc.set_pointer_capture(root);
		doc.set_attr(root, "data-pressed", true);
	});

	let held = press.clone();
	doc.on(root, EventKind::PointerMove, move |doc, ev| {
		let Some(mut press) = held.get().filter(|p| p.pointer == ev.pointer.id) else {
			return;
		};
		let zoom = doc.current_zoom(root);
		let dx = (ev.x - press.start) / zoom;
		if press.dragged.is_none() {
			if dx.abs() < DRAG_THRESHOLD {
				return;
			}
			// 拖过之后松手带来的 click 不再切换。
			doc.deny_click();
			doc.set_attr(root, "data-dragging", true);
		}
		let (height, max) = travel(doc, track);
		let x = (press.base + dx).clamp(INSET, max);
		press.dragged = Some(x);
		held.set(Some(press));
		// 按压时压扁量的一半把滑块往下移,绕自身中线压扁。
		let y = INSET + squash(height) / 2.0;
		doc.style(thumb)
			.text(Property::Translate, &format!("{x}px {y}px"));
	});

	let held = press.clone();
	doc.on(root, EventKind::PointerUp, move |doc, ev| {
		if ev.button != PointerButton::Primary || held.get().is_none_or(|p| p.pointer != ev.pointer.id) {
			return;
		}
		let Some(press) = held.take() else {
			return;
		};
		let rect = doc.rect(root).raw();
		let outside =
			ev.x < rect.x || ev.x >= rect.x + rect.w || ev.y < rect.y || ev.y >= rect.y + rect.h;
		let next = press.dragged.map(|x| {
			// 松手位置过了行程中点为开,与从哪边拖起无关;RTL 下开在左端。
			let middle = (INSET + travel(doc, track).1) / 2.0;
			if crate::choice::is_rtl(doc, root) { x < middle } else { x > middle }
		});
		if press.dragged.is_some() || outside {
			doc.deny_click();
		}
		release(doc, root, thumb);
		if next.is_some_and(|next| next != is_checked(doc, root)) {
			doc.click(root);
		}
	});

	// 系统取消手势时弹回,不切换。松手后的 `LostPointerCapture` 到这里时按下已经结束。
	for kind in [EventKind::PointerCancel, EventKind::LostPointerCapture] {
		let held = press.clone();
		doc.on(root, kind, move |doc, ev| {
			if held.get().is_some_and(|p| p.pointer == ev.pointer.id) {
				held.set(None);
				release(doc, root, thumb);
			}
		});
	}

	// Space 按住呈按压形状,松开时由基础按钮切换;Enter 按下即切换。
	doc.on(root, EventKind::KeyDown, move |doc, ev| {
		if ev.key == Some(Key::Space) && !ev.repeat && !disabled(doc, root) {
			doc.set_attr(root, "data-pressed", true);
		}
	});
	doc.on(root, EventKind::KeyUp, move |doc, ev| {
		if ev.key == Some(Key::Space) {
			doc.remove_attr(root, "data-pressed");
		}
	});
	doc.on(root, EventKind::FocusOut, move |doc, _| {
		if press.get().is_none() {
			doc.remove_attr(root, "data-pressed");
		}
	});
}

/// 去掉拖动写的位置,滑块由样式接手,从当前画出的位置过渡过去。
fn release(doc: &mut Document, root: NodeId, thumb: NodeId) {
	doc.style(thumb).clear(Property::Translate);
	doc.remove_attr(root, "data-dragging");
	doc.remove_attr(root, "data-pressed");
}

/// 按压时的加宽与压扁量:静止边长的四分之一。
fn squash(track_height: f32) -> f32 {
	((track_height - INSET * 2.0) / 4.0).round()
}

/// 轨道高,以及拖动时滑块能到的最右位置(滑块保持按压形状)。
fn travel(doc: &mut Document, track: NodeId) -> (f32, f32) {
	let zoom = doc.current_zoom(track);
	let rect = doc.rect(track).raw();
	let (width, height) = (rect.w / zoom, rect.h / zoom);
	let pressed = height - INSET * 2.0 + squash(height);
	(height, width - INSET - pressed)
}
