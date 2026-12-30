//! DatePicker 与 ColorPickerPopover 共用的非模态弹层:定位、进退场、透明遮挡层。
//!
//! 遮挡层盖住整个窗口、在锚点处挖空(四块拼成),弹层外的按压只关闭弹层,不落到页面上;
//! Escape、按遮挡层、焦点移出组件都只是请求关闭,开合状态归调用方。

use std::{cell::Cell, rc::Rc};

use brayer::{
	sheet,
	ui::{
		Document, Event, EventKind, LocalPx, NodeId, PxRect, Sheet, Tag,
		css::Property,
		gfx,
		placement::Side,
		top_layer::{Anchor, AnchorPlacement, AnchorSizing, InputTrap, LayerTier},
	},
};

use crate::{
	menu::{ensure_side, forward_wheel, is_rtl, mark_side},
	primitives::{PresenceKind, Tier, presence, resize},
	theme,
};

const SHEET: Sheet = sheet!("popover.css");

/// 弹层与锚点的间距。
const GAP: f32 = 6.0;
/// 与窗口边缘的最小距离。
const MARGIN: f32 = 8.0;

type Dismiss = Rc<dyn Fn(&mut Document)>;

pub(crate) struct Popover {
	pub panel: NodeId,
	root:      NodeId,
	/// 挂载时排在面板前面;后来加的内容插在它之前。
	pub shield: NodeId,
	covers:    [NodeId; 4],
	/// 定位参照。
	anchor:    Cell<NodeId>,
	/// 遮挡层挖空的元素。
	hole:      Cell<NodeId>,
	open:      Cell<bool>,
}

impl Popover {
	/// `root` 是组件根(含锚点),遮挡层与面板挂在它下面。`dismiss` 在 Escape、按遮挡层、
	/// 焦点离开 `root` 时调用。
	pub fn mount(
		doc: &mut Document,
		root: NodeId,
		anchor: NodeId,
		class: &str,
		dismiss: impl Fn(&mut Document) + 'static,
	) -> Rc<Self> {
		theme::use_sheet(doc, &SHEET);
		let dismiss: Dismiss = Rc::new(dismiss);

		let shield = doc.create(Tag::Div);
		doc.add_class(shield, "zx-popover-shield");
		doc.set_attr(shield, "aria-hidden", "true");
		doc.set_attr(shield, "hidden", true);
		let covers = std::array::from_fn(|_| {
			let cover = doc.create(Tag::Div);
			doc.add_class(cover, "zx-popover-cover");
			doc.append(shield, cover);
			cover
		});
		doc.append(root, shield);

		let panel = doc.create(Tag::Div);
		doc.add_class(panel, "zx-popover");
		doc.add_class(panel, class);
		doc.set_attr(panel, "role", "dialog");
		doc.set_attr(panel, "tabindex", "-1");
		doc.set_attr(panel, "hidden", true);
		doc.append(root, panel);
		presence::attach(doc, panel, PresenceKind::Popup, Tier::Fast);

		let this = Rc::new(Self {
			panel,
			root,
			shield,
			covers,
			anchor: Cell::new(anchor),
			hole: Cell::new(anchor),
			open: Cell::new(false),
		});

		let on_dismiss = dismiss.clone();
		doc.on_layer_dismiss(panel, move |doc| on_dismiss(doc));
		let on_dismiss = dismiss.clone();
		doc.on(shield, EventKind::PointerDown, move |doc, ev| {
			ev.prevent();
			ev.stop();
			on_dismiss(doc);
		});
		let weak = Rc::downgrade(&this);
		doc.on(shield, EventKind::Wheel, move |doc, ev: &mut Event| {
			ev.prevent();
			ev.stop();
			forward_wheel(doc, shield, ev);
			if let Some(this) = weak.upgrade() {
				this.cut(doc);
			}
		});
		// 焦点移到组件之外就关闭(弹层里叠的菜单仍是它的后代)。
		let weak = Rc::downgrade(&this);
		doc.on(root, EventKind::FocusOut, move |doc, _| {
			let (weak, dismiss) = (weak.clone(), dismiss.clone());
			doc.after_for(root, 0.0, move |doc| {
				let Some(this) = weak.upgrade().filter(|this| this.open.get()) else { return };
				if doc.focused().is_some_and(|f| !this.contains(doc, f)) {
					dismiss(doc);
				}
			});
		});
		// 窗口或面板尺寸变化后重新挖洞。
		let weak = Rc::downgrade(&this);
		resize::watch(doc, panel, move |doc| {
			if let Some(this) = weak.upgrade().filter(|this| this.open.get()) {
				this.cut(doc);
			}
		});
		this
	}

	/// 定位参照与遮挡层的洞,下次打开时生效。
	pub fn set_anchor(&self, anchor: NodeId, hole: NodeId) {
		self.anchor.set(anchor);
		self.hole.set(hole);
	}

	pub fn is_open(&self) -> bool {
		self.open.get()
	}

	fn contains(&self, doc: &Document, node: NodeId) -> bool {
		doc.inclusive_ancestors(node).any(|n| n == self.root)
	}

	/// 打开;焦点不动,由调用方决定。
	pub fn open(&self, doc: &mut Document) {
		if self.open.replace(true) {
			return;
		}
		theme::popup_surface(doc, self.panel, self.anchor.get());
		presence::cancel(doc, self.panel);
		doc.remove_attr(self.panel, "hidden");
		doc.remove_attr(self.shield, "hidden");
		doc.show_top_layer(self.shield, LayerTier::Popover, InputTrap::None);
		doc.show_top_layer(self.panel, LayerTier::Popover, InputTrap::None);
		doc.set_layer_return_focus(self.panel, None);
		presence::show(doc, self.panel);
		self.place(doc);
		ensure_side(doc, self.panel);
		self.cut(doc);
	}

	/// 关闭;焦点在面板里时交给 `return_to`。
	pub fn close(&self, doc: &mut Document, return_to: Option<NodeId>) {
		if !self.open.replace(false) {
			return;
		}
		let focus_inside = doc
			.focused()
			.is_some_and(|f| doc.inclusive_ancestors(f).any(|n| n == self.panel));
		doc.hide_top_layer(self.shield);
		doc.set_attr(self.shield, "hidden", true);
		if focus_inside {
			match return_to {
				Some(target) => doc.focus(target),
				None => doc.blur(),
			}
		}
		doc.retire_top_layer(self.panel);
		let panel = self.panel;
		presence::exit(doc, panel, move |doc| {
			doc.hide_top_layer(panel);
			doc.set_attr(panel, "hidden", true);
		});
	}

	/// 面板在锚点下方、对齐阅读方向的起始边;放不下时引擎翻到上方。
	fn place(&self, doc: &mut Document) {
		let anchor = self.anchor.get();
		// 读一次矩形让面板先排版。
		doc.rect(self.panel);
		let target = if is_rtl(doc, anchor) {
			let (a, p) = (doc.box_size(anchor), doc.box_size(self.panel));
			Anchor::Local {
				node:   anchor,
				rect:   PxRect::<LocalPx>::new(gfx::Rect::new(0.0, 0.0, a.w, a.h)),
				offset: gfx::Vec2::new(a.w - p.w, 0.0),
			}
		} else {
			Anchor::Node(anchor)
		};
		doc.observe_layer_anchor(self.panel, mark_side);
		let placement =
			AnchorPlacement { anchor: target, prefer: Side::Below, gap: GAP, margin: MARGIN };
		doc.set_layer_anchor_sizing(self.panel, Some(placement), AnchorSizing::Fit);
	}

	/// 四块盖住窗口、空出 `hole`。
	fn cut(&self, doc: &mut Document) {
		let hole = doc.rect(self.hole.get()).raw();
		let all = doc.rect(self.shield).raw();
		let (x, y) = (hole.x - all.x, hole.y - all.y);
		let areas = [
			(0.0, 0.0, all.w, y),
			(0.0, y + hole.h, all.w, all.h - y - hole.h),
			(0.0, y, x, hole.h),
			(x + hole.w, y, all.w - x - hole.w, hole.h),
		];
		for (&cover, (left, top, width, height)) in self.covers.iter().zip(areas) {
			doc.style(cover)
				.set(Property::Left, left)
				.set(Property::Top, top)
				.set(Property::Width, width.max(0.0))
				.set(Property::Height, height.max(0.0));
		}
	}
}
