use std::time::Duration;

use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "autocomplete",
    demos: &[
        ("basic", basic),
        ("inline-completion", inline_completion),
        ("async-search", async_search),
        ("limit", limit),
        ("custom-rows", custom_rows),
        ("disabled", disabled),
        ("playground", playground),
    ],
};

const SEARCH: Glyph =
    Glyph::Custom(&["M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20"]);
const PIN: Glyph = Glyph::Custom(&[
    "M12 21s-6-5.5-6-11a6 6 0 0 1 12 0c0 5.5-6 11-6 11zM12 8a2 2 0 1 1 0 4a2 2 0 1 1 0-4z",
]);
const CITIES: [&str; 9] = [
    "Amsterdam",
    "Barcelona",
    "Berlin",
    "Copenhagen",
    "Lisbon",
    "London",
    "Porto",
    "Prague",
    "Vienna",
];

fn top() -> Div {
    div()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(16.))
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    top()
        .child(
            Autocomplete::new("city")
                .items(CITIES)
                .child(
                    AutocompleteInput::new()
                        .aria_label("City")
                        .placeholder("Where to?")
                        .w(px(280.)),
                )
                .child(AutocompleteContent::new().empty("No suggestion, your text is kept")),
        )
        .into_any_element()
}

pub fn inline_completion(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let commands = [
        "git checkout",
        "git cherry-pick",
        "git commit",
        "git fetch",
        "git rebase",
        "git stash",
    ];
    top()
        .children(
            [
                (true, "With inline completion"),
                (false, "Without"),
            ]
            .map(|(inline, label)| {
                Autocomplete::new(label)
                    .items(commands)
                    .inline_complete(inline)
                    .child(
                        AutocompleteInput::new()
                            .aria_label(label)
                            .placeholder(label)
                            .w(px(280.)),
                    )
                    .child(AutocompleteContent::new())
            }),
        )
        .into_any_element()
}

#[derive(Default)]
struct Search {
    query: SharedString,
    results: Vec<&'static str>,
    loading: bool,
    /// 丢掉即取消上一次搜索。
    task: Option<Task<()>>,
}

pub fn async_search(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let packages = [
        "astro",
        "react",
        "react-dom",
        "react-router",
        "redux",
        "remix",
        "rollup",
        "svelte",
        "vite",
        "vitest",
        "vue",
    ];
    let search = window.use_keyed_state("search", cx, |_, _| Search::default());
    let (query, results, loading) = {
        let search = search.read(cx);
        (search.query.clone(), search.results.clone(), search.loading)
    };
    top()
        .child(
            Autocomplete::new("package")
                .items(results)
                .unfiltered()
                .value(query)
                .loading(loading)
                .on_value_change(move |next, _, cx| {
                    let next = SharedString::from(next.to_owned());
                    search.update(cx, |search, cx| {
                        let needle = next.trim().to_lowercase();
                        search.query = next;
                        search.loading = !needle.is_empty();
                        if needle.is_empty() {
                            search.results.clear();
                            search.task = None;
                        } else {
                            // 模拟一次远程搜索。
                            search.task = Some(cx.spawn(async move |search, cx| {
                                cx.background_executor()
                                    .timer(Duration::from_millis(600))
                                    .await;
                                let _ = search.update(cx, |search, cx| {
                                    search.results = packages
                                        .into_iter()
                                        .filter(|name| name.contains(&needle))
                                        .collect();
                                    search.loading = false;
                                    cx.notify();
                                });
                            }));
                        }
                        cx.notify();
                    });
                })
                .child(
                    AutocompleteInput::new()
                        .aria_label("Package")
                        .icon(SEARCH)
                        .placeholder("Search packages…")
                        .w(px(280.)),
                )
                .child(
                    AutocompleteContent::new()
                        .empty("No package found")
                        .loading_label("Searching…"),
                ),
        )
        .into_any_element()
}

pub fn limit(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let ingredients = [
        "Basil",
        "Bay leaf",
        "Black pepper",
        "Cardamom",
        "Cinnamon",
        "Clove",
        "Coriander",
        "Cumin",
        "Dill",
        "Fennel",
        "Ginger",
        "Nutmeg",
        "Oregano",
        "Paprika",
        "Rosemary",
        "Thyme",
    ];
    top()
        .child(
            Autocomplete::new("ingredient")
                .items(ingredients)
                .limit(5)
                .child(
                    AutocompleteInput::new()
                        .aria_label("Ingredient")
                        .placeholder("Add an ingredient…")
                        .w(px(280.)),
                )
                .child(
                    AutocompleteContent::new()
                        .empty("No ingredient found")
                        .status(),
                ),
        )
        .into_any_element()
}

pub fn custom_rows(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let pages = [
        ("install", "Installation", "Getting started"),
        ("theming", "Theming", "Getting started"),
        ("button", "Button", "Components"),
        ("dialog", "Dialog", "Components"),
        ("select", "Select", "Components"),
        ("motion", "Motion tokens", "Foundations"),
    ];
    let query = window.use_keyed_state("query", cx, |_, _| SharedString::default());
    top()
        .child(
            Autocomplete::new("page")
                .items(pages.map(|(value, label, _)| AutocompleteItem::new(value, label)))
                .value(query.read(cx).clone())
                .on_value_change(move |next, _, cx| {
                    query.update(cx, |query, cx| {
                        *query = SharedString::from(next.to_owned());
                        cx.notify();
                    });
                })
                .child(
                    AutocompleteInput::new()
                        .aria_label("Documentation page")
                        .placeholder("Search the docs…")
                        .w(px(320.)),
                )
                .child(
                    AutocompleteContent::new()
                        .empty("No page found")
                        .render_item(move |item, query, cx| {
                            let group = pages
                                .iter()
                                .find(|page| page.0 == item.value())
                                .map(|page| page.2);
                            let label = SharedString::from(item.label().to_owned());
                            div()
                                .flex_1()
                                .flex()
                                .justify_between()
                                .gap(px(12.))
                                .child(autocomplete_match(label, query, cx))
                                .child(
                                    div()
                                        .text_color(color(cx.zx().colors().muted_foreground))
                                        .children(group),
                                )
                        }),
                ),
        )
        .into_any_element()
}

pub fn disabled(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    Autocomplete::new("locked")
        .default_value("Lisbon")
        .disabled(true)
        .child(AutocompleteInput::new().aria_label("City").w(px(280.)))
        .into_any_element()
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let mut input = AutocompleteInput::new()
        .aria_label("City")
        .placeholder("Where to?")
        .clearable(flag("clearable", false))
        .error(flag("error", false))
        .w(px(280.));
    if flag("icon", true) {
        input = input.icon(PIN);
    }
    top()
        .child(
            Autocomplete::new("playground")
                .items(CITIES)
                .inline_complete(flag("inlineComplete", true))
                .loading(flag("loading", false))
                .disabled(flag("disabled", false))
                .child(input)
                .child(
                    AutocompleteContent::new()
                        .empty("No city found")
                        .loading_label("Searching…"),
                ),
        )
        .into_any_element()
}
