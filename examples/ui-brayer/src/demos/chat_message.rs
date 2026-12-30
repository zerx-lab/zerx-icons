use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{Button, ButtonSize, ButtonVariant, ChatFrom, ChatMessage};

use super::{Component, sample_files::photo};

pub const COMPONENT: Component = Component {
	name:  "chat-message",
	demos: &[
		("roles", roles),
		("conversation", conversation),
		("attachments", attachments),
		("playground", playground),
	],
};

#[derive(Clone, Copy)]
struct Icon(&'static IconData);

impl IconSet for Icon {
	fn data(self) -> &'static IconData {
		self.0
	}
}

macro_rules! icon {
	($name:literal, $path:literal) => {
		Icon(&IconData {
			name:   $name,
			source: concat!(
				r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
				$path,
				r#""/></svg>"#
			),
			size:   Size::new(16.0, 16.0),
			style:  IconStyle::Stroke,
		})
	};
}

const COPY: Icon = icon!(
	"copy-message",
	"M7.3333 6h4.6667a1.3333 1.3333 0 0 1 1.3333 1.3333v4.6667a1.3333 1.3333 0 0 1 -1.3333 1.3333h-4.6667a1.3333 1.3333 0 0 1 -1.3333 -1.3333v-4.6667a1.3333 1.3333 0 0 1 1.3333 -1.3333zM3.3333 10a0.6667 0.6667 0 0 1 -0.6667 -0.6667V4a1.3333 1.3333 0 0 1 1.3333 -1.3333h5.3333a0.6667 0.6667 0 0 1 0.6667 0.6667"
);
const EDIT: Icon = icon!(
	"edit-message",
	"M3.3333 10L10.3333 3a1.4133 1.4133 0 0 1 2 2L5.3333 12l-2.6667 0.6667zM9 4.3333l2 2"
);
const REGENERATE: Icon = icon!(
	"regenerate-response",
	"M13.3333 8a5.3333 5.3333 0 1 1 -1.5333 -3.8M13.3333 2.6667v3h-3"
);

fn action(doc: &mut Document, parent: NodeId, label: &str, icon: Icon) {
	Button::icon(icon)
		.variant(ButtonVariant::Ghost)
		.size(ButtonSize::IconCompact)
		.label(label)
		.mount(doc, parent);
}

fn column(doc: &mut Document, parent: NodeId, width: u32) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(
		node,
		&format!("display: flex; flex-direction: column; gap: 8px; width: {width}px; max-width: 100%"),
	);
	doc.append(parent, node);
	node
}

fn roles(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, 480);
	ChatMessage::new(ChatFrom::User)
		.text("This one is from you.")
		.mount(doc, area);
	ChatMessage::new(ChatFrom::Assistant)
		.text("This one is from the assistant.")
		.mount(doc, area);
}

const CONVERSATION: [(ChatFrom, &str, &str); 5] = [
	(ChatFrom::User, "Monday 9:12 AM", "What makes a design feel good?"),
	(
		ChatFrom::Assistant,
		"Monday 9:13 AM",
		"It answers before you wonder. Every control sits where you expect it and responds the moment you touch it.",
	),
	(ChatFrom::User, "Monday 9:14 AM", "So is it more about form or function?"),
	(
		ChatFrom::Assistant,
		"Monday 9:15 AM",
		"They are the same question asked twice. Form is how function explains itself, so a change to one usually moves the other.",
	),
	(ChatFrom::User, "Monday 9:16 AM", "That helps, thanks."),
];

fn conversation(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, 576);
	for (from, time, text) in CONVERSATION {
		ChatMessage::new(from)
			.text(text)
			.time(time)
			.actions(move |doc, actions| {
				action(doc, actions, "Copy message", COPY);
				match from {
					ChatFrom::User => action(doc, actions, "Edit message", EDIT),
					ChatFrom::Assistant => action(doc, actions, "Regenerate response", REGENERATE),
				}
			})
			.mount(doc, area);
	}
}

fn attachments(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, 480);
	ChatMessage::new(ChatFrom::User)
		.files([photo()])
		.text("Can you use this as my avatar?")
		.mount(doc, area);
	ChatMessage::new(ChatFrom::Assistant)
		.text("Yes, it crops cleanly into a circle.")
		.mount(doc, area);
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let area = column(doc, parent, 480);
	let from = props["from"]
		.as_str()
		.and_then(ChatFrom::parse)
		.unwrap_or_default();
	let mut message = ChatMessage::new(from)
		.text(props["text"].as_str().unwrap_or("This one is from you."))
		.time(props["time"].as_str().unwrap_or("Monday 9:12 AM"))
		.animate_entrance(props["animateEntrance"].as_bool().unwrap_or(true));
	if props["files"].as_bool().unwrap_or(false) {
		message = message.files([photo()]);
	}
	if let Some(size) = props["thumbnailSize"].as_f64() {
		message = message.thumbnail_size(size as f32);
	}
	if props["actions"].as_bool().unwrap_or(true) {
		message = message.actions(|doc, actions| action(doc, actions, "Copy message", COPY));
	}
	message.mount(doc, area);
}
