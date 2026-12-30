use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "select",
    demos: &[
        ("basic", basic),
        ("variants", variants),
        ("with-icons", with_icons),
        ("groups", groups),
        ("scrollable", scrollable),
        ("error", error),
        ("disabled", disabled),
        ("playground", playground),
    ],
};

const BELL: Glyph = Glyph::Custom(&["M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15zM10 21h4"]);
const MAIL: Glyph = Glyph::Custom(&["M4 6h16v12H4zM4 7l8 6 8-6"]);
const PHONE: Glyph = Glyph::Custom(&["M8 3h8v18H8zM11 18h2"]);
const MUTE: Glyph =
    Glyph::Custom(&["M5 5l14 14M6 16V11a6 6 0 0 1 9-5.2M18 11v4M10 21h4"]);
const FOLDER: Glyph = Glyph::Custom(&[
    "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
]);

/// 触发器靠上放,弹层在示例高度内向下展开。
fn top() -> Div {
    div()
        .h_full()
        .flex()
        .flex_wrap()
        .justify_center()
        .items_start()
        .content_start()
        .gap(px(16.))
}

fn options<const N: usize>(items: [(&'static str, &'static str); N]) -> SelectContent {
    SelectContent::new().children(
        items
            .into_iter()
            .map(|(value, label)| SelectItem::new(value, label)),
    )
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    top()
        .child(
            Select::new("fruit")
                .child(
                    SelectTrigger::new()
                        .aria_label("Fruit")
                        .placeholder("Pick a fruit")
                        .w(px(200.)),
                )
                .child(options([
                    ("apple", "Apple"),
                    ("banana", "Banana"),
                    ("cherry", "Cherry"),
                    ("mango", "Mango"),
                    ("pear", "Pear"),
                ])),
        )
        .into_any_element()
}

pub fn variants(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    top()
        .children(
            [
                ("bordered", SelectVariant::Bordered, "Digest frequency, bordered"),
                ("borderless", SelectVariant::Borderless, "Digest frequency, borderless"),
            ]
            .map(|(id, variant, label)| {
                Select::new(id)
                    .default_value("weekly")
                    .child(
                        SelectTrigger::new()
                            .variant(variant)
                            .aria_label(label)
                            .w(px(180.)),
                    )
                    .child(options([
                        ("daily", "Daily"),
                        ("weekly", "Weekly"),
                        ("monthly", "Monthly"),
                    ]))
            }),
        )
        .into_any_element()
}

pub fn with_icons(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    top()
        .child(
            Select::new("channel")
                .child(
                    SelectTrigger::new()
                        .aria_label("Notification channel")
                        .icon(BELL)
                        .placeholder("Notify me by")
                        .w(px(200.)),
                )
                .child(
                    SelectContent::new()
                        .child(SelectItem::new("email", "Email").icon(MAIL))
                        .child(SelectItem::new("push", "Push").icon(PHONE))
                        .child(SelectItem::new("app", "In app").icon(BELL))
                        .child(SelectItem::new("none", "Nothing").icon(MUTE)),
                ),
        )
        .into_any_element()
}

pub fn groups(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    top()
        .child(
            Select::new("region")
                .child(
                    SelectTrigger::new()
                        .aria_label("Deployment region")
                        .placeholder("Choose a region")
                        .w(px(220.)),
                )
                .child(
                    SelectContent::new()
                        .child(
                            SelectGroup::new()
                                .child(SelectLabel::new("Europe"))
                                .child(SelectItem::new("fra", "Frankfurt"))
                                .child(SelectItem::new("lhr", "London"))
                                .child(SelectItem::new("arn", "Stockholm")),
                        )
                        .child(SelectSeparator)
                        .child(
                            SelectGroup::new()
                                .child(SelectLabel::new("Americas"))
                                .child(SelectItem::new("iad", "Washington, D.C."))
                                .child(SelectItem::new("gru", "São Paulo")),
                        ),
                ),
        )
        .into_any_element()
}

pub fn scrollable(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let zones = [
        "Honolulu",
        "Anchorage",
        "Los Angeles",
        "Denver",
        "Chicago",
        "New York",
        "São Paulo",
        "London",
        "Berlin",
        "Cairo",
        "Dubai",
        "Mumbai",
        "Bangkok",
        "Singapore",
        "Tokyo",
        "Auckland",
    ];
    top()
        .child(
            Select::new("zone")
                .child(
                    SelectTrigger::new()
                        .aria_label("Time zone")
                        .placeholder("Select a time zone")
                        .w(px(220.)),
                )
                .child(
                    SelectContent::new()
                        .children(zones.map(|zone| SelectItem::new(zone, zone))),
                ),
        )
        .into_any_element()
}

pub fn error(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let role = window.use_keyed_state("role", cx, |_, _| SharedString::default());
    let value = role.read(cx).clone();
    let message = value
        .is_empty()
        .then(|| SharedString::from("Choose a role to continue."));
    top()
        .child(
            Select::new("role")
                .value(value)
                .on_value_change(move |next, _, cx| {
                    role.update(cx, |role, cx| {
                        *role = SharedString::from(next.to_owned());
                        cx.notify();
                    });
                })
                .child(
                    SelectTrigger::new()
                        .aria_label("Role")
                        .placeholder("Select a role")
                        .error(message)
                        .w(px(240.)),
                )
                .child(options([
                    ("admin", "Administrator"),
                    ("editor", "Editor"),
                    ("viewer", "Viewer"),
                ])),
        )
        .into_any_element()
}

pub fn disabled(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    top()
        .child(
            Select::new("locked")
                .default_value("team")
                .disabled(true)
                .child(SelectTrigger::new().aria_label("Plan, locked").w(px(180.)))
                .child(options([("team", "Team")])),
        )
        .child(
            Select::new("plan")
                .child(
                    SelectTrigger::new()
                        .aria_label("Plan")
                        .placeholder("Choose a plan")
                        .w(px(180.)),
                )
                .child(
                    SelectContent::new()
                        .child(SelectItem::new("free", "Free"))
                        .child(SelectItem::new("pro", "Pro"))
                        .child(SelectItem::new("enterprise", "Enterprise").disabled(true)),
                ),
        )
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let flag = |name: &str| props[name].as_bool().unwrap_or(false);
    let icon = flag("icon");
    let variant = if props["variant"] == "borderless" {
        SelectVariant::Borderless
    } else {
        SelectVariant::Bordered
    };
    let mut trigger = SelectTrigger::new()
        .variant(variant)
        .aria_label("Project")
        .placeholder("Choose a project")
        .error(flag("error").then(|| SharedString::from("Choose a project to continue.")))
        .w(px(220.));
    if icon {
        trigger = trigger.icon(FOLDER);
    }
    let items = [
        ("website", "Website"),
        ("mobile", "Mobile app"),
        ("api", "Public API"),
        ("docs", "Documentation"),
    ]
    .map(|(value, label)| {
        let item = SelectItem::new(value, label);
        if icon { item.icon(FOLDER) } else { item }
    });
    top()
        .child(
            Select::new("project")
                .disabled(flag("disabled"))
                .child(trigger)
                .child(SelectContent::new().children(items)),
        )
        .into_any_element()
}
