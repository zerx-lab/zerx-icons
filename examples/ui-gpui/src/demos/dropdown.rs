use gpui_kit::{prelude::*, *};
use serde_json::Value;
// gpui 自己也有 `MenuItem`(系统菜单),这里显式引入本库的。
use zerx_ui_gpui::MenuItem;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "dropdown",
    demos: &[
        ("basic", basic),
        ("groups", groups),
        ("triggered-menu", triggered_menu),
        ("submenus", submenus),
        ("multiple-selection", multiple_selection),
        ("searchable", searchable),
        ("searchable-multiple", searchable_multiple),
        ("create-from-query", create_from_query),
        ("playground", playground),
    ],
};

/// 弹层示例把 trigger 放在预览区顶部,给面板留出高度。
fn top(menu: DropdownMenu) -> AnyElement {
    div()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .child(menu)
        .into_any_element()
}

fn trigger(text: impl Into<SharedString>) -> DropdownTrigger {
    DropdownTrigger::new(
        Button::new("trigger")
            .variant(ButtonVariant::Secondary)
            .text(text),
    )
}

/// 点一下勾上,再点取消。
fn toggle(
    list: &Entity<Vec<SharedString>>,
    item: SharedString,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let list = list.clone();
    move |_, cx| {
        list.update(cx, |list, cx| {
            match list.iter().position(|other| *other == item) {
                Some(index) => {
                    list.remove(index);
                }
                None => list.push(item.clone()),
            }
            cx.notify();
        });
    }
}

pub fn basic(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let views = [
        (
            "list",
            "List",
            Glyph::Custom(&["M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01"]),
        ),
        (
            "board",
            "Board",
            Glyph::Custom(&["M5 4h4v16H5zM15 4h4v10h-4z"]),
        ),
        (
            "calendar",
            "Calendar",
            Glyph::Custom(&["M4 6h16v14H4zM4 10h16M8 3v4M16 3v4"]),
        ),
        (
            "gallery",
            "Gallery",
            Glyph::Custom(&["M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"]),
        ),
    ];
    let view = window.use_keyed_state("view", cx, |_, _| "list");
    let current = *view.read(cx);

    Dropdown::new("basic")
        .aria_label("View")
        .children(views.map(|(value, label, icon)| {
            let view = view.clone();
            MenuItem::new(value)
                .label(label)
                .icon(icon)
                .checked(current == value)
                .on_select(move |_, cx| {
                    view.update(cx, |view, cx| {
                        *view = value;
                        cx.notify();
                    });
                })
        }))
        .into_any_element()
}

pub fn groups(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let sort = window.use_keyed_state("sort", cx, |_, _| "Name");
    let current = *sort.read(cx);

    Dropdown::new("groups")
        .aria_label("File options")
        .child(DropdownLabel::new("Sort by"))
        .children(["Name", "Date modified", "Size"].map(|label| {
            let sort = sort.clone();
            MenuItem::new(label)
                .checked(current == label)
                .on_select(move |_, cx| {
                    sort.update(cx, |sort, cx| {
                        *sort = label;
                        cx.notify();
                    });
                })
        }))
        .child(DropdownSeparator::new())
        .child(DropdownLabel::new("Actions"))
        .child(MenuItem::new("rename").label("Rename"))
        .child(
            MenuItem::new("duplicate")
                .label("Duplicate")
                .shortcut("mod+d"),
        )
        .child(MenuItem::new("delete").label("Delete").destructive(true))
        .into_any_element()
}

pub fn triggered_menu(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    top(DropdownMenu::new("triggered")
        .child(trigger("Options"))
        .child(
            DropdownContent::new()
                .aria_label("Options")
                .child(MenuItem::new("edit").label("Edit").shortcut("mod+e"))
                .child(
                    MenuItem::new("duplicate")
                        .label("Duplicate")
                        .shortcut("mod+d"),
                )
                .child(MenuItem::new("archive").label("Archive"))
                .child(MenuItem::new("move").label("Move").disabled(true))
                .child(DropdownSeparator::new())
                .child(MenuItem::new("delete").label("Delete").destructive(true)),
        ))
}

pub fn submenus(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    top(DropdownMenu::new("submenus")
        .child(trigger("File"))
        .child(
            DropdownContent::new()
                .aria_label("File")
                .child(MenuItem::new("new").label("New file"))
                .child(
                    DropdownSub::new()
                        .child(DropdownSubTrigger::new("share").label("Share"))
                        .child(
                            DropdownSubContent::new()
                                .child(MenuItem::new("link").label("Copy link"))
                                .child(MenuItem::new("email").label("Email"))
                                .child(MenuItem::new("message").label("Message")),
                        ),
                )
                .child(
                    DropdownSub::new()
                        .child(DropdownSubTrigger::new("export").label("Export as"))
                        .child(
                            DropdownSubContent::new()
                                .child(MenuItem::new("pdf").label("PDF"))
                                .child(MenuItem::new("markdown").label("Markdown"))
                                .child(MenuItem::new("html").label("HTML")),
                        ),
                )
                .child(DropdownSeparator::new())
                .child(MenuItem::new("close").label("Close")),
        ))
}

pub fn multiple_selection(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown = window.use_keyed_state("shown", cx, |_, _| {
        vec![SharedString::from("Name"), SharedString::from("Status")]
    });
    let current = shown.read(cx).clone();

    top(DropdownMenu::new("columns")
        .child(trigger("Columns"))
        .child(
            DropdownContent::new()
                .aria_label("Columns")
                .multiple(true)
                .children(
                    ["Name", "Status", "Owner", "Priority", "Updated"].map(|column| {
                        MenuItem::new(column)
                            .checked(current.iter().any(|other| *other == column))
                            .on_select(toggle(&shown, column.into()))
                    }),
                ),
        ))
}

pub fn searchable(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let countries = [
        "Argentina",
        "Australia",
        "Brazil",
        "Canada",
        "Chile",
        "Denmark",
        "Egypt",
        "Finland",
        "France",
        "Germany",
        "India",
        "Italy",
        "Japan",
        "Kenya",
        "Mexico",
        "Norway",
        "Portugal",
        "Spain",
    ];
    let query = window.use_keyed_state("query", cx, |_, _| SharedString::default());
    let country = window.use_keyed_state("country", cx, |_, _| "Japan");
    let text = query.read(cx).clone();
    let current = *country.read(cx);
    let matches = filter_by_query(&countries, &text, |name| name);
    let empty = matches.is_empty();

    top(DropdownMenu::new("countries")
        .child(trigger(current))
        .child(
            DropdownContent::new()
                .aria_label("Country")
                .child(DropdownSearch::new().value(text).on_value_change({
                    let query = query.clone();
                    move |value, _, cx| {
                        query.update(cx, |query, cx| {
                            *query = value.to_owned().into();
                            cx.notify();
                        });
                    }
                }))
                .children(matches.into_iter().map(|&name| {
                    let country = country.clone();
                    MenuItem::new(name)
                        .checked(name == current)
                        .on_select(move |_, cx| {
                            country.update(cx, |country, cx| {
                                *country = name;
                                cx.notify();
                            });
                        })
                }))
                .children(empty.then(|| DropdownEmpty::new("No countries found"))),
        ))
}

pub fn searchable_multiple(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let labels = [
        "Accessibility",
        "Bug",
        "Design",
        "Documentation",
        "Enhancement",
        "Performance",
        "Question",
        "Security",
    ];
    let query = window.use_keyed_state("query", cx, |_, _| SharedString::default());
    let picked = window.use_keyed_state("picked", cx, |_, _| vec![SharedString::from("Bug")]);
    let text = query.read(cx).clone();
    let chosen = picked.read(cx).clone();
    let matches = filter_by_query(&labels, &text, |label| label);
    let empty = matches.is_empty();

    top(DropdownMenu::new("labels")
        .child(trigger(format!("Labels ({})", chosen.len())))
        .child(
            DropdownContent::new()
                .aria_label("Labels")
                .multiple(true)
                .child(
                    DropdownSearch::new()
                        .value(text)
                        .placeholder("Search labels…")
                        .on_value_change({
                            let query = query.clone();
                            move |value, _, cx| {
                                query.update(cx, |query, cx| {
                                    *query = value.to_owned().into();
                                    cx.notify();
                                });
                            }
                        }),
                )
                .children(matches.into_iter().map(|&label| {
                    MenuItem::new(label)
                        .checked(chosen.iter().any(|other| *other == label))
                        .on_select(toggle(&picked, label.into()))
                }))
                .children(empty.then(|| DropdownEmpty::new("No labels found"))),
        ))
}

pub fn create_from_query(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let tags = window.use_keyed_state("tags", cx, |_, _| {
        ["Design", "Engineering", "Marketing", "Research", "Sales"]
            .map(SharedString::from)
            .to_vec()
    });
    let picked = window.use_keyed_state("picked", cx, |_, _| vec![SharedString::from("Design")]);
    let query = window.use_keyed_state("query", cx, |_, _| SharedString::default());
    let names = tags.read(cx).clone();
    let chosen = picked.read(cx).clone();
    let text = query.read(cx).clone();

    let create = can_create(&text, &names).then(|| {
        let (tags, picked, query) = (tags.clone(), picked.clone(), query.clone());
        let tag = SharedString::from(text.trim().to_owned());
        MenuItem::new("+create")
            .label(create_item_label(&text))
            .icon(Glyph::Plus)
            .close_on_click(false)
            .on_select(move |_, cx| {
                for list in [&tags, &picked] {
                    list.update(cx, |list, cx| {
                        list.push(tag.clone());
                        cx.notify();
                    });
                }
                query.update(cx, |query, cx| {
                    *query = SharedString::default();
                    cx.notify();
                });
            })
    });

    top(DropdownMenu::new("tags")
        .child(trigger(format!("Tags ({})", chosen.len())))
        .child(
            DropdownContent::new()
                .aria_label("Tags")
                .multiple(true)
                .child(
                    DropdownSearch::new()
                        .value(text.clone())
                        .placeholder("Find or create…")
                        .on_value_change({
                            let query = query.clone();
                            move |value, _, cx| {
                                query.update(cx, |query, cx| {
                                    *query = value.to_owned().into();
                                    cx.notify();
                                });
                            }
                        }),
                )
                .children(
                    filter_by_query(&names, &text, |tag| tag)
                        .into_iter()
                        .map(|tag| {
                            MenuItem::new(tag.clone())
                                .checked(chosen.contains(tag))
                                .on_select(toggle(&picked, tag.clone()))
                        }),
                )
                .children(create),
        ))
}

pub fn playground(props: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let inline = props["mode"] == "inline";
    let multiple = props["selection"] == "multiple";
    let selectable = props["selection"] != "none";
    let search = flag("search", false);
    let creatable = flag("creatable", false);
    let icons = flag("icons", true);
    let groups = flag("groups", false);
    let disabled_row = flag("disabledRow", false);
    let submenu = flag("submenu", true);

    let items = window.use_keyed_state("items", cx, |_, _| {
        ["Overview", "Activity", "Members", "Settings"]
            .map(SharedString::from)
            .to_vec()
    });
    let picked = window.use_keyed_state("picked", cx, |_, _| vec![SharedString::from("Overview")]);
    let query = window.use_keyed_state("query", cx, |_, _| SharedString::default());
    let names = items.read(cx).clone();
    let chosen = picked.read(cx).clone();
    let text = if search {
        query.read(cx).clone()
    } else {
        SharedString::default()
    };
    let matches = filter_by_query(&names, &text, |item| item);
    let create = search && creatable && can_create(&text, &names);

    let mut rows: Vec<MenuEntry> = Vec::new();
    if search {
        let query = query.clone();
        rows.push(
            DropdownSearch::new()
                .value(text.clone())
                .on_value_change(move |value, _, cx| {
                    query.update(cx, |query, cx| {
                        *query = value.to_owned().into();
                        cx.notify();
                    });
                })
                .into(),
        );
    }
    if groups {
        rows.push(DropdownLabel::new("Workspace").into());
    }
    for (index, item) in matches.iter().enumerate() {
        let item = (*item).clone();
        let mut row = MenuItem::new(item.clone()).disabled(disabled_row && index == 1);
        if icons {
            row = row.icon(Glyph::File);
        }
        if selectable {
            row = row.checked(chosen.contains(&item));
        }
        row = if multiple {
            row.on_select(toggle(&picked, item))
        } else {
            let picked = picked.clone();
            row.on_select(move |_, cx| {
                picked.update(cx, |picked, cx| {
                    *picked = vec![item.clone()];
                    cx.notify();
                });
            })
        };
        rows.push(row.into());
    }
    if create {
        let (items, picked, query) = (items.clone(), picked.clone(), query.clone());
        let item = SharedString::from(text.trim().to_owned());
        rows.push(
            MenuItem::new("+create")
                .label(create_item_label(&text))
                .icon(Glyph::Plus)
                .close_on_click(!multiple)
                .on_select(move |_, cx| {
                    items.update(cx, |items, cx| {
                        items.push(item.clone());
                        cx.notify();
                    });
                    picked.update(cx, |picked, cx| {
                        if !multiple {
                            picked.clear();
                        }
                        picked.push(item.clone());
                        cx.notify();
                    });
                    query.update(cx, |query, cx| {
                        *query = SharedString::default();
                        cx.notify();
                    });
                })
                .into(),
        );
    }
    if matches.is_empty() && !create {
        rows.push(DropdownEmpty::new("No results").into());
    }
    if submenu {
        rows.push(DropdownSeparator::new().into());
        if groups {
            rows.push(DropdownLabel::new("More").into());
        }
        let mut share = DropdownSubTrigger::new("share").label("Share");
        if icons {
            share = share.icon(Glyph::Custom(&["M12 4v12M7 9l5-5 5 5M5 20h14"]));
        }
        rows.push(
            DropdownSub::new()
                .child(share)
                .child(
                    DropdownSubContent::new()
                        .child(MenuItem::new("link").label("Copy link"))
                        .child(MenuItem::new("email").label("Email")),
                )
                .into(),
        );
    }

    if inline {
        return Dropdown::new("playground")
            .aria_label("Pages")
            .multiple(multiple)
            .children(rows)
            .into_any_element();
    }
    top(DropdownMenu::new("playground")
        .child(trigger("Open menu"))
        .child(
            DropdownContent::new()
                .aria_label("Open menu")
                .multiple(multiple)
                .children(rows),
        ))
}
