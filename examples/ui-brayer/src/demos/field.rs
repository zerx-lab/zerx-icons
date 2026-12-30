use std::{cell::Cell, rc::Rc};

use brayer::ui::{Document, EventKind, Key, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::{
	Button, ButtonType, ButtonVariant, Checkbox, Field, FieldContent, FieldDescription, FieldError,
	FieldGroup, FieldLabel, FieldLegend, FieldLegendVariant, FieldOrientation, FieldSeparator,
	FieldSet, FieldTitle, Input, InputType, Select, SelectContent, SelectItem, SelectTrigger,
	Textarea, checkbox, field, input,
};

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "field",
	demos: &[
		("form", form),
		("input", input),
		("textarea", textarea),
		("select", select),
		("checkbox", checkbox),
		("choice-card", choice_card),
		("fieldset", fieldset),
		("validation-and-errors", validation_and_errors),
		("horizontal", horizontal),
		("separator", separator),
		("playground", playground),
	],
};

fn element(doc: &mut Document, parent: NodeId, tag: Tag, style: &str) -> NodeId {
	let node = doc.create(tag);
	doc.set_style(node, style);
	doc.append(parent, node);
	node
}

fn column(doc: &mut Document, parent: NodeId, width: u32) -> NodeId {
	let style = format!("width: {width}px; max-width: 100%");
	element(doc, parent, Tag::Div, &style)
}

/// 在字段里装一个 Select,`options` 是 `(值, 标签)`。
fn field_select(
	doc: &mut Document,
	parent: NodeId,
	root: Select,
	trigger: SelectTrigger,
	options: &'static [(&'static str, &'static str)],
) {
	let root = root.mount(doc, parent);
	trigger.mount(doc, root);
	SelectContent::new(move |list| {
		for &(value, label) in options {
			list.item(SelectItem::new(value, label));
		}
	})
	.mount(doc, root);
}

/// 一个标签加一个单行输入框;返回字段与输入框。
fn labelled_input(
	doc: &mut Document,
	parent: NodeId,
	id: &str,
	label: &str,
	input: Input,
) -> (NodeId, NodeId) {
	let field = Field::new().mount(doc, parent);
	FieldLabel::new(label).html_for(id).mount(doc, field);
	let input = input.id(id).mount(doc, field);
	(field, input)
}

/// 表单里要校验的节点。
struct Form {
	company: (NodeId, NodeId, NodeId),
	email:   (NodeId, NodeId, NodeId),
	agreed:  (NodeId, NodeId, NodeId),
	/// 提交成功后的提示放在这下面。
	root:    NodeId,
	sent:    Cell<Option<NodeId>>,
}

/// 同 `^[^\s@]+@[^\s@]+\.[^\s@]+$`。
fn is_email(value: &str) -> bool {
	if value.contains(char::is_whitespace) {
		return false;
	}
	let Some((local, domain)) = value.split_once('@') else {
		return false;
	};
	!local.is_empty()
		&& !domain.contains('@')
		&& domain
			.match_indices('.')
			.any(|(at, _)| at > 0 && at + 1 < domain.len())
}

fn report(doc: &mut Document, (field, error): (NodeId, NodeId), message: Option<&str>) {
	field::set_invalid(doc, field, message.is_some());
	field::set_errors(doc, error, message);
}

fn submit(doc: &mut Document, form: &Form) {
	let (field, control, error) = form.company;
	let company = doc.input_value(control).trim().is_empty().then_some("Company is required");
	input::set_invalid(doc, control, company.is_some());
	report(doc, (field, error), company);

	let (field, control, error) = form.email;
	let value = doc.input_value(control);
	let email = if value.trim().is_empty() {
		Some("Work email is required")
	} else {
		(!is_email(value)).then_some("Enter a valid email address")
	};
	input::set_invalid(doc, control, email.is_some());
	report(doc, (field, error), email);

	let (field, control, error) = form.agreed;
	let agreed = (!checkbox::is_checked(doc, control)).then_some("Required to join the event");
	checkbox::set_invalid(doc, control, agreed.is_some());
	report(doc, (field, error), agreed);

	let sent = company.is_none() && email.is_none() && agreed.is_none();
	match form.sent.get() {
		Some(note) if !sent => {
			doc.remove(note);
			form.sent.set(None);
		},
		None if sent => {
			let note = FieldDescription::new("Request sent.").mount(doc, form.root);
			doc.set_attr(note, "role", "status");
			doc.set_style(note, "margin-top: 8px; text-align: center");
			form.sent.set(Some(note));
		},
		_ => {},
	}
}

fn form(doc: &mut Document, parent: NodeId, _props: &Value) {
	const STAGES: &[(&str, &str)] = &[
		("Pre-seed", "Pre-seed"),
		("Seed", "Seed"),
		("Series A", "Series A"),
		("Series B", "Series B"),
		("Series C+", "Series C+"),
		("Public", "Public"),
	];
	let root = column(doc, parent, 384);
	let set = FieldSet::new().mount(doc, root);
	FieldLegend::new("Request to join").mount(doc, set);
	FieldDescription::new("We read every request before the event.").mount(doc, set);
	let group = FieldGroup::new().mount(doc, set);

	let company = {
		let (field, control) =
			labelled_input(doc, group, "field-form-company", "Company *", Input::new());
		(field, control, FieldError::new("").mount(doc, field))
	};
	let email = {
		let (field, control) = labelled_input(
			doc,
			group,
			"field-form-email",
			"Work email address *",
			Input::new()
				.input_type(InputType::Email)
				.placeholder("you@company.com"),
		);
		(field, control, FieldError::new("").mount(doc, field))
	};

	let stage = Field::new().mount(doc, group);
	FieldLabel::new("What stage is your company at?")
		.html_for("field-form-stage")
		.mount(doc, stage);
	let trigger = SelectTrigger::new()
		.id("field-form-stage")
		.placeholder("Select an option")
		.width("100%");
	field_select(doc, stage, Select::new(), trigger, STAGES);

	let agreed = {
		let field = Field::new()
			.orientation(FieldOrientation::Horizontal)
			.mount(doc, group);
		let control = Checkbox::new().id("field-form-agreed").mount(doc, field);
		let content = FieldContent::new().mount(doc, field);
		FieldLabel::new("I agree to the code of conduct *")
			.html_for("field-form-agreed")
			.mount(doc, content);
		(field, control, FieldError::new("").mount(doc, content))
	};

	let more = Field::new().mount(doc, group);
	FieldLabel::new("Is there anything else you’d like us to know?")
		.html_for("field-form-more")
		.mount(doc, more);
	Textarea::new().id("field-form-more").mount(doc, more);

	let form = Rc::new(Form { company, email, agreed, root, sent: Cell::new(None) });
	// 框架没有 `form` 元素:提交按钮和单行框里的 Enter 走同一个函数。
	for control in [company.1, email.1] {
		let form = form.clone();
		doc.on(control, EventKind::KeyDown, move |doc, ev| {
			if ev.key == Some(Key::Enter) && !ev.repeat {
				ev.prevent();
				submit(doc, &form);
			}
		});
	}
	let send = Button::new("Request to Join")
		.button_type(ButtonType::Submit)
		.on_click(move |doc| submit(doc, &form))
		.mount(doc, root);
	doc.set_style(send, "width: 100%; margin-top: 24px");
}

fn username(doc: &mut Document, parent: NodeId, width: u32, id: &str) {
	let area = column(doc, parent, width);
	let (field, _) = labelled_input(doc, area, id, "Username", Input::new().placeholder("ada"));
	FieldDescription::new("Choose a unique username for your account.").mount(doc, field);
}

fn input(doc: &mut Document, parent: NodeId, _props: &Value) {
	username(doc, parent, 384, "field-input-username");
}

fn textarea(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, 384);
	let field = Field::new().mount(doc, area);
	FieldLabel::new("Feedback")
		.html_for("field-textarea-feedback")
		.mount(doc, field);
	Textarea::new()
		.id("field-textarea-feedback")
		.placeholder("What worked, what didn’t?")
		.mount(doc, field);
	FieldDescription::new("It grows with your text.").mount(doc, field);
}

fn select(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, 384);
	let field = Field::new().mount(doc, area);
	FieldLabel::new("Department")
		.html_for("field-select-department")
		.mount(doc, field);
	let trigger = SelectTrigger::new()
		.id("field-select-department")
		.placeholder("Choose a department")
		.width("100%");
	field_select(doc, field, Select::new(), trigger, &[
		("design", "Design"),
		("engineering", "Engineering"),
		("research", "Research"),
	]);
	FieldDescription::new("Where you spend most of your week.").mount(doc, field);
}

fn checkbox(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, 384);
	let set = FieldSet::new().mount(doc, area);
	FieldLegend::new("Notify me about")
		.variant(FieldLegendVariant::Label)
		.mount(doc, set);

	let replies = Field::new()
		.orientation(FieldOrientation::Horizontal)
		.mount(doc, set);
	Checkbox::new()
		.id("field-checkbox-replies")
		.default_checked(true)
		.mount(doc, replies);
	FieldLabel::new("Replies to my comments")
		.html_for("field-checkbox-replies")
		.mount(doc, replies);

	let mentions = Field::new()
		.orientation(FieldOrientation::Horizontal)
		.mount(doc, set);
	Checkbox::new()
		.id("field-checkbox-mentions")
		.mount(doc, mentions);
	let content = FieldContent::new().mount(doc, mentions);
	FieldLabel::new("Mentions")
		.html_for("field-checkbox-mentions")
		.mount(doc, content);
	FieldDescription::new("Only from people in your workspace.").mount(doc, content);
}

fn choice_card(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, 384);
	let group = FieldGroup::new().mount(doc, area);
	for (id, title, description, checked) in [
		("field-choice-kubernetes", "Kubernetes", "Run GPU workloads on a K8s cluster.", true),
		("field-choice-vm", "Virtual machine", "Access a cluster to run GPU workloads.", false),
	] {
		let card = FieldLabel::default().html_for(id).mount(doc, group);
		let field = Field::new()
			.orientation(FieldOrientation::Horizontal)
			.mount(doc, card);
		let content = FieldContent::new().mount(doc, field);
		FieldTitle::new(title).mount(doc, content);
		FieldDescription::new(description).mount(doc, content);
		Checkbox::new()
			.id(id)
			.default_checked(checked)
			.mount(doc, field);
	}
}

fn fieldset(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, 384);
	let set = FieldSet::new().mount(doc, area);
	FieldLegend::new("Address").mount(doc, set);
	FieldDescription::new("We need your address to deliver your order.").mount(doc, set);
	let group = FieldGroup::new().mount(doc, set);
	labelled_input(
		doc,
		group,
		"field-fieldset-street",
		"Street address",
		Input::new().placeholder("123 Main St"),
	);
	let grid = element(
		doc,
		group,
		Tag::Div,
		"display: grid; grid-template-columns: 1fr 1fr; gap: 16px",
	);
	labelled_input(doc, grid, "field-fieldset-city", "City", Input::new().placeholder("Paris"));
	labelled_input(
		doc,
		grid,
		"field-fieldset-postal",
		"Postal code",
		Input::new().placeholder("75001"),
	);
}

fn validation_and_errors(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = element(
		doc,
		parent,
		Tag::Div,
		"display: flex; flex-direction: column; gap: 16px; width: 384px; max-width: 100%",
	);
	let (field, _) = labelled_input(
		doc,
		area,
		"field-validation-email",
		"Work email address",
		Input::new()
			.input_type(InputType::Email)
			.default_value("ada@anthropic")
			.invalid(true),
	);
	field::set_invalid(doc, field, true);
	FieldError::new("Enter a valid email address").mount(doc, field);
	FieldError::default()
		.errors(["At least 8 characters", "One number"])
		.mount(doc, area);
}

fn horizontal(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, 448);
	let field = Field::new()
		.orientation(FieldOrientation::Horizontal)
		.mount(doc, area);
	let content = FieldContent::new().mount(doc, field);
	FieldLabel::new("Language")
		.html_for("field-horizontal-language")
		.mount(doc, content);
	FieldDescription::new("Used across the app and in emails.").mount(doc, content);
	let trigger = SelectTrigger::new().id("field-horizontal-language");
	field_select(doc, field, Select::new().default_value("en"), trigger, &[
		("en", "English"),
		("fr", "Français"),
	]);
}

fn separator(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent, 384);
	let group = FieldGroup::new().mount(doc, area);
	labelled_input(
		doc,
		group,
		"field-separator-email",
		"Work email",
		Input::new()
			.input_type(InputType::Email)
			.placeholder("you@company.com"),
	);
	FieldSeparator::new()
		.content("Or continue with")
		.mount(doc, group);
	let sso = Button::new("Continue with SSO")
		.variant(ButtonVariant::Secondary)
		.mount(doc, group);
	doc.set_style(sso, "width: 100%");
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	const ID: &str = "field-playground-username";
	let orientation = props
		.get("orientation")
		.and_then(Value::as_str)
		.and_then(FieldOrientation::parse)
		.unwrap_or_default();
	let invalid = props.get("invalid").and_then(Value::as_bool).unwrap_or(false);
	let area = column(doc, parent, 448);
	let group = FieldGroup::new().mount(doc, area);
	let field = Field::new()
		.orientation(orientation)
		.invalid(invalid)
		.mount(doc, group);
	// 纵向时控件夹在标签和说明中间,否则文字归到一列、控件在后。
	let vertical = orientation == FieldOrientation::Vertical;
	let text = if vertical { field } else { FieldContent::new().mount(doc, field) };
	let control = Input::new().id(ID).placeholder("ada").invalid(invalid);
	FieldLabel::new("Username").html_for(ID).mount(doc, text);
	let control = if vertical {
		control.mount(doc, field);
		None
	} else {
		Some(control)
	};
	FieldDescription::new("Choose a unique username for your account.").mount(doc, text);
	if invalid {
		FieldError::new("That username is taken").mount(doc, text);
	}
	if let Some(control) = control {
		let node = control.mount(doc, field);
		doc.set_style(node, "width: 176px");
	}
}
