//! 占位示例:把各个原语摆在一起验证手感。有了真正的组件后删掉这个模块。

use brayer::{
	sheet,
	ui::{Document, EventKind, NodeId, Sheet, Tag, ui},
};
use serde_json::Value;
use zerx_ui_brayer::{
	primitives::{
		Highlight, Indicator, Merge, PresenceKind, SwapKind, Tier, collapse, presence, press, swap,
	},
	theme,
};

use super::Component;

pub const COMPONENT: Component =
	Component { name: "placeholder", demos: &[("basic", basic), ("playground", basic)] };

const SHEET: Sheet = sheet!("placeholder.css");

fn basic(doc: &mut Document, parent: NodeId, props: &Value) {
	theme::use_sheet(doc, &SHEET);
	let label = props.get("label").and_then(Value::as_str).unwrap_or("Show details");

	let mut tabs = NodeId::default();
	let mut menu = NodeId::default();
	let mut anchor = NodeId::default();
	let mut fold = NodeId::default();
	ui!(retain doc, parent =>
		<div class="ph">
			<div class="ph-tabs" role="tablist" ref={&mut tabs}></div>
			<div class="ph-menu" ref={&mut menu}></div>
			<div class="ph-actions" ref={&mut anchor}></div>
			<div ref={&mut fold}>
				<div>
					<p class="ph-note">"Press, swap, collapse and presence come from the shared primitives."</p>
				</div>
			</div>
		</div>
	);

	tab_row(doc, tabs);
	checklist(doc, menu);

	let toggle = button(doc, anchor);
	let text = doc.create(Tag::Span);
	doc.append(toggle, text);
	let closed = span(doc, text, label);
	let opened = span(doc, text, "Hide details");
	swap::attach(doc, text, SwapKind::Fade, closed);
	collapse::attach(doc, fold, Tier::Fast, false);
	doc.on(toggle, EventKind::Click, move |doc, _| {
		let open = !collapse::is_open(doc, fold);
		collapse::set_open(doc, fold, open);
		swap::show(doc, text, if open { opened } else { closed });
	});

	let trigger = button(doc, anchor);
	span(doc, trigger, "Popover");
	let popup = doc.create(Tag::Div);
	doc.add_class(popup, "ph-popup");
	doc.set_attr(popup, "hidden", true);
	span(doc, popup, "Enters from the trigger side.");
	doc.append(anchor, popup);
	theme::popup_surface(doc, popup, parent);
	presence::attach(doc, popup, PresenceKind::Popup, Tier::Fast);
	doc.on(trigger, EventKind::Click, move |doc, _| {
		if doc.attr(popup, "hidden").is_some() || presence::is_leaving(doc, popup) {
			presence::show(doc, popup);
		} else {
			presence::hide(doc, popup);
		}
	});
}

fn span(doc: &mut Document, parent: NodeId, text: &str) -> NodeId {
	let node = doc.create(Tag::Span);
	doc.set_text(node, text);
	doc.append(parent, node);
	node
}

fn button(doc: &mut Document, parent: NodeId) -> NodeId {
	let node = doc.create(Tag::Button);
	doc.set_attr(node, "type", "button");
	doc.add_class(node, "ph-button");
	doc.append(parent, node);
	press::attach(doc, node);
	press::surface(doc, node);
	node
}

fn row(doc: &mut Document, parent: NodeId, class: &str, text: &str) -> NodeId {
	let node = doc.create(Tag::Button);
	doc.set_attr(node, "type", "button");
	doc.add_class(node, class);
	doc.set_text(node, text);
	doc.append(parent, node);
	node
}

fn tab_row(doc: &mut Document, tabs: NodeId) {
	let highlight = Highlight::attach(doc, tabs);
	let indicator = Indicator::attach(doc, tabs);
	for (index, name) in ["Overview", "Activity", "Settings"].into_iter().enumerate() {
		let tab = row(doc, tabs, "ph-tab", name);
		doc.set_attr(tab, "role", "tab");
		highlight.add(doc, tab);
		if index == 0 {
			indicator.select(doc, Some(tab));
		}
		let indicator = indicator.clone();
		doc.on(tab, EventKind::Click, move |doc, _| indicator.select(doc, Some(tab)));
	}
}

fn checklist(doc: &mut Document, menu: NodeId) {
	let highlight = Highlight::attach(doc, menu).include_selected();
	let merge = Merge::attach(doc, menu);
	let items: Vec<NodeId> = ["Design", "Build", "Review", "Ship"]
		.into_iter()
		.map(|name| row(doc, menu, "ph-item", name))
		.collect();
	for &item in &items {
		highlight.add(doc, item);
		doc.set_attr(item, "aria-pressed", "false");
		let (merge, items) = (merge.clone(), items.clone());
		doc.on(item, EventKind::Click, move |doc, _| {
			let selected = doc.attr(item, "data-selected").is_none();
			if selected {
				doc.set_attr(item, "data-selected", true);
			} else {
				doc.remove_attr(item, "data-selected");
			}
			doc.set_attr(item, "aria-pressed", if selected { "true" } else { "false" });
			merge.update(doc, &items);
		});
	}
	merge.update(doc, &items);
}
