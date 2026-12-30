use std::{
	cell::{Cell, OnceCell, RefCell},
	rc::Rc,
};

use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{
	Card, CardBorder, CardButton, CardButtonVariant, CardContent, CardDescription, CardFeature,
	CardFooter, CardGroup, CardHeader, CardImage, CardMedia, CardOrientation, CardTitle, card,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "card",
	demos: &[
		("basic", basic),
		("grid", grid),
		("outlined", outlined),
		("separated", separated),
		("promo", promo),
		("selected", selected),
		("playground", playground),
	],
};

/// 按品牌色着色的示例图片与 logo(与 React 示例的 SVG 相同)。
const ART: &str = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 320 180' width='320' height='180' preserveAspectRatio='xMidYMid slice'><rect width='320' height='180' fill='%236B97FF' fill-opacity='0.16'/><circle cx='236' cy='62' r='78' fill='%236B97FF' fill-opacity='0.28'/><circle cx='92' cy='156' r='96' fill='%236B97FF' fill-opacity='0.4'/><circle cx='196' cy='112' r='34' fill='%236B97FF'/></svg>";
const LOGO: &str = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32' width='32' height='32'><rect width='32' height='32' rx='8' fill='%236B97FF'/><path d='M10 10h12L10 22h12' fill='none' stroke='%23fff' stroke-width='3' stroke-linecap='round' stroke-linejoin='round'/></svg>";

/// 示例自己的图标:`features.ts` 的 24 网格换算到 16 网格。
#[derive(Clone, Copy)]
struct Icon(&'static IconData);

impl IconSet for Icon {
	fn data(self) -> &'static IconData {
		self.0
	}
}

macro_rules! icon {
	($name:literal, $($path:literal),+) => {
		Icon(&IconData {
			name:   $name,
			source: concat!(
				r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round">"#,
				$(r#"<path d=""#, $path, r#""/>"#,)+
				"</svg>"
			),
			size:   Size::new(16.0, 16.0),
			style:  IconStyle::Stroke,
		})
	};
}

/// 四张功能卡,各示例共用:(标题, 描述, 图标)。
const FEATURES: [(&str, &str, Icon); 4] = [
	(
		"Spring motion",
		"Three speed tiers shared by every component",
		icon!("circle", "M13.3333 8a5.3333 5.3333 0 1 1-10.6667 0 5.3333 5.3333 0 0 1 10.6667 0z"),
	),
	(
		"Keyboard ready",
		"Focus rings and ARIA roles built into each part",
		icon!(
			"shield",
			"M8 2l4.6667 2v3.3333c0 3-2 5.5333-4.6667 6.6667-2.6667-1.1333-4.6667-3.6667-4.6667-6.6667V4z"
		),
	),
	(
		"Themeable",
		"Change radius, size and accent while it runs",
		icon!(
			"palette",
			"M8 2a6 6 0 0 0 0 12c.8 0 1.2-.5333 1.2-1.1333 0-.8-.6667-1.0667-.6667-1.7333s.5333-1.1333 1.2-1.1333h1.6a2.6667 2.6667 0 0 0 2.6667-2.6667c0-2.9333-2.6667-5.3333-6-5.3333z",
			"M5 7.6667h.0067",
			"M6.6667 5h.0067",
			"M9.6667 5h.0067"
		),
	),
	(
		"Dark theme",
		"Colors follow light and dark without extra work",
		icon!("moon", "M13.3333 9.6667a5.6667 5.6667 0 0 1-7-7 5.6667 5.6667 0 1 0 7 7z"),
	),
];

const BRUSH: Icon = icon!(
	"brush",
	"M9.6667 3l3.3333 3.3333-4.6667 4.6667-3.3333-3.3333z",
	"M5 7.6667l-2.3333 3.6667a1.3333 1.3333 0 0 0 2 2l3.6667-2.3333"
);

const GRID: Icon = icon!(
	"grid",
	"M2.6667 2.6667h4.6667v4.6667H2.6667z",
	"M8.6667 2.6667h4.6667v4.6667H8.6667z",
	"M2.6667 8.6667h4.6667v4.6667H2.6667z",
	"M8.6667 8.6667h4.6667v4.6667H8.6667z"
);

/// 铺满示例宽度、限宽居中的容器。
fn frame(doc: &mut Document, parent: NodeId, width: u32) -> NodeId {
	doc.set_style(parent, "width: 100%");
	let node = doc.create(Tag::Div);
	doc.set_style(node, format!("width: 100%; max-width: {width}px; margin: 0 auto"));
	doc.append(parent, node);
	node
}

fn open(_doc: &mut Document) {}

fn header(doc: &mut Document, card: NodeId, title: &str, description: &str) {
	let header = CardHeader::new().mount(doc, card);
	CardTitle::new(title).mount(doc, header);
	CardDescription::new(description).mount(doc, header);
}

fn footer(doc: &mut Document, card: NodeId, buttons: &[(CardButtonVariant, &str)]) {
	let footer = CardFooter::new().mount(doc, card);
	for &(variant, text) in buttons {
		CardButton::new(text)
			.variant(variant)
			.on_click(open)
			.mount(doc, footer);
	}
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let frame = frame(doc, parent, 520);
	let group = CardGroup::new()
		.orientation(CardOrientation::Inline)
		.mount(doc, frame);
	for (title, description, icon) in FEATURES {
		let card = Card::new().on_click(open).mount(doc, group);
		CardMedia::icon(icon).mount(doc, card);
		header(doc, card, title, description);
		footer(doc, card, &[(CardButtonVariant::Ghost, "Open")]);
	}
}

fn grid(doc: &mut Document, parent: NodeId, _props: &Value) {
	let frame = frame(doc, parent, 560);
	let group = CardGroup::new()
		.columns(2)
		.separated(true)
		.border(CardBorder::Outlined)
		.mount(doc, frame);
	for (title, description, _) in FEATURES {
		let card = Card::new().on_click(open).mount(doc, group);
		CardImage::new(ART).mount(doc, card);
		header(doc, card, title, description);
		footer(doc, card, &[
			(CardButtonVariant::Primary, "Start"),
			(CardButtonVariant::Secondary, "Details"),
		]);
	}
}

fn outlined(doc: &mut Document, parent: NodeId, _props: &Value) {
	let frame = frame(doc, parent, 520);
	let group = CardGroup::new()
		.orientation(CardOrientation::Inline)
		.border(CardBorder::Outlined)
		.mount(doc, frame);
	for (title, description, _) in FEATURES {
		let card = Card::new().on_click(open).mount(doc, group);
		CardMedia::logo(LOGO).mount(doc, card);
		header(doc, card, title, description);
		footer(doc, card, &[(CardButtonVariant::Primary, "Start")]);
	}
}

fn separated(doc: &mut Document, parent: NodeId, _props: &Value) {
	let frame = frame(doc, parent, 560);
	let group = CardGroup::new()
		.orientation(CardOrientation::Inline)
		.separated(true)
		.mount(doc, frame);
	for (title, description, _) in FEATURES {
		let card = Card::new().on_click(open).mount(doc, group);
		CardImage::new(ART).mount(doc, card);
		header(doc, card, title, description);
		footer(doc, card, &[
			(CardButtonVariant::Primary, "Start"),
			(CardButtonVariant::Secondary, "Details"),
			(CardButtonVariant::Ghost, "Open"),
		]);
	}
}

/// 关掉后原处换成 `Restore card`,再按回来。
fn promo(doc: &mut Document, parent: NodeId, _props: &Value) {
	let slot = frame(doc, parent, 300);
	promo_card(doc, slot);
}

fn promo_card(doc: &mut Document, slot: NodeId) {
	let card = Card::new()
		.dismissible(true)
		.on_dismiss(move |doc| {
			clear(doc, slot);
			let restore = CardButton::new("Restore card")
				.variant(CardButtonVariant::Link)
				.on_click(move |doc| {
					clear(doc, slot);
					promo_card(doc, slot);
				})
				.mount(doc, slot);
			doc.set_style(restore, "text-decoration: underline; margin: 0 auto; display: flex; width: max-content");
		})
		.mount(doc, slot);
	doc.set_style(card, "border: 1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)");
	CardImage::new(ART).mount(doc, card);
	let header = CardHeader::new().mount(doc, card);
	CardTitle::new("Try the new Card").mount(doc, header);
	let content = CardContent::new().mount(doc, card);
	CardFeature::new()
		.icon(BRUSH)
		.title("Sharp at any size")
		.description("Built from tokens, so light, dark and every radius match")
		.mount(doc, content);
	CardFeature::new()
		.icon(GRID)
		.title("Three layouts")
		.description("Stacked, inline or grid from one set of parts")
		.mount(doc, content);
	footer(doc, card, &[(CardButtonVariant::Primary, "Start"), (CardButtonVariant::Ghost, "Details")]);
}

fn clear(doc: &mut Document, node: NodeId) {
	for child in doc.children(node).to_vec() {
		doc.remove(child);
	}
}

fn selected(doc: &mut Document, parent: NodeId, _props: &Value) {
	let frame = frame(doc, parent, 520);
	let group = CardGroup::new()
		.orientation(CardOrientation::Inline)
		.mount(doc, frame);
	let cards = Rc::new(RefCell::new(Vec::new()));
	for (index, (title, description, icon)) in FEATURES.into_iter().enumerate() {
		let all = cards.clone();
		let card = Card::new()
			.label(title)
			.selected(index == 1)
			.on_click(move |doc| {
				for (at, &card) in all.borrow().iter().enumerate() {
					card::set_selected(doc, card, at == index);
				}
			})
			.mount(doc, group);
		CardMedia::icon(icon).mount(doc, card);
		header(doc, card, title, description);
		cards.borrow_mut().push(card);
	}
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |key: &str| props.get(key).and_then(Value::as_str);
	let on = |key: &str, default| props.get(key).and_then(Value::as_bool).unwrap_or(default);
	let media = text("media").unwrap_or("icon");
	let description = on("description", true);
	let orientation = text("orientation")
		.and_then(CardOrientation::parse)
		.unwrap_or_default();
	let inline = orientation == CardOrientation::Inline;
	let columns = text("columns").unwrap_or("2");
	let count = if columns == "3" { 6 } else { 4 };
	let columns = columns.parse().unwrap_or(2);
	let border = text("border").and_then(CardBorder::parse).unwrap_or_default();
	let fluid_hover = on("fluidHover", true);
	let accent = on("coloredIcon", false) && !fluid_hover;
	let selectable = on("selected", false);

	let mut buttons = Vec::new();
	if on("primaryButton", false) {
		buttons.push((CardButtonVariant::Primary, "Start"));
	}
	if on("secondaryButton", false) {
		buttons.push((CardButtonVariant::Secondary, "Details"));
	}
	if on("ghostButton", false) {
		buttons.push((CardButtonVariant::Ghost, "Open"));
	}
	// 横向且无图时按钮在行尾:primary 贴末端。
	if inline && media != "image" {
		buttons.reverse();
	}

	let frame = frame(doc, parent, 560);
	let group = CardGroup::new()
		.orientation(orientation)
		.columns(if inline { 1 } else { columns })
		.border(border)
		.separated(on("separated", false) || media == "image")
		.fluid_hover(fluid_hover)
		.mount(doc, frame);
	for index in 0..count {
		let (title, about, icon) = FEATURES[index % FEATURES.len()];
		let node = Rc::new(OnceCell::new());
		let chosen = Cell::new(index == 1);
		let own = node.clone();
		let card = Card::new()
			.selected(selectable && index == 1)
			.on_click(move |doc| {
				if selectable && let Some(&card) = own.get() {
					chosen.set(!chosen.get());
					card::set_selected(doc, card, chosen.get());
				}
			})
			.mount(doc, group);
		let _ = node.set(card);
		let mount_media = |doc: &mut Document, parent| match media {
			"icon" => {
				CardMedia::icon(icon).accent(accent).mount(doc, parent);
			},
			"logo" => {
				CardMedia::logo(LOGO).size(32.0).mount(doc, parent);
			},
			_ => {},
		};
		if media == "image" {
			CardImage::new(ART).mount(doc, card);
		}
		if inline {
			mount_media(doc, card);
		}
		let header = CardHeader::new().mount(doc, card);
		if !inline {
			mount_media(doc, header);
		}
		CardTitle::new(title).mount(doc, header);
		if description {
			CardDescription::new(about).mount(doc, header);
		}
		if !buttons.is_empty() {
			footer(doc, card, &buttons);
		}
	}
}
