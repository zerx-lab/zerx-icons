//! 手风琴、可折叠分组的开合。
//!
//! 用法:一个外层元素套恰好一个内容元素。内容的内外边距写在它自己的子元素上,否则收不到 0。
//! 高度用 `grid-template-rows: 0fr → 1fr` 过渡:反向时从当前高度继续,只有自身开合时播放,
//! 内容自己变高时直接跟上。减少动态效果时高度直接到位,只留淡入淡出。

use brayer::ui::{Document, EventKind, NodeId, css::Property};

use super::Tier;

/// 把 `root` 变成可开合的容器,初始状态为 `open`,不播动画。
pub fn attach(doc: &mut Document, root: NodeId, tier: Tier, open: bool) {
	doc.add_class(root, "zx-collapse");
	doc.set_attr(root, "data-zx-tier", tier.as_str());
	apply(doc, root, open);
	doc.on(root, EventKind::TransitionEnd, move |doc, ev| {
		if ev.target == root && ev.property == Some(Property::GridTemplateRows) {
			doc.remove_attr(root, "data-animating");
		}
	});
}

/// 展开或收起。
pub fn set_open(doc: &mut Document, root: NodeId, open: bool) {
	if is_open(doc, root) == open {
		return;
	}
	// 开合途中裁掉溢出;停住后放开,子元素的焦点环才不会被切掉。
	if !doc.reduced_motion {
		doc.set_attr(root, "data-animating", true);
	}
	apply(doc, root, open);
}

/// 当前是否展开。
pub fn is_open(doc: &Document, root: NodeId) -> bool {
	doc.attr(root, "data-state")
		.and_then(|v| v.text())
		.is_some_and(|v| v == "open")
}

fn apply(doc: &mut Document, root: NodeId, open: bool) {
	doc.set_attr(root, "data-state", if open { "open" } else { "closed" });
	let content = doc.children(root).first().copied();
	if let Some(content) = content {
		if open {
			doc.remove_attr(content, "inert");
		} else {
			doc.set_attr(content, "inert", true);
		}
	}
}
