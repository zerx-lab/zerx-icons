//! 图标或文字切换,新旧同时进行。
//!
//! 容器的元素子节点是几份内容,叠在同一格里,容器按最大的一份定尺寸,切换时不跳。当前那份带
//! `data-active`,其余的对无障碍隐藏。

use brayer::ui::{Document, NodeId};

/// 切换的样子。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
	/// 淡入淡出,同时缩放与模糊:图标用。
	#[default]
	Icon,
	/// 只淡入淡出:文字用。
	Fade,
}

/// 把 `container` 变成切换容器,先显示 `active`(它的某个子节点)。调用前子节点要已经建好。
pub fn attach(doc: &mut Document, container: NodeId, kind: Kind, active: NodeId) {
	doc.add_class(container, "zx-swap");
	let kind = match kind {
		Kind::Icon => "icon",
		Kind::Fade => "fade",
	};
	doc.set_attr(container, "data-zx-swap", kind);
	show(doc, container, active);
}

/// 换成 `active`。
pub fn show(doc: &mut Document, container: NodeId, active: NodeId) {
	let items: Vec<NodeId> = doc.children(container).to_vec();
	for item in items {
		if item == active {
			doc.set_attr(item, "data-active", true);
			doc.remove_attr(item, "aria-hidden");
		} else {
			doc.remove_attr(item, "data-active");
			doc.set_attr(item, "aria-hidden", "true");
		}
	}
}
