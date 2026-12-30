//! `components/badge/craft.md` 里用户看得见的边界情况,裸 `Document`。

use brayer::ui::{Document, NodeId, Tag};
use zerx_ui_brayer::{Badge, BadgeColor, BadgeVariant, badge, theme};

struct Stage {
	doc: Document,
}

impl Stage {
	fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(600.0, 400.0, 1.0);
		theme::install(&mut doc);
		Self { doc }
	}

	fn frame(&mut self) {
		self.doc.begin_layout_batch();
		self.doc.update_document(0.0);
		self.doc.run_callbacks();
		self.doc.finish_layout(|_| {});
	}

	fn div(&mut self, style: &str) -> NodeId {
		let node = self.doc.create(Tag::Div);
		self.doc.set_style(node, style);
		let body = self.doc.body();
		self.doc.append(body, node);
		node
	}

	fn part(&self, root: NodeId, name: &str) -> Option<NodeId> {
		self
			.doc
			.query_all_in(root, &format!("[data-part='{name}']"))
			.expect("selector parses")
			.first()
			.copied()
	}

	fn rect(&mut self, node: NodeId) -> (f32, f32, f32, f32) {
		let r = self.doc.rect(node).raw();
		(r.x, r.y, r.w, r.h)
	}
}

#[test]
fn badge_truncates_label_keeps_dot() {
	let mut stage = Stage::new();
	let row = stage.div("display: flex; width: 80px");
	let node = Badge::new("A label far too long for the box it sits in")
		.variant(BadgeVariant::Dot)
		.color(BadgeColor::Green)
		.mount(&mut stage.doc, row);
	stage.frame();
	let dot = stage.part(node, "dot").expect("dot badges have a dot");
	let label = stage.part(node, "label").expect("label");
	let (x, _, w, height) = stage.rect(node);
	let (lx, _, lw, _) = stage.rect(label);
	assert!(w <= 80.0, "shrinks into its box: {w}");
	assert_eq!(stage.rect(dot).2, 7.0, "the dot never shrinks");
	assert!(lx + lw <= x + w, "the label is cut, not spilling");

	// 文字再长也只占一行。
	badge::set_text(&mut stage.doc, node, "Short");
	stage.frame();
	assert_eq!(stage.rect(node).3, height);
}

#[test]
fn badge_rtl_dot_at_start() {
	let mut stage = Stage::new();
	for (dir, dot_first) in [("ltr", true), ("rtl", false)] {
		let row = stage.div("display: flex");
		stage.doc.set_attr(row, "dir", dir);
		let node = Badge::new("Stable")
			.variant(BadgeVariant::Dot)
			.mount(&mut stage.doc, row);
		stage.frame();
		let dot = stage.part(node, "dot").expect("dot");
		let label = stage.part(node, "label").expect("label");
		assert_eq!(stage.rect(dot).0 < stage.rect(label).0, dot_first, "{dir}");
	}
}
