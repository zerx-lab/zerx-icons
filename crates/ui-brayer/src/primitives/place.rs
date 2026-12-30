//! 把绝对定位的装饰元素(高亮、指示器、合并背景)摆到某个选项的位置上。

use brayer::ui::{Document, NodeId, css::Property};

/// 相对装饰元素自身布局原点的矩形。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Area {
	pub x: f32,
	pub y: f32,
	pub w: f32,
	pub h: f32,
}

/// `item` 相对 `marker` 静止位置的矩形;还没有布局盒时为 `None`。
///
/// 读布局位置而不是 `Document::rect`:弹层进场时带缩放,带变换的矩形会把装饰摆偏。
/// `marker` 是 `left: 0; top: 0` 的绝对定位元素,两者相减即抵消容器的边框与内边距。
pub(crate) fn measure(doc: &Document, marker: NodeId, item: NodeId, container: NodeId) -> Option<Area> {
	if !doc.is_attached(item) {
		return None;
	}
	let size = doc.box_size(item);
	if size.w <= 0.0 || size.h <= 0.0 {
		return None;
	}
	let at = doc.offset_in(item, container);
	let origin = doc.offset_in(marker, container);
	Some(Area { x: at.x - origin.x, y: at.y - origin.y, w: size.w, h: size.h })
}

/// 把 `node` 摆到 `area`。`snap` 为真时直接到位,否则从当前位置过渡过去。
pub(crate) fn put(doc: &mut Document, node: NodeId, area: Area, snap: bool) {
	doc.set_attr(node, "data-motion", if snap { "snap" } else { "glide" });
	let translate = format!("{}px {}px", area.x, area.y);
	doc.style(node)
		.text(Property::Translate, &translate)
		.set(Property::Width, area.w)
		.set(Property::Height, area.h);
}

/// 把一个装饰元素(对无障碍隐藏)插到 `container` 最前面。
pub(super) fn decoration(doc: &mut Document, container: NodeId, class: &str) -> NodeId {
	let node = doc.create(brayer::ui::Tag::Div);
	doc.add_class(node, class);
	doc.set_attr(node, "aria-hidden", "true");
	doc.set_attr(node, "data-state", "off");
	let first = doc.children(container).first().copied();
	doc.insert_before(container, node, first);
	node
}
