//! 内容增减时容器高度弹到新值:chip 字段换行、命令面板过滤。
//!
//! 改内容之前调用 [`hold`] 记下当前高度,改完调用 [`release`]。只在两次调用之间高度变了才播放,
//! 首次显示、缩放与滚动直接到位;减少动态效果时直接到位。

use brayer::{
	kit::motion,
	ui::{
		Document, NodeId,
		anim::{AnimId, Fill, Keyframe},
		css::{Property, TimingFunction},
	},
};

use super::Tier;

/// 节点上正在进行的高度动画。
struct Running(AnimId);

/// 当前画出的高度(进行中的动画被撤掉)。传给 [`release`]。
pub fn hold(doc: &mut Document, node: NodeId) -> f32 {
	doc.rect(node);
	let height = doc.box_size(node).h;
	if let Some(Running(anim)) = doc.take_state::<Running>(node) {
		doc.anim_cancel(anim);
	}
	height
}

/// 从 `from` 弹到现在的排版高度。
pub fn release(doc: &mut Document, node: NodeId, from: f32, tier: Tier) {
	if doc.reduced_motion || from <= 0.0 {
		return;
	}
	doc.rect(node);
	let to = doc.box_size(node).h;
	if to <= 0.0 || (to - from).abs() < 0.5 {
		return;
	}
	let spring = tier.spring();
	let easing = TimingFunction::Spring {
		duration: spring.duration.as_secs_f32(),
		bounce:   spring.bounce,
	};
	let timing = motion::timing(spring.duration.as_secs_f64() * 1000.0, easing, Fill::None);
	let frames = vec![
		Keyframe::new().set(Property::Height, from),
		Keyframe::new().set(Property::Height, to),
	];
	let anim = doc.animate(node, frames, timing);
	doc.set_state(node, Running(anim));
}
