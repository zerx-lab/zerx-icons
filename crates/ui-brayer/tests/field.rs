//! `components/field/craft.md` 的行为。

mod field_stage;

use field_stage::App;
use zerx_ui_brayer::{
	Checkbox, Field, FieldContent, FieldDescription, FieldError, FieldLabel, FieldLegend,
	FieldOrientation, FieldSet, FieldTitle, Input, checkbox, field,
};

#[test]
fn label_reaches_its_control() {
	let mut app = App::new();
	let host = app.host();
	let field = Field::new().mount(&mut app.doc, host);
	let label = FieldLabel::new("Username")
		.html_for("user")
		.mount(&mut app.doc, field);
	let input = Input::new().id("user").mount(&mut app.doc, field);
	let row = Field::new()
		.orientation(FieldOrientation::Horizontal)
		.mount(&mut app.doc, host);
	let check = Checkbox::new().id("agree").mount(&mut app.doc, row);
	let agree = FieldLabel::new("I agree")
		.html_for("agree")
		.mount(&mut app.doc, row);
	app.settle();

	app.click(label);
	assert_eq!(app.doc.focused(), Some(input));
	app.click(agree);
	assert!(checkbox::is_checked(&app.doc, check));
	app.click(check);
	assert!(!checkbox::is_checked(&app.doc, check), "点控件本身只切换一次");
}

#[test]
fn choice_card_toggles_from_anywhere_on_it() {
	let mut app = App::new();
	let host = app.host();
	let card = FieldLabel::default().html_for("vm").mount(&mut app.doc, host);
	let field = Field::new()
		.orientation(FieldOrientation::Horizontal)
		.mount(&mut app.doc, card);
	let content = FieldContent::new().mount(&mut app.doc, field);
	let title = FieldTitle::new("Virtual machine").mount(&mut app.doc, content);
	FieldDescription::new("Run GPU workloads.").mount(&mut app.doc, content);
	let check = Checkbox::new().id("vm").mount(&mut app.doc, field);
	app.settle();

	app.click(title);
	assert!(checkbox::is_checked(&app.doc, check));
	app.click(check);
	assert!(!checkbox::is_checked(&app.doc, check));
	assert_eq!(app.description(check), ["Run GPU workloads."]);
}

#[test]
fn description_and_errors_describe_the_control() {
	let mut app = App::new();
	let host = app.host();
	let field = Field::new().mount(&mut app.doc, host);
	FieldLabel::new("Password")
		.html_for("pw")
		.mount(&mut app.doc, field);
	let input = Input::new().id("pw").mount(&mut app.doc, field);
	FieldDescription::new("Keep it long.").mount(&mut app.doc, field);
	let error = FieldError::new("").mount(&mut app.doc, field);
	app.settle();
	assert_eq!(app.description(input), ["Keep it long."]);
	assert_eq!(app.height(error), 0.0, "没有错误时不占位");

	// 空项丢掉,相同文字只留一条。
	field::set_errors(&mut app.doc, error, ["Too short", "", "Too short", "Add a number"]);
	app.settle();
	assert_eq!(app.description(input), ["Keep it long.", "Too shortAdd a number"]);
	assert!(app.height(error) > 0.0);

	field::set_errors(&mut app.doc, error, None::<&str>);
	app.settle();
	assert_eq!(app.description(input), ["Keep it long."]);
	assert_eq!(app.height(error), 0.0);
}

#[test]
fn legend_names_the_set() {
	let mut app = App::new();
	let host = app.host();
	let set = FieldSet::new().mount(&mut app.doc, host);
	let legend = FieldLegend::new("Address").mount(&mut app.doc, set);
	app.settle();
	assert_eq!(app.attr(set, "role").as_deref(), Some("group"));
	assert_eq!(app.attr(set, "aria-labelledby"), app.attr(legend, "id"));
}
