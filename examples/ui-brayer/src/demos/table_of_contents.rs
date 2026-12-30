use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{TableOfContents, TableOfContentsAnchor, TocItem, TocSide};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "table-of-contents",
	demos: &[("basic", basic), ("headings", headings), ("playground", playground)],
};

const BASIC: [(&str, &str, &str); 6] = [
	(
		"toc-basic-overview",
		"Overview",
		"A short tour of how releases move from a branch to your users.",
	),
	(
		"toc-basic-branches",
		"Branches and reviews",
		"Every change starts on a branch and needs one approval.",
	),
	(
		"toc-basic-checks",
		"Automated checks",
		"Types, tests and size budgets run before anything can merge.",
	),
	(
		"toc-basic-previews",
		"Preview builds",
		"Each pull request gets its own address that lives for a week.",
	),
	(
		"toc-basic-rollout",
		"Staged rollout",
		"Releases reach five percent of traffic first, then everyone.",
	),
	(
		"toc-basic-rollback",
		"Rolling back",
		"One command restores the previous release in under a minute.",
	),
];

const HEADINGS: [(u8, &str, &str); 7] = [
	(2, "toc-headings-install", "Installation"),
	(3, "toc-headings-packages", "Package managers"),
	(3, "toc-headings-manual", "Manual setup"),
	(2, "toc-headings-theming", "Theming"),
	(3, "toc-headings-tokens", "Color tokens"),
	(3, "toc-headings-dark", "Following the system color scheme and overriding it per region"),
	(2, "toc-headings-upgrading", "Upgrading"),
];

const SECTIONS: [(&str, &str, u8); 9] = [
	("toc-playground-intro", "Introduction", 1),
	("toc-playground-concepts", "Core concepts", 1),
	("toc-playground-projects", "Projects", 2),
	("toc-playground-members", "Members and roles", 2),
	("toc-playground-guests", "Guest access", 3),
	("toc-playground-billing", "Billing", 1),
	("toc-playground-invoices", "Invoices", 2),
	("toc-playground-tax", "Tax numbers", 3),
	("toc-playground-support", "Support", 1),
];

fn el(doc: &mut Document, parent: NodeId, tag: Tag, style: &str) -> NodeId {
	let node = doc.create(tag);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

fn text(doc: &mut Document, parent: NodeId, tag: Tag, style: &str, value: &str) {
	let node = el(doc, parent, tag, style);
	doc.set_text(node, value);
}

/// 一篇可滚动的文章与页边距里的目录槽;返回 `(文章, 槽)`。
fn stage(doc: &mut Document, parent: NodeId, side: TocSide) -> (NodeId, NodeId) {
	doc.set_style(parent, "width: 100%");
	let frame = el(doc, parent, Tag::Div, "position: relative; width: 100%; height: 380px");
	let padding = match side {
		TocSide::Left => "0 24px 0 72px",
		TocSide::Right => "0 72px 0 24px",
	};
	let article = el(
		doc,
		frame,
		Tag::Article,
		&format!(
			"height: 100%; overflow-y: auto; padding: {padding}; font-size: var(--zx-fs-body); \
			 line-height: var(--zx-lh-body)"
		),
	);
	doc.set_attr(article, "tabindex", "-1");
	let slot = el(
		doc,
		frame,
		Tag::Div,
		&format!(
			"position: absolute; top: 0; bottom: 0; {}: 24px; display: flex; align-items: center",
			side.as_str()
		),
	);
	(article, slot)
}

fn heading(doc: &mut Document, article: NodeId, id: &str, tag: Tag, size: u32, title: &str) {
	let section = el(doc, article, Tag::Section, "");
	let anchor = TableOfContentsAnchor::new(id).mount(doc, section);
	text(
		doc,
		anchor,
		tag,
		&format!("margin: 0; padding: 24px 0 8px; font-size: {size}px; font-weight: 700"),
		title,
	);
}

fn muted(doc: &mut Document, article: NodeId, margin: &str, value: &str) {
	let section = doc.children(article).last().copied().unwrap_or(article);
	text(
		doc,
		section,
		Tag::P,
		&format!("margin: {margin}; color: var(--zx-muted-foreground)"),
		value,
	);
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let (article, slot) = stage(doc, parent, TocSide::Left);
	for (id, label, lead) in BASIC {
		heading(doc, article, id, Tag::H2, 16, label);
		muted(doc, article, "0", lead);
		// Web 版是浏览器默认的段落外边距 1em。
		muted(
			doc,
			article,
			"var(--zx-fs-body) 0",
			"Teams usually adjust this step to match how often they ship. Keep the defaults until a \
			 release actually hurts, then change one thing at a time and write down why.",
		);
	}
	TableOfContents::new(BASIC.map(|(id, label, _)| TocItem::new(id, label))).mount(doc, slot);
}

fn headings(doc: &mut Document, parent: NodeId, _props: &Value) {
	let (article, slot) = stage(doc, parent, TocSide::Right);
	for (level, id, title) in HEADINGS {
		let (tag, size) = if level == 2 { (Tag::H2, 16) } else { (Tag::H3, 14) };
		heading(doc, article, id, tag, size, title);
		muted(
			doc,
			article,
			"0",
			"Add the package, import the stylesheet once and render a component. Nothing else needs \
			 configuring, and every value you might want to change is a CSS variable.",
		);
		muted(
			doc,
			article,
			"var(--zx-fs-body) 0",
			"The defaults are chosen to look right on their own, so start there and adjust only what \
			 your product actually needs.",
		);
	}
	// Web 版用 `useHeadings` 从标题读出;原生端直接给出同样的条目(h2 是 1 级)。
	TableOfContents::new(HEADINGS.map(|(level, id, title)| TocItem::new(id, title).level(level - 1)))
		.side(TocSide::Right)
		.mount(doc, slot);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let side = props.get("side").and_then(Value::as_str).and_then(TocSide::parse).unwrap_or_default();
	let levels =
		props.get("levels").and_then(Value::as_str).and_then(|v| v.parse().ok()).unwrap_or(3u8);
	let (article, slot) = stage(doc, parent, side);
	for (id, label, level) in SECTIONS {
		let level = level.min(levels);
		heading(doc, article, id, Tag::H2, if level == 1 { 16 } else { 14 }, label);
		muted(
			doc,
			article,
			"0",
			"Everything in this section applies to every workspace. Settings made on a project take \
			 priority over the workspace defaults, and members see the change the next time the page \
			 loads.",
		);
	}
	TableOfContents::new(SECTIONS.map(|(id, label, level)| TocItem::new(id, label).level(level.min(levels))))
		.side(side)
		.mount(doc, slot);
}
