use std::{cell::OnceCell, rc::Rc};

use brayer::{
	icons::{IconData, IconSet, IconStyle, Size},
	ui::{Document, NodeId, Tag},
};
use serde_json::Value;
use zerx_ui_brayer::{
	Banner, BannerAction, BannerActions, BannerContrast, BannerDescription, BannerStatus,
	BannerTitle, BannerVariant, Button, ButtonSize, ButtonVariant, Confirmation,
	ConfirmationState, Glyph, banner, primitives::resize,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "banner",
	demos: &[
		("statuses", statuses),
		("actions", actions),
		("fixed", fixed),
		("icon", icon),
		("confirmation", confirmation),
		("confirmation-ai-sdk", confirmation_ai_sdk),
		("playground", playground),
	],
};

const HAIRLINE: &str = "1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)";

fn container(doc: &mut Document, parent: NodeId, style: impl Into<String>) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(node, style.into());
	doc.append(parent, node);
	node
}

/// 铺满示例宽度、限宽居中的纵向容器。
fn column(doc: &mut Document, parent: NodeId, width: u32, gap: u32) -> NodeId {
	doc.set_style(parent, "width: 100%");
	container(
		doc,
		parent,
		format!(
			"display: flex; flex-direction: column; gap: {gap}px; width: 100%; max-width: {width}px; \
			 margin: 0 auto"
		),
	)
}

fn statuses(doc: &mut Document, parent: NodeId, _props: &Value) {
	doc.set_style(parent, "width: 100%");
	let grid = container(
		doc,
		parent,
		"display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 12px; \
		 width: 100%; max-width: 560px; margin: 0 auto",
	);
	for (contrast, heading) in
		[(BannerContrast::Low, "Low contrast"), (BannerContrast::High, "High contrast")]
	{
		let column = container(doc, grid, "display: flex; flex-direction: column; gap: 8px");
		let label = container(
			doc,
			column,
			"color: var(--zx-muted-foreground); font-size: var(--zx-fs-caption); \
			 line-height: var(--zx-lh-caption)",
		);
		doc.set_text(label, heading);
		for (status, text) in [
			(BannerStatus::Default, "Default"),
			(BannerStatus::Info, "Info"),
			(BannerStatus::Success, "Success"),
			(BannerStatus::Warning, "Warning"),
			(BannerStatus::Error, "Error"),
		] {
			let banner = Banner::new()
				.status(status)
				.contrast(contrast)
				.mount(doc, column);
			BannerTitle::new(text).mount(doc, banner);
		}
	}
}

/// 按书写顺序:primary、secondary、ghost,没有的跳过。
fn buttons(doc: &mut Document, banner: NodeId, texts: [Option<&str>; 3]) {
	if texts.iter().all(Option::is_none) {
		return;
	}
	let actions = BannerActions::new().mount(doc, banner);
	let variants = [ButtonVariant::Primary, ButtonVariant::Secondary, ButtonVariant::Ghost];
	for (text, variant) in texts.into_iter().zip(variants) {
		if let Some(text) = text {
			BannerAction::new(text).variant(variant).mount(doc, actions);
		}
	}
}

fn actions(doc: &mut Document, parent: NodeId, _props: &Value) {
	let column = column(doc, parent, 520, 12);
	let first = Banner::new().status(BannerStatus::Info).mount(doc, column);
	BannerTitle::new("Like the new components?").mount(doc, first);
	buttons(doc, first, [Some("Star the repo"), Some("Share"), Some("Later")]);

	let second = Banner::new().status(BannerStatus::Info).mount(doc, column);
	BannerTitle::new("New components are available").mount(doc, second);
	BannerDescription::new("Run the install command again to get the latest versions.")
		.mount(doc, second);
	buttons(doc, second, [Some("Copy command"), Some("Changes"), Some("Later")]);
}

/// 骨架条,代表页面内容。
fn bars(doc: &mut Document, parent: NodeId, count: usize) {
	let column =
		container(doc, parent, "display: flex; flex-direction: column; gap: 10px; width: 100%");
	for index in 0..count {
		let width = [92, 76, 84, 60][index % 4];
		container(
			doc,
			column,
			format!(
				"flex-shrink: 0; height: 12px; width: {width}%; border-radius: 4px; \
				 background: var(--zx-muted)"
			),
		);
	}
}

/// 模拟页面:页头、吸顶横幅、单独滚动的内容。`action` 装页头右侧,`banner` 装页头之下。
fn page(
	doc: &mut Document,
	parent: NodeId,
	height: u32,
	action: impl FnOnce(&mut Document, NodeId),
	banner: impl FnOnce(&mut Document, NodeId),
) {
	doc.set_style(parent, "width: 100%");
	let page = container(
		doc,
		parent,
		format!(
			"display: flex; flex-direction: column; width: 100%; max-width: 560px; \
			 height: {height}px; margin: 0 auto; overflow: hidden; border: {HAIRLINE}; \
			 border-radius: var(--zx-radius-container); background: var(--zx-background); \
			 color: var(--zx-foreground)"
		),
	);
	let head = container(
		doc,
		page,
		format!(
			"display: flex; flex-shrink: 0; align-items: center; justify-content: space-between; \
			 height: 44px; padding-inline: 16px; border-bottom: {HAIRLINE}; \
			 font-size: var(--zx-fs-subtitle)"
		),
	);
	let title = doc.create(Tag::Span);
	doc.set_text(title, "Dashboard");
	doc.append(head, title);
	action(doc, head);
	banner(doc, page);
	let body = container(doc, page, "flex: 1; min-height: 0; overflow: auto; padding: 16px");
	bars(doc, body, 18);
}

fn ghost_button(text: &str) -> Button {
	Button::new(text)
		.variant(ButtonVariant::Ghost)
		.size(ButtonSize::Compact)
}

fn fixed(doc: &mut Document, parent: NodeId, _props: &Value) {
	let slot = Rc::new(OnceCell::new());
	let target = slot.clone();
	page(
		doc,
		parent,
		300,
		move |doc, head| {
			ghost_button("Replay")
				.on_click(move |doc| {
					if let Some(&banner) = target.get() {
						banner::set_open(doc, banner, true);
					}
				})
				.mount(doc, head);
		},
		move |doc, page| {
			let banner = Banner::new()
				.variant(BannerVariant::Fixed)
				.status(BannerStatus::Warning)
				.dismissible(true)
				.mount(doc, page);
			BannerTitle::new("Scheduled maintenance tonight at 22:00 UTC").mount(doc, banner);
			buttons(doc, banner, [None, Some("Details"), None]);
			let _ = slot.set(banner);
		},
	);
}

/// 铃铛,16 网格。
#[derive(Clone, Copy)]
struct Bell;

impl IconSet for Bell {
	fn data(self) -> &'static IconData {
		static DATA: IconData = IconData {
			name:   "bell",
			source: r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"><path d="M4 10.6667V7.3333a4 4 0 0 1 8 0v3.3333l1 1.3333H3z"/><path d="M6.6667 14h2.6667"/></svg>"#,
			size:   Size::new(16.0, 16.0),
			style:  IconStyle::Stroke,
		};
		&DATA
	}
}

fn icon(doc: &mut Document, parent: NodeId, _props: &Value) {
	let column = column(doc, parent, 520, 0);
	let banner = Banner::new()
		.status(BannerStatus::Info)
		.icon(Bell)
		.mount(doc, column);
	BannerTitle::new("3 components added since your last visit").mount(doc, banner);
}

/// 批准与拒绝都改确认条自己的状态。
fn answered(
	doc: &mut Document,
	parent: NodeId,
	confirmation: Confirmation,
	change: impl Fn(&mut Document, ConfirmationState) + 'static,
) -> NodeId {
	let slot = Rc::new(OnceCell::new());
	let change = Rc::new(change);
	let answer = |state: ConfirmationState| {
		let (slot, change) = (slot.clone(), change.clone());
		move |doc: &mut Document| {
			if let Some(&node) = slot.get() {
				banner::set_confirmation_state(doc, node, state);
				change(doc, state);
			}
		}
	};
	let node = confirmation
		.on_approve(answer(ConfirmationState::Approved))
		.on_deny(answer(ConfirmationState::Denied))
		.mount(doc, parent);
	let _ = slot.set(node);
	node
}

fn confirmation(doc: &mut Document, parent: NodeId, _props: &Value) {
	let column = column(doc, parent, 480, 12);
	doc.style(column).text(brayer::ui::css::Property::AlignItems, "center");
	let again = Rc::new(OnceCell::new());
	let shown = again.clone();
	let node = answered(
		doc,
		column,
		Confirmation::new("Run cargo build?")
			.description("Compiles the whole workspace. Takes about a minute."),
		move |doc, _| {
			if let Some(&button) = shown.get() {
				doc.set_style(button, "visibility: visible");
			}
		},
	);
	let button = ghost_button("Ask again").mount(doc, column);
	doc.set_style(button, "visibility: hidden");
	doc.on(button, brayer::ui::EventKind::Click, move |doc, _| {
		banner::set_confirmation_state(doc, node, ConfirmationState::Requested);
		doc.set_style(button, "visibility: hidden");
	});
	let _ = again.set(button);
}

/// AI SDK 的审批状态在应用里;这里只演示它驱动 `state`。
fn confirmation_ai_sdk(doc: &mut Document, parent: NodeId, _props: &Value) {
	let column = column(doc, parent, 480, 0);
	answered(
		doc,
		column,
		Confirmation::new("Run searchDocs?")
			.icon(Glyph::Search)
			.description("Searches the project documentation."),
		|_, _| {},
	);
}

struct Copy {
	title:       &'static str,
	description: &'static str,
	actions:     [&'static str; 3],
}

fn copy(status: BannerStatus) -> Copy {
	let (title, description, actions) = match status {
		BannerStatus::Default => (
			"A new version is ready",
			"Restart the app to finish updating.",
			["Restart", "Release notes", "Later"],
		),
		BannerStatus::Info => (
			"New components are available",
			"Run the install command again to get the latest versions.",
			["Copy command", "Changes", "Later"],
		),
		BannerStatus::Success => (
			"Your changes are live",
			"The site was published two minutes ago.",
			["View site", "Share", "Undo"],
		),
		BannerStatus::Warning => (
			"Scheduled maintenance tonight at 22:00 UTC",
			"The API will be read only for about fifteen minutes.",
			["Review plan", "Status page", "Remind me"],
		),
		BannerStatus::Error => (
			"The build failed",
			"Type errors in two files stopped the deploy.",
			["View logs", "Retry", "Ignore"],
		),
	};
	Copy { title, description, actions }
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |key: &str| props.get(key).and_then(Value::as_str);
	let on = |key: &str, default| props.get(key).and_then(Value::as_bool).unwrap_or(default);
	let variant = text("variant")
		.and_then(BannerVariant::parse)
		.unwrap_or_default();
	let status = text("status")
		.and_then(BannerStatus::parse)
		.unwrap_or(BannerStatus::Success);
	let contrast = text("contrast")
		.and_then(BannerContrast::parse)
		.unwrap_or_default();
	let description = on("description", true);
	let shown = [
		on("primaryAction", true),
		on("secondaryAction", true),
		on("ghostAction", false),
	];
	let dismissible = on("dismissible", true);

	// 页头或页尾的 `Show banner`:横幅关掉后才看得见。
	let banner_slot = Rc::new(OnceCell::new());
	let show_slot = Rc::new(OnceCell::new());
	let show = {
		let (banner_slot, show_slot) = (banner_slot.clone(), show_slot.clone());
		move |doc: &mut Document, parent: NodeId| {
			let button = ghost_button("Show banner").mount(doc, parent);
			doc.set_style(button, "visibility: hidden; align-self: center");
			doc.on(button, brayer::ui::EventKind::Click, move |doc, _| {
				if let Some(&banner) = banner_slot.get() {
					banner::set_open(doc, banner, true);
					doc.set_style(button, "visibility: hidden; align-self: center");
				}
			});
			let _ = show_slot.set(button);
		}
	};
	let mount = move |doc: &mut Document, parent: NodeId| {
		let text = copy(status);
		let show_slot = show_slot.clone();
		let banner = Banner::new()
			.variant(variant)
			.status(status)
			.contrast(contrast)
			.dismissible(dismissible)
			.on_open_change(move |doc, open| {
				if let (false, Some(&button)) = (open, show_slot.get()) {
					doc.set_style(button, "visibility: visible; align-self: center");
				}
			})
			.mount(doc, parent);
		BannerTitle::new(text.title).mount(doc, banner);
		if description {
			BannerDescription::new(text.description).mount(doc, banner);
		}
		let texts = std::array::from_fn(|i| shown[i].then(|| text.actions[i]));
		buttons(doc, banner, texts);
		let _ = banner_slot.set(banner);
	};

	if variant == BannerVariant::Fixed {
		page(doc, parent, 280, show, mount);
		return;
	}
	let column = column(doc, parent, 560, 12);
	bars(doc, column, 2);
	mount(doc, column);
	bars(doc, column, 2);
	show(doc, column);
	// 记住出现过的最大高度:横幅关掉后页面不缩。
	let tallest = std::cell::Cell::new(0.0_f32);
	resize::watch(doc, column, move |doc| {
		let height = doc.box_size(column).h;
		if height > tallest.get() {
			tallest.set(height);
			doc.style(column)
				.set(brayer::ui::css::Property::MinHeight, height);
		}
	});
}
