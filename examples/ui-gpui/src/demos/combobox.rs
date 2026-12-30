use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "combobox",
    demos: &[
        ("basic", basic),
        ("with-icons", with_icons),
        ("multiple-selection", multiple_selection),
        ("create-from-query", create_from_query),
        ("hide-picked", hide_picked),
        ("variants", variants),
        ("long-list", long_list),
        ("error-disabled", error_disabled),
        ("playground", playground),
    ],
};

const SEARCH: Glyph =
    Glyph::Custom(&["M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20"]);
const GLOBE: Glyph = Glyph::Custom(&[
    "M12 4a8 8 0 1 1 0 16a8 8 0 1 1 0-16zM4 12h16M12 4c3 3 3 13 0 16M12 4c-3 3-3 13 0 16",
]);

/// 字段靠上放,弹层在示例高度内向下展开。
fn top() -> Div {
    div()
        .h_full()
        .max_w_full()
        .flex()
        .flex_wrap()
        .justify_center()
        .items_start()
        .content_start()
        .gap(px(16.))
}

fn single(id: &'static str, combobox: ComboboxInput, items: &[&str], empty: &'static str) -> Combobox {
    Combobox::new(id)
        .items(items.iter().copied())
        .child(combobox)
        .child(ComboboxContent::new().empty(empty))
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let frameworks = [
        "Next.js",
        "SvelteKit",
        "Nuxt",
        "Remix",
        "Astro",
        "SolidStart",
        "Qwik City",
        "TanStack Start",
    ];
    top()
        .child(single(
            "framework",
            ComboboxInput::new()
                .aria_label("Framework")
                .placeholder("Search frameworks…")
                .w(px(240.)),
            &frameworks,
            "No framework found",
        ))
        .into_any_element()
}

pub fn with_icons(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let section = |value: &'static str, label: &'static str, path: &'static [&'static str]| {
        ComboboxItem::new(value, label).icon(Glyph::Custom(path))
    };
    let sections = [
        section("inbox", "Inbox", &["M4 13l3-8h10l3 8v6H4zM4 13h5l1 2h4l1-2h5"]),
        section(
            "projects",
            "Projects",
            &["M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"],
        ),
        section("calendar", "Calendar", &["M4 6h16v14H4zM4 10h16M8 4v4M16 4v4"]),
        section(
            "members",
            "Members",
            &["M12 5a3.5 3.5 0 1 1 0 7a3.5 3.5 0 1 1 0-7zM5 20a7 7 0 0 1 14 0"],
        ),
        section("billing", "Billing", &["M3 6h18v12H3zM3 10h18M7 15h4"]),
    ];
    top()
        .child(
            Combobox::new("section")
                .items(sections)
                .child(
                    ComboboxInput::new()
                        .aria_label("Section")
                        .icon(SEARCH)
                        .placeholder("Jump to…")
                        .w(px(240.)),
                )
                .child(ComboboxContent::new().empty("No section found")),
        )
        .into_any_element()
}

pub fn multiple_selection(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let languages = [
        "TypeScript",
        "Rust",
        "Go",
        "Python",
        "Swift",
        "Kotlin",
        "Elixir",
        "Zig",
    ];
    top()
        .child(
            Combobox::new("languages")
                .items(languages)
                .multiple(true)
                .default_value(["TypeScript", "Rust"])
                .child(
                    ComboboxInput::new()
                        .aria_label("Languages")
                        .placeholder("Add a language…")
                        .clearable(true)
                        .w(px(320.)),
                )
                .child(ComboboxContent::new().empty("No language found")),
        )
        .into_any_element()
}

/// 可新建的列表:新项追加到末尾并选中。
fn creatable(items: &Entity<Vec<SharedString>>) -> impl Fn(&str, &mut Window, &mut App) -> Option<SharedString> + 'static {
    let items = items.clone();
    move |query, _, cx| {
        let value = SharedString::from(query.to_owned());
        items.update(cx, |items, cx| {
            items.push(value.clone());
            cx.notify();
        });
        Some(value)
    }
}

fn list(
    key: &'static str,
    items: &'static [&'static str],
    window: &mut Window,
    cx: &mut App,
) -> Entity<Vec<SharedString>> {
    window.use_keyed_state(key, cx, |_, _| {
        items.iter().map(|&item| SharedString::from(item)).collect()
    })
}

pub fn create_from_query(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let labels = list("labels", &["Bug", "Feature", "Design", "Docs"], window, cx);
    top()
        .child(
            Combobox::new("labels")
                .items(labels.read(cx).clone())
                .multiple(true)
                .default_value(["Bug"])
                .on_create(creatable(&labels))
                .child(
                    ComboboxInput::new()
                        .aria_label("Labels")
                        .placeholder("Add a label…")
                        .w(px(320.)),
                )
                .child(ComboboxContent::new().empty("No label found")),
        )
        .into_any_element()
}

pub fn hide_picked(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let teammates = [
        "Ada Okafor",
        "Ben Ruiz",
        "Chloe Martin",
        "Dmitri Novak",
        "Emi Tanaka",
    ];
    top()
        .child(
            Combobox::new("reviewers")
                .items(teammates)
                .multiple(true)
                .hide_selected(true)
                .default_value(["Ada Okafor"])
                .child(
                    ComboboxInput::new()
                        .aria_label("Reviewers")
                        .placeholder("Add a reviewer…")
                        .w(px(320.)),
                )
                .child(
                    ComboboxContent::new()
                        .empty("No teammate found")
                        .all_selected("Everyone is added"),
                ),
        )
        .into_any_element()
}

pub fn variants(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let currencies = ["Euro", "US dollar", "Pound sterling", "Yen", "Swiss franc"];
    top()
        .children(
            [
                ("bordered", ComboboxVariant::Bordered, "Currency, bordered"),
                ("borderless", ComboboxVariant::Borderless, "Currency, borderless"),
            ]
            .map(|(id, variant, label)| {
                single(
                    id,
                    ComboboxInput::new()
                        .variant(variant)
                        .aria_label(label)
                        .placeholder("Currency…")
                        .w(px(200.)),
                    &currencies,
                    "No currency found",
                )
            }),
        )
        .into_any_element()
}

pub fn long_list(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let zones = [
        "Honolulu",
        "Anchorage",
        "Los Angeles",
        "Vancouver",
        "Denver",
        "Mexico City",
        "Chicago",
        "New York",
        "Toronto",
        "São Paulo",
        "Reykjavík",
        "London",
        "Lisbon",
        "Berlin",
        "Madrid",
        "Cairo",
        "Nairobi",
        "Dubai",
        "Mumbai",
        "Bangkok",
        "Singapore",
        "Shanghai",
        "Tokyo",
        "Sydney",
        "Auckland",
    ];
    top()
        .child(
            Combobox::new("zone")
                .items(zones.map(|zone| ComboboxItem::new(zone, zone).icon(GLOBE)))
                .child(
                    ComboboxInput::new()
                        .aria_label("Time zone")
                        .placeholder("Search time zones…")
                        .w(px(240.)),
                )
                .child(ComboboxContent::new().empty("No time zone found")),
        )
        .into_any_element()
}

pub fn error_disabled(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let countries = ["France", "Germany", "Japan", "Portugal", "Sweden"];
    let country = window.use_keyed_state("country", cx, |_, _| Vec::<SharedString>::new());
    let value = country.read(cx).clone();
    let message = value
        .is_empty()
        .then(|| SharedString::from("Choose a country to continue."));
    top()
        .flex_col()
        .items_center()
        .child(
            Combobox::new("billing")
                .items(countries)
                .value(value)
                .on_value_change(move |next, _, cx| {
                    country.update(cx, |country, cx| {
                        *country = next.to_vec();
                        cx.notify();
                    });
                })
                .child(
                    ComboboxInput::new()
                        .aria_label("Billing country")
                        .placeholder("Billing country…")
                        .error(message)
                        .w(px(260.)),
                )
                .child(ComboboxContent::new().empty("No country found")),
        )
        .child(
            Combobox::new("shipping")
                .items(countries)
                .default_value(["Japan"])
                .disabled(true)
                .child(ComboboxInput::new().aria_label("Shipping country").w(px(260.))),
        )
        .into_any_element()
}

pub fn playground(props: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let multiple = flag("multiple", true);
    let variant = if props["variant"] == "borderless" {
        ComboboxVariant::Borderless
    } else {
        ComboboxVariant::Bordered
    };
    let items = list(
        "teams",
        &["Design", "Engineering", "Marketing", "Sales", "Support"],
        window,
        cx,
    );
    let mut input = ComboboxInput::new()
        .variant(variant)
        .aria_label("Team")
        .placeholder("Search teams…")
        .clearable(flag("clearable", false))
        .error(flag("error", false).then(|| SharedString::from("Choose a team to continue.")))
        .w(px(280.));
    if flag("icon", false) {
        input = input.icon(SEARCH);
    }
    // 单选与多选的值形状不同,切换时重建。
    let mut combobox = Combobox::new(if multiple { "multiple" } else { "single" })
        .items(items.read(cx).clone())
        .multiple(multiple)
        .hide_selected(flag("hideSelected", false))
        .disabled(flag("disabled", false))
        .child(input)
        .child(
            ComboboxContent::new()
                .empty("No team found")
                .all_selected("Every team is added"),
        );
    if flag("creatable", false) {
        combobox = combobox.on_create(creatable(&items));
    }
    top().child(combobox).into_any_element()
}
