use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "field",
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

fn column(width: f32) -> Div {
    div().flex().flex_col().w(px(width)).max_w_full()
}

fn options<const N: usize>(items: [(&'static str, &'static str); N]) -> SelectContent {
    SelectContent::new().children(
        items
            .into_iter()
            .map(|(value, label)| SelectItem::new(value, label)),
    )
}

#[derive(Default)]
struct Request {
    company: SharedString,
    email: SharedString,
    agreed: bool,
    company_error: Option<&'static str>,
    email_error: Option<&'static str>,
    agreed_error: Option<&'static str>,
    sent: bool,
}

fn valid_email(email: &str) -> bool {
    let plain = |part: &str| !part.contains(|c: char| c.is_whitespace() || c == '@');
    email.split_once('@').is_some_and(|(name, domain)| {
        !name.is_empty()
            && plain(name)
            && plain(domain)
            && domain
                .char_indices()
                .any(|(at, c)| c == '.' && at > 0 && at + 1 < domain.len())
    })
}

fn submit(request: &Entity<Request>, cx: &mut App) {
    request.update(cx, |request, cx| {
        request.company_error = request
            .company
            .trim()
            .is_empty()
            .then_some("Company is required");
        request.email_error = if request.email.trim().is_empty() {
            Some("Work email is required")
        } else {
            (!valid_email(&request.email)).then_some("Enter a valid email address")
        };
        request.agreed_error = (!request.agreed).then_some("Required to join the event");
        request.sent = request.company_error.is_none()
            && request.email_error.is_none()
            && request.agreed_error.is_none();
        cx.notify();
    });
}

pub fn form(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let request = window.use_keyed_state("request", cx, |_, _| Request::default());
    let state = request.read(cx);
    let (company_error, email_error, agreed_error) = (
        state.company_error,
        state.email_error,
        state.agreed_error,
    );
    let (company, email, agreed, sent) = (
        state.company.clone(),
        state.email.clone(),
        state.agreed,
        state.sent,
    );
    let on_enter = {
        let request = request.clone();
        move |_: &str, _: &mut Window, cx: &mut App| submit(&request, cx)
    };
    let set_company = request.clone();
    let set_email = request.clone();
    let set_agreed = request.clone();
    let send = request.clone();

    column(384.)
        .child(
            FieldSet::new()
                .child(FieldLegend::new("Request to join"))
                .child(FieldDescription::new(
                    "We read every request before the event.",
                ))
                .child(
                    FieldGroup::new()
                        .child(
                            Field::new("company-field")
                                .invalid(company_error.is_some())
                                .child(FieldLabel::new("Company *").html_for("company"))
                                .child(
                                    Input::new("company")
                                        .value(company)
                                        .invalid(company_error.is_some())
                                        .on_value_change(move |value, _, cx| {
                                            set_company.update(cx, |request, cx| {
                                                request.company = value.to_owned().into();
                                                cx.notify();
                                            })
                                        })
                                        .on_submit(on_enter.clone()),
                                )
                                .child(FieldError::new(company_error)),
                        )
                        .child(
                            Field::new("email-field")
                                .invalid(email_error.is_some())
                                .child(
                                    FieldLabel::new("Work email address *").html_for("email"),
                                )
                                .child(
                                    Input::new("email")
                                        .input_type(InputType::Email)
                                        .placeholder("you@company.com")
                                        .value(email)
                                        .invalid(email_error.is_some())
                                        .on_value_change(move |value, _, cx| {
                                            set_email.update(cx, |request, cx| {
                                                request.email = value.to_owned().into();
                                                cx.notify();
                                            })
                                        })
                                        .on_submit(on_enter),
                                )
                                .child(FieldError::new(email_error)),
                        )
                        .child(
                            Field::new("stage-field")
                                .child(
                                    FieldLabel::new("What stage is your company at?")
                                        .html_for("stage"),
                                )
                                .child(
                                    Select::new("stage")
                                        .child(
                                            SelectTrigger::new()
                                                .placeholder("Select an option")
                                                .w_full(),
                                        )
                                        .child(SelectContent::new().children(
                                            [
                                                "Pre-seed",
                                                "Seed",
                                                "Series A",
                                                "Series B",
                                                "Series C+",
                                                "Public",
                                            ]
                                            .map(|stage| SelectItem::new(stage, stage)),
                                        )),
                                ),
                        )
                        .child(
                            Field::new("agreed-field")
                                .orientation(FieldOrientation::Horizontal)
                                .invalid(agreed_error.is_some())
                                .child(
                                    Checkbox::new("agreed")
                                        .checked(agreed)
                                        .invalid(agreed_error.is_some())
                                        .on_checked_change(move |checked, _, cx| {
                                            set_agreed.update(cx, |request, cx| {
                                                request.agreed = checked;
                                                cx.notify();
                                            })
                                        }),
                                )
                                .content(
                                    FieldContent::new()
                                        .child(
                                            FieldLabel::new("I agree to the code of conduct *")
                                                .html_for("agreed"),
                                        )
                                        .child(FieldError::new(agreed_error)),
                                ),
                        )
                        .child(
                            Field::new("more-field")
                                .child(
                                    FieldLabel::new(
                                        "Is there anything else you’d like us to know?",
                                    )
                                    .html_for("more"),
                                )
                                .child(Textarea::new("more")),
                        ),
                ),
        )
        .child(
            Button::new("submit")
                .text("Request to Join")
                .w_full()
                .mt(px(24.))
                .on_click(move |_, _, cx| submit(&send, cx)),
        )
        .when(sent, |form| {
            form.child(
                div()
                    .id("sent")
                    .role(Role::Status)
                    .aria_label("Request sent.")
                    .mt(px(8.))
                    .text_center()
                    .child(FieldDescription::new("Request sent.")),
            )
        })
        .into_any_element()
}

pub fn input(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(384.)
        .child(
            Field::new("field")
                .child(FieldLabel::new("Username").html_for("username"))
                .child(Input::new("username").placeholder("ada"))
                .child(FieldDescription::new(
                    "Choose a unique username for your account.",
                )),
        )
        .into_any_element()
}

pub fn textarea(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(384.)
        .child(
            Field::new("field")
                .child(FieldLabel::new("Feedback").html_for("feedback"))
                .child(Textarea::new("feedback").placeholder("What worked, what didn’t?"))
                .child(FieldDescription::new("It grows with your text.")),
        )
        .into_any_element()
}

pub fn select(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    // 弹层要留在预览区里,所以内容靠上。
    column(384.)
        .h_full()
        .child(
            Field::new("field")
                .child(FieldLabel::new("Department").html_for("department"))
                .child(
                    Select::new("department")
                        .child(
                            SelectTrigger::new()
                                .placeholder("Choose a department")
                                .w_full(),
                        )
                        .child(options([
                            ("design", "Design"),
                            ("engineering", "Engineering"),
                            ("research", "Research"),
                        ])),
                )
                .child(FieldDescription::new("Where you spend most of your week.")),
        )
        .into_any_element()
}

pub fn checkbox(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(384.)
        .child(
            FieldSet::new()
                .child(FieldLegend::new("Notify me about").variant(FieldLegendVariant::Label))
                .child(
                    Field::new("replies-field")
                        .orientation(FieldOrientation::Horizontal)
                        .child(Checkbox::new("replies").default_checked(true))
                        .child(FieldLabel::new("Replies to my comments").html_for("replies")),
                )
                .child(
                    Field::new("mentions-field")
                        .orientation(FieldOrientation::Horizontal)
                        .child(Checkbox::new("mentions"))
                        .content(
                            FieldContent::new()
                                .child(FieldLabel::new("Mentions").html_for("mentions"))
                                .child(FieldDescription::new(
                                    "Only from people in your workspace.",
                                )),
                        ),
                ),
        )
        .into_any_element()
}

pub fn choice_card(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let options = [
        (
            "kubernetes",
            "Kubernetes",
            "Run GPU workloads on a K8s cluster.",
            true,
        ),
        (
            "vm",
            "Virtual machine",
            "Access a cluster to run GPU workloads.",
            false,
        ),
    ];
    column(384.)
        .child(
            FieldGroup::new().children(options.map(|(value, title, description, checked)| {
                FieldLabel::card(
                    Field::new(value)
                        .orientation(FieldOrientation::Horizontal)
                        .content(
                            FieldContent::new()
                                .child(FieldTitle::new(title))
                                .child(FieldDescription::new(description)),
                        )
                        .child(
                            Checkbox::new(value)
                                .default_checked(checked)
                                .aria_label(title),
                        ),
                )
                .html_for(value)
            })),
        )
        .into_any_element()
}

pub fn fieldset(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let text = |id: &'static str, label: &'static str, placeholder: &'static str| {
        Field::new((ElementId::from(id), "field"))
            .child(FieldLabel::new(label).html_for(id))
            .child(Input::new(id).placeholder(placeholder))
    };
    column(384.)
        .child(
            FieldSet::new()
                .child(FieldLegend::new("Address"))
                .child(FieldDescription::new(
                    "We need your address to deliver your order.",
                ))
                .child(
                    FieldGroup::new()
                        .child(text("street", "Street address", "123 Main St"))
                        .child(
                            div()
                                .grid()
                                .grid_cols(2)
                                .gap(px(16.))
                                .child(text("city", "City", "Paris"))
                                .child(text("postal", "Postal code", "75001")),
                        ),
                ),
        )
        .into_any_element()
}

pub fn validation_and_errors(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(384.)
        .gap(px(16.))
        .child(
            Field::new("field")
                .invalid(true)
                .child(FieldLabel::new("Work email address").html_for("email"))
                .child(
                    Input::new("email")
                        .input_type(InputType::Email)
                        .default_value("ada@anthropic")
                        .invalid(true),
                )
                .child(FieldError::new(["Enter a valid email address"])),
        )
        .child(FieldError::new(["At least 8 characters", "One number"]).id("password-errors"))
        .into_any_element()
}

pub fn horizontal(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(448.)
        .h_full()
        .child(
            Field::new("field")
                .orientation(FieldOrientation::Horizontal)
                .content(
                    FieldContent::new()
                        .child(FieldLabel::new("Language").html_for("language"))
                        .child(FieldDescription::new("Used across the app and in emails.")),
                )
                .child(
                    Select::new("language")
                        .default_value("en")
                        .child(SelectTrigger::new())
                        .child(options([("en", "English"), ("fr", "Français")])),
                ),
        )
        .into_any_element()
}

pub fn separator(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    column(384.)
        .child(
            FieldGroup::new()
                .child(
                    Field::new("field")
                        .child(FieldLabel::new("Work email").html_for("email"))
                        .child(
                            Input::new("email")
                                .input_type(InputType::Email)
                                .placeholder("you@company.com"),
                        ),
                )
                .child(FieldSeparator::new().text("Or continue with"))
                .child(
                    Button::new("sso")
                        .variant(ButtonVariant::Secondary)
                        .text("Continue with SSO")
                        .w_full(),
                ),
        )
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let orientation = match props["orientation"].as_str() {
        Some("horizontal") => FieldOrientation::Horizontal,
        Some("responsive") => FieldOrientation::Responsive,
        _ => FieldOrientation::Vertical,
    };
    let invalid = props["invalid"].as_bool().unwrap_or(false);
    let label = FieldLabel::new("Username").html_for("username");
    let input = Input::new("username").placeholder("ada").invalid(invalid);
    let help = FieldDescription::new("Choose a unique username for your account.");
    let error = FieldError::new(invalid.then_some("That username is taken"));
    let field = Field::new("field").orientation(orientation).invalid(invalid);
    let field = if orientation == FieldOrientation::Vertical {
        field.child(label).child(input).child(help).child(error)
    } else {
        field
            .content(FieldContent::new().child(label).child(help).child(error))
            .child(input.w(px(176.)).flex_shrink_0())
    };

    column(448.)
        .child(FieldGroup::new().child(field))
        .into_any_element()
}
