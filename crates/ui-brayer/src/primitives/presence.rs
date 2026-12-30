//! 弹层、toast、对话框的进场与退场。
//!
//! 进场由 `@starting-style` 从初始状态过渡过来;退场加 `closing` 类(`brayer::base` 的弹层用的也是它),
//! 过渡结束后才执行收尾。退场途中重新打开从当前状态继续。
//!
//! 弹层按 `data-side`(`brayer::base` 会写)决定从哪一侧进入。挂了 presence 的元素不要再自己设
//! `opacity`、`translate`、`scale`。

use std::time::Duration;

use brayer::ui::{Document, ExitTransition, NodeId, TimerId};

use super::Tier;

/// 减少动态效果时淡出最长多久,与框架对过渡的上限一致。
const REDUCED: Duration = Duration::from_millis(150);

const CLOSING: &str = "closing";

/// 进退场的形态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	/// 菜单、下拉、popover:从触发点一侧移 4px,纵向 0.96。
	Popup,
	/// 对话框:原地从 0.97 放大。
	Dialog,
	/// 只有淡入淡出:遮罩、tooltip。
	Fade,
}

impl Kind {
	const fn as_str(self) -> &'static str {
		match self {
			Self::Popup => "popup",
			Self::Dialog => "dialog",
			Self::Fade => "fade",
		}
	}
}

/// 减少动态效果时正在淡出。
struct Leaving {
	timer: TimerId,
	inert: bool,
}

/// 让 `node` 按 `kind` 与 `tier` 进退场。
pub fn attach(doc: &mut Document, node: NodeId, kind: Kind, tier: Tier) {
	doc.add_class(node, "zx-presence");
	doc.set_attr(node, "data-zx-presence", kind.as_str());
	doc.set_attr(node, "data-zx-tier", tier.as_str());
}

/// 显示;正在退场时从当前状态返回。
pub fn show(doc: &mut Document, node: NodeId) {
	cancel(doc, node);
	doc.remove_attr(node, "hidden");
}

/// 播放退场,结束后设 `hidden`。
pub fn hide(doc: &mut Document, node: NodeId) {
	exit(doc, node, move |doc| doc.set_attr(node, "hidden", true));
}

/// 播放退场,结束后从文档移除。
pub fn remove(doc: &mut Document, node: NodeId) {
	exit(doc, node, move |doc| doc.remove(node));
}

/// 播放退场,结束后调用 `done`;期间 `node` 是 `inert` 的。已经在退场时忽略。
///
/// 时长取 `node` 上的 `data-zx-tier`(没有时按 `fast`)。[`cancel`] 或 [`show`] 会撤销,`done` 不再调用。
pub fn exit(doc: &mut Document, node: NodeId, done: impl FnOnce(&mut Document) + 'static) {
	if is_leaving(doc, node) {
		return;
	}
	if !doc.reduced_motion {
		doc.exit_then(node, ExitTransition::class(CLOSING), done);
		return;
	}
	// 框架在减少动态效果时直接结束退场;规范要求保留淡出,这里自己等它。
	if doc
		.focused()
		.is_some_and(|f| doc.inclusive_ancestors(f).any(|n| n == node))
	{
		doc.blur();
	}
	let tier = doc
		.attr(node, "data-zx-tier")
		.and_then(|v| v.text())
		.and_then(|v| Tier::parse(&v))
		.unwrap_or_default();
	let inert = doc.attr(node, "inert").is_none();
	if inert {
		doc.set_attr(node, "inert", true);
	}
	doc.add_class(node, CLOSING);
	let ms = tier.exit().min(REDUCED).as_secs_f64() * 1000.0;
	let timer = doc.after_for(node, ms, move |doc| {
		if let Some(leaving) = doc.take_state::<Leaving>(node) {
			restore(doc, node, leaving.inert);
			done(doc);
		}
	});
	doc.set_state(node, Leaving { timer, inert });
}

/// 撤销正在进行的退场。
pub fn cancel(doc: &mut Document, node: NodeId) {
	doc.cancel_exit(node);
	if let Some(leaving) = doc.take_state::<Leaving>(node) {
		doc.cancel_timer_for(node, leaving.timer);
		restore(doc, node, leaving.inert);
	}
}

/// `node` 是否正在退场。
pub fn is_leaving(doc: &Document, node: NodeId) -> bool {
	doc.is_exiting(node) || doc.state::<Leaving>(node).is_some()
}

fn restore(doc: &mut Document, node: NodeId, inert: bool) {
	doc.remove_class(node, CLOSING);
	if inert {
		doc.remove_attr(node, "inert");
	}
}
